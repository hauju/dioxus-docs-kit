use dioxus::prelude::*;
use dioxus_mdx::lucide::*;

/// "Copy page" button for MDX documentation pages.
///
/// Copies the page's raw Markdown source to the clipboard — the "copy page for
/// LLMs" pattern. On success it swaps to a "Copied" state (check icon) for ~2
/// seconds, then reverts.
///
/// The Markdown is handed to the clipboard via `document::eval` argument
/// passing (`eval.send`), never string-interpolated into the script, so
/// backticks and quotes in the source can't break the JS.
///
/// # Props
///
/// - `content`: Raw Markdown source of the current page.
///
/// # Stable public classes
///
/// Carries `dk-copy-page` so theme presets can target the button.
#[component]
pub fn CopyPageButton(content: String) -> Element {
    #[allow(unused_mut)]
    let mut result = use_signal(|| None::<bool>);

    rsx! {
        button {
            class: "dk-copy-page btn btn-ghost btn-sm gap-1.5 opacity-60 hover:opacity-100 transition-all duration-150 hover:bg-base-content/10 shrink-0",
            title: "Copy page as Markdown",
            aria_label: match result() {
                Some(true) => "Copied",
                Some(false) => "Copy failed",
                None => "Copy page as Markdown",
            },
            onclick: move |_| {
                #[cfg(target_arch = "wasm32")]
                {
                    let content = content.clone();
                    spawn(async move {
                        result.set(Some(dioxus_mdx::components::copy_to_clipboard(content).await));
                        gloo_timers::future::TimeoutFuture::new(2000).await;
                        result.set(None);
                    });
                }
            },
            // The label is hidden on phones: with it, the button plus a
            // full-width title is wider than a 390px viewport.
            if result() == Some(true) {
                Icon { class: "size-4 text-success", icon: LdCheck }
                span { class: "text-xs hidden sm:inline", "Copied!" }
            } else if result() == Some(false) {
                "Copy failed"
            } else {
                Icon { class: "size-4", icon: LdCopy }
                span { class: "text-xs hidden sm:inline", "Copy page" }
            }
        }
    }
}
