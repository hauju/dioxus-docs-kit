//! Code block components for documentation.
//!
//! Syntax highlighting comes from [`hl_lite`]: the code is lexed into spans and
//! rendered as `<span class="hl-{kind}">`, so the colors are a stylesheet
//! concern (`--dk-hl-*` in the docs kit), not a Rust one.

use crate::lucide::*;
use dioxus::prelude::*;
use hl_lite::{Kind, Lang};

#[cfg(feature = "mermaid")]
use super::mermaid::MermaidDiagram;
use crate::parser::{CodeBlockNode, CodeGroupNode};

/// Provide with `use_context_provider` to resolve named `component` fences.
/// Return RSX containing your component, or None for a plain code fallback.
#[derive(Clone, Copy)]
pub struct MdxComponents(pub fn(name: &str, body: &str) -> Option<Element>);

/// Copy text through the browser clipboard and report the actual outcome.
#[cfg(target_arch = "wasm32")]
pub async fn copy_to_clipboard(text: String) -> bool {
    let eval = document::eval(
        "try { await navigator.clipboard.writeText(await dioxus.recv()); return true; }
         catch { return false; }",
    );
    eval.send(text).is_ok() && eval.join::<bool>().await.unwrap_or(false)
}

/// Props for DocCodeBlock component.
#[derive(Props, Clone, PartialEq)]
pub struct DocCodeBlockProps {
    /// Code block data.
    pub block: CodeBlockNode,
}

/// Single code block with syntax highlighting and copy button.
#[component]
pub fn DocCodeBlock(props: DocCodeBlockProps) -> Element {
    let components = try_use_context::<MdxComponents>();
    if props.block.language.as_deref() == Some("component")
        && let Some(name) = props.block.filename.as_deref()
        && let Some(rendered) = components.and_then(|c| (c.0)(name, &props.block.code))
    {
        return rendered;
    }

    // Mermaid blocks are rendered as diagrams, not syntax-highlighted code
    #[cfg(feature = "mermaid")]
    if props.block.language.as_deref() == Some("mermaid") {
        return rsx! { MermaidDiagram { code: props.block.code.clone() } };
    }

    let code = props.block.code.clone();

    rsx! {
        // `not-prose` opts the whole block out of Tailwind Typography: a consumer's
        // `prose-code:*` / `prose-pre:*` utilities otherwise target the inner
        // `<pre class="dk-code"><code>`, painting the inline-code pill background
        // as a box behind every wrapped line.
        div { class: "dk-code-block not-prose my-6 relative group inline-block max-w-full rounded-lg border border-base-content/10 overflow-hidden",
            // Language label and filename - refined header
            if props.block.language.is_some() || props.block.filename.is_some() {
                div { class: "flex items-center justify-between bg-base-200/80 px-4 py-2.5 border-b border-base-content/10 text-sm",
                    span { class: "text-base-content/60 font-mono text-xs tracking-wide",
                        if let Some(filename) = &props.block.filename {
                            "{filename}"
                        } else if let Some(lang) = &props.block.language {
                            "{lang}"
                        }
                    }
                    // Copy button - always visible with subtle opacity
                    CopyButton { code: code.clone() }
                }
            }

            // Code content with syntax highlighting
            div {
                class: if props.block.language.is_some() || props.block.filename.is_some() {
                    "dk-code-block-body bg-base-200"
                } else {
                    "dk-code-block-body dk-code-block-body--bare bg-base-200 relative"
                },
                HighlightedCode {
                    code: code.clone(),
                    language: props.block.language.clone(),
                    filename: props.block.filename.clone(),
                }
                // Copy button for blocks without header
                if props.block.language.is_none() && props.block.filename.is_none() {
                    div { class: "absolute top-3 right-3",
                        CopyButton { code: code.clone() }
                    }
                }
            }
        }
    }
}

/// Props for DocCodeGroup component.
#[derive(Props, Clone, PartialEq)]
pub struct DocCodeGroupProps {
    /// Code group data.
    pub group: CodeGroupNode,
}

// Shared by code groups in this app. A local index still distinguishes files
// in a group with several examples in the same language.
static LANGUAGE: GlobalSignal<Option<String>> = Signal::global(|| None);

