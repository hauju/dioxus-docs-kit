use dioxus::prelude::*;
use dioxus_mdx::{DocTableOfContents, StaticDocContent, extract_headers, render_endpoint};

use crate::DocsContext;
use crate::registry::DocsRegistry;

use super::copy_page::CopyPageButton;
use super::docs_layout::LayoutOffsets;
use super::docs_meta::DocsPageMeta;
use super::managed_head::NotFoundMeta;
use super::page_nav::DocsPageNav;
use oxidt_docs_kit_core::seo::join_site_url;

/// Documentation page content renderer.
///
/// Checks if the path is an API endpoint page or a regular MDX page and renders accordingly.
/// Missing paths render a noindex page and return HTTP 404 during server
/// rendering when the `server` feature is enabled.
///
/// # Props
///
/// - `path`: Current docs page path.
/// - `article_footer`: Optional element rendered after the article body, before
///   pagination (e.g. "Was this helpful?" widget).
///
/// # Stable public classes
///
/// Uses `dk-article`, `dk-article-title`, `dk-article-body`, `dk-article-header`,
/// and `dk-article-footer-slot` for consumer CSS hooks.
#[component]
pub fn DocsPageContent(path: String, article_footer: Option<Element>) -> Element {
    let registry = use_context::<&'static DocsRegistry>();
    let ctx = use_context::<DocsContext>();

    let offsets = try_use_context::<LayoutOffsets>().unwrap_or(LayoutOffsets {
        sticky_top: "top-20",
        scroll_mt: "scroll-mt-20",
        sidebar_height: "h-[calc(100vh-5rem)]",
    });

    // Check if this is an API endpoint page
    if let Some((operation, spec)) = registry.get_api_operation_with_spec(&path) {
        return rsx! {
            DocsPageMeta { path: path.clone() }
            div { class: "dk-endpoint flex flex-col",
                {render_endpoint(operation, spec)}
                main { class: "px-8 lg:px-12 pb-12",
                    div { class: "max-w-2xl",
                        if let Some(ft) = article_footer {
                            div { class: "dk-article-footer-slot mb-6", {ft} }
                        }
                        DocsPageNav { current_path: path.clone() }
                    }
                }
            }
        };
    }

    let doc = match registry.get_parsed_doc(&path) {
        Some(d) => d,
        None => {
            let base = join_site_url("", &ctx.base_path, &registry.default_path);
            return rsx! {
                NotFoundMeta { title: "Documentation page not found", auto_meta: ctx.auto_meta }
                div { class: "container mx-auto px-8 py-12 max-w-4xl",
                    div { class: "text-center",
                        h1 { class: "text-4xl font-bold mb-4", "404" }
                        p { class: "text-base-content/70 mb-8",
                            "Page not found: {path}"
                        }
                        Link {
                            to: NavigationTarget::Internal(base),
                            class: "btn btn-primary",
                            "Go to Documentation"
                        }
                    }
                }
            };
        }
    };

    let headers = extract_headers(&doc.raw_markdown);

    rsx! {
        DocsPageMeta { path: path.clone() }
        div { class: "flex",
            // Main content
            main { class: "flex-1 min-w-0 px-8 py-12 lg:px-12",
                article { class: "dk-article max-w-3xl mx-auto",
                    // Page header
                    header { class: "dk-article-header mb-8 pb-8 border-b border-base-300",
                        div { class: "flex items-start justify-between gap-4",
                            // `min-w-0` + `break-words`: a single long title word
                            // otherwise refuses to shrink and pushes the
                            // `shrink-0` copy button past the viewport.
                            h1 { class: "dk-article-title text-4xl font-bold tracking-tight mb-3 min-w-0 break-words",
                                "{doc.frontmatter.title}"
                            }
                            if !doc.raw_markdown.is_empty() {
                                CopyPageButton { content: doc.raw_markdown.clone() }
                            }
                        }
                        if let Some(desc) = &doc.frontmatter.description {
                            p { class: "dk-article-description text-lg text-base-content/70",
                                "{desc}"
                            }
                        }
                    }

                    // MDX content
                    div { class: "dk-article-body prose prose-base max-w-none
                        prose-headings:{offsets.scroll_mt}
                        prose-h2:text-2xl prose-h2:font-semibold prose-h2:mt-10 prose-h2:mb-4
                        prose-h3:text-xl prose-h3:font-medium prose-h3:mt-8 prose-h3:mb-3
                        prose-p:text-base-content/80 prose-p:leading-relaxed
                        prose-a:text-primary prose-a:no-underline hover:prose-a:underline
                        prose-code:bg-base-200 prose-code:px-1.5 prose-code:py-0.5 prose-code:rounded prose-code:text-sm",
                        StaticDocContent { key: "{path}", nodes: &doc.content }
                    }

                    if let Some(base) = &ctx.edit_url {
                        a {
                            class: "dk-edit-page inline-block mt-8 text-sm text-primary hover:underline",
                            href: join_site_url(base, "", &format!("{path}.mdx")),
                            "Edit this page"
                        }
                    }

                    // Optional consumer footer slot (e.g. "Was this helpful?")
                    if let Some(ft) = article_footer {
                        div { class: "dk-article-footer-slot mt-12", {ft} }
                    }

                    // Page navigation
                    DocsPageNav { current_path: path.clone() }
                }
            }

            // Table of Contents sidebar (right side)
            if !headers.is_empty() {
                aside { class: "dk-toc w-56 shrink-0 hidden xl:block",
                    div { class: "sticky {offsets.sticky_top} p-6",
                        DocTableOfContents { headers }
                    }
                }
            }
        }
    }
}
