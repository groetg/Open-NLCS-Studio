//! `nlcs-zoek` — command-line inspection tool for the NLCS data (Fase 1).
//!
//! There is no CAD UI yet in Fase 1, so this is how a non-developer checks
//! that `nlcs_core` produces the right layer names and properties, by
//! comparing its output against what they already know from
//! InfraCAD/BricsCAD. See `TESTEN.md` for a walkthrough.

use nlcs_core::layer_name::{LayerName, STATUS_CODES};
use nlcs_core::symbol::candidate_symbols;
use nlcs_core::NlcsDatabase;
use std::path::{Path, PathBuf};

fn usage() -> ! {
    eprintln!(
        "Gebruik:\n\
         \u{20}  nlcs-zoek <zoekterm>                     Zoek objecten waarvan de naam <zoekterm> bevat\n\
         \u{20}  nlcs-zoek --laag <laagnaam>               Leg een laagnaam uit (status/hoofdgroep/object/variant)\n\
         \u{20}  nlcs-zoek --symbolen <zoekterm>           Toon gekoppelde symbool-DWG's voor objecten die <zoekterm> bevatten\n\
         \u{20}  nlcs-zoek --export-lagenlijst <pad.csv>   Exporteer alle lagen met eigenschappen naar een CSV-bestand\n\
         \n\
         Optioneel: --data <pad-naar-data/nlcs> (standaard: data/nlcs vanaf de huidige map, of een bovenliggende map)."
    );
    std::process::exit(2);
}

/// Find `data/nlcs` by walking up from the current directory, so the tool
/// works whether it's run from the repo root or from `tools/nlcs_zoek/`.
fn find_data_root() -> Option<PathBuf> {
    let mut dir = std::env::current_dir().ok()?;
    loop {
        let candidate = dir.join("data/nlcs");
        if candidate.join("tabellen").is_dir() {
            return Some(candidate);
        }
        if !dir.pop() {
            return None;
        }
    }
}

fn load_database(data_override: Option<&str>) -> NlcsDatabase {
    let root = match data_override {
        Some(p) => PathBuf::from(p),
        None => find_data_root().unwrap_or_else(|| {
            eprintln!("Kon data/nlcs niet vinden. Geef het pad op met --data <pad>.");
            std::process::exit(1);
        }),
    };
    NlcsDatabase::load(&root).unwrap_or_else(|e| {
        eprintln!("Kon NLCS-data niet laden uit {}: {e}", root.display());
        std::process::exit(1);
    })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }

    // Pull out an optional "--data <pad>" pair from anywhere in argv.
    let mut args = args;
    let mut data_override = None;
    if let Some(pos) = args.iter().position(|a| a == "--data") {
        if pos + 1 >= args.len() {
            usage();
        }
        data_override = Some(args.remove(pos + 1));
        args.remove(pos);
    }

    match args.first().map(String::as_str) {
        Some("--laag") => {
            let Some(naam) = args.get(1) else { usage() };
            cmd_laag(&load_database(data_override.as_deref()), naam);
        }
        Some("--symbolen") => {
            let Some(zoekterm) = args.get(1) else { usage() };
            cmd_symbolen(&load_database(data_override.as_deref()), zoekterm);
        }
        Some("--export-lagenlijst") => {
            let Some(pad) = args.get(1) else { usage() };
            cmd_export_lagenlijst(&load_database(data_override.as_deref()), Path::new(pad));
        }
        Some(zoekterm) if !zoekterm.starts_with("--") => {
            cmd_zoek(&load_database(data_override.as_deref()), zoekterm);
        }
        _ => usage(),
    }
}

fn cmd_zoek(db: &NlcsDatabase, zoekterm: &str) {
    let hits = db.objecten.search(zoekterm);
    if hits.is_empty() {
        println!("Geen objecten gevonden voor '{zoekterm}'.");
        return;
    }
    println!("{} object(en) gevonden voor '{zoekterm}':\n", hits.len());
    for obj in hits {
        println!(
            "- {} (hoofdgroep {}, id {})",
            obj.omschrijving, obj.hoofdgroep, obj.id
        );
        let variants: Vec<Option<&str>> = if obj.elementen.is_empty() {
            vec![None]
        } else {
            obj.elementen.iter().map(|e| Some(e.as_str())).collect()
        };
        for status in STATUS_CODES {
            let Some(status_entry) = db.statussen.get(status) else {
                continue;
            };
            let Some(props) = obj.eigenschappen.for_status(&status_entry.weergave_als) else {
                continue;
            };
            for variant in &variants {
                let layer = LayerName::build(status, &obj.hoofdgroep, &obj.omschrijving, *variant);
                println!(
                    "    {:<45} kleur={:<4} lijndikte={:<5} lijntype={}",
                    layer.to_layer_string(),
                    props.kleur,
                    props.lijndikte,
                    props.lijntype
                );
            }
        }
        println!();
    }
}

