mod block;
mod engine;
mod error;
mod frontmatter;
mod headings;
mod images;
mod line_endings;
mod links;
mod machine;
mod options;
mod post_process;
mod reading;
mod remote_media;
mod rewrite;
mod sanitize;
mod urls;

pub use block::*;
pub use engine::*;
pub use error::*;
pub use headings::*;
pub use images::*;
pub use machine::*;
pub use options::*;
pub use reading::*;
pub use remote_media::*;

use frontmatter::extract_and_render_frontmatter;
use post_process::post_process_html_tags;
use remote_media::detach;
use std::path::{Path, PathBuf};

/// Everything the render functions need after the document was rendered.
struct PipelineResult {
    raw_html: String,
    frontmatter_html: String,
    base_dir: PathBuf,
    headings: Vec<HeadingInfo>,
    reading: ReadingProfile,
}

/// Run the pipeline up to the raw HTML: frontmatter extraction and the
/// engine.
///
/// With `with_toc`, the headings are collected from the same parse and keep
/// their ids on the rendered headings; without it no ids are written and
/// `headings` comes back empty.
fn run_pipeline(
    markdown: &str,
    base_path: &Path,
    options: &RenderOptions,
    with_toc: bool,
) -> Result<PipelineResult, RenderError> {
    let base_dir = base_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));

    let markdown = line_endings::normalize(markdown);
    let (frontmatter_html, body, frontmatter_lines) = extract_and_render_frontmatter(&markdown);
    let rendered = engine::render(&body, frontmatter_lines, options, with_toc)?;

    Ok(PipelineResult {
        raw_html: rendered.html,
        frontmatter_html,
        base_dir,
        headings: rendered.headings,
        reading: rendered.reading,
    })
}

/// Prepend frontmatter HTML to the post-processed output.
fn prepend_frontmatter(frontmatter_html: &str, html_output: String) -> String {
    if frontmatter_html.is_empty() {
        html_output
    } else {
        format!("{}\n{}", frontmatter_html, html_output)
    }
}

/// A local image the host agreed to serve, and the file it stands for.
///
/// Produced only under [`ImageResolution::Deferred`]; the id is the one that
/// appears in the `<img src>` the render wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeferredImage {
    pub id: String,
    pub path: PathBuf,
    /// What to answer the request with, from the same table the inlined
    /// path uses, so the two do not disagree about a format.
    pub mime: &'static str,
}

/// What a render produced.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RenderResult {
    /// The rendered document.
    pub html: String,
    /// Every heading, when a table of contents was asked for; otherwise empty,
    /// because a render without one writes no ids to point at.
    pub headings: Vec<HeadingInfo>,
    /// The images the host has to serve, in the order they were first
    /// referenced. Always empty under [`ImageResolution::DataUrl`], where the
    /// bytes are in the document already.
    pub images: Vec<DeferredImage>,
    /// What the document asks a reader to read, one entry per top-level
    /// block (see [`ReadingProfile`]). The frontmatter is not read.
    pub reading: ReadingProfile,
}

/// Render Markdown to HTML.
///
/// Relative links and images resolve against the directory of `base_path`.
pub fn render_to_html(
    markdown: impl AsRef<str>,
    base_path: impl AsRef<Path>,
    options: &RenderOptions,
) -> Result<RenderResult, RenderError> {
    render(markdown.as_ref(), base_path.as_ref(), options, false)
}

/// Render Markdown to HTML, keeping the heading ids and reporting the
/// headings a table of contents is built from.
pub fn render_to_html_with_toc(
    markdown: impl AsRef<str>,
    base_path: impl AsRef<Path>,
    options: &RenderOptions,
) -> Result<RenderResult, RenderError> {
    render(markdown.as_ref(), base_path.as_ref(), options, true)
}

/// Render the document at `base_path` to be previewed on another
/// document's page, beside a link to it.
///
/// Heading ids are kept, so the part a link's fragment names can be found
/// in it, and its links are rebased (see [`rebase_document_links`]) so that
/// they go on naming what they named in their own document. The result
/// carries no source ranges, which would point into the wrong file.
///
/// Nothing in it is fetched from elsewhere, whatever `options` allow: a
/// preview appears when the pointer passes over a link, which is not the
/// reader opening the document, so nothing the document names is sent a
/// request for having been passed over. Raw HTML
/// is escaped — the filter a reader trusts their own documents to lets
/// through a stylesheet or a style's `url()` — and media from another host
/// is dropped. A Mermaid diagram is the exception: it is handed to the page,
/// which draws it as it would its own — images it names included — and
/// takes out of the drawing only what would run in the app
/// (`frontend/src/preview-diagram.ts`).
pub fn render_preview(
    markdown: impl AsRef<str>,
    base_path: impl AsRef<Path>,
    options: &RenderOptions,
) -> Result<RenderResult, RenderError> {
    let base_path = base_path.as_ref();
    let options = RenderOptions {
        raw_html: RawHtml::Escape,
        ..options.clone()
    };
    let mut rendered = render(markdown.as_ref(), base_path, &options, true)?;
    let local = match &options.images {
        ImageResolution::Deferred { base_url } => Some(base_url.as_str()),
        _ => None,
    };
    let html = detach(&rendered.html, local);
    rendered.html = rebase_document_links(&html, base_path);
    Ok(rendered)
}

/// `html`, rendered from the document at `document_path`, made to be shown
/// on another document's page: every document link names its target the
/// way it did in its own document.
///
/// `data-md-link` holds a path as written, which the app resolves against
/// the document on screen, so a relative one is joined onto the directory
/// of `document_path`; a fragment-only link, which would otherwise scroll
/// the page it is shown on, becomes a document link to `document_path`
/// itself. Links with a scheme of their own are left alone.
pub fn rebase_document_links(html: &str, document_path: impl AsRef<Path>) -> String {
    links::rebase_document_links(html, document_path.as_ref())
}

fn render(
    markdown: &str,
    base_path: &Path,
    options: &RenderOptions,
    with_toc: bool,
) -> Result<RenderResult, RenderError> {
    let pipeline = run_pipeline(markdown, base_path, options, with_toc)?;

    let post_processed = post_process_html_tags(
        &pipeline.raw_html,
        &pipeline.base_dir,
        &options.images,
        options.raw_html,
    );
    let (html_output, images) = match post_processed {
        Ok(post_processed) => post_processed,
        Err(interrupted) => {
            tracing::debug!(error = %interrupted.error, "post-processing stopped part way");
            match options.raw_html {
                // What the filter did not reach would reach the page
                // unfiltered. Escaped, the raw HTML needs no filter to be
                // safe, and the document is shown whole.
                RawHtml::Filter => {
                    let escaped = RenderOptions {
                        raw_html: RawHtml::Escape,
                        ..options.clone()
                    };
                    return render(markdown, base_path, &escaped, with_toc);
                }
                // Trusted with its raw HTML, the document loses only its
                // images and link targets by being shown as it came.
                RawHtml::Allow => (pipeline.raw_html, Vec::new()),
                // Nothing raw is left to be ambiguous, so this is not
                // expected; what was written went through the filter.
                RawHtml::Escape => (interrupted.written, Vec::new()),
            }
        }
    };

    Ok(RenderResult {
        html: prepend_frontmatter(&pipeline.frontmatter_html, html_output),
        headings: pipeline.headings,
        images,
        reading: pipeline.reading,
    })
}
