//! A compact, owned, serializable snapshot of the parts of [`NlcsDatabase`]
//! `nlcs_ocs_plugin` needs at runtime. The OCS plugin is a standalone
//! `cdylib` installed far away from this repo's `data/nlcs` submodule, so it
//! cannot parse CSVs at runtime the way `nlcs-zoek`/`nlcs_build_data` do —
//! instead its `build.rs` builds one of these at compile time and embeds it
//! (`include_str!`), exactly the use this type was reserved for back in
//! Fase 1 (see `tools/nlcs_build_data`).
//!
//! Deliberately narrow: statuses, disciplines, hoofdgroepen and objects are
//! everything `NLCS_LAAG` needs (disciplines added in v0.5.0, for the
//! "Vakdiscipline" panel control — see `DEVELOPMENT_CONTEXT.md`).
//! Symbols/arceringen/any eigen symbol library are Fase 3+ scope and not
//! included here.

use crate::discipline::{Discipline, Hoofdgroep};
use crate::hatch::Arcering;
use crate::object::NlcsObject;
use crate::status::Status;
use crate::NlcsDatabase;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct NlcsSnapshot {
    pub statussen: Vec<Status>,
    pub disciplines: Vec<Discipline>,
    pub hoofdgroepen: Vec<Hoofdgroep>,
    pub objecten: Vec<NlcsObject>,
    /// NLCS hatch-pattern metadata for the Arcering picker (v0.21.0).
    #[serde(default)]
    pub arceringen: Vec<Arcering>,
    /// De namen van alle symbolen in de tabel.
    #[serde(default)]
    pub symbolen: Vec<String>,
}

impl NlcsSnapshot {
    pub fn from_database(db: &NlcsDatabase) -> Self {
        Self {
            statussen: db.statussen.iter().cloned().collect(),
            disciplines: db.disciplines.iter().cloned().collect(),
            hoofdgroepen: db.hoofdgroepen.iter().cloned().collect(),
            objecten: db.objecten.iter().cloned().collect(),
            arceringen: db.arceringen.iter().cloned().collect(),
            symbolen: db.symbolen.iter().map(|s| s.symbool.clone()).collect(),
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("NlcsSnapshot always serializes")
    }

    pub fn from_json(json: &str) -> Result<Self, crate::NlcsError> {
        serde_json::from_str(json)
            .map_err(|e| crate::NlcsError::Io("snapshot".into(), e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn round_trips_through_json() {
        let root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/nlcs"));
        let db = NlcsDatabase::load(&root).unwrap();
        let snapshot = NlcsSnapshot::from_database(&db);
        let json = snapshot.to_json();
        let loaded = NlcsSnapshot::from_json(&json).unwrap();
        assert_eq!(loaded.statussen.len(), snapshot.statussen.len());
        assert_eq!(loaded.disciplines.len(), snapshot.disciplines.len());
        assert_eq!(loaded.hoofdgroepen.len(), snapshot.hoofdgroepen.len());
        assert_eq!(loaded.objecten.len(), snapshot.objecten.len());
        assert_eq!(loaded.objecten.len(), 4602);
        assert_eq!(loaded.disciplines.len(), 11);
        assert_eq!(loaded.arceringen.len(), 393);
    }
}
