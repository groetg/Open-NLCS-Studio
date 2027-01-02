//! De bedrijfsmap: objecten, symbolen en laageigenschappen die voor het hele bedrijf gelden.
//!
//! Het is een gewone map, op het netwerk of gesynchroniseerd door SharePoint,
//! OneDrive of Nextcloud. Wie er iets in mag zetten, regelt dat systeem. Elk
//! object en elk symbool is een eigen bestand, zodat twee beheerders niet in
//! hetzelfde bestand schrijven:
//!
//! ```text
//! open-nlcs-bedrijf.json
//! objecten/VH/KANTOPSLUITING_TROTTOIRBAND_130X150_250.json
//! symbolen/AL/AANKLEDING/SAL-AANKLEDING_AUTO3_VOORAANZICHT-D.dwg
//! lagen/N-WE-VH-KANTOPSLUITING_TROTTOIRBAND-G.json
//! ```
//!
//! De plugin leest altijd uit een kopie op de computer zelf. Is de map even niet
//! bereikbaar, dan blijft die kopie gelden.

use nlcs_core::eigen_object::EigenObject;
use nlcs_core::properties::Vulkleur;
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Zonder dit bestand telt een map niet als bedrijfsmap. Een netwerkmap die niet
/// gekoppeld is, is vaak een lege map; zonder deze controle zou de kopie dan
/// leeggemaakt worden.
const KENMERK: &str = "open-nlcs-bedrijf.json";
const SOORTEN: [(&str, &str); 5] = [
    ("objecten", "json"),
    ("symbolen", "dwg"),
    ("lagen", "json"),
    ("ondergrond", "json"),
    ("legenda", "json"),
];

/// Hoe een laag er bij het bedrijf uitziet.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Laagafspraak {
    /// Bij een `-V`-laag is dit de vulkleur.
    pub kleur: Vulkleur,
    pub lijndikte: f64,
    pub lijntype: String,
    /// De gebruiker mag niet afwijken.
    pub vast: bool,
}

pub fn symbolen(map: &Path) -> PathBuf {
    map.join("symbolen")
}

/// Het pad uit een instelling. `~` en `%NAAM%` mogen, want een gesynchroniseerde
/// map staat bij elke gebruiker ergens anders.
pub fn pad_uit_tekst(tekst: &str) -> Option<PathBuf> {
    let tekst = tekst.lines().map(str::trim).find(|r| !r.is_empty())?;
    let tekst = tekst.trim_matches('"');
    let thuis = || std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE"));
    if let (Some(rest), Ok(thuis)) = (tekst.strip_prefix('~'), thuis()) {
        return Some(PathBuf::from(format!("{thuis}{rest}")));
    }
    let mut uit = String::new();
    let mut rest = tekst;
    while let Some((voor, na)) = rest.split_once('%') {
        uit.push_str(voor);
        let waarde = na
            .split_once('%')
            .and_then(|(naam, na)| Some((std::env::var(naam).ok()?, na)));
        match waarde {
            Some((waarde, na)) => {
                uit.push_str(&waarde);
                rest = na;
            }
            None => {
                uit.push('%');
                rest = na;
            }
        }
    }
    uit.push_str(rest);
    Some(PathBuf::from(uit))
}

pub fn is_ingericht(map: &Path) -> bool {
    map.join(KENMERK).is_file()
}

/// Maakt van een bestaande map een bedrijfsmap. Wat er al staat blijft staan.
pub fn richt_in(map: &Path) -> Result<(), String> {
    if !map.is_dir() {
        return Err("deze map bestaat niet.".to_string());
    }
    let fout = |e: std::io::Error| format!("de map kon niet worden ingericht: {e}.");
    for (soort, _) in SOORTEN {
        fs::create_dir_all(map.join(soort)).map_err(fout)?;
    }
    if !is_ingericht(map) {
        fs::write(map.join(KENMERK), "{\n  \"versie\": 1\n}\n").map_err(fout)?;
    }
    Ok(())
}

