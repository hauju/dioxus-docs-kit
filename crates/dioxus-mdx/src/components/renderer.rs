//! Main documentation renderer component.

use dioxus::prelude::*;

use crate::components::{
    DocAccordionGroup, DocCallout, DocCardGroup, DocCodeBlock, DocCodeGroup, DocExpandable,
    DocParamField, DocRequestExample, DocResponseExample, DocResponseField, DocSteps, DocTabs,
    DocUpdate, OpenApiViewer,
};
use crate::parser::{CardGroupNode, DocNode};

/// Props for DocNodeRenderer component.
#[derive(Props, Clone, PartialEq)]
pub struct DocNodeRendererProps {
    /// The DocNode to render.
    pub node: DocNode,
}

/// Render a single DocNode.
#[component]
pub fn DocNodeRenderer(props: DocNodeRendererProps) -> Element {
    render_node(&props.node)
}

/// Render a prebuilt page borrowed from a static registry. Only the individual
/// interactive components need owned props.
#[component]
pub fn StaticDocContent(nodes: &'static [DocNode]) -> Element {
    rsx! {
        div { class: "doc-content",
            for node in nodes {
                {render_node(node)}
            }
        }
    }
}

fn render_node(node: &DocNode) -> Element {
    match node {
        DocNode::Html(html) => {
            rsx! {
                div {
                    class: "prose-content",
                    dangerous_inner_html: heading_links(html),
                }
            }
        }
        DocNode::Callout(callout) => {
            rsx! {
                DocCallout {
                    callout_type: callout.callout_type,
                    content_html: callout.content_html.clone(),
                }
            }
        }
        DocNode::Card(card) => {
            // Wrap single card in a group
            rsx! {
                DocCardGroup {
                    group: CardGroupNode {
                        cols: 1,
                        cards: vec![card.clone()],
                    }
                }
            }
        }
        DocNode::CardGroup(group) => {
            rsx! {
                DocCardGroup { group: group.clone() }
            }
        }
        DocNode::Tabs(tabs) => {
            rsx! {
                DocTabs { tabs: tabs.clone() }
            }
        }
        DocNode::Steps(steps) => {
            rsx! {
                DocSteps { steps: steps.clone() }
            }
        }
        DocNode::AccordionGroup(group) => {
            rsx! {
                DocAccordionGroup { group: group.clone() }
            }
        }
        DocNode::CodeBlock(block) => {
            rsx! {
                DocCodeBlock { block: block.clone() }
            }
        }
        DocNode::CodeGroup(group) => {
            rsx! {
                DocCodeGroup { group: group.clone() }
            }
        }
        DocNode::ParamField(field) => {
            rsx! {
                DocParamField { field: field.clone() }
            }
        }
        DocNode::ResponseField(field) => {
            rsx! {
                DocResponseField { field: field.clone() }
            }
        }
        DocNode::Expandable(expandable) => {
            rsx! {
                DocExpandable { expandable: expandable.clone() }
            }
        }
        DocNode::RequestExample(example) => {
            rsx! {
                DocRequestExample { example: example.clone() }
            }
        }
        DocNode::ResponseExample(example) => {
            rsx! {
                DocResponseExample { example: example.clone() }
            }
        }
        DocNode::Update(update) => {
            rsx! {
                DocUpdate { update: update.clone() }
            }
        }
        DocNode::OpenApi(openapi) => {
            rsx! {
                OpenApiViewer {
                    spec: openapi.spec.clone(),
                    tags: openapi.tags.clone(),
                    show_schemas: openapi.show_schemas,
                }
            }
        }
        // `DocNode` is non-exhaustive: a node kind newer than this renderer
        // renders nothing rather than failing to compile.
        _ => rsx! {},
    }
}

// The build pipeline emits exactly <h2 id="slug"> through <h4 id="slug">.
// Keep the original fragment target and any inline markup in the heading.
fn heading_links(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut rest = html;
    while let Some((before, after)) = rest.split_once("<h") {
        output.push_str(before);
        output.push_str("<h");
        rest = after;
        if let Some((tag, body)) = after.split_once('>')
            && let Some((level, attr)) = tag.split_once(" id=\"")
            && matches!(level, "2" | "3" | "4")
            && let Some(id) = attr.strip_suffix('"')
            && !id.is_empty()
            && id
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
            && let Some((title, end)) = body.split_once(&format!("</h{level}>"))
        {
            use std::fmt::Write;
            write!(output, r##"{tag}>{title}<a class="dk-permalink" aria-label="Permalink to {id}" href="#{id}">#</a></h{level}>"##).unwrap();
            rest = end;
        }
    }
    output.push_str(rest);
    output
}

#[test]
fn permalinks_preserve_html() {
    let html = r#"<hr><h2 id="hi"><em>Hello</em></h2><h3 id="two">Two</h3><h4>No id</h4>"#;
    let result = heading_links(html);
    assert_eq!(result.matches("dk-permalink").count(), 2);
    assert!(result.contains(r##"href="#hi""##));
    assert!(result.starts_with(r#"<hr><h2 id="hi"><em>Hello</em>"#));
    assert!(result.ends_with("<h4>No id</h4>"));
}

/// Props for DocContent component.
#[derive(Props, Clone, PartialEq)]
pub struct DocContentProps {
    /// Parsed documentation nodes.
    pub nodes: Vec<DocNode>,
}

/// Render a list of DocNodes.
#[component]
pub fn DocContent(props: DocContentProps) -> Element {
    rsx! {
        div { class: "doc-content",
            for (i, node) in props.nodes.iter().enumerate() {
                DocNodeRenderer { key: "{i}", node: node.clone() }
            }
        }
    }
}

/// Props for MdxContent component.
#[cfg(feature = "parse")]
#[derive(Props, Clone, PartialEq)]
pub struct MdxContentProps {
    /// Raw MDX content to parse and render.
    pub content: String,
}

/// Parse and render MDX content *at runtime*.
///
/// Needs the `parse` feature (on by default), which links the MDX parser and
/// markdown-rs into the binary. A docs-kit app does not use this: its content
/// is parsed at build time and rendered through [`DocContent`].
///
/// # Example
///
/// ```rust,ignore
/// use dioxus::prelude::*;
/// use dioxus_mdx::MdxContent;
///
/// #[component]
/// fn DocsPage(content: String) -> Element {
///     rsx! {
///         MdxContent { content }
///     }
/// }
/// ```
#[cfg(feature = "parse")]
#[component]
pub fn MdxContent(props: MdxContentProps) -> Element {
    let nodes = crate::parser::parse_mdx(&props.content);

    rsx! {
        DocContent { nodes: nodes }
    }
}

/// Parse and render MDX content at runtime (legacy alias).
///
/// Needs the `parse` feature (on by default).
#[cfg(feature = "parse")]
#[component]
pub fn MdxRenderer(content: String) -> Element {
    let nodes = crate::parser::parse_mdx(&content);

    rsx! {
        DocContent { nodes: nodes }
    }
}
