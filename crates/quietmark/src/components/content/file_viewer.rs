mod viewer_window_bridge;

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::context_menu::ContextMenuData;
use super::context_menu_state::{open_context_menu, ContentContextMenuState};
use crate::config::CONFIG;
use crate::document_link::{open_document_link, scroll_to_heading_js, LinkOpen};
use crate::highlights::page::{show_js, take_up, use_page_highlights};
use crate::markdown::render_to_html_with_toc;
use crate::scroll_anchor::ScrollAnchor;
use crate::state::RenderedSource;
use crate::state::{AppState, DocumentContent, Unreadable};
use crate::utils::file::is_markdown_file;
use crate::utils::page_runtime::once_quietmark_has;
use crate::watcher::FILE_WATCHER;
use viewer_window_bridge::use_viewer_window_bridge;

/// Data structure for markdown link clicks from JavaScript
#[derive(Serialize, Deserialize)]
struct LinkClickData {
    path: String,
    button: u32,
    /// Where the reader was when they clicked, so that going back lands there
    scroll_anchor: ScrollAnchor,
}

/// A request from the page for the document a link points at, to preview it.
#[derive(Deserialize)]
struct LinkPreviewRequest {
    /// Which request this is; the page drops answers to any but its latest.
    seq: u64,
    /// The link as written in the document on screen.
    link: String,
}

/// Mouse button constants
const LEFT_CLICK: u32 = 0;
const MIDDLE_CLICK: u32 = 1;

/// Jump to the top of a document that has just been replaced.
///
/// It goes through the renderer rather than scrolling `.content` directly so
/// that a destination still being held from the previous document is given up
/// (see `frontend/src/scroll-destination.ts`); the raw scroll is the fallback
/// for the moment before the renderer module has finished loading.
const SCROLL_RESET_JS: &str =
    "if (window.QuietMark?.scroll?.reset) { window.QuietMark.scroll.reset(); } \
     else { document.querySelector('.content')?.scrollTo(0, 0); }";