/// Mag deze gebruiker de map wijzigen? Het kenmerk openen om te schrijven
/// verandert niets, dus er valt ook niets te synchroniseren.
pub fn mag_beheren(map: &Path) -> bool {
    fs::OpenOptions::new()
        .write(true)
        .open(map.join(KENMERK))
        .is_ok()
}

/// Alle bestanden van een soort onder `map`, met hun pad vanaf `map`.
fn bestanden(map: &Path, uitgang: &str) -> std::io::Result<Vec<PathBuf>> {
    fn loop_door(
        map: &Path,
        pad: &Path,
        uitgang: &str,
        uit: &mut Vec<PathBuf>,
    ) -> std::io::Result<()> {
        for item in fs::read_dir(map.join(pad))? {
            let item = item?;
            let naam = item.file_name();
            if naam.to_string_lossy().starts_with(['.', '~']) {
                continue;
            }
            let pad = pad.join(&naam);
            let soort = item.file_type()?;
            if soort.is_dir() {
                loop_door(map, &pad, uitgang, uit)?;
            } else if soort.is_file()
                && pad
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case(uitgang))
            {
                uit.push(pad);
            }
        }
        Ok(())
    }
    let mut uit = Vec::new();
    match loop_door(map, Path::new(""), uitgang, &mut uit) {
        Err(e) if e.kind() == ErrorKind::NotFound && !map.exists() => Ok(Vec::new()),
        Err(e) => Err(e),
        Ok(()) => {
            uit.sort();
            Ok(uit)
        }
    }
}

fn is_gelijk(bron: &Path, kopie: &Path) -> bool {
    let kenmerken = |pad: &Path| {
        let meta = fs::metadata(pad).ok()?;
        Some((meta.len(), meta.modified().ok()?))
    };
    kenmerken(bron).is_some_and(|k| kenmerken(kopie) == Some(k))
}

fn kopieer(bron: &Path, doel: &Path) -> std::io::Result<()> {
    if let Some(map) = doel.parent() {
        fs::create_dir_all(map)?;
    }
    // Eerst naast het doel, zodat er nooit een half bestand staat.
    let tijdelijk = doel.with_extension("tijdelijk");
    fs::write(&tijdelijk, fs::read(bron)?)?;
    let tijd = fs::metadata(bron)?.modified()?;
    fs::OpenOptions::new()
        .write(true)
        .open(&tijdelijk)?
        .set_modified(tijd)?;
    fs::rename(&tijdelijk, doel)
}

/// Maakt `kopie` gelijk aan `map`; `true` als er iets veranderd is. Lukt het
/// lezen van de map niet helemaal, dan verdwijnt er niets uit de kopie.
pub fn werk_kopie_bij(map: &Path, kopie: &Path) -> Result<bool, String> {
    static BEZIG: Mutex<()> = Mutex::new(());
    let _bezig = BEZIG.lock().unwrap_or_else(|e| e.into_inner());
    if !is_ingericht(map) {
        return Err(format!(
            "{} is niet bereikbaar of geen bedrijfsmap",
            map.display()
        ));
    }
    let fout = |e: std::io::Error| format!("{}: {e}", map.display());
    let mut veranderd = false;
    let mut mislukt = Vec::new();
    for (soort, uitgang) in SOORTEN {
        let (van, naar) = (map.join(soort), kopie.join(soort));
        let nieuw = bestanden(&van, uitgang).map_err(fout)?;
        let oud = bestanden(&naar, uitgang).map_err(fout)?;
        for pad in &nieuw {
            if is_gelijk(&van.join(pad), &naar.join(pad)) {
                continue;
            }
            match kopieer(&van.join(pad), &naar.join(pad)) {
                Ok(()) => veranderd = true,
                Err(e) => mislukt.push(format!("{}: {e}", pad.display())),
            }
        }
        for pad in oud.iter().filter(|pad| !nieuw.contains(pad)) {
            fs::remove_file(naar.join(pad)).map_err(fout)?;
            veranderd = true;
        }
    }
    if let Some(eerste) = mislukt.first() {
        // Wat wel lukte is al bruikbaar; de volgende keer komt de rest.
        if !veranderd {
            return Err(format!(
                "{} bestand(en) niet te lezen, zoals {eerste}",
                mislukt.len()
            ));
        }
    }
    Ok(veranderd)
}

