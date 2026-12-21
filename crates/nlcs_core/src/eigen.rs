//! "Eigen" (project-owned, personal) symbol libraries — kept clearly
//! separate from the upstream `data/nlcs` submodule, which is
//! DigiGO-managed and must never be touched for additions like this. See
//! `DEVELOPMENT_CONTEXT.md`, "Eigen data-bronnen naast de NLCS-submodule".
//!
//! No concrete eigen library ships in this repository right now (the first
//! one, an RVV-verkeersborden block library, was removed — see
//! `DEVELOPMENT_CONTEXT.md` for why). This module stays as the generic,
//! reusable mechanism for the next one: a `block_name;layer` catalog next
//! to a source DWG, with each entry's layer validated against the real
//! NLCS grammar via [`LayerName::parse_validated`].

use crate::discipline::{DisciplineTable, HoofdgroepTable};
use crate::layer_name::LayerName;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct EigenSymbool {
    pub block_name: String,
    /// The layer exactly as it sits on the block's entities in the source DWG.
    pub layer_raw: String,
    /// Only populated when `layer_raw` parses as the full
    /// `{STATUS}[{SUBSTATUS}]-{DISCIPLINE}-{HOOFDGROEP}-{OBJECT}[-{VARIANT}[-{SCHAAL}]]`
    /// grammar AND both the discipline and the hoofdgroep are real ones —
    /// see the module doc comment.
    pub layer_name: Option<LayerName>,
    /// Path to the DWG this block is defined in.
    pub dwg_path: PathBuf,
}

/// Where a symbol search hit came from — lets a future UI show "NLCS-
/// standaard" and "eigen bibliotheek" as clearly distinct, per the user's
/// safety requirement (always able to tell official content apart from
/// personal additions).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub enum SymbolSource {
    Nlcs,
    /// `bron` names the eigen library, e.g. "RVV-verkeersborden".
    Eigen {
        bron: String,
    },
}

#[derive(Debug, Clone, Default)]
pub struct EigenSymbolTable {
    symbols: Vec<EigenSymbool>,
}

impl EigenSymbolTable {
    /// Parse a `block_name;layer` catalog.
    /// Uses the same row parser as the official NLCS tables (`crate::csv`),
    /// which already handles a plain, unquoted `;`-delimited file (the same
    /// format the upstream `WH` object table happens to use).
    pub fn parse(
        contents: &str,
        dwg_path: &Path,
        disciplines: &DisciplineTable,
        hoofdgroepen: &HoofdgroepTable,
    ) -> Result<Self, crate::NlcsError> {
        let (header, rows) = crate::csv::parse_document(contents)
            .ok_or_else(|| crate::NlcsError::EmptyDocument("eigen-catalog".into()))?;
        let col = |name: &str| {
            header
                .iter()
                .position(|h| h == name)
                .ok_or_else(|| crate::NlcsError::MissingColumn("eigen-catalog".into(), name.into()))
        };
        let i_block_name = col("block_name")?;
        let i_layer = col("layer")?;

        let mut symbols = Vec::with_capacity(rows.len());
        for row in rows {
            let block_name = row.get(i_block_name).cloned().unwrap_or_default();
            if block_name.is_empty() {
                continue;
            }
            let layer_raw = row.get(i_layer).cloned().unwrap_or_default();
            let layer_name = LayerName::parse_validated(&layer_raw, disciplines, hoofdgroepen).ok();
            symbols.push(EigenSymbool {
                block_name,
                layer_raw,
                layer_name,
                dwg_path: dwg_path.to_path_buf(),
            });
        }
        Ok(Self { symbols })
    }

    pub fn len(&self) -> usize {
        self.symbols.len()
    }

    pub fn is_empty(&self) -> bool {
        self.symbols.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &EigenSymbool> {
        self.symbols.iter()
    }

    /// Case-insensitive exact or substring match on `block_name`, as
    /// `nlcs-zoek --symbolen` needs for lookups like "A01".
    pub fn search(&self, needle: &str) -> Vec<&EigenSymbool> {
        let needle = needle.to_lowercase();
        self.symbols
            .iter()
            .filter(|s| s.block_name.to_lowercase().contains(&needle))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disciplines() -> DisciplineTable {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/disciplines-5-2.csv"
        );
        DisciplineTable::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    fn hoofdgroepen() -> HoofdgroepTable {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/hoofdgroepen-5-2.csv"
        );
        HoofdgroepTable::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    const SAMPLE_CATALOG: &str = "block_name;layer\n\
         A01;N-WE-VW-VERKEERSTEKEN_BORD_A-S-200\n\
         A01-F;N-WE-VW-VERKEERSTEKEN_BORD_A-S-200\n\
         NIET_CONFORM;OUDE-LAAGNAAM-ZONDER-STRUCTUUR\n";

    fn load() -> EigenSymbolTable {
        EigenSymbolTable::parse(
            SAMPLE_CATALOG,
            Path::new("sample.dwg"),
            &disciplines(),
            &hoofdgroepen(),
        )
        .unwrap()
    }

    #[test]
    fn catalog_loads_with_the_expected_count() {
        let table = load();
        assert_eq!(table.len(), 3);
    }

    #[test]
    fn a01_is_findable_and_tagged_with_the_dwg_source() {
        let table = load();
        let hits = table.search("A01");
        assert_eq!(hits.len(), 2);
        for hit in &hits {
            assert_eq!(hit.dwg_path, Path::new("sample.dwg"));
        }
    }

    #[test]
    fn a_conformant_layer_validates_and_a_non_conformant_one_does_not() {
        let table = load();
        let conformant = table.search("A01-F");
        assert_eq!(conformant.len(), 1);
        let layer = conformant[0]
            .layer_name
            .as_ref()
            .expect("A01-F's layer should validate");
        assert_eq!(layer.discipline, "WE");
        assert_eq!(layer.hoofdgroep, "VW");

        let non_conformant = table.search("NIET_CONFORM");
        assert_eq!(non_conformant.len(), 1);
        assert!(
            non_conformant[0].layer_name.is_none(),
            "a layer with no real NLCS structure must not validate"
        );
    }

    #[test]
    fn official_and_eigen_sources_are_distinguishable() {
        assert_ne!(
            SymbolSource::Nlcs,
            SymbolSource::Eigen {
                bron: "voorbeeld-bibliotheek".to_string()
            }
        );
    }
}