/// The directory relative links in `file` resolve against.
fn base_dir_of(file: &Path) -> PathBuf {
    file.parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// `file` is a `ReadSignal` so the hooks below re-run when the parent passes
/// a different path: reading it inside an effect subscribes the effect, which
/// is what `use_reactive!` used to emulate for a plain value.
#[component]
pub fn FileViewer(file: ReadSignal<PathBuf>) -> Element {
    let state = use_context::<AppState>();
    let html = use_signal(String::new);
    // The file, reload revision and request whose HTML `html` holds. The
    // revision distinguishes duplicated views of the same file, and the
    // request distinguishes successive loads within the active view.
    let loaded = use_signal(|| None::<(PathBuf, usize, u64)>);

    // Setup component hooks
    use_file_loader(file, html, loaded, state);
    use_file_watcher(file, state);
    use_link_click_handler(file, state);
    use_link_preview_handler(file);
    use_viewer_window_bridge(state);
    use_clipboard_handlers();
    use_context_menu_handler(file);
    use_page_highlights(file, state);
    // The source, reading profile and highlights belong to this viewer.
    use_drop(move || {
        let mut source = state.rendered_source;
        if let Ok(mut rendered) = source.try_write() {
            *rendered = None;
        };
        let mut profile = state.reading_profile;
        if let Ok(mut profile) = profile.try_write() {
            *profile = None;
        };
        // Nor has it highlights, which the contents would otherwise go on
        // listing.
        let mut highlights = state.highlights;
        if let Ok(mut kept) = highlights.try_write() {
            kept.clear();
        };
    });

    // Tag the visible render so delayed highlighting can reject stale work.
    let generation = state
        .rendered_source
        .read()
        .as_ref()
        .map(|rendered| rendered.generation.to_string());

    // Saved presentation preferences change only the viewer's style/class:
    // the article's inner HTML is not rendered again and the reader stays put.
    let page_style = use_memo(move || {
        let _ = state.config_revision.read();
        let config = CONFIG.read();
        format!(
            "{} {}",
            config.typography.css_declarations(),
            config.reading.full_screen.css_declarations(),
        )
    });
    let show_heading_borders = use_memo(move || {
        let _ = state.config_revision.read();
        CONFIG.read().typography.show_heading_borders
    });

    rsx! {
        div {
            class: "markdown-viewer",
            class: if state.content_uses_full_width() { "full-width" },
            class: if !show_heading_borders() { "hide-heading-borders" },
            style: "{page_style}",
            article {
                class: "markdown-body",
                // This private build reads English documents.
                lang: "en",
                "data-render-generation": generation,
                "data-quietmark-loaded": loaded.read().as_ref().map(|(file, _, _)| file.to_string_lossy().into_owned()),
                "data-quietmark-view": loaded.read().as_ref().map(|(_, revision, request)| format!("{revision}:{request}")),
                dangerous_inner_html: "{html}"
            }
            // Context menu is rendered at App level to avoid re-rendering content
        }
    }
}

/// Hook to load and render file content
fn use_file_loader(
    file: ReadSignal<PathBuf>,
    html: Signal<String>,
    loaded: Signal<Option<(PathBuf, usize, u64)>>,
    mut state: AppState,
) {
    let mut load_request = use_signal(|| 0_u64);
    use_effect(move || {
        let file = file();
        let mut html = html;
        let mut loaded = loaded;
        // Reading reload_trigger subscribes this effect to it, so a manual
        // reload or a file-watcher event re-runs the load as well.
        let revision = *state.reload_trigger.read();
        let request = load_request.peek().wrapping_add(1);
        load_request.set(request);

        // A preview belongs to the document it was shown over; the page
        // puts it away itself once the next render settles, but that can
        // be a while after the document has gone.
        let _ = document::eval("window.QuietMark?.linkPreview?.hide?.();");

        // Handle scroll position SYNCHRONOUSLY before spawning async task.
        // This ensures the onRenderComplete callback is registered before
        // MutationObserver triggers #executeBatchRender().
        handle_scroll_anchor(&mut state, revision, request);

        spawn(async move {
            tracing::info!("Loading and rendering file: {:?}", &file);

            // Try to read as string (UTF-8 text file)
            let result = tokio::fs::read_to_string(file.as_path())
                .await
                .map(crate::utils::document_text::without_byte_order_mark);
            // A slower read from a tab already left must not overwrite the
            // active tab's HTML, headings, source or error state.
            if *load_request.peek() != request
                || *state.reload_trigger.peek() != revision
                || state.current_file().as_deref() != Some(file.as_path())
            {
                return;
            }
            match result {
                Ok(content) => {
                    // Check if file has markdown extension
                    if is_markdown_file(&file) {
                        // Render as markdown with TOC heading extraction
                        match render_to_html_with_toc(&content, &file) {
                            Ok(rendered) => {
                                html.set(rendered.html);
                                loaded.set(Some((file.clone(), revision, request)));
                                state.headings.set(rendered.headings);
                                state.reading_profile.set(Some(Arc::new(rendered.reading)));
                                let source = RenderedSource::new(file.clone(), content);
                                state.rendered_source.set(Some(source));
                                tracing::trace!("Rendered as Markdown: {:?}", &file);
                            }
                            Err(e) => {
                                // Markdown parsing failed, render as plain text
                                tracing::warn!(
                                    "Markdown parsing failed for {:?}, rendering as plain text: {}",
                                    &file,
                                    e
                                );
                                let escaped_content = html_escape::encode_text(&content);
                                let plain_html = format!(
                                    r#"<pre class="plain-text-viewer">{}</pre>"#,
                                    escaped_content
                                );
                                html.set(plain_html);
                                loaded.set(Some((file.clone(), revision, request)));
                                state.headings.set(Vec::new());
                                state.rendered_source.set(None);
                                state.reading_profile.set(None);
                            }
                        }
                    } else {
                        // Non-markdown file, render as plain text directly
                        tracing::info!("Rendering non-markdown file as plain text: {:?}", &file);
                        let escaped_content = html_escape::encode_text(&content);
                        let plain_html = format!(
                            r#"<pre class="plain-text-viewer">{}</pre>"#,
                            escaped_content
                        );
                        html.set(plain_html);
                        loaded.set(Some((file.clone(), revision, request)));
                        state.headings.set(Vec::new());
                        state.rendered_source.set(None);
                        state.reading_profile.set(None);
                    }

                    // The reader's highlights go on first: the search marks
                    // are drawn around them. Only a rendered document has
                    // any; plain text is one code block, which is not marked.
                    let generation = state
                        .rendered_source
                        .peek()
                        .as_ref()
                        .map(|rendered| rendered.generation);
                    let highlights = take_up(state, generation.and(Some(file.as_path())));
                    let show = show_js(&file, &highlights, generation);

                    // Re-apply search highlighting after content changes
                    // This preserves search state across document changes
                    reapply_search(&show).await;
                }
                Err(error) => {
                    tracing::warn!(?file, %error, "Failed to read file as text");
                    let reason = Unreadable::from(&error);

                    // Report the failure as the document's content
                    let file_clone = file.clone();
                    // The place is kept for when the file can be read again.
                    let here = *state.current_scroll_anchor.peek();
                    state.pending_scroll_anchor.set(Some(here));
                    state.update_document(move |document| {
                        document.content = DocumentContent::FileError(file_clone, reason);
                    });
                    state.rendered_source.set(None);
                    state.reading_profile.set(None);
                    html.set(String::new());
                }
            }
        });
    });
}

/// Handle scroll position when navigating to a file.
///
/// If pending_scroll_anchor is set (from back/forward navigation),
/// restore that position in two phases:
/// 1. When the expected view's stamp arrives (including identical HTML)
/// 2. After Mermaid/KaTeX rendering completes (adjusts for content height changes)
///
/// The value is an anchor rather than a pixel offset — a source line plus a
/// fraction of the block on that line, see `frontend/src/scroll-anchor.ts` —
/// so the two phases can disagree about how tall the document is and still
/// land on the same content.
///
/// A pending fragment (from a `file.md#heading` link) wins over both: the
/// heading is scrolled into view once the document is in the DOM, and again
/// after Mermaid/KaTeX rendering has settled the layout.
///
/// Otherwise, reset to top when the new view arrives (for new link navigation).
fn handle_scroll_anchor(state: &mut AppState, revision: usize, request: u64) {
    let pending_scroll = state.pending_scroll_anchor.take();
    let pending_fragment = state.pending_scroll_fragment.take();
    let action = if let Some(fragment) = pending_fragment {
        scroll_to_heading_js(&fragment)
    } else if let Some(scroll) = pending_scroll.filter(|scroll| !scroll.is_top()) {
        format!(
            "window.QuietMark.scroll.toAnchor({});",
            serde_json::to_string(&scroll).unwrap_or_else(|_| "null".to_string())
        )
    } else {
        SCROLL_RESET_JS.to_string()
    };
    // The file path alone cannot identify a duplicated tab. Wait for this
    // particular load's DOM stamp, including when its HTML is unchanged.
    // Superseded observers and render-complete callbacks are harmless.
    let script = format!(
        r#"(() => {{
            window.__quietmarkCancelScrollRestore?.();
            const expected = "{revision}:{request}";
            let cancelled = false;
            let observer;
            let timer;
            const matches = () => !cancelled &&
                document.querySelector('.markdown-body')?.getAttribute('data-quietmark-view') === expected;
            const cancel = () => {{
                cancelled = true;
                observer?.disconnect();
                clearTimeout(timer);
            }};
            window.__quietmarkCancelScrollRestore = cancel;
            const restore = () => {{ if (matches()) {{ {action} }} }};
            const ready = () => {{
                if (!matches() || !window.QuietMark?.render?.onComplete) return false;
                observer?.disconnect();
                clearTimeout(timer);
                restore();
                window.QuietMark.render.onComplete(restore);
                return true;
            }};
            observer = new MutationObserver(ready);
            observer.observe(document.body, {{ subtree: true, childList: true, attributes: true,
                attributeFilter: ['data-quietmark-view'] }});
            let attempts = 0;
            const poll = () => {{
                if (cancelled || ready()) return;
                if (attempts++ < 200) timer = setTimeout(poll, 50);
                else cancel();
            }};
            poll();
        }})();"#
    );
    let _ = document::eval(&script);
}

