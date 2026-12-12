use crate::components::mobile_drawer::DrawerPanel;
use dioxus::prelude::*;

use crate::BlogContext;
use crate::blog::registry::BlogRegistry;

use super::tag_filter::TagFilter;

/// Slide-in drawer for mobile screens (blog variant).
#[component]
pub fn BlogMobileDrawer(mut open: Signal<bool>) -> Element {
    let ctx = use_context::<BlogContext>();
    let registry = use_context::<&'static BlogRegistry>();

    let current_slug = ctx.current_slug;
    let current_category = ctx.current_category;
    use_effect(move || {
        let _ = current_slug();
        let _ = current_category.map(|slug| slug());
        open.set(false);
    });

    rsx! {
        DrawerPanel { open, title: "Blog",
            if !registry.all_tags().is_empty() {
                div { class: "mb-6",
                    h3 { class: "font-semibold text-sm text-base-content/70 uppercase tracking-wider mb-3",
                        "Tags"
                    }
                    TagFilter {}
                }
            }

            div {
                h3 { class: "font-semibold text-sm text-base-content/70 uppercase tracking-wider mb-3",
                    "Recent Posts"
                }
                ul { class: "space-y-1",
                    for post in registry.all_posts().iter().take(10) {
                        {
                            let href = format!("{}/{}", ctx.base_path, post.slug);
                            let is_active = current_slug() == post.slug;
                            let active_class = if is_active {
                                "bg-primary/10 text-primary font-medium"
                            } else {
                                "text-base-content/70 hover:text-base-content hover:bg-base-200"
                            };
                            rsx! {
                                li {
                                    Link {
                                        to: NavigationTarget::Internal(href),
                                        class: "block px-3 py-2 text-sm rounded-lg transition-colors {active_class}",
                                        "{post.frontmatter.title}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
