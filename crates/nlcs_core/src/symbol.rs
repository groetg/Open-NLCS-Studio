//! `5.02-sbibliotheken.csv` (symbol libraries, one per hoofdgroep, prefixed
//! `S`: `SRI` = symbols for hoofdgroep `RI`, `SVH` for `VH`, etc.),
//! `5.02-symbolen.csv` (the symbol table), and the real DWG files under
//! `symbolen/autocad/<SBIBLIOTHEEK>/`.
//!
//! **Hard rule (from the opdracht): never guess a block path from an object
//! name alone.** The index built here always requires BOTH a row in
//! `5.02-symbolen.csv` naming the symbol AND a real file found on disk with
//! a matching name — a symbol absent from either source is not indexed.
//!
//! Real-data surprise #1: the `symbolen.csv` "symbool" column (e.g.
//! `"SRI-KOLK_COMBINATIE-SO"`) has **no status prefix**, but on disk the same
//! symbol exists as up to three separate files:
//! `SRI-KOLK_COMBINATIE-SO.dwg` (unprefixed), `B-SRI-KOLK_COMBINATIE-SO.dwg`,
//! and `V-SRI-KOLK_COMBINATIE-SO.dwg`. The index records every status
//! variant found, rather than assuming the unprefixed file is the only one.
//!
//! Real-data surprise #2, more serious — **`candidate_symbols` below rarely
//! finds anything in practice.** Measured against the real RI (riolering)
//! table: only 5 of 1078 objects have even one SRI symbol whose name
//! contains the object's own `omschrijving` as a substring. The symbol
//! table's naming (e.g. `"SRI-KOLK_COMBINATIE-SO"`) and the object table's
//! naming (e.g. `"GWA_KOLK_COMBIKOLK"`) were evidently curated
//! independently and do not share enough text to match this way for most
//! objects. `candidate_symbols` is kept because it *does* work for the
//! minority of objects where the names do align (e.g. "TEKENBLAD"), but
//! **Fase 3's `NLCS_SYMBOOL` cannot rely on it as the primary way to offer
//! symbols for a chosen object** — this needs either the full normative
//! NLCS symbol-report PDF (not read in Fase 0/1, it may define an explicit
//! object↔symbol mapping this parser doesn't have access to yet) or a
//! fallback UI that lets the user browse the whole hoofdgroep's symbol
//! library directly instead of a filtered-by-object list. Flagging this now
//! rather than silently shipping a feature that mostly returns nothing.

use crate::csv;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Sbibliotheek {
    /// e.g. "SRI".
    pub code: String,
    pub omschrijving: String,
}

#[derive(Debug, Clone, Default)]
pub struct SbibliothekenTable {
    by_code: BTreeMap<String, Sbibliotheek>,
}

impl SbibliothekenTable {
    pub fn parse(contents: &str) -> Result<Self, crate::NlcsError> {
        let (header, rows) = csv::parse_document(contents)
            .ok_or_else(|| crate::NlcsError::EmptyDocument("sbibliotheken".into()))?;
        let col = |name: &str| {
            header
                .iter()
                .position(|h| h == name)
                .ok_or_else(|| crate::NlcsError::MissingColumn("sbibliotheken".into(), name.into()))
        };
        let i_code = col("sbibliotheek")?;
        let i_omschrijving = col("omschrijving")?;

        let mut by_code = BTreeMap::new();
        for row in rows {
            let code = row.get(i_code).cloned().unwrap_or_default();
            if code.is_empty() {
                continue;
            }
            by_code.insert(
                code.clone(),
                Sbibliotheek {
                    code,
                    omschrijving: row.get(i_omschrijving).cloned().unwrap_or_default(),
                },
            );
        }
        Ok(Self { by_code })
    }