fn preferred_tab(blocks: &[CodeBlockNode], local: usize, language: Option<&str>) -> usize {
    let local = if local < blocks.len() { local } else { 0 };
    let Some(language) = language else {
        return local;
    };
    if blocks.get(local).and_then(|b| b.language.as_deref()) == Some(language) {
        return local;
    }
    blocks
        .iter()
        .position(|b| b.language.as_deref() == Some(language))
        .unwrap_or(local)
}

/// Code group with multiple language variants in tabs.
#[component]
pub fn DocCodeGroup(props: DocCodeGroupProps) -> Element {
    let mut local = use_signal(|| 0usize);
    #[cfg(target_arch = "wasm32")]
    use_effect(|| {
        if LANGUAGE.peek().is_none() {
            spawn(async {
                let read = document::eval(
                    "try { return localStorage.getItem('dk-language'); } catch { return null; }",
                );
                if let Ok(Some(lang)) = read.join::<Option<String>>().await
                    && LANGUAGE.peek().is_none()
                {
                    *LANGUAGE.write() = Some(lang);
                }
            });
        }
    });
    let active_tab = preferred_tab(&props.group.blocks, local(), LANGUAGE.read().as_deref());

    rsx! {
        div { class: "dk-code-block not-prose my-6 inline-block max-w-full rounded-lg border border-base-content/10 overflow-hidden",
            // Tab headers - refined styling with subtle shadows
            div { class: "flex items-center bg-base-200/80 border-b border-base-content/10",
                for (i, block) in props.group.blocks.iter().enumerate() {
                    button {
                        key: "{i}",
                        class: if active_tab == i {
                            "px-4 py-2.5 text-sm font-medium text-primary border-b-2 border-primary -mb-px bg-base-200/60 transition-colors"
                        } else {
                            "px-4 py-2.5 text-sm font-medium text-base-content/60 hover:text-base-content hover:bg-base-300/20 transition-colors"
                        },
                        aria_pressed: active_tab == i,
                        onclick: {
                            let language = block.language.clone();
                            move |_| {
                                local.set(i);
                                *LANGUAGE.write() = language.clone();
                                #[cfg(target_arch = "wasm32")]
                                if let Some(lang) = &language {
                                    let value = serde_json::to_string(lang).unwrap();
                                    let _ = document::eval(&format!("try {{ localStorage.setItem('dk-language', {value}); }} catch {{}}"));
                                }
                            }
                        },
                        if let Some(filename) = &block.filename {
                            "{filename}"
                        } else if let Some(lang) = &block.language {
                            "{lang}"
                        } else {
                            "Code"
                        }
                    }
                }
            }

            // Active code block
            if let Some(block) = props.group.blocks.get(active_tab) {
                CodeGroupBlock { key: "{active_tab}", block: block.clone() }
            }
        }
    }
}

/// Props for CodeGroupBlock.
#[derive(Props, Clone, PartialEq)]
struct CodeGroupBlockProps {
    block: CodeBlockNode,
}