/// De objecten in een bedrijfsmap of de kopie daarvan, met hun bestand. Een
/// conflictkopie van een synchronisatieprogramma telt niet dubbel; een
/// onleesbaar bestand wordt overgeslagen.
fn objectbestanden(map: &Path) -> Vec<(PathBuf, EigenObject)> {
    let map = map.join("objecten");
    bestanden(&map, "json")
        .unwrap_or_default()
        .into_iter()
        .filter_map(|pad| {
            let pad = map.join(pad);
            let object = serde_json::from_str(&fs::read_to_string(&pad).ok()?).ok()?;
            Some((pad, object))
        })
        .collect()
}

pub fn objecten(map: &Path) -> Vec<EigenObject> {
    let uniek: BTreeMap<String, EigenObject> = objectbestanden(map)
        .into_iter()
        .map(|(_, object)| (object.id(), object))
        .collect();
    uniek.into_values().collect()
}

pub fn aantal_symbolen(map: &Path) -> usize {
    bestanden(&symbolen(map), "dwg").map_or(0, |lijst| lijst.len())
}

pub fn bewaar_object(map: &Path, object: &EigenObject) -> Result<(), String> {
    let fout = |e: std::io::Error| format!("de bedrijfsmap kon niet worden bijgewerkt: {e}.");
    let map = map.join("objecten").join(&object.hoofdgroep);
    fs::create_dir_all(&map).map_err(fout)?;
    let json = serde_json::to_string_pretty(object).map_err(|e| e.to_string())?;
    fs::write(map.join(format!("{}.json", object.object)), json).map_err(fout)
}

pub fn verwijder_objecten(map: &Path, weg: impl Fn(&EigenObject) -> bool) -> Result<(), String> {
    for (pad, _) in objectbestanden(map).iter().filter(|(_, o)| weg(o)) {
        fs::remove_file(pad)
            .map_err(|e| format!("de bedrijfsmap kon niet worden bijgewerkt: {e}."))?;
    }
    Ok(())
}

fn laagbestand(map: &Path, laag: &str) -> PathBuf {
    map.join("lagen").join(format!("{}.json", nlcs_core::layer_name::zonder_schaal(laag)))
}

/// De afspraak over een laag; een onleesbaar bestand telt niet.
pub fn laagafspraak(map: &Path, laag: &str) -> Option<Laagafspraak> {
    serde_json::from_str(&fs::read_to_string(laagbestand(map, laag)).ok()?).ok()
}

pub fn aantal_lagen(map: &Path) -> usize {
    bestanden(&map.join("lagen"), "json").map_or(0, |lijst| lijst.len())
}

