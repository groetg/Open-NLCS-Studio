//! `5.02-arceringsbibliotheken.csv` and `5.02_arceringen.csv`.
//!
//! Unlike symbols, hatch patterns are not matched against files in this
//! submodule by `nlcs_core`: Open CAD Studio loads `.pat` files from its own
//! user configuration folder at startup (see `docs/opencad/FASE0.md`,
//! question 2) — installing `data/nlcs/arceringen/*.pat` there is an
//! installer concern (`scripts/test-install.*`), not something `nlcs_core`
//! indexes at runtime. This module only parses the NLCS metadata tables so a
//! UI can list and pick arceringen by name.

use crate::csv;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Arceringbibliotheek {
    pub code: String,
    pub omschrijving: String,
}

#[derive(Debug, Clone, Default)]
pub struct ArceringbibliothekenTable {
    by_code: BTreeMap<String, Arceringbibliotheek>,
}

impl ArceringbibliothekenTable {
    pub fn parse(contents: &str) -> Result<Self, crate::NlcsError> {
        let (header, rows) = csv::parse_document(contents)
            .ok_or_else(|| crate::NlcsError::EmptyDocument("arceringsbibliotheken".into()))?;
        let col = |name: &str| {
            header.iter().position(|h| h == name).ok_or_else(|| {
                crate::NlcsError::MissingColumn("arceringsbibliotheken".into(), name.into())
            })
        };
        let i_code = col("abibliotheek")?;
        let i_omschrijving = col("omschrijving")?;

        let mut by_code = BTreeMap::new();
        for row in rows {
            let code = row.get(i_code).cloned().unwrap_or_default();
            if code.is_empty() {
                continue;
            }
            by_code.insert(
                code.clone(),
                Arceringbibliotheek {
                    code,
                    omschrijving: row.get(i_omschrijving).cloned().unwrap_or_default(),
                },
            );
        }
        Ok(Self { by_code })
    }

    pub fn get(&self, code: &str) -> Option<&Arceringbibliotheek> {
        self.by_code.get(code)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Arcering {
    pub id: String,
    /// NLCS search term / object group for this pattern, e.g. "ACO-BETON".
    #[serde(default)]
    pub searchterm: String,
    /// Short Dutch pattern name shown in the UI, e.g. "ballast01".
    #[serde(default)]
    pub vrkl_kort: String,
    /// Library code, e.g. "ACO", "AGR".
    pub abibliotheek: String,
    /// Full pattern name, e.g. "ACO-BALLAST_01-SODMM" — this is the `.pat`
    /// pattern name OpenCADStudio's catalog resolves by.
    pub arcering: String,
    pub optie: String,
    pub schaal: String,
}

#[derive(Debug, Clone, Default)]
pub struct ArceringTable {
    rows: Vec<Arcering>,
}

impl ArceringTable {
    pub fn parse(contents: &str) -> Result<Self, crate::NlcsError> {
        let (header, rows) = csv::parse_document(contents)
            .ok_or_else(|| crate::NlcsError::EmptyDocument("arceringen".into()))?;
        let col = |name: &str| {
            header
                .iter()
                .position(|h| h == name)
                .ok_or_else(|| crate::NlcsError::MissingColumn("arceringen".into(), name.into()))
        };
        let i_id = col("id")?;
        let i_abibliotheek = col("abibliotheek")?;
        let i_arcering = col("arcering")?;
        let i_optie = col("optie")?;
        let i_schaal = col("schaal")?;
        let i_searchterm = header.iter().position(|h| h == "searchterm");
        let i_vrkl_kort = header.iter().position(|h| h == "vrkl_kort");

        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            let id = row.get(i_id).cloned().unwrap_or_default();
            if id.is_empty() {
                continue;
            }
            out.push(Arcering {
                id,
                searchterm: i_searchterm
                    .and_then(|i| row.get(i).cloned())
                    .unwrap_or_default(),
                vrkl_kort: i_vrkl_kort
                    .and_then(|i| row.get(i).cloned())
                    .unwrap_or_default(),
                abibliotheek: row.get(i_abibliotheek).cloned().unwrap_or_default(),
                arcering: row.get(i_arcering).cloned().unwrap_or_default(),
                optie: row.get(i_optie).cloned().unwrap_or_default(),
                schaal: row.get(i_schaal).cloned().unwrap_or_default(),
            });
        }
        Ok(Self { rows: out })
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Arcering> {
        self.rows.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arceringen_csv() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/arceringen-5-2.csv"
        );
        std::fs::read_to_string(path).unwrap()
    }

    fn arceringsbibliotheken_csv() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/abibliotheken-5-2.csv"
        );
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn parses_aco_library() {
        let table = ArceringbibliothekenTable::parse(&arceringsbibliotheken_csv()).unwrap();
        assert_eq!(table.get("ACO").unwrap().omschrijving, "COnstructies");
    }

    #[test]
    fn ballast_pattern_has_expected_name_and_library() {
        let table = ArceringTable::parse(&arceringen_csv()).unwrap();
        let ballast = table
            .iter()
            .find(|a| a.arcering == "ACO-BALLAST_01-SODMM")
            .expect("ACO-BALLAST_01-SODMM must exist");
        assert_eq!(ballast.abibliotheek, "ACO");
        assert_eq!(ballast.schaal, "1");

        let pat_path = std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/arceringen"
        ))
        .join(format!("{}.pat", ballast.arcering));
        assert!(
            pat_path.is_file(),
            "expected a .pat file for {}: {pat_path:?}",
            ballast.arcering
        );
    }
}
