//! NLCS-Opentool plugin for Open CAD Studio — Fase 1 scaffold only.
//!
//! This crate is deliberately empty of `ocs_plugin_api` integration for now.
//! Fase 2 adds the `cdylib` crate-type, the `ocs_plugin_api` dependency (API
//! v66+, see `docs/opencad/FASE0.md`), the `PluginManifest`, the ribbon tab
//! and the `NLCS_DIAG`/`NLCS_LAAG` commands.
//!
//! GPL-3.0-only (see this crate's own `Cargo.toml`): `ocs_plugin_api` itself
//! is GPL-3.0-only, and a compiled plugin cdylib statically contains its
//! code. `nlcs_core` stays dependency-free of `ocs_plugin_api` so it can
//! still be used by the proprietary BricsCAD plugin.

pub fn placeholder() -> &'static str {
    "nlcs_ocs_plugin: Fase 2 bouwt hier de echte Open CAD Studio-plugin."
}

#[cfg(test)]
mod tests {
    #[test]
    fn nlcs_core_is_reachable() {
        // Smoke test: this crate can see nlcs_core's types. Real plugin
        // logic starts in Fase 2.
        let _ = nlcs_core::LayerName::build("B", "VH", "ASFALT", None);
    }
}