/// Zet de afspraak over een laag in de bedrijfsmap; `None` haalt hem weg.
pub fn bewaar_laagafspraak(
    map: &Path,
    laag: &str,
    afspraak: Option<&Laagafspraak>,
) -> Result<(), String> {
    let pad = laagbestand(map, laag);
    let uitkomst = match afspraak {
        Some(afspraak) => {
            let json = serde_json::to_string_pretty(afspraak).map_err(|e| e.to_string())?;
            fs::create_dir_all(map.join("lagen")).and_then(|()| fs::write(pad, json))
        }
        None => match fs::remove_file(pad) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            uitkomst => uitkomst,
        },
    };
    uitkomst.map_err(|e| format!("de bedrijfsmap kon niet worden bijgewerkt: {e}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proefmap(naam: &str) -> PathBuf {
        let map =
            std::env::temp_dir().join(format!("open-nlcs-bedrijf-{naam}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&map);
        fs::create_dir_all(map.join("server")).unwrap();
        map
    }

    fn object(naam: &str) -> EigenObject {
        EigenObject {
            hoofdgroep: "VH".to_string(),
            object: naam.to_string(),
            eigenschappen: None,
        }
    }

    #[test]
    fn kopie_volgt_de_map() {
        let proef = proefmap("volgt");
        let (map, kopie) = (proef.join("server"), proef.join("kopie"));
        assert!(werk_kopie_bij(&map, &kopie).is_err());
        richt_in(&map).unwrap();
        assert_eq!(werk_kopie_bij(&map, &kopie), Ok(false));

        bewaar_object(&map, &object("A_1")).unwrap();
        bewaar_object(&map, &object("A_1_2")).unwrap();
        let symbool = symbolen(&map).join("VH/A/SVH-A.dwg");
        fs::create_dir_all(symbool.parent().unwrap()).unwrap();
        fs::write(&symbool, b"een").unwrap();
        fs::write(symbolen(&map).join("lijst.txt"), b"x").unwrap();
        assert_eq!(werk_kopie_bij(&map, &kopie), Ok(true));
        assert_eq!(werk_kopie_bij(&map, &kopie), Ok(false));
        assert_eq!(objecten(&kopie), [object("A_1"), object("A_1_2")]);
        assert_eq!(aantal_symbolen(&kopie), 1);

        fs::write(&symbool, b"gewijzigd").unwrap();
        assert_eq!(werk_kopie_bij(&map, &kopie), Ok(true));
        assert_eq!(
            fs::read(symbolen(&kopie).join("VH/A/SVH-A.dwg")).unwrap(),
            b"gewijzigd"
        );

        verwijder_objecten(&map, |o| o.object == "A_1").unwrap();
        assert_eq!(werk_kopie_bij(&map, &kopie), Ok(true));
        assert_eq!(objecten(&kopie), [object("A_1_2")]);
        let _ = fs::remove_dir_all(&proef);
    }

    /// Een netwerkmap die niet gekoppeld is, is er niet of is leeg.
    #[test]
    fn kopie_blijft_als_de_map_wegvalt() {
        let proef = proefmap("weg");
        let (map, kopie) = (proef.join("server"), proef.join("kopie"));
        richt_in(&map).unwrap();
        bewaar_object(&map, &object("A_1")).unwrap();
        werk_kopie_bij(&map, &kopie).unwrap();
        fs::remove_dir_all(&map).unwrap();
        assert!(werk_kopie_bij(&map, &kopie).is_err());
        fs::create_dir_all(&map).unwrap();
        assert!(werk_kopie_bij(&map, &kopie).is_err());
        assert_eq!(objecten(&kopie), [object("A_1")]);
        let _ = fs::remove_dir_all(&proef);
    }

    #[test]
    fn conflictkopie_telt_niet_dubbel() {
        let proef = proefmap("conflict");
        let map = proef.join("server");
        richt_in(&map).unwrap();
        bewaar_object(&map, &object("A_1")).unwrap();
        let bestand = map.join("objecten/VH/A_1.json");
        fs::copy(&bestand, map.join("objecten/VH/A_1 (conflict).json")).unwrap();
        fs::write(map.join("objecten/VH/stuk.json"), "{").unwrap();
        assert_eq!(objecten(&map), [object("A_1")]);
        verwijder_objecten(&map, |_| true).unwrap();
        assert!(objecten(&map).is_empty());
        let _ = fs::remove_dir_all(&proef);
    }

    #[test]
    fn pad_met_thuismap_en_omgevingsvariabele() {
        assert_eq!(pad_uit_tekst(" \n"), None);
        assert_eq!(
            pad_uit_tekst("\n \"/srv/NLCS bedrijf\"\n"),
            Some(PathBuf::from("/srv/NLCS bedrijf"))
        );
        let thuis = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .unwrap();
        assert_eq!(
            pad_uit_tekst("~/NLCS"),
            Some(PathBuf::from(format!("{thuis}/NLCS")))
        );
        let pad = std::env::var("PATH").unwrap();
        assert_eq!(
            pad_uit_tekst("%PATH%/a%b%GEEN_NAAM%"),
            Some(PathBuf::from(format!("{pad}/a%b%GEEN_NAAM%")))
        );
    }
}
