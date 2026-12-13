//! Shared NLCS data model and CSV parsers for every NLCS-Opentool frontend.
//!
//! `std`-only, no CAD-host dependency (no `ocs_plugin_api`, no AutoLISP
//! bridge) — this crate is meant to be usable by the proprietary BricsCAD
//! plugin and the GPL-3.0 Open CAD Studio plugin alike. See
//! `DEVELOPMENT_CONTEXT.md` for the license-split rationale.

pub mod conformance;
pub mod csv;
pub mod database;
pub mod discipline;
pub mod eigen;
pub mod error;
pub mod hatch;
pub mod layer_name;
pub mod object;
pub mod overrides;
pub mod properties;
pub mod snapshot;
pub mod status;
pub mod symbol;

pub use database::NlcsDatabase;
pub use error::NlcsError;
pub use layer_name::{LayerName, LayerNameError};