/// Code block within a code group (no top border radius).
#[component]
fn CodeGroupBlock(props: CodeGroupBlockProps) -> Element {
    let code = props.block.code.clone();

    rsx! {
        div { class: "dk-code-group-block bg-base-200 relative group",
            HighlightedCode {
                code: code.clone(),
                language: props.block.language.clone(),
                filename: props.block.filename.clone(),
            }
            div { class: "absolute top-3 right-3",
                CopyButton { code: code.clone() }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct HighlightedCodeProps {
    code: String,
    language: Option<String>,
    filename: Option<String>,
}

#[component]
fn HighlightedCode(props: HighlightedCodeProps) -> Element {
    let language = code_language(props.language.as_deref(), props.filename.as_deref());
    code_block(&props.code, language)
}

/// Render `<pre class="dk-code"><code>` with one `<span class="hl-{kind}">` per
/// classified token and bare text for everything unclassified.
///
/// An unknown language produces the same markup with no spans at all.
///
/// The base layout (padding, `overflow`, monospace font, tab size) is inlined on
/// the `<pre>` so a block still reads correctly with no stylesheet linked; the
/// token colors come from the `.hl-*` classes, which the docs kit wires to its
/// `--dk-hl-*` tokens.
pub(crate) fn code_block(code: &str, language: Option<Lang>) -> Element {
    // `highlight` borrows the source, so materialise the spans before rsx.
    let spans: Vec<(Option<&'static str>, String)> = match language {
        Some(lang) => hl_lite::highlight(lang, code)
            .into_iter()
            .map(|span| {
                let class = (span.kind != Kind::Plain).then(|| span.kind.class());
                (class, span.text.to_string())
            })
            .collect(),
        None => vec![(None, code.to_string())],
    };

    rsx! {
        pre {
            class: "dk-code",
            margin: "0",
            padding: "1rem",
            overflow: "auto",
            tab_size: "4",
            font_family: "ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, \"Liberation Mono\", monospace",
            font_size: "0.9rem",
            line_height: "1.55",
            code {
                for (i, (class, text)) in spans.into_iter().enumerate() {
                    if let Some(class) = class {
                        span { key: "{i}", class: "hl-{class}", "{text}" }
                    } else {
                        "{text}"
                    }
                }
            }
        }
    }
}

/// Resolve a fence's language: its slug first, then the filename shown in the
/// block header. `None` renders the block as plain text.
pub(crate) fn code_language(language: Option<&str>, filename: Option<&str>) -> Option<Lang> {
    language
        .map(str::trim)
        .and_then(Lang::from_slug)
        .or_else(|| filename.and_then(Lang::from_path))
}

#[component]
fn CopyButton(code: String) -> Element {
    #[allow(unused_mut)]
    let mut result = use_signal(|| None::<bool>);
    let label = match result() {
        Some(true) => "Copied",
        Some(false) => "Copy failed",
        None => "Copy code",
    };
    rsx! {
        button {
            class: "btn btn-ghost btn-xs opacity-60 hover:opacity-100 group-hover:opacity-100 transition-all duration-150 hover:bg-base-content/10",
            aria_label: label,
            title: label,
            "data-code": "{code}",
            onclick: move |_| {
                #[cfg(target_arch = "wasm32")]
                {
                    let text = code.clone();
                    spawn(async move {
                        result.set(Some(copy_to_clipboard(text).await));
                        gloo_timers::future::TimeoutFuture::new(2000).await;
                        result.set(None);
                    });
                }
            },
            if result() == Some(true) {
                Icon { class: "size-4 text-success", icon: LdCheck }
            } else if result() == Some(false) {
                "Copy failed"
            } else {
                Icon { class: "size-4", icon: LdCopy }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_preference_handles_missing_and_duplicate_languages() {
        let blocks = ["rs", "js", "rs"].map(|lang| CodeBlockNode {
            language: Some(lang.into()),
            filename: None,
            code: String::new(),
        });
        assert_eq!(preferred_tab(&blocks, 0, Some("js")), 1);
        assert_eq!(preferred_tab(&blocks, 2, Some("rs")), 2);
        assert_eq!(preferred_tab(&blocks, 9, Some("py")), 0);
    }

    #[test]
    fn fence_slug_wins() {
        assert_eq!(code_language(Some("rs"), None), Some(Lang::Rust));
        assert_eq!(code_language(Some(" TOML "), None), Some(Lang::Toml));
        assert_eq!(
            code_language(Some("python"), Some("Cargo.toml")),
            Some(Lang::Python)
        );
    }

    /// A fence with no usable slug falls back to the filename in its header.
    #[test]
    fn filename_is_the_fallback() {
        assert_eq!(code_language(None, Some("src/main.rs")), Some(Lang::Rust));
        assert_eq!(
            code_language(Some("brainfuck"), Some("Dockerfile")),
            Some(Lang::Dockerfile)
        );
    }

    /// Nothing to go on, or nothing recognised: the block renders as plain text.
    #[test]
    fn unknown_language_renders_plain() {
        assert_eq!(code_language(None, None), None);
        assert_eq!(code_language(Some("brainfuck"), None), None);
        assert_eq!(code_language(Some("c++"), Some("LICENSE")), None);
    }
}
