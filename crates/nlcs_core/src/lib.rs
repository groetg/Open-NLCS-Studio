//! Shared NLCS data model and CSV parsers for Open NLCS Studio.
//!
//! `std`-only, no CAD-host dependency (no `ocs_plugin_api`) — kept
//! license-neutral and separate from the GPL-3.0 Open CAD Studio plugin
//! crate so the CLI tools (`nlcs-zoek`, `nlcs_build_data`) stay usable
//! without pulling in `ocs_plugin_api`'s own GPL-3.0 terms. See
//! `DEVELOPMENT_CONTEXT.md` for the license-split rationale.

pub mod bgt;
mod bgt_mapping;
pub mod conformance;
pub mod csv;
pub mod database;
pub mod discipline;
pub mod eigen;
pub mod eigen_object;
pub mod error;
pub mod hatch;
pub mod kantopsluiting;
pub mod klic;
pub mod kolk;
pub mod layer_name;
pub mod object;
pub mod overrides;
pub mod properties;
pub mod riool;
pub mod snapshot;
pub mod status;
pub mod symbol;
pub mod talud;

pub use database::NlcsDatabase;
pub use error::NlcsError;
pub use layer_name::{LayerName, LayerNameError};
