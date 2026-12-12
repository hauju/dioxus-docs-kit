//! Compile the README's integration example with the same public API a consumer uses.
#![allow(dead_code)]

include!(concat!(env!("OUT_DIR"), "/readme_integration.rs"));

#[test]
fn documented_setup_resolves_the_default_page() {
    assert!(DOCS.get_parsed_doc(&DOCS.default_path).is_some());
}

#[test]
fn guides_use_the_current_release_and_reactive_router_hook() {
    let line = format!(
        "{}.{}",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR")
    );
    let guide = include_str!("../docs/guides/integration.mdx");
    for name in ["dioxus-docs-kit", "oxidt-docs-kit-build"] {
        assert!(guide.contains(&format!(r#"{name} = "{line}""#)));
    }
    let skill = include_str!("../skills/dioxus-docs-kit-integration/SKILL.md");
    assert!(skill.contains(&format!(r#"oxidt-docs-kit-build = "{line}""#)));
    assert!(skill.contains(&format!(r#"dioxus-docs-kit = {{ version = "{line}""#)));
    assert!(guide.contains("use_docs_context("));
    assert!(!guide.contains("use_memo(move || match route"));
    assert!(include_str!("../docs/guides/webmcp.mdx").contains(&format!(r#"version = "{line}""#)));
}
