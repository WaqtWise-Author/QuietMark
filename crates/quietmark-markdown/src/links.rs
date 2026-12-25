//! Which hrefs name a local document: the post-processing pass uses it to
//! turn an anchor into an in-app link.

use lol_html::{element, Settings};
use std::path::Path;

use crate::rewrite::rewrite;
use crate::urls::{attribute_text, file_url_to_path, has_foreign_scheme, path_spellings};

/// An href that names something on the filesystem.
pub(crate) struct LocalLink<'a> {
    /// The path as a link writes it, with a `file:` URL turned into one.
    pub path: String,
    pub fragment: Option<&'a str>,
}

impl LocalLink<'_> {
    /// Whether the path names a Markdown document, by its extension.
    pub fn is_markdown(&self) -> bool {
        Path::new(&self.path)
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| {
                ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("markdown")
            })
    }
}

/// `path`, a real file name, spelled so that a link can hold it: `#` would be
/// read as the start of a fragment, and `%` as an encoded letter. Whoever opens
/// the link tries the path percent-decoded too ([`path_spellings`]), so nothing
/// else needs a spelling of its own.
fn as_link_path(path: &str) -> String {
    path.replace('%', "%25").replace('#', "%23")
}

/// The file an href names, or `None` when it addresses something else — a
/// URL with a scheme of its own, a place in the same document, or nothing
/// with an extension.
///
/// A fragment belongs to the target document, not to its file name, so it
/// is split off before the extension is read.
pub(crate) fn local_link(href: &str) -> Option<LocalLink<'_>> {
    if has_foreign_scheme(href) {
        return None;
    }
    let (path, fragment) = href
        .split_once('#')
        .map_or((href, None), |(path, fragment)| (path, Some(fragment)));
    // The app resolves the link as a filesystem path, so a `file:` URL is
    // turned into one here rather than being joined onto the base directory
    // as a literal string.
    let path = file_url_to_path(path).map_or_else(
        || path.to_string(),
        |path| as_link_path(&path.to_string_lossy()),
    );
    std::path::Path::new(&path).extension()?;
    Some(LocalLink { path, fragment })
}

/// Whether the file a local link points at exists. The check is what the
/// click handler will do with the same path, so a link that cannot open is
/// shown as such before it is clicked.
///
/// One on another computer is taken at its word: looking would reach out to
/// it (see [`crate::machine`]).
pub(crate) fn link_target_exists(base_dir: &Path, path: &str) -> bool {
    if crate::machine::on_another_machine(base_dir, path) {
        return true;
    }
    path_spellings(path).any(|path| base_dir.join(&*path).is_file())
}

/// Turn `el` into the `span.md-link` the app follows (see the HTML contract
/// in the crate docs). `link` is what it says, not how the markup spells it.
pub(crate) fn make_document_link(
    el: &mut lol_html::html_content::Element,
    link: &str,
    class: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    el.set_tag_name("span")?;
    el.remove_attribute("href");
    set_link(el, link)?;
    el.set_attribute("class", class)?;
    el.set_attribute(
        "onmousedown",
        "if(event.button===0||event.button===1){event.preventDefault();window.handleMarkdownLinkClick(this.dataset.mdLink,event.button)}",
    )?;
    Ok(())
}

fn set_link(
    el: &mut lol_html::html_content::Element,
    link: &str,
) -> Result<(), lol_html::errors::AttributeNameError> {
    el.set_attribute(
        "data-md-link",
        &html_escape::encode_double_quoted_attribute(link),
    )
}

/// `html`, rendered from the document at `document_path`, with its links
/// made to name their targets the same wherever it is shown.
///
/// A document link keeps the path as written, which the app resolves
/// against the document on screen; shown on another document's page it
/// would resolve against that one instead. A relative path is therefore
/// joined onto the directory `document_path` is in, and a link that is only
/// a fragment becomes a document link to `document_path` itself.
pub(crate) fn rebase_document_links(html: &str, document_path: &Path) -> String {
    let base_dir = document_path.parent().unwrap_or(Path::new(""));
    let settings = Settings::new()
        .append_element_content_handler(element!("span.md-link[data-md-link]", |el| {
            let Some(link) = el.get_attribute("data-md-link") else {
                return Ok(());
            };
            let link = attribute_text(&link);
            let (path, fragment) = link
                .split_once('#')
                .map_or((&*link, None), |(path, fragment)| (path, Some(fragment)));
            if Path::new(path).is_absolute() {
                return Ok(());
            }
            let rebased = Path::new(&as_link_path(&base_dir.to_string_lossy()))
                .join(path)
                .display()
                .to_string();
            let rebased = match fragment {
                Some(fragment) => format!("{rebased}#{fragment}"),
                None => rebased,
            };
            set_link(el, &rebased)?;
            Ok(())
        }))
        .append_element_content_handler(element!(r##"a[href^="#"]"##, |el| {
            let Some(href) = el.get_attribute("href") else {
                return Ok(());
            };
            let link = format!(
                "{}{}",
                as_link_path(&document_path.to_string_lossy()),
                attribute_text(&href)
            );
            make_document_link(el, &link, "md-link")?;
            Ok(())
        }));
    // Links left unrebased still open something; links cut off open nothing.
    rewrite(html, settings).unwrap_or_else(|_| html.to_string())
}
