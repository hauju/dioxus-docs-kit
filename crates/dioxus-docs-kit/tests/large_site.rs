//! Run with cargo test -p dioxus-docs-kit --release --test large_site -- --ignored --nocapture
#![cfg(feature = "openapi")]

use dioxus::prelude::*;
use dioxus_docs_kit::{DocsConfig, DocsRegistry};
use dioxus_mdx::{DocContent, EndpointPage, StaticDocContent, render_endpoint};
use serde_json::json;
use std::time::Instant;

fn render((registry, path, owned): (&'static DocsRegistry, String, bool)) -> Element {
    if let Some((op, spec)) = registry.get_api_operation_with_spec(&path) {
        if owned {
            return rsx! { EndpointPage { operation: op.clone(), spec: spec.clone() } };
        }
        return render_endpoint(op, spec);
    }
    let doc = registry.get_parsed_doc(&path).unwrap();
    if owned {
        rsx! { DocContent { nodes: doc.content.clone() } }
    } else {
        rsx! { StaticDocContent { nodes: &doc.content } }
    }
}

#[test]
#[ignore = "manual timing comparison"]
fn large_site() {
    let slugs: Vec<_> = (0..500).map(|i| format!("guide/{i}")).collect();
    let nav =
        json!({"groups":[{"group":"Guides","pages":slugs},{"group":"API Reference","pages":[]} ]});
    let source: String = (0..12).map(|i| format!(
        "## Section {i}\n\nRead a pet from the API.\n\n<Note>Requires access.</Note>\n\n```rust\nlet pet = client.get({i});\n```\n\n"
    )).collect();
    let pages: Vec<_> = slugs
        .iter()
        .map(|path| (path.as_str(), source.as_str()))
        .collect();
    let mut spec = json!({"openapi":"3.0.0","info":{"title":"Pets","version":"1"},"paths":{}});
    for i in 0..1000 {
        spec["paths"][format!("/pets/{i}")] = json!({"get":{
            "operationId":format!("pet{i}"),"summary":format!("Read pet {i}"),
            "responses":{"200":{"description":"OK"}}
        }});
    }
    let bundle = oxidt_docs_kit_build::docs_bundle_json(
        &nav.to_string(),
        &pages,
        &[("api", &spec.to_string())],
    )
    .unwrap();
    let bytes = bundle.len();
    let start = Instant::now();
    let registry: &'static DocsRegistry =
        Box::leak(Box::new(DocsConfig::new(bundle.leak()).build()));
    println!("Registry: {bytes} bytes, {:?}", start.elapsed());
    let endpoints = registry.get_api_endpoint_paths();
    assert_eq!(endpoints.len(), 1000);
    for paths in [&slugs, &endpoints] {
        for owned in [true, false] {
            let start = Instant::now();
            for path in paths {
                let mut dom = VirtualDom::new_with_props(render, (registry, path.clone(), owned));
                dom.rebuild_in_place();
            }
            println!(
                "{} virtual DOM mounts, owned={owned}: {:?}",
                paths.len(),
                start.elapsed()
            );
        }
    }
}
