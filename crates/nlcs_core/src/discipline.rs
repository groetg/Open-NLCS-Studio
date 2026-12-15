//! `5.02_disciplines.csv` and `5.02_hoofdgroepen.csv`.

use crate::csv;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Discipline {
    pub code: String,
    pub verklaring: String,
    pub omschrijving: String,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DisciplineTable {
    by_code: BTreeMap<String, Discipline>,
}

impl DisciplineTable {
    pub fn parse(contents: &str) -> Result<Self, crate::NlcsError> {
        let (header, rows) = csv::parse_document(contents)
            .ok_or_else(|| crate::NlcsError::EmptyDocument("disciplines".into()))?;
        let col = |name: &str| {
            header
                .iter()
                .position(|h| h == name)
                .ok_or_else(|| crate::NlcsError::MissingColumn("disciplines".into(), name.into()))
        };
        let i_code = col("code")?;
        let i_verklaring = col("verklaring")?;
        let i_omschrijving = col("omschrijving")?;

        let mut by_code = BTreeMap::new();
        for row in rows {
            let code = row.get(i_code).cloned().unwrap_or_default();
            if code.is_empty() {
                continue;
            }
            by_code.insert(
                code.clone(),
                Discipline {
                    code,
                    verklaring: row.get(i_verklaring).cloned().unwrap_or_default(),
                    omschrijving: row.get(i_omschrijving).cloned().unwrap_or_default(),
                },
            );
        }
        Ok(Self { by_code })
    }

    pub fn get(&self, code: &str) -> Option<&Discipline> {
        self.by_code.get(code)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Discipline> {
        self.by_code.values()
    }

    pub fn len(&self) -> usize {
        self.by_code.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_code.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Hoofdgroep {
    /// The two-letter code used in layer names, e.g. "VH", "RI", "KW".
    pub afkorting: String,
    pub naam: String,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct HoofdgroepTable {
    by_afkorting: BTreeMap<String, Hoofdgroep>,
}

impl HoofdgroepTable {
    pub fn parse(contents: &str) -> Result<Self, crate::NlcsError> {
        let (header, rows) = csv::parse_document(contents)
            .ok_or_else(|| crate::NlcsError::EmptyDocument("hoofdgroepen".into()))?;
        let col = |name: &str| {
            header
                .iter()
                .position(|h| h == name)
                .ok_or_else(|| crate::NlcsError::MissingColumn("hoofdgroepen".into(), name.into()))
        };
        let i_naam = col("hoofdgroep")?;
        let i_afkorting = col("afkorting")?;

        let mut by_afkorting = BTreeMap::new();
        for row in rows {
            let afkorting = row.get(i_afkorting).cloned().unwrap_or_default();
            if afkorting.is_empty() {
                continue;
            }
            by_afkorting.insert(
                afkorting.clone(),
                Hoofdgroep {
                    afkorting,
                    naam: row.get(i_naam).cloned().unwrap_or_default(),
                },
            );
        }
        Ok(Self { by_afkorting })
    }

    pub fn get(&self, afkorting: &str) -> Option<&Hoofdgroep> {
        self.by_afkorting.get(afkorting)
    }

    pub fn codes(&self) -> impl Iterator<Item = &str> {
        self.by_afkorting.keys().map(String::as_str)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Hoofdgroep> {
        self.by_afkorting.values()
    }

    pub fn len(&self) -> usize {
        self.by_afkorting.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_afkorting.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disciplines_csv() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/publicatie/5.02_disciplines.csv"
        );
        std::fs::read_to_string(path).unwrap()
    }

    fn hoofdgroepen_csv() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/publicatie/5.02_hoofdgroepen.csv"
        );
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn parses_xx_discipline() {
        let table = DisciplineTable::parse(&disciplines_csv()).unwrap();
        let xx = table.get("XX").expect("XX discipline must exist");
        assert_eq!(xx.omschrijving, "Onafhankelijk van discipline");
    }

    #[test]
    fn parses_all_31_main_groups_from_readme() {
        let table = HoofdgroepTable::parse(&hoofdgroepen_csv()).unwrap();
        // README.md lists these as the supported main groups; every one must
        // resolve against the real table.
        for code in [
            "AL", "AM", "BC", "BV", "FC", "FV", "GC", "GK", "GR", "GW", "HU", "IE", "IV", "IW",
            "KC", "KG", "KL", "KW", "MC", "MO", "MW", "OB", "OG", "OV", "RI", "SC", "VH", "VV",
            "VW", "WH", "ZZ",
        ] {
            assert!(table.get(code).is_some(), "missing hoofdgroep {code}");
        }
        // The real 5.02 table has 32 hoofdgroepen, not the 31 README.md
        // lists: "HC" (HoutConstructies) is present in the data but missing
        // from the README. See docs/opencad/FASE0.md-style discrepancy note
        // in DEVELOPMENT_CONTEXT.md.
        assert_eq!(table.len(), 32);
        assert_eq!(table.get("HC").unwrap().naam, "HoutConstructies");
    }
}
