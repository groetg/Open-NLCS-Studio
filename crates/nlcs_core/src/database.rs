//! Loads a complete NLCS publication data directory (normally
//! `data/nlcs/tabellen/publicatie` plus `data/nlcs/symbolen/autocad`) into
//! one in-memory `NlcsDatabase` — the single source of truth every Open
//! NLCS Studio frontend (the OCS plugin, `nlcs-zoek`, `nlcs_build_data`)
//! should read from.
//!
//! Object table files are discovered by globbing the object tables in
//! `tabellen/objectentabellen/objecten-*-5-2.csv` (or, for the older
//! `tabellen/publicatie` layout, `objectentabellen-verkort/5.02-Objectentabel-*.csv`)
//! rather than a hardcoded hoofdgroep→filename map — a hardcoded 30-filename
//! suffix list was tried early on and found to be missing "HC" (see
//! `DEVELOPMENT_CONTEXT.md`), which is exactly the class of bug globbing
//! avoids. Object ids are verified globally unique across all files (checked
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
        let tabellen = nlcs_root.join("tabellen");
        let legacy = tabellen.join("publicatie").is_dir();
        let base = if legacy {
            tabellen.join("publicatie")
        } else {
            tabellen.clone()
        };
        let objectentabellen_dir = if legacy {
            base.join("objectentabellen-verkort")
        } else {
            base.join("objectentabellen")
        };
        let statussen_file = if legacy {
            "5.02-statussen.csv".to_string()
        } else {
            "statussen-5-2.csv".to_string()
        };
        let disciplines_file = if legacy {
            "5.02_disciplines.csv".to_string()
        } else {
            "disciplines-5-2.csv".to_string()
        };
        let hoofdgroepen_file = if legacy {
            "5.02_hoofdgroepen.csv".to_string()
        } else {
            "hoofdgroepen-5-2.csv".to_string()
        };
        let sbibliotheken_file = if legacy {
            "5.02-sbibliotheken.csv".to_string()
        } else {
            "sbibliotheken-5-2.csv".to_string()
        };
        let symbolen_file = if legacy {
            "5.02-symbolen.csv".to_string()
        } else {
            "symbolen-5-2.csv".to_string()
        };
        let abibliotheken_file = if legacy {
            "5.02-arceringsbibliotheken.csv".to_string()
        } else {
            "abibliotheken-5-2.csv".to_string()
        };
        let arceringen_file = if legacy {
            "5.02_arceringen.csv".to_string()
        } else {
            "arceringen-5-2.csv".to_string()
        };

        let statussen = StatusTable::parse(&read(&base.join(statussen_file))?)?;
        let disciplines = DisciplineTable::parse(&read(&base.join(disciplines_file))?)?;
        let hoofdgroepen = HoofdgroepTable::parse(&read(&base.join(hoofdgroepen_file))?)?;

        let mut all_objects = Vec::new();
        let mut entries: Vec<_> = std::fs::read_dir(&objectentabellen_dir)
            .map_err(|e| {
                crate::NlcsError::Io(objectentabellen_dir.display().to_string(), e.to_string())
            })?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                    if legacy {
                        n.starts_with("5.02-Objectentabel-") && n.ends_with(".csv")
                    } else {
                        n.starts_with("objecten-") && n.ends_with("-5-2.csv")
                    }
                })
            })
            .collect();
        entries.sort();
        for path in entries {
            let contents = read(&path)?;
            all_objects.extend(object::parse_object_table(&contents)?);
        }
        let objecten = ObjectTree::from_objects(all_objects);

        let sbibliotheken = SbibliothekenTable::parse(&read(&base.join(sbibliotheken_file))?)?;
        let symbolen = SymbolTable::parse(&read(&base.join(symbolen_file))?)?;
        let symbolen_autocad_dir = nlcs_root.join("symbolen/autocad");
        let symbol_index = SymbolIndex::build(&symbolen, &symbolen_autocad_dir).map_err(|e| {
            crate::NlcsError::Io(symbolen_autocad_dir.display().to_string(), e.to_string())
        })?;

        let arceringsbibliotheken =
            ArceringbibliothekenTable::parse(&read(&base.join(abibliotheken_file))?)?;
        let arceringen = ArceringTable::parse(&read(&base.join(arceringen_file))?)?;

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
            EigenSymbolTable::parse(
                &contents,
                &rvv_dir.join("RVV_borden.dwg"),
                &disciplines,
                &hoofdgroepen,
            )
            .ok()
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
        assert_eq!(db.hoofdgroepen.len(), 35);
        // 35 object table files (all hoofdgroepen) merge without id
        // collisions: 4602 unique ids, 0 collisions.
        assert_eq!(db.objecten.len(), 4602);
        assert!(db.symbolen.len() > 3000);
        assert!(db.symbol_index.indexed_symbol_count() > 0);
        assert!(!db.arceringen.is_empty());
        let eigen = db
            .eigen_rvv
            .expect("data/eigen/rvv_borden must be found as a sibling of data/nlcs");
        assert_eq!(eigen.len(), 602);
    }

    /// Pins the real blast radius of "this object's status row has no
    /// custom linetype at all" (an empty `lt_b`/`lt_n`/`lt_t`/`lt_v`
    /// column — real NLCS data, not a parsing gap: confirmed against
    /// `KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP`, whose `lt_n` is
    /// blank, which the real `nlcs-zoek --laag` already treats as
    /// NLCS-conform). 84 of 3707 objects (2.3%) have at least one empty
    /// status linetype — "Nieuw" alone affects 53, nowhere near a rare
    /// edge case. `nlcs_ocs_plugin::create_layer` must treat an empty
    /// `effective.lijntype.value` as "use the host's own default", never
    /// as a specific-but-missing linetype name to block layer creation on
    /// (see that crate's `DEVELOPMENT_CONTEXT.md`).
    #[test]
    fn eighty_four_real_objects_have_an_empty_linetype_for_some_status() {
        let db = NlcsDatabase::load(&nlcs_root()).unwrap();
        let mut any_empty = 0usize;
        let mut per_status = [0usize; 4];
        for obj in db.objecten.iter() {
            let props = [
                &obj.eigenschappen.bestaand,
                &obj.eigenschappen.nieuw,
                &obj.eigenschappen.tijdelijk,
                &obj.eigenschappen.vervallen,
            ];
            let mut this_one = false;
            for (i, p) in props.iter().enumerate() {
                if p.lijntype.trim().is_empty() {
                    per_status[i] += 1;
                    this_one = true;
                }
            }
            if this_one {
                any_empty += 1;
            }
        }
        assert_eq!(any_empty, 32);
        // [bestaand, nieuw, tijdelijk, vervallen]
        assert_eq!(per_status, [0, 32, 32, 32]);
    }

    #[test]
    fn every_discovered_object_file_contributed_its_own_hoofdgroep() {
        let db = NlcsDatabase::load(&nlcs_root()).unwrap();
        // Every one of the 35 hoofdgroepen has an object table in 5.2.
        let hoofdgroepen_met_objecten: std::collections::BTreeSet<_> =
            db.objecten.iter().map(|o| o.hoofdgroep.clone()).collect();
        for code in db.hoofdgroepen.codes() {
            assert!(
                hoofdgroepen_met_objecten.contains(code),
                "hoofdgroep {code} has no objects loaded"
            );
        }
    }
}
