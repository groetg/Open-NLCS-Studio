//! "Eigen" (project-owned, personal) symbol libraries — kept clearly
//! separate from the upstream `data/nlcs` submodule, which is
//! DigiGO-managed and must never be touched for additions like this. See
//! `DEVELOPMENT_CONTEXT.md`, "Eigen data-bronnen naast de NLCS-submodule".
//!
//! The first (and so far only) one is the RVV verkeersborden library in
//! `data/eigen/rvv_borden/`, sourced from the user's own AutoCAD block
//! library `RVV_borden.dwg`. The block catalog (`catalog.csv`) was
//! extracted from a **live** inspection of that DWG via Open CAD Studio's
//! automation API — never guessed from block names — and 5 non-RVV/outlier
//! blocks were excluded (see `data/eigen/rvv_borden/README.md` for exactly
//! which and why).
//!
//! Real-data surprise: most RVV block layers (e.g.
//! `"N-WE-IE-VERKEERSTEKEN_BORD_S"`) do **not** validate as a 3-part
//! `{STATUS}-{HOOFDGROEP}-{OBJECT}` NLCS layer name the way `nlcs_core`
//! currently models it. `LayerName::parse` does not error on them (it is
//! lenient), but it silently mis-decomposes them: it reads `"WE"` as the
//! hoofdgroep (it is actually a *discipline* code — `WE` = "wegen" in
//! `5.02_disciplines.csv` — not a hoofdgroep at all) and absorbs the real
//! hoofdgroep (`IE`, `VW`, ...) into the object name instead. This looks
//! like the same four-segment `{STATUS}-{DISCIPLINE}-{HOOFDGROEP}-{OBJECT}`
//! pattern behind the unresolved `X-XX-AL` rule from Fase 1
//! (`conformance.rs`). Not fixed here — the opdracht for this task
//! explicitly says not to force `LayerName::parse` to accept these, just to
//! report the discrepancy. `EigenSymbool::layer_name` is therefore `Some`
//! only when parsing AND cross-validating the hoofdgroep against the real
//! `HoofdgroepTable` both succeed, which in practice is **never** for the
//! real RVV catalog — every entry currently carries `layer_name: None`.

use crate::discipline::HoofdgroepTable;
use crate::layer_name::LayerName;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct EigenSymbool {
    pub block_name: String,
    /// The layer exactly as it sits on the block's entities in the source DWG.
    pub layer_raw: String,
    /// Only populated when `layer_raw` both parses as `{STATUS}-{HOOFDGROEP}-{OBJECT}`
    /// AND the hoofdgroep is a real one — see the module doc comment on why
    /// this is `None` for the real RVV data today.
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
    /// Parse a `block_name;layer` catalog (see `data/eigen/rvv_borden/catalog.csv`).
    /// Uses the same row parser as the official NLCS tables (`crate::csv`),
    /// which already handles a plain, unquoted `;`-delimited file (the same
    /// format the upstream `WH` object table happens to use).
    pub fn parse(
        contents: &str,
        dwg_path: &Path,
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
            let layer_name = LayerName::parse(&layer_raw)
                .ok()
                .filter(|l| hoofdgroepen.get(&l.hoofdgroep).is_some());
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

    fn rvv_root() -> PathBuf {
        PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/eigen/rvv_borden"
        ))
    }

    fn hoofdgroepen() -> HoofdgroepTable {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/publicatie/5.02_hoofdgroepen.csv"
        );
        HoofdgroepTable::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    fn load() -> EigenSymbolTable {
        let csv = std::fs::read_to_string(rvv_root().join("catalog.csv")).unwrap();
        EigenSymbolTable::parse(&csv, &rvv_root().join("RVV_borden.dwg"), &hoofdgroepen()).unwrap()
    }

    #[test]
    fn catalog_loads_with_the_expected_count() {
        // 617 raw block rows in the source extraction, 602 unique usable
        // ones after excluding 5 non-RVV/outlier blocks (see README.md).
        let table = load();
        assert_eq!(table.len(), 602);
    }

    #[test]
    fn a01_is_findable_and_tagged_with_the_dwg_source() {
        let table = load();
        let hits = table.search("A01");
        assert!(hits.iter().any(|s| s.block_name == "A01"));
        for hit in &hits {
            assert_eq!(hit.dwg_path, rvv_root().join("RVV_borden.dwg"));
            assert!(
                hit.dwg_path.is_file(),
                "the source DWG must really exist on disk"
            );
        }
    }

    #[test]
    fn excluded_outliers_are_really_excluded() {
        let table = load();
        for excluded in [
            "L10+C12",
            "J01-F",
            "SVW-VERKEERSTEKEN_BORD_ZONEBORD BEGIN_A01_060BB15 2-SO",
            "SVW-VERKEERSTEKEN_BORD_ZONEBORD EINDE_A01_060BB15 2-SO",
            "Dimstyle",
        ] {
            assert!(
                table.iter().all(|s| s.block_name != excluded),
                "{excluded} should have been excluded from the catalog"
            );
        }
    }

    #[test]
    fn rvv_layers_do_not_validate_as_nlcs_layer_names() {
        // Documents the real-data surprise in the module doc comment: every
        // real RVV layer currently resolves to layer_name: None, because
        // "WE" (a discipline) gets read as the hoofdgroep by the plain
        // 3-part parser and fails hoofdgroep validation.
        let table = load();
        let none_count = table.iter().filter(|s| s.layer_name.is_none()).count();
        assert_eq!(
            none_count,
            table.len(),
            "expected every RVV entry's layer to fail hoofdgroep validation today"
        );
    }

    #[test]
    fn official_and_eigen_sources_are_distinguishable() {
        assert_ne!(
            SymbolSource::Nlcs,
            SymbolSource::Eigen {
                bron: "RVV-verkeersborden".to_string()
            }
        );
    }
}
