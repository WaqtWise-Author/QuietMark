//! Markdown rendering for the desktop app.
//!
//! The rendering pipeline itself lives in the `quietmark-markdown` crate.
//! This module re-exports the items the app uses and
//! supplies the user's rendering preferences from the global `CONFIG`, so the
//! app's call sites keep their two-argument signatures.
//!
//! The re-export is an explicit list rather than a glob: the functions below
//! share their names with quietmark-markdown's originals, which take the options
//! as one more argument, and a glob would import those only to shadow them.

pub use quietmark_markdown::{
    BlockKind, HeadingInfo, ImageResolution, RawHtml, ReadingBlock, ReadingProfile, RenderOptions,
    SourcePosition, SourceRange,
};

use crate::config::CONFIG;
use anyhow::Result;
use std::path::Path;

fn render_options() -> RenderOptions {
    RenderOptions {
        images: ImageResolution::Deferred {
            base_url: crate::assets::image_base_url(),
        },
        ..CONFIG.read().markdown.clone()
    }
}

/// A document rendered for the app: the page, its outline and what it asks
/// a reader to read.
pub struct Rendered {
    pub html: String,
    pub headings: Vec<HeadingInfo>,
    pub reading: ReadingProfile,
}

/// Render Markdown to HTML with TOC information, honoring the user's
/// rendering preferences.
pub fn render_to_html_with_toc(
    markdown: impl AsRef<str>,
    base_path: impl AsRef<Path>,
) -> Result<Rendered> {
    let rendered = quietmark_markdown::render_to_html_with_toc(markdown, base_path, &render_options())?;
    crate::assets::images::register(rendered.images);
    Ok(Rendered {
        html: rendered.html,
        headings: rendered.headings,
        reading: rendered.reading,
    })
}

/// Extract the Markdown source behind a selection of the rendered text.
///
/// The same preferences the document was rendered with, because the map that
/// answers this is built by parsing the source again: reading it any other
/// way would describe a document the reader is not looking at.
pub fn extract_source_selection(
    source: impl AsRef<str>,
    selected_text: impl AsRef<str>,
) -> Option<String> {
    quietmark_markdown::extract_source_selection(source, selected_text, &render_options())
}

/// The content of one rendered block, read out of the source it was
/// rendered from, with the same preferences so that the same text counts as
/// syntax.
pub fn block_content(
    source: impl AsRef<str>,
    kind: BlockKind,
    range: &SourceRange,
    until: Option<SourcePosition>,
) -> Option<String> {
    quietmark_markdown::block_content(source.as_ref(), kind, range, until, &render_options())
}

/// The preferences a preview of another document is rendered with: the
/// reader's, so that its heading ids are the ones opening it would give.
/// What a preview may not do whatever they are — fetch, run raw HTML — is
/// `quietmark_markdown::render_preview`'s to hold back.
pub fn preview_options() -> RenderOptions {
    render_options()
}

/// Render the document at `path` to be shown on another document's page,
/// with `options` from [`preview_options`]: heading ids kept, local images
/// served like the document's own and nothing fetched from elsewhere, and
/// links rebased so that they name what they named in their own document.
pub fn render_preview(
    markdown: impl AsRef<str>,
    path: impl AsRef<Path>,
    options: &RenderOptions,
) -> Result<String> {
    let rendered = quietmark_markdown::render_preview(markdown, path, options)?;
    crate::assets::images::register(rendered.images);
    Ok(rendered.html)
}
