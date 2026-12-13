//! `5.02-statussen.csv` — the NLCS status table.
//!
//! The real data has **6** statuses, not the 5 the original spec summary
//! listed (N/B/V/T/R): there is also an `X` status ("onafhankelijk van
//! status/fase", displayed using B's properties) used for the reserved
//! `X-XX-AL` layer. See `docs/opencad/FASE0.md` discrepancy notes.

use crate::csv;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Status {
    /// The one-letter status code used as a layer-name prefix: `N`, `B`, `V`, `T`, `X`, `R`.
    pub code: String,
    pub omschrijving: String,
    /// Which status's presentation (color/lineweight/linetype columns) this
    /// status actually renders with. `R` (revisie) renders as `N`; `X`
    /// renders as `B`; every other status renders as itself.
    pub weergave_als: String,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct StatusTable {
    by_code: BTreeMap<String, Status>,
}

impl StatusTable {
    pub fn parse(contents: &str) -> Result<Self, crate::NlcsError> {
        let (header, rows) = csv::parse_document(contents)
            .ok_or_else(|| crate::NlcsError::EmptyDocument("statussen".into()))?;
        let col = |name: &str| {
            header
                .iter()
                .position(|h| h == name)
                .ok_or_else(|| crate::NlcsError::MissingColumn("statussen".into(), name.into()))
        };
        let i_status = col("status")?;
        let i_omschrijving = col("omschrijving")?;
        let i_weergave = col("weergave_als")?;

        let mut by_code = BTreeMap::new();
        for row in rows {
            let code = row.get(i_status).cloned().unwrap_or_default();
            if code.is_empty() {
                continue;
            }
            by_code.insert(
                code.clone(),
                Status {
                    code,
                    omschrijving: row.get(i_omschrijving).cloned().unwrap_or_default(),
                    weergave_als: row.get(i_weergave).cloned().unwrap_or_default(),
                },
            );
        }
        Ok(Self { by_code })
    }

    pub fn get(&self, code: &str) -> Option<&Status> {
        self.by_code.get(code)
    }

    pub fn codes(&self) -> impl Iterator<Item = &str> {
        self.by_code.keys().map(String::as_str)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Status> {
        self.by_code.values()
    }

    pub fn len(&self) -> usize {
        self.by_code.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_code.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn real_csv() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/publicatie/5.02-statussen.csv"
        );
        std::fs::read_to_string(path).expect("5.02-statussen.csv must exist in the data submodule")
    }

    #[test]
    fn parses_all_six_known_statuses() {
        let table = StatusTable::parse(&real_csv()).unwrap();
        assert_eq!(table.len(), 6, "NLCS 5.02 defines 6 statuses, not 5");
        for code in ["N", "B", "V", "T", "X", "R"] {
            assert!(table.get(code).is_some(), "missing status {code}");
        }
    }

    #[test]
    fn revisie_renders_as_nieuw() {
        let table = StatusTable::parse(&real_csv()).unwrap();
        let r = table.get("R").unwrap();
        assert_eq!(r.weergave_als, "N");
    }

    #[test]
    fn onafhankelijk_renders_as_bestaand() {
        let table = StatusTable::parse(&real_csv()).unwrap();
        let x = table.get("X").unwrap();
        assert_eq!(x.weergave_als, "B");
    }
}
