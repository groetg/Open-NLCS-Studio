//! Loads a complete NLCS publication data directory (normally
//! `data/nlcs/tabellen/publicatie` plus `data/nlcs/symbolen/autocad`) into
//! one in-memory `NlcsDatabase` — the single source of truth every frontend
//! (BricsCAD LISP generator, OCS plugin, `nlcs-zoek`, `nlcs_build_data`)
//! should read from.
//!
//! Object table files are discovered by globbing
//! `objectentabellen-verkort/5.02-Objectentabel-*.csv` rather than a
//! hardcoded hoofdgroep→filename map (the BricsCAD Python generator hardcodes
//! 30 filename suffixes and is missing "HC", see `DEVELOPMENT_CONTEXT.md`).
//! Object ids are verified globally unique across all 31 files (checked
//! against the real data while writing this parser), so every file's objects
//! can be merged into one `ObjectTree`.

use crate::discipline::{DisciplineTable, HoofdgroepTable};
use crate::eigen::EigenSymbolTable;
use crate::hatch::{ArceringTable, ArceringbibliothekenTable};
use crate::object::{self, ObjectTree};
use crate::status::StatusTable;
use crate::symbol::{SbibliothekenTable, SymbolIndex, SymbolTable};
use std::path::Path;

pub struct NlcsDatabase {
    pub statussen: StatusTable,
    pub disciplines: DisciplineTable,
    pub hoofdgroepen: HoofdgroepTable,
    pub objecten: ObjectTree,
    pub sbibliotheken: SbibliothekenTable,
    pub symbolen: SymbolTable,
    pub symbol_index: SymbolIndex,
    pub arceringsbibliotheken: ArceringbibliothekenTable,
    pub arceringen: ArceringTable,
    /// The RVV verkeersborden "eigen" symbol library
    /// (`data/eigen/rvv_borden/`, a sibling of the `data/nlcs` submodule,
    /// never inside it). `None` when that directory isn't present — missing
    /// eigen data is not a reason to fail loading the official NLCS data.
    pub eigen_rvv: Option<EigenSymbolTable>,
}

fn read(path: &Path) -> Result<String, crate::NlcsError> {
    std::fs::read_to_string(path)
        .map_err(|e| crate::NlcsError::Io(path.display().to_string(), e.to_string()))
}

impl NlcsDatabase {
    /// `nlcs_root` is the NLCS submodule root (contains `tabellen/`, `symbolen/`, ...).
    pub fn load(nlcs_root: &Path) -> Result<Self, crate::NlcsError> {
        let publicatie = nlcs_root.join("tabellen/publicatie");

        let statussen = StatusTable::parse(&read(&publicatie.join("5.02-statussen.csv"))?)?;
        let disciplines = DisciplineTable::parse(&read(&publicatie.join("5.02_disciplines.csv"))?)?;
        let hoofdgroepen =
            HoofdgroepTable::parse(&read(&publicatie.join("5.02_hoofdgroepen.csv"))?)?;

        let objectentabellen_dir = publicatie.join("objectentabellen-verkort");
        let mut all_objects = Vec::new();
        let mut entries: Vec<_> = std::fs::read_dir(&objectentabellen_dir)
            .map_err(|e| {
                crate::NlcsError::Io(objectentabellen_dir.display().to_string(), e.to_string())
            })?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("5.02-Objectentabel-") && n.ends_with(".csv"))
            })
            .collect();
        entries.sort();
        for path in entries {
            let contents = read(&path)?;
            all_objects.extend(object::parse_object_table(&contents)?);
        }
        let objecten = ObjectTree::from_objects(all_objects);

        let sbibliotheken =
            SbibliothekenTable::parse(&read(&publicatie.join("5.02-sbibliotheken.csv"))?)?;
        let symbolen = SymbolTable::parse(&read(&publicatie.join("5.02-symbolen.csv"))?)?;
        let symbolen_autocad_dir = nlcs_root.join("symbolen/autocad");
        let symbol_index = SymbolIndex::build(&symbolen, &symbolen_autocad_dir).map_err(|e| {
            crate::NlcsError::Io(symbolen_autocad_dir.display().to_string(), e.to_string())
        })?;

        let arceringsbibliotheken = ArceringbibliothekenTable::parse(&read(
            &publicatie.join("5.02-arceringsbibliotheken.csv"),
        )?)?;
        let arceringen = ArceringTable::parse(&read(&publicatie.join("5.02_arceringen.csv"))?)?;

        // "eigen" data lives beside data/nlcs, never inside it (data/nlcs is
        // the upstream submodule). nlcs_root is .../data/nlcs, so its parent
        // is .../data.
        let eigen_rvv = nlcs_root.parent().and_then(|data_dir| {
            let rvv_dir = data_dir.join("eigen/rvv_borden");
            let catalog_path = rvv_dir.join("catalog.csv");
            if !catalog_path.is_file() {
                return None;
            }
            let contents = std::fs::read_to_string(&catalog_path).ok()?;
            EigenSymbolTable::parse(&contents, &rvv_dir.join("RVV_borden.dwg"), &hoofdgroepen).ok()
        });

        Ok(Self {
            statussen,
            disciplines,
            hoofdgroepen,
            objecten,
            sbibliotheken,
            symbolen,
            symbol_index,
            arceringsbibliotheken,
            arceringen,
            eigen_rvv,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nlcs_root() -> std::path::PathBuf {
        std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/nlcs"))
    }

    #[test]
    fn loads_the_whole_real_submodule() {
        let db = NlcsDatabase::load(&nlcs_root()).unwrap();
        assert_eq!(db.statussen.len(), 6);
        assert_eq!(db.hoofdgroepen.len(), 32);
        // 31 object table files merge without id collisions (verified against
        // the real data: 3707 unique ids, 0 collisions). One file
        // (WH-Waterhuishouding) uses a different, semicolon-delimited
        // unquoted format than the other 30 — see csv.rs.
        assert_eq!(db.objecten.len(), 3707);
        assert!(db.symbolen.len() > 3000);
        assert!(db.symbol_index.indexed_symbol_count() > 0);
        assert!(!db.arceringen.is_empty());
        let eigen = db
            .eigen_rvv
            .expect("data/eigen/rvv_borden must be found as a sibling of data/nlcs");
        assert_eq!(eigen.len(), 602);
    }

    #[test]
    fn every_discovered_object_file_contributed_its_own_hoofdgroep() {
        let db = NlcsDatabase::load(&nlcs_root()).unwrap();
        // HC (HoutConstructies) has a hoofdgroep-table entry but was
        // confirmed (manually) to have no objectentabellen-verkort file in
        // the submodule's current main-branch commit; every other hoofdgroep
        // must have at least one object.
        let hoofdgroepen_met_objecten: std::collections::BTreeSet<_> =
            db.objecten.iter().map(|o| o.hoofdgroep.clone()).collect();
        for code in db.hoofdgroepen.codes() {
            if code == "HC" {
                continue;
            }
            assert!(
                hoofdgroepen_met_objecten.contains(code),
                "hoofdgroep {code} has no objects loaded"
            );
        }
    }
}
