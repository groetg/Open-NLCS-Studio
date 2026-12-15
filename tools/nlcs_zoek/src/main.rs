//! `nlcs-zoek` — command-line inspection tool for the NLCS data (Fase 1).
//!
//! There is no CAD UI yet in Fase 1, so this is how a non-developer checks
//! that `nlcs_core` produces the right layer names and properties, by
//! comparing its output against what they already know from
//! InfraCAD/BricsCAD. See `TESTEN.md` for a walkthrough.

use nlcs_core::layer_name::{LayerName, STATUS_CODES};
use nlcs_core::overrides::{
    effective_properties, EffectiveSource, GlobalOverrideStore, PropertyOverride,
};
use nlcs_core::symbol::candidate_symbols;
use nlcs_core::NlcsDatabase;
use std::path::{Path, PathBuf};

fn usage() -> ! {
    eprintln!(
        "Gebruik:\n\
         \u{20}  nlcs-zoek <zoekterm>                     Zoek objecten waarvan de naam <zoekterm> bevat\n\
         \u{20}  nlcs-zoek --laag <laagnaam>               Leg een laagnaam uit (status/substatus/discipline/hoofdgroep/object/elementcode/schaal)\n\
         \u{20}  nlcs-zoek --symbolen <zoekterm>           Toon gekoppelde symbool-DWG's (NLCS + eigen bibliotheken) voor <zoekterm>\n\
         \u{20}  nlcs-zoek --export-lagenlijst <pad.csv>   Exporteer alle lagen met eigenschappen naar een CSV-bestand\n\
         \n\
         \u{20}  nlcs-zoek --override-set <laagnaam> [--kleur <n>] [--lijndikte <f>] [--lijntype <naam>]\n\
         \u{20}                                            Zet een persoonlijke (globale) afwijking van de NLCS-standaardkleur/-lijndikte/-lijntype\n\
         \u{20}  nlcs-zoek --override-get <laagnaam>       Toon de NLCS-standaard, de eigen afwijking (indien aanwezig) en het resultaat\n\
         \u{20}  nlcs-zoek --override-clear <laagnaam>     Zet een laag terug naar de NLCS-standaard (verwijdert de afwijking)\n\
         \u{20}  nlcs-zoek --override-list                 Toon alle opgeslagen persoonlijke afwijkingen\n\
         \n\
         Optioneel: --data <pad-naar-data/nlcs> (standaard: data/nlcs vanaf de huidige map, of een bovenliggende map).\n\
         Optioneel: --discipline <code> bij <zoekterm> en --export-lagenlijst (standaard: WE — NLCS\n\
         \u{20}  schrijft geen vaste discipline per object/hoofdgroep voor, dit is alleen de laagnaam\n\
         \u{20}  die getoond/geëxporteerd wordt, geen claim over de juiste discipline voor dat object)."
    );
    std::process::exit(2);
}

