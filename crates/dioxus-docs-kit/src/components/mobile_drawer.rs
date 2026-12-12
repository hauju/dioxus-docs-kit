use dioxus::prelude::*;
use dioxus_mdx::lucide::{Icon, LdX};

use crate::DocsContext;

use super::sidebar::DocsSidebar;

/// Slide-in sidebar drawer for mobile screens.
#[component]
pub fn MobileDrawer(mut open: Signal<bool>) -> Element {
    let ctx = use_context::<DocsContext>();

    // Auto-close on path change
    let current_path = ctx.current_path;
    use_effect(move || {
        let _ = current_path();
        open.set(false);
    });

    rsx! {
        DrawerPanel { open, title: "Navigation", DocsSidebar {} }
    }
}

/// Backdrop plus slide-in panel shared by docs, blog and skills.
#[component]
pub(crate) fn DrawerPanel(mut open: Signal<bool>, title: String, children: Element) -> Element {
    // A native dialog makes closed drawer links unfocusable and restores
    // focus to the opener on close. A desktop resize must release the modal.
    use_effect(move || {
        let show = open();
        let _ = document::eval(&format!(
            r#"
            const drawer = document.getElementById('dk-mobile-nav');
            if (!drawer) return;
            if ({show} && !drawer.open) {{
                const desktop = matchMedia('(min-width: 64rem)');
                const close = () => drawer.querySelector('button').click();
                drawer.showModal();
                desktop.addEventListener('change', close);
                drawer.addEventListener('close', () => desktop.removeEventListener('change', close), {{once: true}});
                if (desktop.matches) close();
            }} else if (!{show} && drawer.open) drawer.close();
        "#
        ));
    });

    use_drop(|| {
        let _ = document::eval("document.getElementById('dk-mobile-nav')?.close();");
    });

    rsx! {
        dialog {
            id: "dk-mobile-nav",
            class: "dk-drawer fixed inset-0 m-0 p-0 border-0 w-72 h-dvh max-h-none bg-base-200 text-base-content shadow-2xl backdrop:bg-black/50",
            aria_label: title.clone(),
            oncancel: move |event| {
                event.prevent_default();
                open.set(false);
            },
            onclick: move |_| open.set(false),
            div {
                class: "h-full",
                onclick: move |event| event.stop_propagation(),
                // Header
                div { class: "flex items-center justify-between px-4 py-3 border-b border-base-300",
                    span { class: "font-semibold text-sm", "{title}" }
                    button {
                        class: "btn btn-ghost btn-xs btn-square",
                        "aria-label": "Close navigation",
                        onclick: move |_| open.set(false),
                        Icon { class: "size-4", icon: LdX }
                    }
                }

                // Sidebar content
                div { class: "overflow-y-auto h-[calc(100%-3.5rem)] p-6",
                    {children}
                }
            }
        }
    }
}