fn cmd_laag(db: &NlcsDatabase, naam: &str) {
    match LayerName::parse(naam) {
        Ok(layer) => {
            println!("'{naam}' is een geldige NLCS-laagnaam:");
            let status_omschrijving = db
                .statussen
                .get(&layer.status)
                .map(|s| s.omschrijving.as_str())
                .unwrap_or("(onbekende status)");
            println!("  status:     {} ({status_omschrijving})", layer.status);
            let hoofdgroep_naam = db
                .hoofdgroepen
                .get(&layer.hoofdgroep)
                .map(|h| h.naam.as_str())
                .unwrap_or("(onbekende hoofdgroep)");
            println!("  hoofdgroep: {} ({hoofdgroep_naam})", layer.hoofdgroep);
            println!("  object:     {}", layer.object);
            match &layer.variant {
                Some(v) => println!("  variant:    {v}"),
                None => println!("  variant:    (geen)"),
            }

            let object = db
                .objecten
                .iter()
                .find(|o| o.hoofdgroep == layer.hoofdgroep && o.omschrijving == layer.object);
            match object {
                Some(obj) => {
                    let status_entry = db.statussen.get(&layer.status);
                    let weergave_als = status_entry.map(|s| s.weergave_als.as_str()).unwrap_or("?");
                    match obj.eigenschappen.for_status(weergave_als) {
                        Some(props) => println!(
                            "  NLCS-conform: ja (verwacht kleur={}, lijndikte={}, lijntype={})",
                            props.kleur, props.lijndikte, props.lijntype
                        ),
                        None => println!(
                            "  NLCS-conform: onbekend (status '{weergave_als}' niet herkend)"
                        ),
                    }
                }
                None => println!(
                    "  Let op: dit object ({} / {}) staat niet in de NLCS-objectentabel.",
                    layer.hoofdgroep, layer.object
                ),
            }
        }
        Err(e) => println!("'{naam}' is GEEN geldige NLCS-laagnaam: {e}"),
    }
}

fn cmd_symbolen(db: &NlcsDatabase, zoekterm: &str) {
    let objects = db.objecten.search(zoekterm);
    if objects.is_empty() {
        println!("Geen objecten gevonden voor '{zoekterm}'.");
        return;
    }
    for obj in objects {
        let symbols = candidate_symbols(&db.symbolen, &obj.hoofdgroep, &obj.omschrijving);
        if symbols.is_empty() {
            continue;
        }
        println!("{} ({}):", obj.omschrijving, obj.hoofdgroep);
        for symbol in symbols {
            let files = db.symbol_index.files_for(&symbol.id);
            if files.is_empty() {
                println!(
                    "  - {} : GEEN bestand gevonden op schijf (alleen in tabel)",
                    symbol.symbool
                );
                continue;
            }
            for file in files {
                let prefix = file.status_prefix.as_deref().unwrap_or("(geen prefix)");
                println!(
                    "  - {} [{prefix}] -> {}",
                    symbol.symbool,
                    file.path.display()
                );
            }
        }
        println!();
    }
}

fn cmd_export_lagenlijst(db: &NlcsDatabase, pad: &Path) {
    let mut out =
        String::from("laagnaam;hoofdgroep;object;status;variant;kleur;lijndikte;lijntype\n");
    for obj in db.objecten.iter() {
        let variants: Vec<Option<&str>> = if obj.elementen.is_empty() {
            vec![None]
        } else {
            obj.elementen.iter().map(|e| Some(e.as_str())).collect()
        };
        for status in STATUS_CODES {
            let Some(status_entry) = db.statussen.get(status) else {
                continue;
            };
            let Some(props) = obj.eigenschappen.for_status(&status_entry.weergave_als) else {
                continue;
            };
            for variant in &variants {
                let layer = LayerName::build(status, &obj.hoofdgroep, &obj.omschrijving, *variant);
                out.push_str(&format!(
                    "{};{};{};{};{};{};{};{}\n",
                    layer.to_layer_string(),
                    obj.hoofdgroep,
                    obj.omschrijving,
                    status,
                    variant.unwrap_or(""),
                    props.kleur,
                    props.lijndikte,
                    props.lijntype
                ));
            }
        }
    }
    if let Some(parent) = pad.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(pad, &out).unwrap_or_else(|e| {
        eprintln!("Kon {} niet schrijven: {e}", pad.display());
        std::process::exit(1);
    });
    let rows = out.lines().count().saturating_sub(1);
    println!("Klaar: {rows} lagen geschreven naar {}", pad.display());
}
