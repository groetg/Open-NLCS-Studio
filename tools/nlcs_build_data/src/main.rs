//! Reads an NLCS data directory and writes a compact JSON snapshot.
//!
//! Usage: `nlcs-build-data <nlcs-root> <output.json>`
//!
//! This is groundwork for Fase 2+: the OCS plugin will eventually load this
//! snapshot instead of re-parsing ~3700 object rows and ~3500 symbol
//! filenames from CSV/disk on every launch. For Fase 1 it also doubles as a
//! "does the whole database load without errors" smoke test runnable without
//! `cargo test`.

use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize)]
struct Snapshot<'a> {
    statussen: Vec<&'a nlcs_core::status::Status>,
    disciplines: Vec<&'a nlcs_core::discipline::Discipline>,
    hoofdgroepen: Vec<&'a nlcs_core::discipline::Hoofdgroep>,
    objecten: Vec<&'a nlcs_core::object::NlcsObject>,
    symbolen: Vec<&'a nlcs_core::symbol::Symbool>,
    arceringen: Vec<&'a nlcs_core::hatch::Arcering>,
}

fn main() {
    let mut args = std::env::args().skip(1);
    let nlcs_root = match args.next() {
        Some(p) => PathBuf::from(p),
        None => {
            eprintln!("Gebruik: nlcs-build-data <pad-naar-data/nlcs> <output.json>");
            std::process::exit(2);
        }
    };
    let output = match args.next() {
        Some(p) => PathBuf::from(p),
        None => {
            eprintln!("Gebruik: nlcs-build-data <pad-naar-data/nlcs> <output.json>");
            std::process::exit(2);
        }
    };

    let db = match nlcs_core::NlcsDatabase::load(&nlcs_root) {
        Ok(db) => db,
        Err(e) => {
            eprintln!("Kon NLCS-data niet laden uit {}: {e}", nlcs_root.display());
            std::process::exit(1);
        }
    };

    let snapshot = Snapshot {
        statussen: db.statussen.iter().collect(),
        disciplines: db.disciplines.iter().collect(),
        hoofdgroepen: db.hoofdgroepen.iter().collect(),
        objecten: db.objecten.iter().collect(),
        symbolen: db.symbolen.iter().collect(),
        arceringen: db.arceringen.iter().collect(),
    };

    let json = serde_json::to_string_pretty(&snapshot).expect("snapshot must serialize");
    if let Some(parent) = output.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(&output, json).unwrap_or_else(|e| {
        eprintln!("Kon {} niet schrijven: {e}", output.display());
        std::process::exit(1);
    });

    println!(
        "Klaar: {} statussen, {} hoofdgroepen, {} objecten, {} symbolen, {} arceringen -> {}",
        db.statussen.len(),
        db.hoofdgroepen.len(),
        db.objecten.len(),
        db.symbolen.len(),
        db.arceringen.len(),
        output.display()
    );
}