/// Where the global override store lives: `~/.config/open-nlcs-studio/overrides.json`
/// on Linux/macOS, `%APPDATA%\Open-NLCS-Studio\overrides.json` on Windows. This
/// is the same path the Open CAD Studio plugin needs to read from, so the
/// layout is fixed here deliberately rather than left ad hoc. Renamed with
/// the project in v0.3.0 (was `NLCS-Opentool`/`nlcs-opentool`) — not
/// migrated, since overrides are a lightweight, re-settable preference.
fn override_store_path() -> PathBuf {
    if cfg!(windows) {
        let appdata = std::env::var("APPDATA").unwrap_or_default();
        PathBuf::from(appdata)
            .join("Open-NLCS-Studio")
            .join("overrides.json")
    } else {
        let base = std::env::var("XDG_CONFIG_HOME")
            .unwrap_or_else(|_| format!("{}/.config", std::env::var("HOME").unwrap_or_default()));
        PathBuf::from(base)
            .join("open-nlcs-studio")
            .join("overrides.json")
    }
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

/// Remove `--flag <value>` from argv (wherever it is) and return `<value>`.
fn take_flag_value(args: &mut Vec<String>, flag: &str) -> Option<String> {
    let pos = args.iter().position(|a| a == flag)?;
    if pos + 1 >= args.len() {
        usage();
    }
    let value = args.remove(pos + 1);
    args.remove(pos);
    Some(value)
}

/// Look up an object's NLCS-default properties for the status a layer name carries.
fn nlcs_default_for_layer(
    db: &NlcsDatabase,
    layer: &LayerName,
) -> Option<nlcs_core::properties::Eigenschappen> {
    let obj = db
        .objecten
        .iter()
        .find(|o| o.hoofdgroep == layer.hoofdgroep && o.omschrijving == layer.object)?;
    let weergave_als = &db.statussen.get(&layer.status)?.weergave_als;
    obj.eigenschappen.for_status(weergave_als).cloned()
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

    // Pull out an optional "--discipline <code>" pair — NLCS has no
    // per-object/hoofdgroep discipline mapping (confirmed while resolving
    // the discipline-grammar question, see DEVELOPMENT_CONTEXT.md), so this
    // is purely a display/export choice, defaulting to "WE" (the user's own
    // stated typical practice), not a claim about the "right" discipline
    // for any given object.
    let mut discipline = "WE".to_string();
    if let Some(pos) = args.iter().position(|a| a == "--discipline") {
        if pos + 1 >= args.len() {
            usage();
        }
        discipline = args.remove(pos + 1);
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
            cmd_export_lagenlijst(
                &load_database(data_override.as_deref()),
                Path::new(pad),
                &discipline,
            );
        }
        Some("--override-set") => {
            let Some(laag) = args.get(1).cloned() else {
                usage()
            };
            let kleur = take_flag_value(&mut args, "--kleur").map(|v| {
                v.parse::<u16>().unwrap_or_else(|_| {
                    eprintln!("--kleur moet een geheel getal zijn (ACI-kleurindex), kreeg '{v}'.");
                    std::process::exit(2);
                })
            });
            let lijndikte = take_flag_value(&mut args, "--lijndikte").map(|v| {
                v.parse::<f64>().unwrap_or_else(|_| {
                    eprintln!("--lijndikte moet een getal zijn, kreeg '{v}'.");
                    std::process::exit(2);
                })
            });
            let lijntype = take_flag_value(&mut args, "--lijntype");
            if kleur.is_none() && lijndikte.is_none() && lijntype.is_none() {
                eprintln!("Geef minstens één van --kleur, --lijndikte of --lijntype op.");
                std::process::exit(2);
            }
            cmd_override_set(
                &load_database(data_override.as_deref()),
                &laag,
                kleur,
                lijndikte,
                lijntype,
            );
        }
        Some("--override-get") => {
            let Some(laag) = args.get(1) else { usage() };
            cmd_override_get(&load_database(data_override.as_deref()), laag);
        }
        Some("--override-clear") => {
            let Some(laag) = args.get(1) else { usage() };
            cmd_override_clear(laag);
        }
        Some("--override-list") => {
            cmd_override_list();
        }
        Some(zoekterm) if !zoekterm.starts_with("--") => {
            cmd_zoek(
                &load_database(data_override.as_deref()),
                zoekterm,
                &discipline,
            );
        }
        _ => usage(),
    }
}

