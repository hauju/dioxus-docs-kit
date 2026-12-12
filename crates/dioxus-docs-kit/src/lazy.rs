//! Optional client-side loading of a trusted, same-origin docs bundle.

use std::sync::OnceLock;

use crate::{DocsConfig, DocsRegistry};

/// Declare one static per bundle URL. The first call to [Self::load] fetches
/// the JSON, subsequent visits reuse the same registry. Use embedded bundles
/// for SSR and routes that must work without JavaScript.
pub struct LazyDocs {
    url: &'static str,
    // DocsConfig requires a static source. Keep a single copy per release.
    source: OnceLock<String>,
    registry: OnceLock<DocsRegistry>,
}

impl LazyDocs {
    pub const fn new(url: &'static str) -> Self {
        Self {
            url,
            source: OnceLock::new(),
            registry: OnceLock::new(),
        }
    }

    fn register(&'static self, json: String) -> Result<&'static DocsRegistry, String> {
        let source = self.source.get_or_init(|| json);
        let registry = DocsConfig::new(source)
            .try_build()
            .map_err(|e| e.to_string())?;
        Ok(self.registry.get_or_init(|| registry))
    }

    /// Call in a browser resource after mounting. Network failures are retryable.
    /// Serve only bundles produced by your own build, since articles contain HTML.
    pub async fn load(&'static self) -> Result<&'static DocsRegistry, String> {
        if let Some(registry) = self.registry.get() {
            return Ok(registry);
        }
        let eval = dioxus::prelude::document::eval(
            r#"
            try {
                const response = await fetch(await dioxus.recv(), {mode: 'same-origin'});
                if (!response.ok) return null;
                return await response.text();
            } catch { return null; }
        "#,
        );
        let failed = || format!("Could not load {}", self.url);
        eval.send(self.url).map_err(|_| failed())?;
        let json = eval
            .join::<Option<String>>()
            .await
            .map_err(|_| failed())?
            .ok_or_else(failed)?;
        self.register(json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches_a_separate_registry_per_release() {
        static OLD: LazyDocs = LazyDocs::new("/old.json");
        static NEW: LazyDocs = LazyDocs::new("/new.json");
        let build = |title| {
            oxidt_docs_kit_build::docs_bundle_json(
                r#"{"groups":[{"group":"Docs","pages":["intro"]}]}"#,
                &[("intro", title)],
                &[],
            )
            .unwrap()
        };
        let old = OLD.register(build("---\ntitle: Old\n---\nHello")).unwrap();
        let new = NEW.register(build("---\ntitle: New\n---\nHello")).unwrap();
        assert_eq!(old.get_sidebar_title("intro").as_deref(), Some("Old"));
        assert_eq!(new.get_sidebar_title("intro").as_deref(), Some("New"));
        assert!(std::ptr::eq(old, OLD.registry.get().unwrap()));
    }
}