    pub fn get(&self, code: &str) -> Option<&Sbibliotheek> {
        self.by_code.get(code)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Symbool {
    pub id: String,
    /// Library code, e.g. "SRI".
    pub sbibliotheek: String,
    /// Full symbol name as published, e.g. "SRI-KOLK_COMBINATIE-SO".
    pub symbool: String,
    pub optie: String,
}

#[derive(Debug, Clone, Default)]
pub struct SymbolTable {
    rows: Vec<Symbool>,
}

impl SymbolTable {
    pub fn parse(contents: &str) -> Result<Self, crate::NlcsError> {
        let (header, rows) = csv::parse_document(contents)
            .ok_or_else(|| crate::NlcsError::EmptyDocument("symbolen".into()))?;
        let col = |name: &str| {
            header
                .iter()
                .position(|h| h == name)
                .ok_or_else(|| crate::NlcsError::MissingColumn("symbolen".into(), name.into()))
        };
        let i_id = col("id")?;
        let i_sbibliotheek = col("sbibliotheek")?;
        let i_symbool = col("symbool")?;
        let i_optie = col("optie")?;

        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            let id = row.get(i_id).cloned().unwrap_or_default();
            if id.is_empty() {
                continue;
            }
            out.push(Symbool {
                id,
                sbibliotheek: row.get(i_sbibliotheek).cloned().unwrap_or_default(),
                symbool: row.get(i_symbool).cloned().unwrap_or_default(),
                optie: row.get(i_optie).cloned().unwrap_or_default(),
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

    pub fn iter(&self) -> impl Iterator<Item = &Symbool> {
        self.rows.iter()
    }
}

/// One real DWG file found on disk for a symbol, with the status prefix it
/// was found under, if any.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SymbolFile {
    pub status_prefix: Option<String>,
    pub path: PathBuf,
}

/// Maps a `Symbool` (by id) to the real files found for it on disk.
#[derive(Debug, Clone, Default)]
pub struct SymbolIndex {
    files_by_symbol_id: BTreeMap<String, Vec<SymbolFile>>,
}

impl SymbolIndex {
    /// Build the index by scanning `symbolen_autocad_dir` (normally
    /// `data/nlcs/symbolen/autocad`) for files matching each table row's
    /// `sbibliotheek` subfolder and `symbool` name, with an optional
    /// `N-`/`B-`/`V-`/`T-`/`X-`/`R-` status prefix.
    pub fn build(table: &SymbolTable, symbolen_autocad_dir: &Path) -> std::io::Result<Self> {
        let mut files_by_symbol_id = BTreeMap::new();
        for symbol in table.iter() {
            let dir = symbolen_autocad_dir.join(&symbol.sbibliotheek);
            let mut found = Vec::new();
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                        continue;
                    };
                    if path
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|e| e.eq_ignore_ascii_case("dwg"))
                        != Some(true)
                    {
                        continue;
                    }
                    if stem.eq_ignore_ascii_case(&symbol.symbool) {
                        found.push(SymbolFile {
                            status_prefix: None,
                            path: path.clone(),
                        });
                        continue;
                    }
                    for status in crate::layer_name::STATUS_CODES {
                        let prefixed = format!("{status}-{}", symbol.symbool);
                        if stem.eq_ignore_ascii_case(&prefixed) {
                            found.push(SymbolFile {
                                status_prefix: Some(status.to_string()),
                                path: path.clone(),
                            });
                        }
                    }
                }
            }
            if !found.is_empty() {
                files_by_symbol_id.insert(symbol.id.clone(), found);
            }
        }
        Ok(Self { files_by_symbol_id })
    }

    /// Real files found for one symbol id. Empty means the table names this
    /// symbol but no matching file was ever found on disk.
    pub fn files_for(&self, symbol_id: &str) -> &[SymbolFile] {
        self.files_by_symbol_id
            .get(symbol_id)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn indexed_symbol_count(&self) -> usize {
        self.files_by_symbol_id.len()
    }
}

/// Candidate symbols for an NLCS object: every `Symbool` in the object's
/// hoofdgroep library (`S` + hoofdgroep) whose name contains the object's
/// own `omschrijving`, case-insensitively.
pub fn candidate_symbols<'a>(
    table: &'a SymbolTable,
    hoofdgroep: &str,
    omschrijving: &str,
) -> Vec<&'a Symbool> {
    let library = format!("S{hoofdgroep}");
    let needle = omschrijving.to_lowercase();
    table
        .iter()
        .filter(|s| s.sbibliotheek.eq_ignore_ascii_case(&library))
        .filter(|s| s.symbool.to_lowercase().contains(&needle))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn symbolen_csv() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/publicatie/5.02-symbolen.csv"
        );
        std::fs::read_to_string(path).unwrap()
    }

    fn sbibliotheken_csv() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/publicatie/5.02-sbibliotheken.csv"
        );
        std::fs::read_to_string(path).unwrap()
    }

    fn symbolen_dir() -> PathBuf {
        PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/symbolen/autocad"
        ))
    }

    #[test]
    fn sbibliotheek_sri_maps_to_riolering() {
        let table = SbibliothekenTable::parse(&sbibliotheken_csv()).unwrap();
        assert_eq!(table.get("SRI").unwrap().omschrijving, "RIolering");
    }

    #[test]
    fn kolk_combinatie_resolves_to_three_real_status_variants() {
        let table = SymbolTable::parse(&symbolen_csv()).unwrap();
        let symbol = table
            .iter()
            .find(|s| s.symbool == "SRI-KOLK_COMBINATIE-SO")
            .expect("SRI-KOLK_COMBINATIE-SO must be in 5.02-symbolen.csv");

        let index = SymbolIndex::build(&table, &symbolen_dir()).unwrap();
        let files = index.files_for(&symbol.id);
        assert_eq!(
            files.len(),
            3,
            "expected unprefixed + B- + V- files: {files:?}"
        );
        assert!(files.iter().any(|f| f.status_prefix.is_none()));
        assert!(files
            .iter()
            .any(|f| f.status_prefix.as_deref() == Some("B")));
        assert!(files
            .iter()
            .any(|f| f.status_prefix.as_deref() == Some("V")));
        for f in files {
            assert!(f.path.is_file(), "indexed path must really exist: {f:?}");
        }
    }

    #[test]
    fn candidate_symbols_finds_kolk_combinatie_for_ri_object() {
        let table = SymbolTable::parse(&symbolen_csv()).unwrap();
        let hits = candidate_symbols(&table, "RI", "KOLK_COMBINATIE");
        assert!(hits.iter().any(|s| s.symbool == "SRI-KOLK_COMBINATIE-SO"));
    }

    #[test]
    fn every_indexed_symbol_file_really_exists_on_disk() {
        let table = SymbolTable::parse(&symbolen_csv()).unwrap();
        let index = SymbolIndex::build(&table, &symbolen_dir()).unwrap();
        assert!(index.indexed_symbol_count() > 0);
        for files in index.files_by_symbol_id.values() {
            for f in files {
                assert!(f.path.is_file());
            }
        }
    }
}