fn cmd_zoek(db: &NlcsDatabase, zoekterm: &str, discipline: &str) {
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
                let layer = LayerName::build(
                    status,
                    None,
                    discipline,
                    &obj.hoofdgroep,
                    &obj.omschrijving,
                    *variant,
                    None,
                );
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
            match layer.substatus {
                Some(n) => println!("  substatus:  {n:02}"),
                None => println!("  substatus:  (geen)"),
            }
            let discipline_naam = db
                .disciplines
                .get(&layer.discipline)
                .map(|d| d.verklaring.as_str())
                .unwrap_or("(onbekende discipline)");
            println!("  discipline: {} ({discipline_naam})", layer.discipline);
            let hoofdgroep_naam = db
                .hoofdgroepen
                .get(&layer.hoofdgroep)
                .map(|h| h.naam.as_str())
                .unwrap_or("(onbekende hoofdgroep)");
            println!("  hoofdgroep: {} ({hoofdgroep_naam})", layer.hoofdgroep);
            println!("  object:     {}", layer.object);
            match &layer.element {
                Some(e) => println!("  elementcode: {e}"),
                None => println!("  elementcode: (geen)"),
            }
            match &layer.schaal {
                Some(s) => println!("  schaal:     1:{s}"),
                None => println!("  schaal:     (geen)"),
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
    let mut found_any = false;
    for obj in &objects {
        let symbols = candidate_symbols(&db.symbolen, &obj.hoofdgroep, &obj.omschrijving);
        if symbols.is_empty() {
            continue;
        }
        found_any = true;
        println!(
            "[NLCS-standaard] {} ({}):",
            obj.omschrijving, obj.hoofdgroep
        );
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

    if let Some(eigen) = &db.eigen_rvv {
        let hits = eigen.search(zoekterm);
        if !hits.is_empty() {
            found_any = true;
            println!("[eigen bibliotheek: RVV-verkeersborden]");
            for hit in hits {
                println!(
                    "  - {} (laag in bron: {}) -> {}",
                    hit.block_name,
                    hit.layer_raw,
                    hit.dwg_path.display()
                );
            }
            println!();
        }
    }

    if !found_any {
        println!("Geen symbolen (NLCS of eigen) gevonden voor '{zoekterm}'.");
    }
}

fn cmd_override_set(
    db: &NlcsDatabase,
    laag: &str,
    kleur: Option<u16>,
    lijndikte: Option<f64>,
    lijntype: Option<String>,
) {
    let layer = LayerName::parse(laag).unwrap_or_else(|e| {
        eprintln!("'{laag}' is geen geldige NLCS-laagnaam: {e}");
        std::process::exit(1);
    });
    if nlcs_default_for_layer(db, &layer).is_none() {
        eprintln!(
            "Let op: object '{}' (hoofdgroep {}) staat niet in de NLCS-objectentabel — de afwijking wordt toch opgeslagen.",
            layer.object, layer.hoofdgroep
        );
    }

    let path = override_store_path();
    let mut store = GlobalOverrideStore::load(&path).unwrap_or_else(|e| {
        eprintln!("Kon {} niet lezen: {e}", path.display());
        std::process::exit(1);
    });
    store.set(
        laag,
        PropertyOverride {
            kleur,
            lijndikte,
            lijntype,
        },
    );
    store.save(&path).unwrap_or_else(|e| {
        eprintln!("Kon {} niet opslaan: {e}", path.display());
        std::process::exit(1);
    });
    println!("Afwijking opgeslagen voor '{laag}' in {}.", path.display());
    cmd_override_get(db, laag);
}

fn cmd_override_get(db: &NlcsDatabase, laag: &str) {
    let path = override_store_path();
    let store = GlobalOverrideStore::load(&path).unwrap_or_else(|e| {
        eprintln!("Kon {} niet lezen: {e}", path.display());
        std::process::exit(1);
    });
    let global = store.get(laag);

    let layer = match LayerName::parse(laag) {
        Ok(l) => l,
        Err(e) => {
            println!("'{laag}' is geen geldige NLCS-laagnaam: {e}");
            return;
        }
    };
    let Some(nlcs_default) = nlcs_default_for_layer(db, &layer) else {
        println!("Object '{}' (hoofdgroep {}) staat niet in de NLCS-objectentabel; kan geen standaard tonen.", layer.object, layer.hoofdgroep);
        return;
    };

    println!("NLCS-standaard voor '{laag}':");
    println!(
        "  kleur={}  lijndikte={}  lijntype={}",
        nlcs_default.kleur, nlcs_default.lijndikte, nlcs_default.lijntype
    );
    match global {
        Some(o) => println!(
            "Eigen (globale) afwijking: kleur={:?}  lijndikte={:?}  lijntype={:?}",
            o.kleur, o.lijndikte, o.lijntype
        ),
        None => println!("Eigen (globale) afwijking: (geen)"),
    }

    let effective = effective_properties(&nlcs_default, global, None);
    let bron = |s: EffectiveSource| match s {
        EffectiveSource::NlcsDefault => "NLCS-standaard",
        EffectiveSource::Global => "eigen afwijking (globaal)",
        EffectiveSource::PerDrawing => "eigen afwijking (deze tekening)",
    };
    println!("Resultaat (wat de tekening zou krijgen):");
    println!(
        "  kleur={} ({})",
        effective.kleur.value,
        bron(effective.kleur.source)
    );
    println!(
        "  lijndikte={} ({})",
        effective.lijndikte.value,
        bron(effective.lijndikte.source)
    );
    println!(
        "  lijntype={} ({})",
        effective.lijntype.value,
        bron(effective.lijntype.source)
    );
    if effective.is_overridden() {
        println!("Let op: deze laag wijkt af van de NLCS-standaard (AANGEPAST).");
    }
}

fn cmd_override_clear(laag: &str) {
    let path = override_store_path();
    let mut store = GlobalOverrideStore::load(&path).unwrap_or_else(|e| {
        eprintln!("Kon {} niet lezen: {e}", path.display());
        std::process::exit(1);
    });
    if store.reset_to_default(laag) {
        store.save(&path).unwrap_or_else(|e| {
            eprintln!("Kon {} niet opslaan: {e}", path.display());
            std::process::exit(1);
        });
        println!("Afwijking voor '{laag}' verwijderd — terug naar de NLCS-standaard.");
    } else {
        println!("Er was geen afwijking voor '{laag}' opgeslagen.");
    }
}

fn cmd_override_list() {
    let path = override_store_path();
    let store = GlobalOverrideStore::load(&path).unwrap_or_else(|e| {
        eprintln!("Kon {} niet lezen: {e}", path.display());
        std::process::exit(1);
    });
    if store.is_empty() {
        println!("Geen opgeslagen afwijkingen ({}).", path.display());
        return;
    }
    println!("Opgeslagen afwijkingen ({}):", path.display());
    for (laag, o) in store.iter() {
        println!(
            "  {laag}: kleur={:?} lijndikte={:?} lijntype={:?}",
            o.kleur, o.lijndikte, o.lijntype
        );
    }
}

fn cmd_export_lagenlijst(db: &NlcsDatabase, pad: &Path, discipline: &str) {
    let mut out = String::from(
        "laagnaam;discipline;hoofdgroep;object;status;elementcode;kleur;lijndikte;lijntype\n",
    );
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
                let layer = LayerName::build(
                    status,
                    None,
                    discipline,
                    &obj.hoofdgroep,
                    &obj.omschrijving,
                    *variant,
                    None,
                );
                out.push_str(&format!(
                    "{};{};{};{};{};{};{};{};{}\n",
                    layer.to_layer_string(),
                    discipline,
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
