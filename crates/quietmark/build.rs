use std::io::Write;
use std::path::{Path, PathBuf};

fn main() {
    stamp_version();
    let assets = frontend_assets();
    write_frontend_manifest(&assets);
}

fn stamp_version() {
    // 1. If QUIETMARK_BUILD_VERSION is already set, use it as-is
    println!("cargo:rerun-if-env-changed=QUIETMARK_BUILD_VERSION");
    if let Ok(v) = std::env::var("QUIETMARK_BUILD_VERSION") {
        if !v.is_empty() {
            println!("cargo:rustc-env=QUIETMARK_BUILD_VERSION={v}");
            return;
        }
    }

    // 2. Try VERSION file (used by private builds to override git describe)
    println!("cargo:rerun-if-changed=../../VERSION");
    if let Ok(v) = std::fs::read_to_string("../../VERSION") {
        let v = v.trim();
        let v = v.strip_prefix('v').unwrap_or(v);
        if !v.is_empty() {
            println!("cargo:rustc-env=QUIETMARK_BUILD_VERSION={v}");
            return;
        }
    }

    // 3. Try git describe (works in a Git checkout)
    if let Some(version) = git(&["describe", "--tags", "--always", "--dirty"]) {
        // Strip 'v' prefix (e.g., "v0.15.3" -> "0.15.3")
        let version = version.strip_prefix('v').unwrap_or(&version);
        println!("cargo:rustc-env=QUIETMARK_BUILD_VERSION={version}");
        // Rerun when git state changes. This crate sits below the repository
        // root and may be checked out as a worktree, so ask git where these
        // files really live instead of assuming `.git/` next to Cargo.toml
        // (a missing path would make cargo re-run this script on every build).
        for file in ["HEAD", "refs/tags", "packed-refs"] {
            if let Some(path) = git(&["rev-parse", "--git-path", file]) {
                println!("cargo:rerun-if-changed={path}");
            }
        }
        return;
    }

    // 4. Fallback to Cargo.toml version
    println!(
        "cargo:rustc-env=QUIETMARK_BUILD_VERSION={}",
        std::env::var("CARGO_PKG_VERSION").unwrap()
    );
}

/// JavaScript and CSS files served by the app's custom asset protocol.
///
/// Dynamic imports produce additional JavaScript chunks. Keep their names in
/// one generated manifest so debug builds can read them from disk and release
/// builds can embed the exact same set in the executable.
fn frontend_assets() -> Vec<(String, &'static str)> {
    let root = Path::new("assets/frontend");
    let mut files = Vec::new();
    if root.exists() {
        collect_frontend_assets(root, root, &mut files);
    }

    // Keep `cargo check` useful before the frontend has been built. Release
    // builds still require both files, just as they did before chunking.
    for (name, mime) in [
        ("main.js", "text/javascript; charset=utf-8"),
        ("main.css", "text/css; charset=utf-8"),
    ] {
        if !files.iter().any(|(existing, _)| existing == name) {
            files.push((name.to_string(), mime));
        }
    }

    files.sort_by(|left, right| left.0.cmp(&right.0));
    println!("cargo:rerun-if-changed={}", root.display());
    files
}

fn collect_frontend_assets(
    root: &Path,
    directory: &Path,
    files: &mut Vec<(String, &'static str)>,
) {
    let entries = std::fs::read_dir(directory).unwrap_or_else(|error| {
        panic!("{}: {error}", directory.display());
    });
    println!("cargo:rerun-if-changed={}", directory.display());

    for entry in entries {
        let entry = entry.unwrap_or_else(|error| panic!("{}: {error}", directory.display()));
        let path = entry.path();
        if path.is_dir() {
            collect_frontend_assets(root, &path, files);
            continue;
        }

        let mime = match path.extension().and_then(|extension| extension.to_str()) {
            Some("js") => "text/javascript; charset=utf-8",
            Some("css") => "text/css; charset=utf-8",
            _ => continue,
        };
        println!("cargo:rerun-if-changed={}", path.display());
        let relative = path
            .strip_prefix(root)
            .expect("a walked frontend asset is under the frontend root")
            .to_string_lossy()
            .replace('\\', "/");
        files.push((relative, mime));
    }
}

/// Write the manifest and, for release builds, compressed copies of every
/// frontend module. The application remains a single executable; lazy chunks
/// are embedded just like the main entry and decompressed once on first use.
fn write_frontend_manifest(assets: &[(String, &'static str)]) {
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR is set by cargo"));
    let manifest_path = out_dir.join("frontend_manifest.rs");
    let mut manifest = String::from("pub(super) const BUNDLE: &[Bundled] = &[\n");
    for (name, mime) in assets {
        manifest.push_str(&format!(
            "    Bundled {{ name: {name:?}, mime: {mime:?} }},\n"
        ));
    }
    manifest.push_str("];\n");
    std::fs::write(&manifest_path, manifest)
        .unwrap_or_else(|error| panic!("{}: {error}", manifest_path.display()));

    if std::env::var_os("CARGO_CFG_DEBUG_ASSERTIONS").is_some() {
        return;
    }

    let compressed_dir = out_dir.join("frontend_assets");
    std::fs::create_dir_all(&compressed_dir)
        .unwrap_or_else(|error| panic!("{}: {error}", compressed_dir.display()));
    let release_path = out_dir.join("frontend_release.rs");
    let mut release = String::from(
        "use super::Bundled;\nuse std::borrow::Cow;\nuse std::io::Read;\nuse std::sync::OnceLock;\n",
    );

    for (index, (name, _)) in assets.iter().enumerate() {
        let source = Path::new("assets/frontend").join(name);
        if !source.is_file() {
            panic!(
                "{} is missing. Run `just frontend::assets` before building a release.",
                source.display()
            );
        }
        let compressed_path = compressed_dir.join(format!("{index}.gz"));
        compress(&source, &compressed_path);
        release.push_str(&format!(
            "static ASSET_{index}: OnceLock<Vec<u8>> = OnceLock::new();\nconst COMPRESSED_{index}: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/frontend_assets/{index}.gz\"));\n"
        ));
    }

    release.push_str("pub fn bytes(file: Bundled) -> Option<Cow<'static, [u8]>> {\n    match file.name {\n");
    for (index, (name, _)) in assets.iter().enumerate() {
        release.push_str(&format!(
            "        {name:?} => Some(Cow::Borrowed(ASSET_{index}.get_or_init(|| decompress(COMPRESSED_{index})).as_slice())),\n"
        ));
    }
    release.push_str(
        "        _ => None,\n    }\n}\n\nfn decompress(compressed: &[u8]) -> Vec<u8> {\n    let mut bytes = Vec::new();\n    flate2::read::GzDecoder::new(compressed)\n        .read_to_end(&mut bytes)\n        .expect(\"the embedded frontend asset was compressed by this build\");\n    bytes\n}\n",
    );
    std::fs::write(&release_path, release)
        .unwrap_or_else(|error| panic!("{}: {error}", release_path.display()));
}

fn compress(source: &Path, destination: &Path) {
    let bytes = std::fs::read(source).unwrap_or_else(|error| {
        panic!(
            "{}: {error}. Run `just frontend::assets` to build the bundle first.",
            source.display()
        )
    });

    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    encoder
        .write_all(&bytes)
        .and_then(|()| encoder.finish())
        .and_then(|compressed| std::fs::write(destination, compressed))
        .unwrap_or_else(|error| panic!("{}: {error}", destination.display()));
}

/// Run `git` with `args` and return its trimmed stdout on success.
fn git(args: &[&str]) -> Option<String> {
    let output = std::process::Command::new("git").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