/// Re-apply search highlighting after DOM changes, after running `before`
/// (the script that draws the reader's highlights).
/// This is called after content rendering to preserve search state across
/// document changes.
async fn reapply_search(before: &str) {
    // Use MutationObserver to detect when DOM is actually updated, then reapply.
    // This is more robust than RAF-based timing which is not guaranteed.
    //
    // Flow:
    // 1. html.set() marks signal dirty (Rust side)
    // 2. This function runs and sets up MutationObserver
    // 3. Dioxus updates DOM (innerHTML changes)
    // 4. MutationObserver fires → reapply() is called
    // 5. Fallback timeout ensures reapply even if no mutation detected
    let script = indoc::indoc! {r#"
        (() => {
            let called = false;
            const doReapply = () => {
                if (called) return;
                called = true;
                __DRAW_HIGHLIGHTS__
                window.QuietMark.search.reapply();
            };

            const container = document.querySelector('.markdown-body');
            if (!container) {
                // Container doesn't exist yet - Dioxus may still be building the DOM.
                // Wait for it to appear using MutationObserver on document.body.
                const bodyObserver = new MutationObserver(() => {
                    if (document.querySelector('.markdown-body')) {
                        bodyObserver.disconnect();
                        // Container appeared, wait one frame for content to render
                        requestAnimationFrame(doReapply);
                    }
                });
                bodyObserver.observe(document.body, { childList: true, subtree: true });

                // Fallback timeout in case container never appears
                setTimeout(() => {
                    bodyObserver.disconnect();
                    doReapply();
                }, 100);
                return;
            }

            const observer = new MutationObserver(() => {
                observer.disconnect();
                // Wait one frame after mutation to ensure rendering is complete
                requestAnimationFrame(doReapply);
            });

            // Note: childList + subtree is sufficient for innerHTML changes.
            // characterData is not needed since innerHTML replacement triggers childList mutations.
            observer.observe(container, {
                childList: true,
                subtree: true
            });

            // Fallback: if no mutation within 100ms, reapply anyway
            // This handles edge cases like navigating to the same file
            setTimeout(() => {
                observer.disconnect();
                doReapply();
            }, 100);
        })();
    "#}
    .replace("__DRAW_HIGHLIGHTS__", before);
    let _ = document::eval(&script).await;
}

/// Hook to watch file for changes and trigger reload
fn use_file_watcher(file: ReadSignal<PathBuf>, mut state: AppState) {
    let mut active = use_signal(|| None::<dioxus::core::Task>);
    use_effect(move || {
        let file_path = file();
        if let Some(task) = active.write().take() {
            task.cancel();
        }
        active.set(Some(spawn(async move {
            let mut watcher = match FILE_WATCHER.watch(file_path.clone()).await {
                Ok(watcher) => watcher,
                Err(error) => {
                    tracing::warn!(?file_path, %error, "Failed to register file watcher");
                    return;
                }
            };
            while watcher.recv().await.is_some() {
                if *file.peek() != file_path {
                    break;
                }
                state.reload_document();
            }
        })));
    });
}

/// Hook to setup JavaScript handler for markdown link clicks
fn use_link_click_handler(file: ReadSignal<PathBuf>, state: AppState) {
    use_effect(move || {
        let file = file();
        let mut eval_provider = document::eval(indoc::indoc! {r#"
            window.handleMarkdownLinkClick = (path, button) => {
                // Where to come back to, named by content rather than by
                // pixels; see `frontend/src/scroll-anchor.ts`.
                //
                // The document is clickable before the renderer module, which
                // is imported asynchronously, has installed `window.QuietMark`.
                // Asking it unguarded would throw inside the inline handler
                // that already called preventDefault, so the click would do
                // nothing at all; the top of the document is the right answer
                // that early anyway.
                const anchor = window.QuietMark?.scroll?.anchor?.() ?? { line: 0, fraction: 0 };
                dioxus.send({ path, button, scroll_anchor: anchor });
            };
        "#});

        let mut state_clone = state;

        spawn(async move {
            while let Ok(click_data) = eval_provider.recv::<LinkClickData>().await {
                handle_link_click(click_data, &file, &mut state_clone);
            }
        });
    });
}

/// Hook to answer the page's requests for a linked document's preview.
///
/// The page registers the request callback once `window.QuietMark` exists, which
/// may be after this effect runs, hence the wait. Each answer goes back as
/// `resolve(seq, html | null)`.
fn use_link_preview_handler(file: ReadSignal<PathBuf>) {
    use_effect(move || {
        let file = file();
        let mut eval_provider = document::eval(&once_quietmark_has(
            "linkPreview.onRequest",
            "window.QuietMark.linkPreview.onRequest((request) => dioxus.send(request));",
        ));

        spawn(async move {
            while let Ok(LinkPreviewRequest { seq, link }) =
                eval_provider.recv::<LinkPreviewRequest>().await
            {
                // Each on its own, so a large document being rendered does
                // not hold up the answer for the link the pointer moved to.
                let file = file.clone();
                spawn(async move {
                    let html = match crate::link_preview::preview(file, link.clone()).await {
                        Ok(html) => Some(html),
                        Err(reason) => {
                            tracing::debug!(%link, %reason, "No preview for link");
                            None
                        }
                    };
                    let html_json = serde_json::to_string(&html.as_deref())
                        .unwrap_or_else(|_| "null".to_string());
                    let _ = document::eval(&format!(
                        "window.QuietMark?.linkPreview?.resolve?.({seq}, {html_json});"
                    ));
                });
            }
        });
    });
}

/// Handle a markdown link click event
fn handle_link_click(click_data: LinkClickData, current_file: &Path, state: &mut AppState) {
    let LinkClickData {
        path,
        button,
        scroll_anchor,
    } = click_data;

    tracing::info!("Markdown link clicked: {} (button: {})", path, button);

    let how = match button {
        MIDDLE_CLICK => LinkOpen::NewWindow,
        LEFT_CLICK => LinkOpen::Here { scroll_anchor },
        _ => {
            tracing::debug!("Ignoring click with button: {}", button);
            return;
        }
    };
    open_document_link(state, current_file, &path, how);
}

/// Hook to register Rust clipboard handlers accessible from JavaScript.
///
/// Registers `window.rustCopyText(text)` and `window.rustCopyImage(dataUrl)` functions
/// that bridge JS clipboard requests to Rust's native clipboard utilities.
fn use_clipboard_handlers() {
    use_effect(|| {
        // Text copy handler
        spawn(async {
            let mut eval = document::eval(indoc::indoc! {r#"
                window.rustCopyText = (text) => {
                    dioxus.send({ type: "text", data: text });
                };
            "#});

            while let Ok(msg) = eval.recv::<serde_json::Value>().await {
                if let Some(text) = msg.get("data").and_then(|v| v.as_str()) {
                    let text = text.to_string();
                    std::thread::spawn(move || {
                        crate::utils::clipboard::copy_text(&text);
                    });
                }
            }
        });

        // Image copy handler
        spawn(async {
            let mut eval = document::eval(indoc::indoc! {r#"
                window.rustCopyImage = (dataUrl) => {
                    dioxus.send({ type: "image", data: dataUrl });
                };
            "#});

            while let Ok(msg) = eval.recv::<serde_json::Value>().await {
                if let Some(data_url) = msg.get("data").and_then(|v| v.as_str()) {
                    let data_url = data_url.to_string();
                    std::thread::spawn(move || {
                        crate::utils::clipboard::copy_image_from_data_url(&data_url);
                    });
                }
            }
        });
    });
}

/// Hook to setup context menu handler for right-clicks on content
///
/// Uses global state to avoid re-rendering FileViewer when menu state changes.
/// This preserves text selection in the content.
fn use_context_menu_handler(file: ReadSignal<PathBuf>) {
    use_effect(move || {
        let file = file();
        let base_dir = base_dir_of(&file);

        // Setup JS context menu handler using the exported function
        let mut eval_provider = document::eval(&once_quietmark_has(
            "contextMenu.setup",
            "window.QuietMark.contextMenu.setup((data) => dioxus.send(data));",
        ));

        spawn(async move {
            while let Ok(data) = eval_provider.recv::<ContextMenuData>().await {
                tracing::debug!(?data, "Context menu triggered");
                // Write to global state (doesn't subscribe FileViewer)
                open_context_menu(ContentContextMenuState {
                    data,
                    current_file: Some(file.clone()),
                    base_dir: base_dir.clone(),
                });
            }
        });
    });
}
