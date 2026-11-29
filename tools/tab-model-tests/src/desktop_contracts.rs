//! Check complete native-window initializers, including fixtures behind cfg(test).
use std::{collections::BTreeSet, fs, path::Path};
use syn::{
    visit::{self, Visit},
    ExprStruct, Item, ItemImpl, Member, Type,
};

struct Initializers<'a> {
    expected: &'a BTreeSet<String>,
    file: &'a Path,
    in_params_impl: bool,
    checked: usize,
}

impl<'ast> Visit<'ast> for Initializers<'_> {
    fn visit_item_impl(&mut self, implementation: &'ast ItemImpl) {
        let previous = self.in_params_impl;
        self.in_params_impl = matches!(&*implementation.self_ty,
            Type::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == "CreateMainWindowConfigParams"));
        visit::visit_item_impl(self, implementation);
        self.in_params_impl = previous;
    }

    fn visit_expr_struct(&mut self, expression: &'ast ExprStruct) {
        let name = expression.path.segments.last().unwrap().ident.to_string();
        if expression.rest.is_none()
            && (name == "CreateMainWindowConfigParams" || (name == "Self" && self.in_params_impl))
        {
            let supplied: BTreeSet<_> = expression
                .fields
                .iter()
                .filter_map(|field| {
                    if let Member::Named(name) = &field.member {
                        Some(name.to_string())
                    } else {
                        None
                    }
                })
                .collect();
            let missing: Vec<_> = self.expected.difference(&supplied).collect();
            assert!(
                missing.is_empty(),
                "{} has an incomplete window initializer: {missing:?}",
                self.file.display()
            );
            self.checked += 1;
        }
        visit::visit_expr_struct(self, expression);
    }
}

fn scan(directory: &Path, expected: &BTreeSet<String>) -> usize {
    let mut checked = 0;
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            checked += scan(&path, expected);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let source = fs::read_to_string(&path).unwrap();
            let parsed = syn::parse_file(&source).unwrap();
            let mut visitor = Initializers {
                expected,
                file: &path,
                in_params_impl: false,
                checked: 0,
            };
            visitor.visit_file(&parsed);
            checked += visitor.checked;
        }
    }
    checked
}

#[test]
fn every_complete_window_initializer_including_test_fixtures_supplies_all_fields() {
    let root = Path::new(env!("QUIETMARK_DESKTOP_TEST_ROOT"));
    let source = fs::read_to_string(root.join("window/main.rs")).unwrap();
    let parsed = syn::parse_file(&source).unwrap();
    let declaration = parsed
        .items
        .into_iter()
        .find_map(|item| match item {
            Item::Struct(item) if item.ident == "CreateMainWindowConfigParams" => Some(item),
            _ => None,
        })
        .expect("native window parameter declaration");
    let expected = declaration
        .fields
        .iter()
        .filter_map(|field| field.ident.as_ref().map(ToString::to_string))
        .collect();
    assert!(
        scan(root, &expected) >= 2,
        "check both the production constructor and native test fixture"
    );
}

#[test]
fn reader_builder_always_starts_maximized() {
    let root = Path::new(env!("QUIETMARK_DESKTOP_TEST_ROOT"));
    let source = fs::read_to_string(root.join("window/main.rs")).unwrap();
    let parsed = syn::parse_file(&source).unwrap();
    let builder = parsed
        .items
        .into_iter()
        .find_map(|item| match item {
            Item::Fn(item) if item.sig.ident == "create_main_window_config" => Some(item),
            _ => None,
        })
        .unwrap();
    struct Check {
        maximized: bool,
        custom_geometry: bool,
    }
    impl<'ast> Visit<'ast> for Check {
        fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
            if call.method == "with_maximized" {
                self.maximized = matches!(call.args.first(), Some(syn::Expr::Lit(lit))
                    if matches!(&lit.lit, syn::Lit::Bool(value) if value.value));
            }
            if call.method == "with_position" || call.method == "with_inner_size" {
                self.custom_geometry = true;
            }
            visit::visit_expr_method_call(self, call);
        }
    }
    let mut check = Check {
        maximized: false,
        custom_geometry: false,
    };
    check.visit_item_fn(&builder);
    assert!(check.maximized && !check.custom_geometry);
}
