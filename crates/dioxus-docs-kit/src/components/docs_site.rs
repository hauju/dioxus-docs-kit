use std::sync::LazyLock;

use dioxus::prelude::*;
use oxidt_docs_kit_core::seo::join_site_url;

use crate::{DocsLayout, DocsPageContent, DocsRegistry, use_docs_context, use_docs_providers};

/// A separately built release mounted at its own route, e.g. `/docs/v1`.
/// Only the selected release needs to be initialized.
pub struct DocsVersion {
    pub label: &'static str,
    pub base_path: &'static str,
    pub registry: &'static LazyLock<DocsRegistry>,
}

impl DocsVersion {
    fn target(&self, path: &str) -> String {
        let path = if self.registry.get_parsed_doc(path).is_some()
            || self.registry.get_api_operation(path).is_some()
        {
            path
        } else {
            &self.registry.default_path
        };
        join_site_url("", self.base_path, path)
    }
}

/// Props for [DocsSite]. Registries are immutable and compared by identity.
#[derive(Clone, Props)]
pub struct DocsSiteProps {
    pub registry: &'static DocsRegistry,
    pub path: String,
    pub base_path: String,
    pub site_url: Option<String>,
    /// Base URL ending in the repository's docs directory.
    pub edit_url: Option<String>,
    #[props(default = &[])]
    pub versions: &'static [DocsVersion],
}

impl PartialEq for DocsSiteProps {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.registry, other.registry)
            && std::ptr::eq(self.versions, other.versions)
            && self.base_path == other.base_path
            && self.path == other.path
            && self.site_url == other.site_url
            && self.edit_url == other.edit_url
    }
}

/// Render a complete docs route inside a Dioxus router. An empty path selects
/// the registry's default page. The host app supplies the stylesheet.
#[component]
pub fn DocsSite(props: DocsSiteProps) -> Element {
    // Providers capture their initial values. Remount on a release change,
    // keeping the layout mounted across page changes in the same release.
    let key = format!(
        "{:p}:{:p}:{}:{:?}:{:?}",
        props.registry, props.versions, props.base_path, props.site_url, props.edit_url
    );
    // Dioxus reconciles keys on list children.
    rsx! {
        for site in [props] {
            SiteLayout { key: "{key}", ..site }
        }
    }
}

#[component]
fn SiteLayout(props: DocsSiteProps) -> Element {
    let nav = use_navigator();
    let base = props.base_path.trim_end_matches('/').to_owned();
    let path = if props.path.is_empty() {
        props.registry.default_path.clone()
    } else {
        props.path
    };
    let mut ctx = use_docs_context(
        path.clone(),
        base.clone(),
        Callback::new(move |path: String| {
            nav.push(NavigationTarget::Internal(join_site_url("", &base, &path)));
        }),
    );
    ctx.site_url = props.site_url;
    ctx.edit_url = props.edit_url;
    use_docs_providers(props.registry, ctx);
    use_context_provider(|| props.versions);
    rsx! {
        DocsLayout {
            DocsPageContent { path }
        }
    }
}

impl PartialEq for DocsVersion {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
            && self.base_path == other.base_path
            && std::ptr::eq(self.registry, other.registry)
    }
}

/// Switch releases, retaining the current page when present in the new release.
#[component]
pub fn DocsVersionSwitcher(versions: &'static [DocsVersion]) -> Element {
    let ctx = use_context::<crate::DocsContext>();
    let nav = use_navigator();
    rsx! {
        select {
            class: "dk-version select select-sm w-auto",
            aria_label: "Documentation version",
            value: ctx.base_path.trim_end_matches('/'),
            onchange: move |event| {
                if let Some(version) = versions.iter().find(|v| v.base_path.trim_end_matches('/') == event.value()) {
                    nav.push(NavigationTarget::Internal(version.target(&(ctx.current_path)())));
                }
            },
            for version in versions {
                option {
                    value: version.base_path.trim_end_matches('/'),
                    selected: version.base_path.trim_end_matches('/') == ctx.base_path.trim_end_matches('/'),
                    "{version.label}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    static OLD: LazyLock<DocsRegistry> = LazyLock::new(|| {
        let bundle = oxidt_docs_kit_build::docs_bundle_json(
            r#"{"groups":[{"group":"Docs","pages":["intro","guide"]}]}"#,
            &[("intro", "Hello"), ("guide", "Guide")],
            &[],
        )
        .unwrap();
        crate::DocsConfig::new(bundle.leak()).build()
    });

    #[test]
    fn release_switch_retains_known_pages_and_falls_back_for_missing_pages() {
        let old = DocsVersion {
            label: "1.0",
            base_path: "/docs/v1/",
            registry: &OLD,
        };
        assert_eq!(old.target("guide"), "/docs/v1/guide");
        assert_eq!(old.target("new"), "/docs/v1/intro");
    }
}
