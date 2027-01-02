//! Legenda (verklaring) van een stuk situatie. De gebruiker selecteert objecten;
//! elke soort komt een keer in de legenda, met een voorbeeld en een omschrijving.
//!
//! Lijnen worden een stukje lijn, arceringen een vakje en symbolen staan los.
//! Tussen de teksten zit een vaste afstand; wat daar niet in past, komt onderaan.
//! Hoe het eruitziet staat in `legendastijl.rs`.
//! De maten komen uit de legenda die de gebruiker als voorbeeld gaf (2026-12-30).

use super::*;
use acadrust::entities::{Hatch, HatchPattern, Text};
use acadrust::types::Vector2;
use legendastijl::Legendastijl;
use std::collections::BTreeMap;
use tekening::{randpad, tekstbreedte, Tekening};

pub(super) const CMD_LEGENDA: &str = "NLCS_LEGENDA";
/// Drie regels: een lijn, een vakje en een symbool, met tekst ernaast.
pub(super) const ICOON_LEGENDA: &str = r##"<path d="M4 6H10M4 10H10V14H4Z"/><circle cx="7" cy="18.4" r="1.8"/><path stroke="#fefefe" stroke-width="1.3" d="M13 6H20M13 12H20M13 18.4H20"/>"##;

/// Ruimte tussen grote voorbeelden onder elkaar.
const TUSSEN: f64 = 2.0;
/// Wat er tussen twee regels op de vaste afstand minstens vrij blijft. Een put
/// met zijn nummer is al gauw 6,7 mm hoog en past dan nog.
const MARGE: f64 = 0.5;

/// Staat altijd bovenaan, ook als de ondergrond niet geselecteerd is.
const BESTAAND: &str = "bestaande situatie";
/// De laag daarvoor, als de tekening zelf geen ondergrond heeft.
const LAAG_BESTAAND: &str = "B-WE-OG-TOPOGRAFIE-G";
/// Donkergrijs. De NLCS zelf geeft wit; een andere laagkleur mag.
const GRIJS: u8 = 8;
const LAAG_VAK: &str = "X-XX-AL-LEGENDA-GD";

pub(super) fn tekstlaag(hoogte: &str) -> String {
    format!("X-XX-AL-LEGENDA-{hoogte}")
}

fn verband_kort(naam: &str) -> String {
    match naam {
        "KEPER" => "kv".into(),
        "HALFST" => "hv".into(),
        "ELLEBOOG" | "ELLEB" => "ev".into(),
        anders => anders.to_lowercase().replace('_', " "),
    }
}

/// Omschrijving van een verharding uit de naam van de NLCS-arcering: van
/// `AVH-BSS_KEIFORMAAT_KEPER` "bss, kf, kv", van `AVH-TEGEL_300X300_HALFST`
/// "btt 300x300". Bij tegels hoort nog de dikte.
pub(super) fn stenen(patroon: &str) -> Option<String> {
    let naam = zonder_nieuw(patroon).strip_prefix("AVH-")?;
    let naam = naam.strip_suffix("-SO").unwrap_or(naam);
    if let Some(tegel) = naam.strip_prefix("TEGEL_") {
        let maat = tegel.split('_').next()?;
        return maat
            .contains('X')
            .then(|| format!("btt {}", maat.replace('X', "x")));
    }
    let mut delen = naam.splitn(3, '_');
    let steen = match delen.next()? {
        "BSS" => "bss",
        "SBS" => "sbs",
        _ => return None,
    };
    let formaat = match delen.next()? {
        "KEIFORMAAT" => "kf",
        "DIKFORMAAT" => "df",
        "WAALFORMAAT" => "wf",
        "LINGEFORMAAT" => "lf",
        _ => return None,
    };
    Some(format!(
        "{steen}, {formaat}, {}",
        verband_kort(delen.next()?)
    ))
}

/// Een band uit de naam van zijn object.
#[derive(Debug, PartialEq)]
pub(super) struct Band {
    /// Voluit, zoals in een legenda: "trottoirband 130/150x250".
    pub naam: String,
    /// Met de afkorting: "tb 130/150x250".
    pub kort: String,
    /// In meters.
    pub breedte: f64,
    pub hoogte: f64,
}

/// `KANTOPSLUITING_TROTTOIRBAND_130X150` is 130/150x250,
/// `KANTOPSLUITING_OPSLUITBAND_100X200` is 100x200. Een trottoirband heeft
/// boven en onder een andere breedte; zonder derde maat is hij 250 hoog.
pub(super) fn band(object: &str) -> Option<Band> {
    let mut delen = object.strip_prefix("KANTOPSLUITING_")?.split('_');
    let soort = delen.next()?.to_lowercase();
    let maat = delen.next()?;
    let derde = delen.next().filter(|d| d.parse::<f64>().is_ok());
    let (a, b) = maat.split_once('X')?;
    let (a_m, b_m) = (
        a.parse::<f64>().ok()? / 1000.0,
        b.parse::<f64>().ok()? / 1000.0,
    );
    let (maat, breedte, hoogte) = if soort == "trottoirband" || derde.is_some() {
        let hoog = derde.unwrap_or("250");
        (
            format!("{a}/{b}x{hoog}"),
            b_m,
            hoog.parse::<f64>().ok()? / 1000.0,
        )
    } else {
        (format!("{a}x{b}"), a_m, b_m)
    };
    let kort = match soort.as_str() {
        "trottoirband" => "tb",
        "opsluitband" => "ob",
        anders => anders,
    };
    Some(Band {
        kort: format!("{kort} {maat}"),
        naam: format!("{soort} {maat}"),
        breedte,
        hoogte,
    })
}

/// Een regel zonder verschillen in spelling: kleine letters, geen komma's.
fn gelijk_gemaakt(regel: &str) -> String {
    let regel = regel
        .to_lowercase()
        .replace(',', " ")
        .replace("trottoirband", "tb")
        .replace("opsluitband", "ob");
    regel.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Uit "mm beton kleur grijs -d = kleur donkergrijs" alleen "grijs": wat voor het
/// woord kleur staat is materiaal, en wat na een streepje komt een toelichting.
fn alleen_kleur(rest: &str) -> Option<String> {
    let na = ["kleur:", "kleur "]
        .iter()
        .filter_map(|woord| rest.split_once(woord))
        .min_by_key(|(voor, _)| voor.len());
    let mut kleur = na.map_or(rest, |(_, na)| na).trim();
    for ervoor in ["mm ", "beton ", "hv ", "kv ", "ev "] {
        kleur = kleur.strip_prefix(ervoor).unwrap_or(kleur);
    }
    for erna in [" -", " ="] {
        kleur = kleur.split_once(erna).map_or(kleur, |(voor, _)| voor);
    }
    let kleur = kleur.trim();
    (!kleur.is_empty() && !kleur.contains("###")).then(|| kleur.to_string())
}

/// De kleur bij deze omschrijving in de legenda, bijvoorbeeld "rood/bruin".
pub(super) fn kleur_uit(legenda: &[String], omschrijving: &str) -> Option<String> {
    let zoek = gelijk_gemaakt(omschrijving);
    legenda.iter().find_map(|regel| {
        let regel = gelijk_gemaakt(regel);
        alleen_kleur(regel.strip_prefix(&zoek)?.strip_prefix(' ')?)
    })
}

/// De dikte (mm) en de kleur van een tegel "btt 300x300" in de legenda, waar hij
/// bijvoorbeeld "btt 300x300x50, kleur: grijs" heet.
pub(super) fn tegel_uit(legenda: &[String], omschrijving: &str) -> Option<(u32, Option<String>)> {
    let zoek = gelijk_gemaakt(omschrijving);
    legenda.iter().find_map(|regel| {
        let regel = gelijk_gemaakt(regel).replacen("btt ", "btt", 1);
        let rest = regel
            .strip_prefix(&zoek.replacen("btt ", "btt", 1))?
            .strip_prefix('x')?;
        let (dikte, kleur) = rest.split_once(' ').unwrap_or((rest, ""));
        Some((dikte.parse().ok()?, alleen_kleur(kleur)))
    })
}

/// Waar de kleuren vandaan komen: de legenda in de tekening, en daarna de vaste
/// kleuren uit de stijl.
pub(super) fn lees_legenda(
    doc: &ocs_plugin_api::host::Document,
    stijl: &Legendastijl,
) -> Vec<String> {
    let mut regels = legenda_in_tekening(doc, stijl);
    regels.extend(stijl.kleurregels());
    regels
}

/// De regels van een legenda die al in de tekening staat.
pub(super) fn legenda_in_tekening(
    doc: &ocs_plugin_api::host::Document,
    stijl: &Legendastijl,
) -> Vec<String> {
    doc.entities()
        .filter(|e| e.common().layer.to_uppercase().contains("LEGENDA"))
        .filter_map(|e| match e {
            EntityType::Text(t) => Some(t.value.clone()),
            EntityType::MText(t) => Some(t.value.replace("\\P", " ")),
            _ => None,
        })
        .map(|regel| stijl.herken(&regel))
        .collect()
}

/// `OPENVERHARDING_BETONTEGEL` wordt "openverharding betontegel".
fn gewoon(naam: &str) -> String {
    naam.replace('_', " ").trim().to_lowercase()
}

/// Als [`gewoon`], met de afkortingen van kabels en leidingen voluit:
/// "et ls hulpstuk mof" wordt "laagspanning hulpstuk mof".
fn voluit(naam: &str) -> String {
    const WOORDEN: [(&str, &str); 12] = [
        ("overig onbekend", "onbekend punt"),
        ("overig", "overige kabels en leidingen"),
        ("et ls", "laagspanning"),
        ("et ms", "middenspanning"),
        ("et hs", "hoogspanning"),
        ("et zhs", "zeer hoge spanning"),
        ("et hulp", "elektra"),
        ("et", "elektra"),
        ("gas ld", "gas lage druk"),
        ("gas hd", "gas hoge druk"),
        ("data cai", "data coax"),
        ("data hulp", "data"),
    ];
    let naam = gewoon(naam);
    for (kort, lang) in WOORDEN {
        if let Some(rest) = naam.strip_prefix(kort) {
            if rest.is_empty() || rest.starts_with(' ') {
                return format!("{lang}{rest}").trim().to_string();
            }
        }
    }
    naam
}

/// Wat anders heet dan in de NLCS, ook als er nog een nummer achter staat.
const HEET: [(&str, &str); 14] = [
    ("hulp inlaat", "inlaat"),
    ("hulp ontstop", "ontstoppingsstuk"),
    ("hulp ontstoppingsstuk", "ontstoppingsstuk"),
    ("kolk straat", STRAATKOLK),
    ("hwa kolk straatkolk", STRAATKOLK),
    ("kolk trottoir", TROTTOIRKOLK),
    ("hwa kolk trottoirkolk", TROTTOIRKOLK),
    ("ophoogtebrengenput", "op hoogte brengen putrand met deksel"),
    ("weg lichtmast", "lichtmast"),
    ("meubilair lichtmast", "lichtmast"),
    ("meubilair paal lichtmast", "lichtmast"),
    ("meubilair wegmeubilair lichtmast", "lichtmast"),
    ("vuilwaterriool", "DWA riool"),
    ("hemelwaterriool", "HWA riool"),
];
const STRAATKOLK: &str = "straatkolk, type ###";
const TROTTOIRKOLK: &str = "trottoirkolk, type ###";

/// Overal dezelfde schrijfwijze: `PVC %%c125`, altijd met hoofdletters en zonder
/// mm, en DWA en HWA zoals in de NLCS (niet VWA en RWA).
pub(super) fn netjes(tekst: &str) -> String {
    // "(vervalt)" en de namen van netbeheerders blijven zoals ze zijn.
    let (kern, rest) = match tekst.find(" (") {
        Some(plek) => tekst.split_at(plek),
        None => (tekst, ""),
    };
    let klein = kern.to_lowercase();
    let mut kern = kern.to_string();
    for (van, naar) in HEET {
        let Some(erna) = klein.strip_prefix(van) else {
            continue;
        };
        let maat = erna.trim().trim_end_matches("mm");
        if maat.chars().all(|c| c.is_ascii_digit()) {
            kern = naar.to_string();
        } else if naar.ends_with("riool") && erna.starts_with(' ') {
            kern = format!("{naar}{}", &kern[van.len()..]);
        }
    }
    let maat_van = |woord: &str| -> Option<String> {
        let woord = woord.to_lowercase();
        let kaal = woord
            .trim_start_matches("%%c")
            .trim_start_matches(['\u{f8}', '\u{2205}', '\u{2300}']);
        let getal = kaal.strip_suffix("mm").unwrap_or(kaal);
        let goed = !getal.is_empty() && getal.chars().all(|c| c.is_ascii_digit());
        goed.then(|| getal.to_string())
    };
    let is_leiding = ["riool", "leiding", "aansluiting", "drain"]
        .iter()
        .any(|woord| klein.contains(woord));
    let mut uit: Vec<String> = Vec::new();
    let mut woorden = kern.split_whitespace().peekable();
    while let Some(woord) = woorden.next() {
        let kaal = woord.trim_end_matches(',').to_lowercase();
        let komma = if woord.ends_with(',') { "," } else { "" };
        let afkorting = match kaal.as_str() {
            "dwa" | "vwa" => "DWA",
            "hwa" | "rwa" => "HWA",
            "gwa" => "GWA",
            "itr" => "ITR",
            _ => "",
        };
        if !afkorting.is_empty() {
            uit.push(format!("{afkorting}{komma}"));
            continue;
        }
        let kunststof = matches!(
            kaal.as_str(),
            "pvc" | "pe" | "pp" | "hdpe" | "ldpe" | "gvk" | "grp" | "abs"
        );
        let buis = is_leiding && matches!(kaal.as_str(), "beton" | "gres" | "gietijzer" | "staal");
        if kunststof || buis {
            let maat = woorden.peek().and_then(|volgende| maat_van(volgende));
            let naam = if kunststof { kaal.to_uppercase() } else { kaal };
            let Some(maat) = maat.filter(|_| komma.is_empty()) else {
                uit.push(format!("{naam}{komma}"));
                continue;
            };
            woorden.next();
            if let Some(vorige) = uit.last_mut().filter(|vorige| !vorige.ends_with(',')) {
                vorige.push(',');
            }
            uit.push(format!("{naam} %%c{maat}"));
            continue;
        }
        // Maten van materiaal zijn altijd in mm: 600x200mm wordt 600x200.
        let zonder = woord.strip_suffix("mm").filter(|getal| {
            getal.starts_with(|c: char| c.is_ascii_digit())
                && getal.chars().all(|c| c.is_ascii_digit() || c == 'x')
        });
        uit.push(zonder.unwrap_or(woord).to_string());
    }
    format!("{}{rest}", uit.join(" "))
}

/// Het type dat de gebruiker bij deze kolk in de legenda heeft ingevuld.
fn type_uit(legenda: &[String], tekst: &str, bestaand: bool) -> Option<String> {
    let begin = tekst.strip_suffix("###")?;
    let gevonden: Vec<(&str, bool)> = legenda
        .iter()
        .filter(|regel| regel.to_lowercase().starts_with(&begin.to_lowercase()))
        .filter_map(|regel| regel.get(begin.len()..))
        .map(|rest| match rest.strip_suffix(" (bestaand)") {
            Some(rest) => (rest.trim(), true),
            None => (rest.trim(), false),
        })
        .collect();
    // Staan nieuw en bestaand er allebei, dan elk zijn eigen type.
    let eigen = gevonden.iter().find(|(_, al)| *al == bestaand);
    let (soort, _) = eigen.or(gevonden.first())?;
    (!soort.is_empty() && !soort.contains("###")).then(|| format!("{begin}{soort}"))
}

/// Een bestaand object krijgt niets erachter; zie [`samengevoegd`].
fn met_status(tekst: String, status: &str) -> String {
    match status {
        "V" => format!("{tekst} (vervalt)"),
        "T" => format!("{tekst} (tijdelijk)"),
        _ => tekst,
    }
}

/// Een laag als `N-WE-AM-M` of `N-WE-AM-M-200`: na de hoofdgroep staat alleen een
/// elementcode, soms met een schaal.
fn zonder_object(laag: &LayerName) -> bool {
    let element = controle::zonder_schaal(&laag.object).map_or(&*laag.object, |(voor, _)| voor);
    laag.variant.is_none()
        && (element == "T70" || nlcs_core::layer_name::VARIANT_SUFFIXES.contains(&element))
}

fn op_vlaklaag(laag: &LayerName) -> bool {
    matches!(laag.variant.as_deref(), Some("A" | "AD" | "V"))
}

/// Een verharding is een vlak; alleen de kant ervan is een lijn.
fn is_verharding(laag: &LayerName) -> bool {
    laag.hoofdgroep == "VH"
        && laag.object.contains("VERHARDING")
        && !laag.object.starts_with("KANT")
}

/// Beplanting, bomengrond, gras en dergelijke zijn vlakken, ook zonder arcering.
fn is_groenvlak(laag: &LayerName) -> bool {
    // De objecten met een arcering in de NLCS, en bomengrond en gazon.
    const VLAKKEN: [&str; 15] = [
        "BEPLANTING",
        "BOLLEN",
        "BOMENGROND",
        "BOS",
        "GAZON",
        "GRAS",
        "HEESTER",
        "HOUTOPSTAND",
        "KRUIDEN",
        "MOERAS",
        "PLANTGATVERBETERING",
        "RIET",
        "SIERPLANTSOEN",
        "SPORTVELD",
        "STRUWEEL",
    ];
    let soort = laag.object.split(['_', '-']).next().unwrap_or_default();
    laag.hoofdgroep == "GR" && VLAKKEN.contains(&soort)
}

/// Een haag en een wortelscherm zijn lijnen, ook als de haag gevuld is.
fn blijft_lijn(laag: &LayerName) -> bool {
    laag.hoofdgroep == "GR"
        && ["HAAG", "WORTELSCHERM"]
            .iter()
            .any(|o| laag.object.starts_with(o))
}

/// Een hulplijn van het tekenen, geen bestaande situatie.
const HULPLIJN: &str = "CONSTRUCTIELIJN";

/// Omschrijving van een lijn. `None`: hoort niet in een legenda.
fn lijn_tekst(laag: &LayerName, legenda: &[String]) -> Option<String> {
    let kleur = |wat: &str| kleur_uit(legenda, wat).unwrap_or_else(|| "kleur: ###".into());
    let object = laag.object.as_str();
    let tekst = match (laag.hoofdgroep.as_str(), object) {
        ("OG", HULPLIJN) => return None,
        ("OG", _) if laag.status == "B" => return Some(BESTAAND.into()),
        (_, "GRENS_PERCEEL") => return Some("perceelsgrens".into()),
        (_, "GRENS_PROJECT") => return Some("projectgrens".into()),
        ("AL" | "ZZ", _) => return None,
        ("RI", "OVERIG_ONBEKEND") => "onbekend punt".into(),
        ("KL", _) if object != "STROOK" => voluit(object),
        // De voorkant hoort bij de band zelf.
        ("VH", "KANTOPSLUITING_VOORKANTBAND") => return None,
        ("VH", "KANTVERHARDING" | "MATERIAALGRENS") => "materiaalgrens".into(),
        ("VH", "PARKEERSCHEIDING") => "parkeermarkering".into(),
        ("AM", "AS") => "as van de weg".into(),
        ("KL", "STROOK") => "nutstrac\u{e9}".into(),
        ("VH", _) if object.starts_with("KANTOPSLUITING_") => match band(object) {
            Some(band) => format!("{}, {}", band.naam, kleur(&band.naam)),
            None => gewoon(object.trim_start_matches("KANTOPSLUITING_")),
        },
        ("VH", _) if object.starts_with("GOOT") => {
            let goot = gewoon(object);
            format!("{goot}, {}", kleur(&goot))
        }
        ("RI", _) => match object
            .split_once("_TRANSPORTLEIDING_")
            .or_else(|| object.split_once("_RIOOLLEIDING_"))
            .or_else(|| Some((object.strip_suffix("_RIOOLLEIDING")?, "")))
        {
            Some((stelsel, buis)) => {
                let stelsel = match stelsel {
                    "DWA" | "VWA" => "vuilwaterriool".to_string(),
                    "HWA" => "hemelwaterriool".to_string(),
                    "GEMENGD" | "GWA" => "gemengd riool".to_string(),
                    anders => format!("riool {}", gewoon(anders)),
                };
                match buis.rsplit_once('_') {
                    Some((materiaal, maat)) if maat.parse::<u32>().is_ok() => {
                        let materiaal = match materiaal {
                            kort if kort.len() <= 4 && kort != "GRES" => kort.to_string(),
                            lang => gewoon(lang),
                        };
                        format!("{stelsel} {materiaal} %%c{maat}")
                    }
                    // Een afkorting als PVC blijft in hoofdletters.
                    _ if buis.len() <= 3 => format!("{stelsel} {buis}").trim_end().to_string(),
                    _ => format!("{stelsel} {}", gewoon(buis)),
                }
            }
            None => gewoon(object),
        },
        _ => gewoon(object),
    };
    Some(met_status(tekst, &laag.status))
}

/// Omschrijving van een arcering of vulling.
fn vlak_tekst(laag: &LayerName, patroon: &str, legenda: &[String]) -> Option<String> {
    if matches!(laag.hoofdgroep.as_str(), "AL" | "ZZ")
        || (laag.hoofdgroep == "OG" && laag.status == "B")
    {
        return None;
    }
    let kleur = |k: Option<String>| format!("kleur: {}", k.unwrap_or_else(|| "###".into()));
    let tekst = match stenen(patroon) {
        Some(tegel) if tegel.starts_with("btt") => match tegel_uit(legenda, &tegel) {
            Some((dikte, k)) => format!("{tegel}x{dikte}, {}", kleur(k)),
            None => format!("{tegel}x##, {}", kleur(None)),
        },
        Some(steen) => format!("{steen}, {}", kleur(kleur_uit(legenda, &steen))),
        None => gewoon(&laag.object),
    };
    Some(met_status(tekst, &laag.status))
}

/// Een inritband bestaat uit drie symbolen: links, midden en rechts. Van
/// `SVH-INRITELEMENT_130 150_600X200X300_LINKS` de omschrijving
/// "inritbanden 600x200x300" en welk deel het is.
fn inritband(blok: &str) -> Option<(String, usize)> {
    let naam = symboolstam(symboolnaam_van_blok(blok)).to_uppercase();
    let naam = naam.strip_prefix("SVH-INRITELEMENT_")?;
    let naam = naam.strip_suffix("-SO").unwrap_or(naam);
    let (rest, kant) = naam.rsplit_once('_')?;
    let deel = ["LINKS", "MIDDEN", "RECHTS"]
        .iter()
        .position(|k| *k == kant)?;
    // Vooraan staat de maat van de band ernaast.
    let (_, maat) = rest.split_once('_')?;
    Some((format!("inritbanden {}", gewoon(maat)), deel))
}

/// Omschrijving van een symbool uit de naam van zijn blok: `SVH-KOLK_STRAAT-SO`
/// wordt "kolk straat".
fn symbool_tekst(laag: &LayerName, blok: &str) -> Option<String> {
    if matches!(laag.hoofdgroep.as_str(), "AL" | "ZZ")
        || (laag.hoofdgroep == "OG" && laag.status == "B")
    {
        return None;
    }
    let naam = symboolstam(symboolnaam_van_blok(blok));
    let hoort_bij = format!("S{}-", laag.hoofdgroep);
    let naam = match naam.strip_prefix(&hoort_bij) {
        Some(rest) => {
            let zonder = rest.rsplit_once('-').filter(|(_, optie)| {
                matches!(
                    *optie,
                    "SO" | "SOD" | "SOMM" | "SODMM" | "MM" | "DMM" | "D" | "S"
                )
            });
            match gewoon(zonder.map_or(rest, |(stam, _)| stam)).as_str() {
                "bob" => "binnenonderkant buis (b.o.b.)".to_string(),
                naam => match naam.strip_prefix("put ") {
                    // "put inspectie" is een inspectieput.
                    Some(soort) if !soort.contains(' ') => format!("{soort}put"),
                    // Water, gas en warmte delen hun symbolen; de laag zegt welk net.
                    _ if naam.starts_with("wtb hulp ") => {
                        let net = laag.object.split('_').next().unwrap_or_default();
                        let hulpstuk = match &naam["wtb hulp ".len()..] {
                            "materiaal" => "materiaalovergang",
                            anders => anders,
                        };
                        format!("{} {hulpstuk}", gewoon(net))
                    }
                    _ if laag.hoofdgroep == "KL" => voluit(naam),
                    _ => naam.to_string(),
                },
            }
        }
        // Geen blok uit de NLCS: het object van de laag zegt meer.
        None if laag.hoofdgroep == "KL" => voluit(&laag.object),
        None => gewoon(&laag.object),
    };
    Some(met_status(naam, &laag.status))
}

/// Of een tekst een hoogtemaat is, en of die bij de bestaande situatie hoort.
fn hoogtemaat(tekst: &Text) -> Option<bool> {
    let laag = tekst.common.layer.to_uppercase();
    let getal = tekst.value.trim().replace(',', ".").parse::<f64>().is_ok();
    (getal && laag.contains("HOOGTE")).then(|| laag.starts_with("B-"))
}

/// Wat er links van de tekst staat.
#[derive(Debug, Clone)]
enum Voorbeeld {
    Lijn(EntityCommon, f64),
    /// Een rondje met deze straal, zoals een hulpstuk zonder symbool.
    Rond(EntityCommon, f64),
    /// De achterkant van een band of goot, met de breedte in meters en de laag
    /// van de lijn aan de andere kant.
    Dubbel(EntityCommon, f64, String),
    Vak(Box<Hatch>),
    /// Met de uiterste punten: links, onder, rechts, boven.
    Symbool(Box<Insert>, [f64; 4]),
    /// Een inritband: links, drie keer midden en rechts tegen elkaar.
    Inrit(Box<[Option<Symbool>; 3]>),
    /// Een put met het label dat eromheen staat.
    Put(Box<[Symbool; 2]>),
    /// Een huisaansluiting met de inlaat links en het ontstoppingsstuk rechts.
    Aansluiting(EntityCommon, Box<[Option<Symbool>; 2]>),
    /// Een leiding met de labels die er in de tekening bij staan.
    Riool(EntityCommon, Box<Riool>),
    Hoogte(Text),
    /// De lagen van de kruin, de lange en de korte taludlijnen.
    Talud([String; 3]),
}

/// Een blok met zijn uiterste punten: links, onder, rechts, boven.
type Symbool = (Insert, [f64; 4]);

/// De delen van een inritband op volgorde, voor zover ze in de tekening staan.
fn inritdelen(delen: &[Option<Symbool>; 3]) -> impl Iterator<Item = &Symbool> {
    [0, 1, 1, 1, 2]
        .into_iter()
        .filter_map(|i| delen[i].as_ref())
}

#[derive(Debug, Clone)]
struct Regel {
    /// Eerst op groep, dan lijnen, symbolen en vlakken, dan op tekst.
    volgorde: (usize, String, usize),
    tekst: String,
    voorbeeld: Voorbeeld,
    laag: String,
    bestaand: bool,
    /// Uit een KLIC-melding. Meer dan een als ze op dezelfde laag liggen.
    beheerders: Vec<String>,
}

/// De uiterste punten van een put en zijn label samen, vanaf het midden van de put.
fn putmaat(delen: &[Symbool; 2]) -> [f64; 4] {
    let vanaf = |(blok, m): &Symbool| {
        let (x, y) = (blok.insert_point.x, blok.insert_point.y);
        [m[0] - x, m[1] - y, m[2] - x, m[3] - y]
    };
    let (a, b) = (vanaf(&delen[0]), vanaf(&delen[1]));
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

impl Regel {
    /// Breedte en hoogte van het voorbeeld in mm op papier.
    fn maat(&self, schaal: f64, stijl: &Legendastijl) -> (f64, f64) {
        match &self.voorbeeld {
            Voorbeeld::Symbool(_, [x1, y1, x2, y2]) => ((x2 - x1) / schaal, (y2 - y1) / schaal),
            Voorbeeld::Dubbel(_, breed, _) => (stijl.voorbeeld_breed, breed / schaal),
            Voorbeeld::Put(delen) => {
                let [x1, y1, x2, y2] = putmaat(delen);
                ((x2 - x1) / schaal, (y2 - y1) / schaal)
            }
            Voorbeeld::Inrit(delen) => inritdelen(delen)
                .map(|(_, [x1, y1, x2, y2])| ((x2 - x1) / schaal, (y2 - y1) / schaal))
                .fold((0.0, 0.0), |(breed, hoog), (b, h)| (breed + b, h.max(hoog))),
            Voorbeeld::Riool(_, r) if !r.past(stijl.voorbeeld_breed * schaal) => {
                let hoog = 2.0 * (r.los() + r.letter()) / schaal;
                (stijl.voorbeeld_breed, hoog)
            }
            _ => (stijl.voorbeeld_breed, stijl.vak_hoog),
        }
    }
}

/// De algemene lijnen, in de volgorde van het voorbeeld.
fn algemeen(tekst: &str) -> Option<usize> {
    [
        BESTAAND,
        "perceelsgrens",
        "projectgrens",
        "bestaande hoogte",
        "toekomstige hoogte",
        "materiaalgrens",
    ]
    .iter()
    .position(|t| *t == tekst)
}

/// Wat een tekst bij een leiding zegt.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Label {
    Materiaal,
    Diameter,
    BobLinks,
    BobRechts,
}

/// Een object met teksten bij een leiding: een blok met attributen of een losse
/// tekst. `labels` geeft per attribuut wat erin staat, en de tekst zelf.
#[derive(Debug, Clone)]
struct Drager {
    object: EntityType,
    labels: Vec<Option<(Label, String)>>,
}

/// De leidingen van een stelsel op een regel, met het label uit de tekening.
#[derive(Debug, Clone)]
struct Riool {
    dragers: Vec<Drager>,
}

/// Ruimte tussen twee labels op een lijn, in letterhoogtes.
const LABELRUIMTE: f64 = 0.5;

impl Riool {
    fn labels(&self) -> impl Iterator<Item = &(Label, String)> {
        self.dragers.iter().flat_map(|d| d.labels.iter().flatten())
    }
    fn heeft(&self, label: Label) -> bool {
        self.labels().any(|(l, _)| *l == label)
    }
    /// Een materiaal als "PVC %%c250" heeft de diameter erbij.
    fn heeft_diameter(&self) -> bool {
        self.heeft(Label::Diameter)
            || self
                .labels()
                .any(|(l, t)| *l == Label::Materiaal && met_diameter(t))
    }
    fn letter(&self) -> f64 {
        let hoogtes = self.dragers.iter().map(|d| match &d.object {
            EntityType::Insert(i) => i.attributes.iter().map(|a| a.height).fold(0.0, f64::max),
            EntityType::Text(t) => t.height,
            _ => 0.0,
        });
        hoogtes.fold(0.0, f64::max)
    }
    /// De breedte van een label, 0 als het er niet is.
    fn breed(&self, label: Label) -> f64 {
        self.labels()
            .find(|(l, _)| *l == label)
            .map_or(0.0, |(_, t)| tekstbreedte(t, self.letter()))
    }
    /// Materiaal en diameter samen.
    fn midden(&self) -> f64 {
        let (m, d) = (self.breed(Label::Materiaal), self.breed(Label::Diameter));
        m + d
            + if m > 0.0 && d > 0.0 {
                LABELRUIMTE * self.letter()
            } else {
                0.0
            }
    }
    /// Of alle labels naast elkaar boven een lijn van `breedte` passen.
    fn past(&self, breedte: f64) -> bool {
        let bob = self
            .breed(Label::BobLinks)
            .max(self.breed(Label::BobRechts));
        self.midden() + 2.0 * (bob + LABELRUIMTE * self.letter()) <= breedte
    }
    /// Hoe ver de labels van de lijn af staan.
    fn los(&self) -> f64 {
        0.7 * self.letter()
    }
    fn omschrijving(&self, stelsel: &str) -> String {
        let naam = match stelsel {
            "GWA" | "GEMENGD" => "gemengd riool".to_string(),
            "DRAINAGE" => "drain".to_string(),
            anders => format!("{anders} riool"),
        };
        let mut delen = Vec::new();
        if self.heeft(Label::Materiaal) {
            delen.push("materiaal");
        }
        delen.push("diameter");
        if self.heeft(Label::BobLinks) || self.heeft(Label::BobRechts) {
            delen.push("b.o.b. maat");
        }
        let laatste = delen.pop().unwrap_or_default();
        let lijst = match delen.is_empty() {
            true => laatste.to_string(),
            false => format!("{} en {laatste}", delen.join(", ")),
        };
        format!("{naam}, incl. {lijst}")
    }
}

fn met_diameter(tekst: &str) -> bool {
    let klein = tekst.to_lowercase();
    (klein.contains("%%c") || klein.contains('\u{f8}'))
        && klein.contains(|c: char| c.is_ascii_digit())
}

/// Status en stelsel van een leiding: `N-WE-RI-VWA_TRANSPORTLEIDING_PVC_250-G`
/// is nieuw en DWA. Huis- en kolkaansluitingen zijn een eigen soort.
fn stelsel_van(laag: &LayerName) -> Option<(String, String)> {
    let object = laag.object.as_str();
    if laag.hoofdgroep != "RI" || laag.variant.as_deref() != Some("G") {
        return None;
    }
    let leiding = ["_TRANSPORTLEIDING", "_RIOOLLEIDING"]
        .iter()
        .find_map(|soort| object.find(soort))
        .or_else(|| {
            object
                .starts_with("DRAINAGE_DRAIN")
                .then_some("DRAINAGE".len())
        })?;
    Some((laag.status.clone(), stelselnaam(&object[..leiding])))
}

/// Vuilwater heet in oudere tekeningen VWA.
fn stelselnaam(naam: &str) -> String {
    if naam == "VWA" { "DWA" } else { naam }.to_string()
}

/// Het object als drager van labels, of van alleen een stroomrichting.
fn als_drager(e: &EntityType, laag: &LayerName) -> Option<Drager> {
    // "%%c250 - 1:1000 - 14m": verhang en lengte verschillen per streng.
    let kort = |tekst: &str| {
        let tekst = tekst.split(" - ").next().unwrap_or_default().trim();
        (!tekst.is_empty()).then(|| tekst.to_string())
    };
    let labels = match e {
        EntityType::Insert(i) => i
            .attributes
            .iter()
            .map(|a| {
                let tag = a.tag.to_uppercase().replace('.', "");
                let tekst = kort(a.get_value())?;
                let label = if tag.contains("BOBL") {
                    Label::BobLinks
                } else if tag.contains("BOB") {
                    Label::BobRechts
                } else if tag.contains("MAT") {
                    Label::Materiaal
                } else if tag.contains("DIA") {
                    Label::Diameter
                } else {
                    return None;
                };
                let kaal =
                    label == Label::Diameter && tekst.starts_with(|c: char| c.is_ascii_digit());
                Some((label, if kaal { format!("%%c{tekst}") } else { tekst }))
            })
            .collect(),
        EntityType::Text(t) => {
            let tekst = kort(&t.value)?;
            let label = if laag.object.ends_with("BOB") {
                Label::BobRechts
            } else if laag.object.contains("MATERIAAL") && met_diameter(&tekst) {
                Label::Materiaal
            } else {
                return None;
            };
            vec![Some((label, tekst))]
        }
        _ => return None,
    };
    let pijl = matches!(e, EntityType::Insert(_)) && laag.object.ends_with("RICHTING");
    (pijl || labels.iter().any(Option::is_some)).then(|| Drager {
        object: e.clone(),
        labels,
    })
}

fn plek_van(e: &EntityType) -> Option<(f64, f64)> {
    match e {
        EntityType::Insert(i) => Some((i.insert_point.x, i.insert_point.y)),
        EntityType::Text(t) => Some((t.insertion_point.x, t.insertion_point.y)),
        _ => None,
    }
}

/// De stelsels waarvan de diameter bij de leidingen in de tekening staat. Die
/// leidingen krijgen samen een regel.
fn riolen(objecten: &[EntityType]) -> HashMap<(String, String), Riool> {
    type Sleutel = (String, String);
    let mut leidingen: Vec<(Sleutel, Vec<(f64, f64)>)> = Vec::new();
    for e in objecten {
        let Some(sleutel) = LayerName::parse(&e.common().layer)
            .ok()
            .and_then(|laag| stelsel_van(&laag))
        else {
            continue;
        };
        if klic::beheerder_van(e.common()).is_some() {
            continue;
        }
        if let Ok(lijn) = talud::als_lijn(e, 0.1) {
            leidingen.push((sleutel, lijn.punten.iter().map(|p| (p[0], p[1])).collect()));
        }
    }
    let stelsels: HashSet<Sleutel> = leidingen.iter().map(|l| l.0.clone()).collect();
    let dichtstbij = |(x, y): (f64, f64), status: &str| {
        let afstand = |punten: &[(f64, f64)]| {
            let stukken = punten.windows(2).map(|p| {
                let ((x1, y1), (x2, y2)) = (p[0], p[1]);
                let (dx, dy) = (x2 - x1, y2 - y1);
                let t = ((x - x1) * dx + (y - y1) * dy) / (dx * dx + dy * dy).max(1e-12);
                let t = t.clamp(0.0, 1.0);
                (x1 + t * dx - x).hypot(y1 + t * dy - y)
            });
            stukken.fold(f64::INFINITY, f64::min)
        };
        leidingen
            .iter()
            .filter(|(sleutel, _)| sleutel.0 == status)
            .map(|(sleutel, punten)| (sleutel, afstand(punten)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(sleutel, _)| sleutel.clone())
    };
    let mut gevonden: HashMap<Sleutel, Vec<Drager>> = HashMap::new();
    for e in objecten {
        if leidingen.is_empty() || !matches!(e, EntityType::Insert(_) | EntityType::Text(_)) {
            continue;
        }
        let Ok(laag) = LayerName::parse(&e.common().layer) else {
            continue;
        };
        if laag.hoofdgroep != "RI" {
            continue;
        }
        let Some(drager) = als_drager(e, &laag) else {
            continue;
        };
        let eigen = laag.object.split('_').next().unwrap_or_default();
        let eigen = (laag.status.clone(), stelselnaam(eigen));
        // Materiaal staat vaak op een laag voor alle stelsels samen.
        let sleutel = if stelsels.contains(&eigen) {
            Some(eigen)
        } else {
            plek_van(e).and_then(|plek| dichtstbij(plek, &laag.status))
        };
        if let Some(sleutel) = sleutel {
            gevonden.entry(sleutel).or_default().push(drager);
        }
    }
    gevonden
        .into_iter()
        .filter_map(|(sleutel, mut dragers)| {
            // Wie het meest vertelt eerst; daarna alleen wat nog ontbreekt.
            dragers.sort_by_key(|d| std::cmp::Reverse(d.labels.iter().flatten().count()));
            let mut riool = Riool {
                dragers: Vec::new(),
            };
            let mut pijl = false;
            for mut drager in dragers {
                let richting = drager.object.common().layer.contains("RICHTING-");
                let midden = riool.heeft_diameter();
                for label in &mut drager.labels {
                    let dubbel = label.as_ref().is_some_and(|(l, _)| {
                        riool.heeft(*l) || (*l == Label::Materiaal && midden)
                    });
                    if dubbel {
                        *label = None;
                    }
                }
                let nieuw = drager.labels.iter().any(Option::is_some);
                // Een tweede pijl zou over de eerste heen liggen.
                if (nieuw && !(richting && pijl)) || (richting && !pijl) {
                    pijl |= richting;
                    riool.dragers.push(drager);
                }
            }
            riool.heeft_diameter().then_some((sleutel, riool))
        })
        .collect()
}

/// Of een object al in de regel van zijn stelsel staat.
fn in_riool(e: &EntityType, laag: &LayerName, riolen: &HashMap<(String, String), Riool>) -> bool {
    if laag.hoofdgroep != "RI" || als_drager(e, laag).is_none() {
        return false;
    }
    let eigen = stelselnaam(laag.object.split('_').next().unwrap_or_default());
    riolen.contains_key(&(laag.status.clone(), eigen))
        || (laag.object.starts_with("MATERIAAL") && riolen.keys().any(|(s, _)| *s == laag.status))
}

/// De eerste letters van de status en het stelsel van een laag als
/// `N-WE-RI-VWA_PUTNUMMER-S`: nieuw en DWA.
fn status_en_stelsel(laag: &LayerName) -> (String, String) {
    let stelsel = laag.object.split('_').next().unwrap_or_default();
    (laag.status.clone(), stelselnaam(stelsel))
}

fn is_put(laag: &LayerName) -> bool {
    let rest = laag.object.split_once('_').map_or("", |(_, rest)| rest);
    let soort = rest.split('_').next().unwrap_or_default();
    laag.hoofdgroep == "RI" && matches!(soort, "RIOOLPUT" | "PUT")
}

/// Een leiding van een huis naar het riool, met de diameter als die erbij staat.
fn huisaansluiting(laag: &LayerName) -> Option<String> {
    if laag.hoofdgroep != "RI" || laag.variant.as_deref() != Some("G") {
        return None;
    }
    let (_, rest) = laag.object.split_once('_')?;
    let buis = rest
        .strip_prefix("HUISAANSLUITING")
        .or_else(|| rest.strip_prefix("UITLEGGER"))?;
    Some(match buis.trim_start_matches('_').rsplit_once('_') {
        Some((materiaal, maat)) if maat.parse::<u32>().is_ok() => {
            format!("huisaansluiting, {materiaal} %%c{maat}")
        }
        _ => "huisaansluiting".to_string(),
    })
}

/// 0 is de inlaat, 1 het ontstoppingsstuk.
fn hulpstuk(laag: &LayerName, blok: &str) -> Option<usize> {
    if laag.hoofdgroep != "RI" || !laag.object.ends_with("_HULPSTUK") {
        return None;
    }
    let naam = symboolnaam_van_blok(blok).to_uppercase();
    ["HULP_INLAAT", "HULP_ONTSTOP"]
        .iter()
        .position(|deel| naam.contains(deel))
}

/// Wat bij een put staat, zoals het putnummer en de hoogte van het deksel.
fn putlabels(blok: &Insert) -> Vec<&'static str> {
    let heeft = |delen: &[&str]| {
        blok.attributes.iter().any(|a| {
            let tag = a.tag.to_uppercase();
            !a.get_value().trim().is_empty() && delen.iter().any(|deel| tag.contains(deel))
        })
    };
    let soorten = [
        ("putnummer", heeft(&["PUTNR", "PUTNUMMER"])),
        ("dekselhoogte", heeft(&["PUTHGT", "HOOGTE"])),
    ];
    soorten.iter().filter(|s| s.1).map(|s| s.0).collect()
}

/// Wat bij de putten en de huisaansluitingen van een stelsel hoort. Alleen als
/// die er ook zijn: anders houdt elk symbool zijn eigen regel.
#[derive(Default)]
struct Toebehoren {
    putlabel: HashMap<(String, String), Symbool>,
    hulpstukken: HashMap<(String, String), [Option<Symbool>; 2]>,
}

impl Toebehoren {
    fn uit(
        objecten: &[EntityType],
        stijl: &Legendastijl,
        uitersten: &dyn Fn(&Insert) -> Option<[f64; 4]>,
    ) -> Self {
        let mut uit = Self::default();
        let (mut putten, mut aansluitingen) = (HashSet::new(), HashSet::new());
        // Het label dat het best past: met de meeste gegevens en het kleinst.
        let mut beste: HashMap<(String, String), (usize, f64)> = HashMap::new();
        for e in objecten {
            let Ok(laag) = LayerName::parse(&e.common().layer) else {
                continue;
            };
            if laag.hoofdgroep != "RI" {
                continue;
            }
            let sleutel = status_en_stelsel(&laag);
            let EntityType::Insert(i) = e else {
                if huisaansluiting(&laag).is_some() {
                    aansluitingen.insert(sleutel);
                }
                continue;
            };
            let recht_gezet = || {
                let mut blok = i.clone();
                recht(&mut blok);
                uitersten(&blok).map(|maat| (blok, maat))
            };
            if is_put(&laag) {
                putten.insert(sleutel);
            } else if laag.object.ends_with("PUTNUMMER") && !putlabels(i).is_empty() {
                let Some((blok, [x1, y1, x2, y2])) = recht_gezet() else {
                    continue;
                };
                let aantal = putlabels(i).len();
                let groot = ((x2 - x1) / stijl.voorbeeld_breed).max((y2 - y1) / stijl.vak_hoog);
                let beter = beste
                    .get(&sleutel)
                    .is_none_or(|(a, g)| aantal > *a || (aantal == *a && groot < *g));
                if beter {
                    beste.insert(sleutel.clone(), (aantal, groot));
                    uit.putlabel.insert(sleutel, (blok, [x1, y1, x2, y2]));
                }
            } else if let Some(deel) = hulpstuk(&laag, &i.block_name) {
                let plek = &mut uit.hulpstukken.entry(sleutel).or_default()[deel];
                if plek.is_none() {
                    *plek = recht_gezet();
                }
            }
        }
        uit.putlabel.retain(|sleutel, _| putten.contains(sleutel));
        uit.hulpstukken
            .retain(|s, delen| aansluitingen.contains(s) && delen.iter().any(Option::is_some));
        uit
    }

    /// Of een hulpstuk al in de regel van zijn huisaansluiting staat.
    fn bevat(&self, blok: &Insert, laag: &LayerName) -> bool {
        let delen = self.hulpstukken.get(&status_en_stelsel(laag));
        hulpstuk(laag, &blok.block_name)
            .zip(delen)
            .is_some_and(|(deel, delen)| delen[deel].is_some())
    }
}

/// De regels van de legenda, op volgorde. `uitersten` geeft de uiterste punten
/// van een blok. Ook: hoeveel objecten niet op een NLCS-laag liggen.
fn regels(
    objecten: &[EntityType],
    legenda: &[String],
    stijl: &Legendastijl,
    heeft_laag: &dyn Fn(&str) -> bool,
    uitersten: &dyn Fn(&Insert) -> Option<[f64; 4]>,
) -> (Vec<Regel>, usize) {
    let mut gevonden: Vec<Regel> = Vec::new();
    let mut onbekend = 0;
    // Wat als vlak in de legenda komt, hoeft er niet ook als lijn in.
    let vlakken: HashSet<(String, String, String)> = objecten
        .iter()
        .filter(|e| matches!(e, EntityType::Hatch(_)))
        .filter_map(|e| LayerName::parse(&e.common().layer).ok())
        .filter(op_vlaklaag)
        .map(|l| (l.status, l.hoofdgroep, l.object))
        .collect();
    let riolen = riolen(objecten);
    let toebehoren = Toebehoren::uit(objecten, stijl, uitersten);
    let is_vlak = |laag: &LayerName| {
        let sleutel = (
            laag.status.clone(),
            laag.hoofdgroep.clone(),
            laag.object.clone(),
        );
        op_vlaklaag(laag)
            || is_verharding(laag)
            || is_groenvlak(laag)
            || (vlakken.contains(&sleutel) && !blijft_lijn(laag))
    };
    for e in objecten {
        let gemeen = e.common();
        if let EntityType::Text(t) = e {
            if let Some(bestaand) = hoogtemaat(t) {
                let tekst = if bestaand {
                    "bestaande hoogte"
                } else {
                    "toekomstige hoogte"
                };
                gevonden.push(Regel {
                    volgorde: (0, String::new(), 0),
                    tekst: tekst.into(),
                    voorbeeld: Voorbeeld::Hoogte(t.clone()),
                    laag: gemeen.layer.clone(),
                    bestaand,
                    beheerders: Vec::new(),
                });
            }
            continue;
        }
        if matches!(
            e,
            EntityType::MText(_) | EntityType::Dimension(_) | EntityType::MultiLeader(_)
        ) {
            continue;
        }
        let Ok(mut laag) = LayerName::parse(&gemeen.layer) else {
            onbekend += 1;
            continue;
        };
        // Maatlijnen en aanhaallijnen horen niet in een legenda. Op een laag als
        // `N-WE-AM-M` staat de maatvoering van een detail: die heeft geen object.
        let element = laag.variant.as_deref();
        if matches!(element, Some(e) if e == "M" || e.starts_with('T')) || zonder_object(&laag) {
            continue;
        }
        // De cirkel of het streepje om een putnummer hoort bij de put.
        if laag.hoofdgroep == "RI"
            && laag.object.ends_with("PUTNUMMER")
            && toebehoren.putlabel.contains_key(&status_en_stelsel(&laag))
        {
            continue;
        }
        let beheerder = klic::beheerder_van(gemeen);
        if let Some(naam) = beheerder {
            // De naam kan ook in de laagnaam staan.
            let deel = format!("_{}", nlcs_core::klic::laagdeel(naam));
            if let Some(object) = laag.object.strip_suffix(&deel) {
                laag.object = object.to_string();
            }
        }
        let andere = |object: &str, element: &str| {
            LayerName {
                object: object.into(),
                variant: Some(element.into()),
                schaal: None,
                ..laag.clone()
            }
            .to_layer_string()
        };
        let (soort, tekst, voorbeeld) = match e {
            EntityType::Hatch(h) => {
                let Some(tekst) = vlak_tekst(&laag, &h.pattern.name, legenda) else {
                    continue;
                };
                (2, tekst, Voorbeeld::Vak(h.clone()))
            }
            EntityType::Insert(i) if talud::is_talud(i) => {
                let lagen = [
                    andere("TALUD_KRUIN", "G"),
                    andere("TALUDARCERING_LANG", "G"),
                    andere("TALUDARCERING_KORT", "G"),
                ];
                (
                    0,
                    met_status("talud".into(), &laag.status),
                    Voorbeeld::Talud(lagen),
                )
            }
            EntityType::Insert(_) if in_riool(e, &laag, &riolen) => continue,
            EntityType::Insert(i) if toebehoren.bevat(i, &laag) => continue,
            // Stenen die met een reeks zijn gelegd, bijvoorbeeld in een ring: een
            // blok zonder naam, geen symbool. Een bandelement is er wel een.
            EntityType::Insert(i)
                if laag.hoofdgroep == "VH"
                    && !laag.object.starts_with("KANTOPSLUITING")
                    && i.block_name.starts_with('*') =>
            {
                continue;
            }
            EntityType::Insert(i) => {
                let Some(tekst) = symbool_tekst(&laag, &i.block_name) else {
                    continue;
                };
                let mut blok = i.clone();
                recht(&mut blok);
                let Some(maat) = uitersten(&blok) else {
                    continue;
                };
                let label = toebehoren
                    .putlabel
                    .get(&status_en_stelsel(&laag))
                    .filter(|_| is_put(&laag));
                match inritband(&i.block_name) {
                    _ if label.is_some() => {
                        let label = label.cloned().unwrap_or_else(|| (blok.clone(), maat));
                        let (_, stelsel) = status_en_stelsel(&laag);
                        let put = symbool_tekst(
                            &LayerName {
                                status: "N".into(),
                                ..laag.clone()
                            },
                            &i.block_name,
                        )
                        .unwrap_or_default();
                        let naam = match stelsel.as_str() {
                            "DRAINAGE" if put.starts_with("drain") => put,
                            "DRAINAGE" => format!("drain {put}"),
                            _ => format!("{stelsel} {put}"),
                        };
                        let tekst = format!("{naam}, incl. {}", putlabels(&label.0).join(" en "));
                        let tekst = met_status(tekst, &laag.status);
                        (0, tekst, Voorbeeld::Put(Box::new([(blok, maat), label])))
                    }
                    Some((tekst, deel)) => {
                        let mut delen = [None, None, None];
                        delen[deel] = Some((blok, maat));
                        let tekst = met_status(tekst, &laag.status);
                        (1, tekst, Voorbeeld::Inrit(Box::new(delen)))
                    }
                    None => (1, tekst, Voorbeeld::Symbool(Box::new(blok), maat)),
                }
            }
            EntityType::Circle(c) if laag.hoofdgroep == "KL" || laag.hoofdgroep == "RI" => {
                let Some(tekst) = lijn_tekst(&laag, legenda) else {
                    continue;
                };
                (1, tekst, Voorbeeld::Rond(gemeen.clone(), c.radius))
            }
            EntityType::Line(_)
            | EntityType::LwPolyline(_)
            | EntityType::Polyline(_)
            | EntityType::Polyline2D(_)
            | EntityType::Polyline3D(_)
            | EntityType::Arc(_)
            | EntityType::Circle(_)
            | EntityType::Ellipse(_)
            | EntityType::Spline(_) => {
                if is_vlak(&laag) {
                    continue;
                }
                let riool = match stelsel_van(&laag) {
                    Some(sleutel) if beheerder.is_none() => riolen.get_key_value(&sleutel),
                    _ => None,
                };
                if let Some(((status, stelsel), riool)) = riool {
                    gevonden.push(Regel {
                        volgorde: (stijl.plek("RI"), "RI".to_string(), 0),
                        tekst: met_status(riool.omschrijving(stelsel), status),
                        voorbeeld: Voorbeeld::Riool(gemeen.clone(), Box::new(riool.clone())),
                        laag: gemeen.layer.clone(),
                        bestaand: status == "B",
                        beheerders: Vec::new(),
                    });
                    continue;
                }
                let sleutel = status_en_stelsel(&laag);
                let delen = toebehoren.hulpstukken.get(&sleutel);
                if let (Some(naam), Some(delen), None) = (huisaansluiting(&laag), delen, beheerder)
                {
                    let namen: Vec<&str> = ["inlaat", "ontstoppingsstuk"]
                        .into_iter()
                        .zip(delen)
                        .filter_map(|(naam, deel)| deel.is_some().then_some(naam))
                        .collect();
                    let stelsel = match sleutel.1.as_str() {
                        "DRAINAGE" => "drain",
                        anders => anders,
                    };
                    let tekst = format!("{stelsel} {naam}, incl. {}", namen.join(" en "));
                    gevonden.push(Regel {
                        volgorde: (stijl.plek("RI"), "RI".to_string(), 0),
                        tekst: met_status(tekst, &laag.status),
                        voorbeeld: Voorbeeld::Aansluiting(gemeen.clone(), Box::new(delen.clone())),
                        laag: gemeen.layer.clone(),
                        bestaand: laag.status == "B",
                        beheerders: Vec::new(),
                    });
                    continue;
                }
                let Some(tekst) = lijn_tekst(&laag, legenda) else {
                    continue;
                };
                let voorkant = andere("KANTOPSLUITING_VOORKANTBAND", "G");
                let voorbeeld = match (band(&laag.object), e) {
                    (Some(band), _) => Voorbeeld::Dubbel(gemeen.clone(), band.breedte, voorkant),
                    // Een goot van zes streks; de breedte staat niet in de laag.
                    _ if laag.hoofdgroep == "VH" && laag.object.starts_with("GOOT") => {
                        Voorbeeld::Dubbel(gemeen.clone(), 0.42, andere("KANTVERHARDING", "G"))
                    }
                    (_, EntityType::LwPolyline(l)) => {
                        let begin = l.vertices.first().map_or(0.0, |v| v.start_width);
                        Voorbeeld::Lijn(gemeen.clone(), l.constant_width.max(begin))
                    }
                    _ => Voorbeeld::Lijn(gemeen.clone(), 0.0),
                };
                (0, tekst, voorbeeld)
            }
            _ => continue,
        };
        // Een band zonder voorkant in de tekening is maar een lijn.
        let voorbeeld = match voorbeeld {
            Voorbeeld::Dubbel(gemeen, _, ander) if !heeft_laag(&ander) => {
                Voorbeeld::Lijn(gemeen, 0.0)
            }
            anders => anders,
        };
        let (plek, groep) = (stijl.plek(&laag.hoofdgroep), laag.hoofdgroep.clone());
        gevonden.push(Regel {
            volgorde: (plek, groep, soort),
            tekst,
            voorbeeld,
            laag: gemeen.layer.clone(),
            bestaand: laag.status == "B",
            beheerders: beheerder
                .map(nlcs_core::klic::korte_naam)
                .into_iter()
                .collect(),
        });
    }
    for regel in &mut gevonden {
        regel.tekst = netjes(&regel.tekst);
        if let Some(tekst) = type_uit(legenda, &regel.tekst, regel.bestaand) {
            regel.tekst = tekst;
        }
        if let Some(plek) = algemeen(&regel.tekst) {
            regel.volgorde = (0, String::new(), plek);
        }
    }
    gevonden.sort_by_cached_key(|r| (r.volgorde.clone(), r.tekst.to_lowercase()));
    (samengevoegd(gevonden, stijl), onbekend)
}

/// Elke soort een keer. Netbeheerders op dezelfde laag staan achter elkaar op een
/// regel, want de lijn ziet er hetzelfde uit; met een eigen laag krijgt elk een
/// eigen regel. Alleen als dezelfde soort ook nieuw voorkomt, staat er
/// "(bestaand)" achter de bestaande.
fn samengevoegd(regels: Vec<Regel>, stijl: &Legendastijl) -> Vec<Regel> {
    let mut uit: Vec<Regel> = Vec::new();
    // Twee soorten kunnen dezelfde eigen omschrijving hebben.
    let mut gehad: HashMap<(String, bool, Option<String>), usize> = HashMap::new();
    for mut regel in regels {
        if stijl.laat_weg(&regel.tekst) {
            continue;
        }
        regel.tekst = stijl.schrijf(&regel.tekst);
        let laag = (!regel.beheerders.is_empty()).then(|| regel.laag.clone());
        match gehad.entry((regel.tekst.clone(), regel.bestaand, laag)) {
            std::collections::hash_map::Entry::Occupied(plek) => {
                let eerste = &mut uit[*plek.get()];
                if let (Voorbeeld::Inrit(al), Voorbeeld::Inrit(erbij)) =
                    (&mut eerste.voorbeeld, regel.voorbeeld)
                {
                    for (al, erbij) in al.iter_mut().zip(*erbij) {
                        *al = al.take().or(erbij);
                    }
                }
                let vorige = &mut eerste.beheerders;
                for naam in regel.beheerders {
                    if !vorige.contains(&naam) {
                        vorige.push(naam);
                    }
                }
            }
            std::collections::hash_map::Entry::Vacant(plek) => {
                plek.insert(uit.len());
                uit.push(regel);
            }
        }
    }
    let ook_nieuw: HashSet<String> = uit
        .iter()
        .filter(|r| !r.bestaand)
        .map(|r| r.tekst.clone())
        .collect();
    for regel in &mut uit {
        if !regel.beheerders.is_empty() {
            regel.beheerders.sort_by_key(|naam| naam.to_lowercase());
            regel.tekst = format!("{} ({})", regel.tekst, regel.beheerders.join(", "));
        } else if regel.bestaand && ook_nieuw.contains(&regel.tekst) {
            regel.tekst.push_str(" (bestaand)");
        }
    }
    uit
}

fn alleen_bestaand(regel: &Regel) -> bool {
    regel.volgorde.1.is_empty() && regel.volgorde.2 == 0
}

/// Haalt weg wat op een laag met een foute naam ligt, zoals `N-WE-AS-ASWEG`: wat
/// de legenda tekent moet zelf ook aan de NLCS voldoen. Geeft de lagen terug die
/// anders een regel hadden gegeven.
fn zonder_foute_lagen(objecten: &mut Vec<EntityType>) -> Vec<String> {
    let mut fout: BTreeMap<String, bool> = BTreeMap::new();
    for e in objecten.iter() {
        let laag = &e.common().layer;
        if !fout.contains_key(laag) {
            fout.insert(laag.clone(), controle::beoordeel_naam(laag).is_err());
        }
    }
    let (weg, goed): (Vec<_>, Vec<_>) = std::mem::take(objecten).into_iter().partition(|e| {
        let hoogte = matches!(e, EntityType::Text(t) if hoogtemaat(t).is_some());
        fout[&e.common().layer] && (hoogte || LayerName::parse(&e.common().layer).is_ok())
    });
    *objecten = goed;
    let mut per_laag: BTreeMap<String, Vec<EntityType>> = BTreeMap::new();
    for e in weg {
        per_laag
            .entry(e.common().layer.clone())
            .or_default()
            .push(e);
    }
    let stijl = Legendastijl::default();
    per_laag.retain(|_, op_laag| {
        !regels(op_laag, &[], &stijl, &|_| false, &|_| Some([0.0; 4]))
            .0
            .is_empty()
    });
    per_laag.into_keys().collect()
}

/// Of de objecten zelf de regel "bestaande situatie" opleveren. Een tekst of een
/// oneindige lijn op een laag van de ondergrond doet dat niet.
fn geeft_bestaand(objecten: &[EntityType]) -> bool {
    let stijl = Legendastijl::default();
    let (regels, _) = regels(objecten, &[], &stijl, &|_| false, &|_| None);
    regels.iter().any(alleen_bestaand)
}

/// De lijn van de bestaande situatie, als die uit de tekening moet komen: van de
/// laag `TOPOGRAFIE_BGT` als die er is, anders alleen als er niets van de
/// ondergrond geselecteerd is (`geselecteerd`).
fn bestaande_lijn<'a>(
    lagen: impl Iterator<Item = &'a str>,
    geselecteerd: bool,
) -> Option<EntityType> {
    let mut ondergrond: Vec<LayerName> = lagen
        .filter_map(|naam| LayerName::parse(naam).ok())
        .filter(|l| l.hoofdgroep == "OG" && l.status == "B" && l.variant.as_deref() == Some("G"))
        .filter(|l| l.object != HULPLIJN)
        .collect();
    ondergrond.sort_by_key(|l| (l.object != "TOPOGRAFIE_BGT", l.to_layer_string()));
    let mut lijn = LwPolyline::new();
    match ondergrond.first() {
        Some(laag) if laag.object == "TOPOGRAFIE_BGT" || !geselecteerd => {
            lijn.common.layer = laag.to_layer_string();
        }
        _ if geselecteerd => return None,
        _ => {
            lijn.common.layer = LAAG_BESTAAND.to_string();
        }
    }
    Some(EntityType::LwPolyline(lijn))
}

/// Zet een arcering in de stand van de NLCS, los van hoe hij in de situatie is
/// gedraaid: tegels en elleboogverband recht, keperverband onder 45 graden. De
/// eerste steen ligt in de `hoek` van het vakje.
fn zet_recht(h: &mut Hatch, hoek: (f64, f64)) {
    if h.is_solid || h.pattern.lines.is_empty() {
        return;
    }
    let lengte = |p: &HatchPattern| {
        let langste = p.lines.iter().map(|l| l.offset.x.hypot(l.offset.y));
        langste.fold(0.0, f64::max)
    };
    // Uit de bibliotheek is zeker: een gespiegelde arcering klopt dan ook weer.
    let nlcs = tekening::nlcs_patroon(&h.pattern.name, 1.0)
        .ok()
        .filter(|p| p.lines.len() == h.pattern.lines.len() && lengte(p) > 0.0);
    match nlcs {
        Some(mut patroon) => {
            let schaal = lengte(&h.pattern) / lengte(&patroon);
            patroon.update(Vector2::ZERO, 0.0, schaal);
            h.pattern = patroon;
            h.pattern_angle = 0.0;
        }
        None => h.set_pattern_angle(0.0),
    }
    let begin = h.pattern.lines[0].base_point;
    let weg = Vector2::new(hoek.0 - begin.x, hoek.1 - begin.y);
    for lijn in &mut h.pattern.lines {
        lijn.base_point = lijn.base_point + weg;
    }
}

/// Zet een symbool recht: een tekst erin wordt horizontaal, en zonder tekst
/// staat het zoals het in de bibliotheek is getekend. Een stroomrichting wijst
/// dan naar rechts.
fn recht(blok: &mut Insert) {
    let hoek = blok
        .attributes
        .iter()
        .find(|a| !a.get_value().trim().is_empty())
        .map_or(blok.rotation, |a| a.rotation);
    let om = blok.insert_point;
    let (sin, cos) = (-hoek).sin_cos();
    let draai = |p: &mut Vector3| {
        let (x, y) = (p.x - om.x, p.y - om.y);
        p.x = om.x + x * cos - y * sin;
        p.y = om.y + x * sin + y * cos;
    };
    blok.rotation -= hoek;
    for a in &mut blok.attributes {
        a.rotation -= hoek;
        draai(&mut a.insertion_point);
        draai(&mut a.alignment_point);
    }
}

/// Verschuift een blok met zijn attributen.
pub(super) fn verschuif(blok: &mut Insert, dx: f64, dy: f64) {
    let weg = Vector3::new(dx, dy, 0.0);
    blok.common.handle = Handle::NULL;
    blok.common.owner_handle = Handle::NULL;
    blok.insert_point = blok.insert_point + weg;
    blok.seqend_handle = None;
    blok.seqend_data = None;
    for a in &mut blok.attributes {
        a.common.handle = Handle::NULL;
        a.common.owner_handle = Handle::NULL;
        a.common.raw_record = None;
        a.insertion_point = a.insertion_point + weg;
        a.alignment_point = a.alignment_point + weg;
    }
}

/// Een kopie die een nieuw object wordt, met alleen het uiterlijk van het oude.
fn uiterlijk(van: &EntityCommon) -> EntityCommon {
    EntityCommon {
        layer: van.layer.clone(),
        color: van.color,
        linetype: van.linetype.clone(),
        linetype_scale: van.linetype_scale,
        line_weight: van.line_weight,
        transparency: van.transparency,
        ..EntityCommon::default()
    }
}

/// Een regel zoals hij onder elkaar komt.
enum Rij<'a> {
    Kopje(String),
    Regel(&'a Regel),
}

/// De regels met hun kopjes. Wat niet in de vaste afstand past, staat onderaan;
/// met kopjes is dat onderaan zijn eigen groep.
fn rijen<'a>(regels: &'a [Regel], schaal: f64, stijl: &Legendastijl) -> Vec<Rij<'a>> {
    let groot = |r: &&Regel| {
        let (breed, hoog) = r.maat(schaal, stijl);
        hoog > stijl.stap - MARGE || breed > stijl.voorbeeld_breed
    };
    let mut uit = Vec::new();
    for deel in regels.chunk_by(|a, b| !stijl.kopjes || a.volgorde.1 == b.volgorde.1) {
        if stijl.kopjes {
            uit.push(Rij::Kopje(stijl.kopje(&deel[0].volgorde.1)));
        }
        uit.extend(deel.iter().filter(|r| !groot(r)).map(Rij::Regel));
        uit.extend(deel.iter().filter(groot).map(Rij::Regel));
    }
    uit
}

/// Tekent de legenda met de linkerbovenhoek op (`x`, `y`). `namen` zijn de
/// tekststijlen van de tekst en van de titel.
fn teken(
    regels: &[Regel],
    (x, y): (f64, f64),
    schaal: f64,
    stijl: &Legendastijl,
    namen: [&str; 2],
) -> Tekening {
    let mut t = Tekening {
        schaal,
        tekststijl: namen[0].to_string(),
        objecten: Vec::new(),
    };
    let tekst =
        |t: &mut Tekening, waarde: String, x: f64, y: f64, mm: f64, naam: &str, code: &str| {
            let tekst = Text {
                value: waarde,
                insertion_point: Vector3::new(x, y, 0.0),
                height: mm * schaal,
                style: naam.to_string(),
                ..Text::default()
            };
            t.voeg_toe(EntityType::Text(tekst), &tekstlaag(code));
        };
    let kop = |waarde: &str| {
        let streep = if stijl.onderstreept { "%%U" } else { "" };
        format!("{streep}{waarde}")
    };
    let mut midden = y - stijl.vak_hoog / 2.0 * schaal;
    if !stijl.titel.trim().is_empty() {
        let mm = stijl.titel_mm();
        let onder = y - mm * schaal;
        let waarde = kop(stijl.titel.trim());
        tekst(&mut t, waarde, x, onder, mm, namen[1], &stijl.titelhoogte);
        midden = onder - stijl.stap * schaal;
    }

    let stap = stijl.stap;
    let mm = stijl.tekst_mm();
    let mut vorige: Option<f64> = None;
    for rij in rijen(regels, schaal, stijl) {
        let (breed, hoog) = match &rij {
            Rij::Kopje(_) => (0.0, stijl.vak_hoog),
            Rij::Regel(regel) => regel.maat(schaal, stijl),
        };
        // Wat in de vaste afstand past, krijgt die ook.
        let ruimte = |hoog: f64| hoog.max(stap - TUSSEN);
        midden -= match vorige {
            None => (hoog - stap).max(0.0) / 2.0,
            Some(vorige) if hoog <= stap - MARGE && vorige <= stap - MARGE => stap,
            Some(vorige) => (ruimte(vorige) + ruimte(hoog)) / 2.0 + TUSSEN,
        } * schaal;
        vorige = Some(hoog);
        let onder = midden - mm / 2.0 * schaal;
        match rij {
            Rij::Kopje(naam) => {
                let waarde = kop(&naam);
                tekst(&mut t, waarde, x, onder, mm, namen[0], &stijl.teksthoogte);
            }
            Rij::Regel(regel) => {
                teken_voorbeeld(&mut t, &regel.voorbeeld, x, midden, stijl);
                let naast = breed.max(stijl.voorbeeld_breed) + stijl.tussenruimte;
                let (waarde, x) = (regel.tekst.clone(), x + naast * schaal);
                tekst(&mut t, waarde, x, onder, mm, namen[0], &stijl.teksthoogte);
            }
        }
    }
    t
}

/// Een legenda met een paar vaste regels, in mm op papier.
pub(super) fn voorbeeldtekening(stijl: &Legendastijl) -> Tekening {
    let op = |laag: &str| EntityCommon {
        layer: laag.to_string(),
        ..EntityCommon::default()
    };
    let mut steen = Hatch::with_pattern(HatchPattern::new("ANSI31"));
    steen.common = op("N-WE-VH-OPENVERHARDING_BETONSTRAATSTEEN-A");
    let mut hoogte = Text {
        value: "+1.25".into(),
        height: 2.5,
        ..Text::default()
    };
    hoogte.common = op("N-WE-VH-HOOGTELABEL-T25");
    let mut put = Insert::new("PUT", Vector3::ZERO);
    put.common = op("N-WE-RI-DWA_PUT_INSPECTIE-S");
    let voorkant = "N-WE-VH-KANTOPSLUITING_VOORKANTBAND-G".to_string();
    let kleuren: Vec<String> = stijl.kleurregels().collect();
    let kleur = |wat: &str, anders: &str| kleur_uit(&kleuren, wat).unwrap_or(anders.into());
    let band = "trottoirband 130/150x250";
    let steensoort = "bss, kf, kv";
    let ondergrond = op("B-WE-OG-TOPOGRAFIE-G");
    let regels = [
        (
            "",
            0,
            BESTAAND.to_string(),
            Voorbeeld::Lijn(ondergrond, 0.0),
        ),
        (
            "",
            1,
            "projectgrens".to_string(),
            Voorbeeld::Lijn(op("N-WE-KG-GRENS_PROJECT-G"), 0.0),
        ),
        (
            "",
            4,
            "toekomstige hoogte".to_string(),
            Voorbeeld::Hoogte(hoogte),
        ),
        (
            "VH",
            0,
            format!("{band}, {}", kleur(band, "grijs")),
            Voorbeeld::Dubbel(op("N-WE-VH-KANTOPSLUITING_TROTTOIRBAND-G"), 0.75, voorkant),
        ),
        (
            "VH",
            2,
            format!("{steensoort}, kleur: {}", kleur(steensoort, "rood")),
            Voorbeeld::Vak(Box::new(steen)),
        ),
        (
            "RI",
            0,
            "DWA riool, PVC %%c250".to_string(),
            Voorbeeld::Lijn(op("N-WE-RI-DWA_TRANSPORTLEIDING_PVC_250-G"), 0.0),
        ),
        (
            "RI",
            1,
            "inspectieput".to_string(),
            Voorbeeld::Symbool(Box::new(put), [-1.5, -1.5, 1.5, 1.5]),
        ),
    ];
    let mut regels: Vec<Regel> = regels
        .into_iter()
        .filter(|(_, _, tekst, _)| !stijl.laat_weg(tekst))
        .map(|(groep, soort, tekst, voorbeeld)| {
            let plek = if groep.is_empty() {
                0
            } else {
                stijl.plek(groep)
            };
            Regel {
                volgorde: (plek, groep.to_string(), soort),
                tekst: stijl.schrijf(&tekst),
                voorbeeld,
                laag: String::new(),
                bestaand: false,
                beheerders: Vec::new(),
            }
        })
        .collect();
    regels.sort_by(|a, b| a.volgorde.cmp(&b.volgorde));
    teken(&regels, (0.0, 0.0), 1.0, stijl, ["", ""])
}

/// De tekening als plaatje van `maat` pixels: lijnen, teksten, een vakje met
/// schuine strepen voor een arcering en een rondje voor een symbool.
pub(super) fn als_schets(t: &Tekening, maat: [f32; 2]) -> Vec<SketchItem> {
    const RAND: f64 = 10.0;
    let mut hoek = (1.0_f64, -1.0_f64);
    for e in &t.objecten {
        match e {
            EntityType::Text(t) => {
                let breed = tekstbreedte(t.value.trim_start_matches("%%U"), t.height);
                hoek.0 = hoek.0.max(t.insertion_point.x + breed);
                hoek.1 = hoek.1.min(t.insertion_point.y);
            }
            EntityType::LwPolyline(l) => {
                for v in &l.vertices {
                    hoek = (hoek.0.max(v.location.x), hoek.1.min(v.location.y));
                }
            }
            _ => {}
        }
    }
    let per_mm = ((f64::from(maat[0]) - 2.0 * RAND) / hoek.0)
        .min((f64::from(maat[1]) - 2.0 * RAND) / -hoek.1)
        .min(5.0);
    let punt = |x: f64, y: f64| [(RAND + x * per_mm) as f32, (RAND - y * per_mm) as f32];
    let mut items = Vec::new();
    for e in &t.objecten {
        let laag = &e.common().layer;
        let eigen = match e.common().color {
            Color::Index(kleur) => Some(NlcsOpentoolPlugin::vulkleur_rgb(Vulkleur::Aci(kleur))),
            _ => None,
        };
        let van_laag = LayerName::parse(laag)
            .ok()
            .and_then(|l| status::spec_voor(&l, &l.status))
            .and_then(|spec| match laag_standaard(&spec)?.geldt.kleur {
                // Wit en zwart wisselen met de achtergrond.
                7 => None,
                kleur => Some(NlcsOpentoolPlugin::vulkleur_rgb(Vulkleur::Aci(
                    u8::try_from(kleur).ok()?,
                ))),
            });
        let color = eigen.or(van_laag);
        match e {
            EntityType::Text(t) => {
                let streep = t.value.strip_prefix("%%U");
                let text = streep.unwrap_or(&t.value).replace("%%c", "\u{d8}");
                let (x, y) = (t.insertion_point.x, t.insertion_point.y);
                if streep.is_some() {
                    let onder = y - t.height * 0.25;
                    items.push(SketchItem::Line {
                        from: punt(x, onder),
                        to: punt(x + tekstbreedte(&text, t.height), onder),
                        color,
                    });
                }
                items.push(SketchItem::Text {
                    at: punt(x, y + t.height * 1.15),
                    text,
                    size: (t.height * 1.3 * per_mm) as f32,
                    color,
                });
            }
            EntityType::LwPolyline(l) => items.push(SketchItem::Polyline {
                points: l
                    .vertices
                    .iter()
                    .map(|v| punt(v.location.x, v.location.y))
                    .collect(),
                closed: false,
                color,
            }),
            EntityType::Hatch(h) => {
                for rand in tekening::randen(h) {
                    let (x1, y1) = rand[0];
                    let (x2, y2) = rand[2];
                    let hoog = y2 - y1;
                    let mut x = x1;
                    while x + hoog <= x2 {
                        items.push(SketchItem::Line {
                            from: punt(x, y1),
                            to: punt(x + hoog, y2),
                            color,
                        });
                        x += 1.5;
                    }
                }
            }
            EntityType::Insert(i) => items.push(SketchItem::Arc {
                center: punt(i.insert_point.x, i.insert_point.y),
                radius: (1.5 * per_mm) as f32,
                start: 0.0,
                end: 360.0,
                color,
            }),
            _ => {}
        }
    }
    items
}

fn teken_voorbeeld(t: &mut Tekening, voorbeeld: &Voorbeeld, x: f64, y: f64, stijl: &Legendastijl) {
    let (breedte, hoogte) = (stijl.voorbeeld_breed * t.schaal, stijl.vak_hoog * t.schaal);
    let rechts = x + breedte;
    let mut lijn = |gemeen: &EntityCommon, y: f64, breed: f64| {
        t.lijn(&gemeen.layer, &[(x, y), (rechts, y)]);
        if let Some(EntityType::LwPolyline(l)) = t.objecten.last_mut() {
            l.common = uiterlijk(gemeen);
            l.constant_width = breed.min(hoogte);
            for v in &mut l.vertices {
                v.start_width = l.constant_width;
                v.end_width = l.constant_width;
            }
        }
    };
    match voorbeeld {
        Voorbeeld::Lijn(gemeen, breed) => lijn(gemeen, y, *breed),
        Voorbeeld::Riool(gemeen, riool) => {
            lijn(gemeen, y, 0.0);
            teken_labels(t, riool, x, y, breedte);
        }
        Voorbeeld::Rond(gemeen, straal) => {
            let midden = Vector3::new(x + breedte / 2.0, y, 0.0);
            let mut rond = acadrust::entities::Circle::from_center_radius(midden, *straal);
            rond.common = uiterlijk(gemeen);
            t.voeg_toe(EntityType::Circle(rond), &gemeen.layer);
        }
        Voorbeeld::Dubbel(gemeen, breed, ander) => {
            lijn(gemeen, y - breed / 2.0, 0.0);
            t.lijn(ander, &[(x, y + breed / 2.0), (rechts, y + breed / 2.0)]);
        }
        Voorbeeld::Vak(oud) => {
            let h = hoogte / 2.0;
            let vak = [(x, y - h), (rechts, y - h), (rechts, y + h), (x, y + h)];
            let mut nieuw = Hatch {
                pattern: if oud.is_solid {
                    HatchPattern::solid()
                } else {
                    oud.pattern.clone()
                },
                ..(**oud).clone()
            };
            nieuw.common = uiterlijk(&oud.common);
            nieuw.is_associative = false;
            nieuw.elevation = 0.0;
            nieuw.paths = vec![randpad(&vak, true)];
            nieuw.seed_points.clear();
            zet_recht(&mut nieuw, vak[0]);
            t.voeg_toe(EntityType::Hatch(Box::new(nieuw)), &oud.common.layer);
            if stijl.vakrand {
                t.lijn(LAAG_VAK, &[vak[0], vak[1], vak[2], vak[3], vak[0]]);
            }
        }
        Voorbeeld::Symbool(blok, [x1, y1, x2, y2]) => {
            let mut nieuw = (**blok).clone();
            nieuw.common = uiterlijk(&blok.common);
            let midden = x + breedte.max(x2 - x1) / 2.0;
            verschuif(&mut nieuw, midden - (x1 + x2) / 2.0, y - (y1 + y2) / 2.0);
            t.voeg_toe(EntityType::Insert(nieuw), &blok.common.layer);
        }
        Voorbeeld::Put(delen) => {
            let [x1, y1, x2, y2] = putmaat(delen);
            let midden = (
                x + (breedte.max(x2 - x1) - x1 - x2) / 2.0,
                y - (y1 + y2) / 2.0,
            );
            for (blok, _) in delen.iter() {
                let mut nieuw = blok.clone();
                nieuw.common = uiterlijk(&blok.common);
                let van = blok.insert_point;
                verschuif(&mut nieuw, midden.0 - van.x, midden.1 - van.y);
                t.voeg_toe(EntityType::Insert(nieuw), &blok.common.layer);
            }
        }
        Voorbeeld::Aansluiting(gemeen, delen) => {
            lijn(gemeen, y, 0.0);
            for (i, deel) in delen.iter().enumerate() {
                let Some((blok, [x1, y1, x2, y2])) = deel else {
                    continue;
                };
                let mut nieuw = blok.clone();
                nieuw.common = uiterlijk(&blok.common);
                let dx = if i == 0 { x - x1 } else { rechts - x2 };
                verschuif(&mut nieuw, dx, y - (y1 + y2) / 2.0);
                t.voeg_toe(EntityType::Insert(nieuw), &blok.common.layer);
            }
        }
        Voorbeeld::Inrit(delen) => {
            let breed: f64 = inritdelen(delen).map(|(_, m)| m[2] - m[0]).sum();
            let mut links = x + (breedte - breed).max(0.0) / 2.0;
            for (blok, [x1, y1, x2, y2]) in inritdelen(delen) {
                let mut nieuw = blok.clone();
                nieuw.common = uiterlijk(&blok.common);
                verschuif(&mut nieuw, links - x1, y - (y1 + y2) / 2.0);
                t.voeg_toe(EntityType::Insert(nieuw), &blok.common.layer);
                links += x2 - x1;
            }
        }
        Voorbeeld::Hoogte(oud) => {
            let mut nieuw = Text {
                rotation: 0.0,
                ..oud.clone()
            };
            nieuw.common = uiterlijk(&oud.common);
            nieuw.alignment_point = None;
            nieuw.horizontal_alignment = acadrust::entities::TextHorizontalAlignment::Left;
            nieuw.vertical_alignment = acadrust::entities::TextVerticalAlignment::Baseline;
            let breed = tekstbreedte(&oud.value, oud.height);
            nieuw.insertion_point =
                Vector3::new((x + rechts - breed) / 2.0, y - oud.height / 2.0, 0.0);
            t.voeg_toe(EntityType::Text(nieuw), &oud.common.layer);
        }
        Voorbeeld::Talud([kruin, lang, kort]) => {
            let boven = y + hoogte / 2.0;
            t.lijn(kruin, &[(x, boven), (rechts, boven)]);
            for i in 0..10 {
                let xi = x + (f64::from(i) + 0.5) * breedte / 10.0;
                let (laag, lengte) = if i % 2 == 0 {
                    (lang, hoogte)
                } else {
                    (kort, hoogte / 2.0)
                };
                t.lijn(laag, &[(xi, boven), (xi, boven - lengte)]);
            }
        }
    }
}

/// De labels van een leiding boven de lijn: de b.o.b. aan de uiteinden, het
/// materiaal en de diameter in het midden. Past dat niet naast elkaar, dan
/// staat de b.o.b. onder de lijn.
fn teken_labels(t: &mut Tekening, riool: &Riool, x: f64, y: f64, breedte: f64) {
    let letter = riool.letter();
    let boven = y + riool.los();
    let naast = if riool.past(breedte) {
        boven
    } else {
        y - riool.los() - letter
    };
    let begin = x + (breedte - riool.midden()) / 2.0;
    let plek = |label: Label| match label {
        Label::BobLinks => (x, naast),
        Label::BobRechts => (x + breedte - riool.breed(label), naast),
        Label::Materiaal => (begin, boven),
        Label::Diameter => (begin + riool.midden() - riool.breed(label), boven),
    };
    for drager in &riool.dragers {
        let laag = &drager.object.common().layer;
        match &drager.object {
            EntityType::Insert(oud) => {
                let mut nieuw = oud.clone();
                nieuw.common = uiterlijk(&oud.common);
                nieuw.rotation = 0.0;
                let midden = (x + breedte / 2.0, y);
                let weg = (midden.0 - oud.insert_point.x, midden.1 - oud.insert_point.y);
                verschuif(&mut nieuw, weg.0, weg.1);
                for (a, label) in nieuw.attributes.iter_mut().zip(&drager.labels) {
                    let (waarde, (px, py)) = match label {
                        Some((label, waarde)) => (waarde.as_str(), plek(*label)),
                        None => ("", midden),
                    };
                    a.set_value(waarde);
                    a.rotation = 0.0;
                    a.horizontal_alignment = acadrust::entities::HorizontalAlignment::Left;
                    a.vertical_alignment = acadrust::entities::VerticalAlignment::Baseline;
                    a.insertion_point = Vector3::new(px, py, 0.0);
                    a.alignment_point = a.insertion_point;
                }
                t.voeg_toe(EntityType::Insert(nieuw), laag);
            }
            EntityType::Text(oud) => {
                let Some((label, waarde)) = drager.labels.iter().flatten().next() else {
                    continue;
                };
                let (px, py) = plek(*label);
                let mut nieuw = Text {
                    value: waarde.clone(),
                    rotation: 0.0,
                    ..oud.clone()
                };
                nieuw.common = uiterlijk(&oud.common);
                nieuw.alignment_point = None;
                nieuw.horizontal_alignment = acadrust::entities::TextHorizontalAlignment::Left;
                nieuw.vertical_alignment = acadrust::entities::TextVerticalAlignment::Baseline;
                nieuw.insertion_point = Vector3::new(px, py, 0.0);
                t.voeg_toe(EntityType::Text(nieuw), laag);
            }
            _ => {}
        }
    }
}

/// Vraagt de plek van de legenda.
struct PlekKiezer {
    handles: Vec<Handle>,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for PlekKiezer {
    fn prompt(&self) -> String {
        "NLCS legenda: klik de linkerbovenhoek van de legenda".to_string()
    }

    fn on_point(&mut self, plek: [f64; 3]) -> CommandStep {
        let handles = std::mem::take(&mut self.handles);
        *self.keuze.lock().unwrap() = Some(Aangewezen::Legenda(handles, plek));
        CommandStep::Done
    }
}

impl NlcsOpentoolPlugin {
    /// Vraagt welke objecten in de legenda komen. Staat er al iets geselecteerd,
    /// dan volgt meteen de plek.
    pub(super) fn start_legenda(state: &mut PluginState, host: &mut dyn HostApi) {
        *state.wizard.aangewezen.lock().unwrap() = None;
        let handles = host.selection();
        if !handles.is_empty() {
            return Self::vraag_plek_legenda(state, host, handles);
        }
        host.start_interactive(Box::new(SelectieKiezer {
            vraag: "NLCS legenda: selecteer het stuk situatie en druk op Enter".to_string(),
            klaar: Box::new(Aangewezen::LegendaKeuze),
            direct: false,
            gekozen: Vec::new(),
            keuze: Arc::clone(&state.wizard.aangewezen),
        }));
    }

    pub(super) fn vraag_plek_legenda(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        handles: Vec<Handle>,
    ) {
        let _ = host.set_selection(&[]);
        host.start_interactive(Box::new(PlekKiezer {
            handles,
            keuze: Arc::clone(&state.wizard.aangewezen),
        }));
    }

    /// De uiterste punten van een geplaatst blok: links, onder, rechts, boven.
    pub(super) fn uitersten(host: &dyn HostApi, blok: &Insert, diepte: usize) -> Option<[f64; 4]> {
        let doc = host.document();
        let record = doc.block_records.get(&blok.block_name)?;
        let basis = record.base_point;
        let inhoud = host.entities_batch(&record.entity_handles).ok()?;
        let mut punten: Vec<(f64, f64)> = Vec::new();
        for e in inhoud.into_iter().flatten() {
            match &e {
                EntityType::Insert(i) if diepte < 4 => {
                    if let Some([x1, y1, x2, y2]) = Self::uitersten(host, i, diepte + 1) {
                        punten.extend([(x1, y1), (x2, y1), (x2, y2), (x1, y2)]);
                    }
                }
                EntityType::Hatch(h) => punten.extend(tekening::randen(h).into_iter().flatten()),
                EntityType::AttributeDefinition(_) | EntityType::Text(_) | EntityType::MText(_) => {
                }
                _ => {
                    if let Ok(lijn) = talud::als_lijn(&e, 0.1) {
                        punten.extend(lijn.punten.iter().map(|p| (p[0], p[1])));
                    }
                }
            }
        }
        let (sin, cos) = blok.rotation.sin_cos();
        let mut hoeken: Vec<(f64, f64)> = punten
            .into_iter()
            .map(|(x, y)| {
                let (x, y) = (
                    (x - basis.x) * blok.x_scale(),
                    (y - basis.y) * blok.y_scale(),
                );
                (
                    blok.insert_point.x + x * cos - y * sin,
                    blok.insert_point.y + x * sin + y * cos,
                )
            })
            .collect();
        // Een bob-maat heeft alleen tekst. Attributen staan al op hun plek.
        for a in &blok.attributes {
            let breed = tekstbreedte(a.get_value(), a.height);
            let links = a.horizontal_alignment == acadrust::entities::HorizontalAlignment::Left;
            let (plek, begin) = if links {
                (a.insertion_point, 0.0)
            } else {
                (a.alignment_point, -breed / 2.0)
            };
            let (sin, cos) = a.rotation.sin_cos();
            for (x, y) in [
                (begin, 0.0),
                (begin + breed, 0.0),
                (begin + breed, a.height),
                (begin, a.height),
            ] {
                hoeken.push((plek.x + x * cos - y * sin, plek.y + x * sin + y * cos));
            }
        }
        let mut grens: Option<[f64; 4]> = None;
        for (x, y) in hoeken {
            let g = grens.get_or_insert([x, y, x, y]);
            *g = [g[0].min(x), g[1].min(y), g[2].max(x), g[3].max(y)];
        }
        grens
    }

    pub(super) fn maak_legenda(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        handles: &[Handle],
        plek: [f64; 3],
    ) {
        match Self::probeer_legenda(state, host, handles, plek) {
            Ok(melding) => Self::info(
                state,
                host,
                &format!("NLCS legenda (experimenteel): {melding} Controleer de uitkomst."),
            ),
            Err(fout) => Self::error(state, host, &format!("NLCS legenda: {fout}")),
        }
    }

    fn probeer_legenda(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        handles: &[Handle],
        plek: [f64; 3],
    ) -> Result<String, String> {
        let mut objecten: Vec<EntityType> = host
            .entities_batch(handles)?
            .into_iter()
            .flatten()
            .collect();
        let stijl = legendastijl::huidig();
        let legenda = lees_legenda(host.document(), &stijl);
        let foute_lagen = zonder_foute_lagen(&mut objecten);
        let ondergrond = geeft_bestaand(&objecten);
        let lagen = host.document().layers.iter().map(|l| l.name.as_str());
        // Vooraan: van twee gelijke regels blijft de eerste staan.
        objecten.splice(0..0, bestaande_lijn(lagen, ondergrond));
        let (regels, onbekend) = {
            let host = &*host;
            regels(
                &objecten,
                &legenda,
                &stijl,
                &|laag| host.document().layers.contains(laag),
                &|blok| Self::uitersten(host, blok, 0),
            )
        };
        if !ondergrond && regels.iter().all(alleen_bestaand) {
            return Err(
                "in de selectie staat niets op een NLCS-laag dat in een legenda hoort.".to_string(),
            );
        }
        let units = Self::insert_units(state, host);
        let schaal_index = Self::ondergrond_schaal(state);
        let noemer = SCHAAL_UI[schaal_index]
            .1
            .and_then(|n| n.parse::<f64>().ok())
            .unwrap_or(200.0);
        let schaal = noemer * if units == 4 { 1.0 } else { 0.001 };
        let tekststijl = |code: &str| {
            let hoogte = TEKST_HOOGTE_OPTIES.iter().position(|o| o.code == code)?;
            tekst_stijl_voor(units, schaal_index, hoogte, false)
        };
        let (Some(letter), Some(titelletter)) = (
            tekststijl(&stijl.teksthoogte),
            tekststijl(&stijl.titelhoogte),
        ) else {
            return Err("bij deze schaal is er geen tekststijl.".to_string());
        };
        let namen = [letter.name.as_str(), titelletter.name.as_str()];
        let mut tekening = teken(&regels, (plek[0], plek[1]), schaal, &stijl, namen);
        tekening.draai((plek[0], plek[1]), Self::ucs_hoek(host));
        // Alleen een laag waar nog niets op staat, krijgt een kleur.
        let maak_grijs = tekening
            .objecten
            .iter()
            .any(|e| e.common().layer == LAAG_BESTAAND)
            && !host
                .document()
                .entities()
                .any(|e| e.common().layer == LAAG_BESTAAND);
        host.begin_undo_group("NLCS legenda");
        let gelukt = Self::tekststijl_erbij(host, &letter)
            .and_then(|()| Self::tekststijl_erbij(host, &titelletter))
            .and_then(|()| Self::plaats_tekening(state, host, tekening));
        let wit = |host: &dyn HostApi| {
            let laag = host.document().layers.get(LAAG_BESTAAND);
            laag.is_some_and(|l| l.color == Color::Index(7))
        };
        if gelukt.is_ok() && maak_grijs && wit(host) {
            // Lukt het niet, dan is de lijn wit; de legenda klopt verder wel.
            let _ = host.table_operation(TableOperation::LayerModify {
                config: LayerConfig {
                    name: LAAG_BESTAAND.to_string(),
                    color: Some(Color::Index(GRIJS)),
                    ..Default::default()
                },
            });
        }
        host.end_undo_group();
        gelukt?;
        let mut melding = match regels.len() {
            1 => format!("1 regel getekend, stijl {}, schaal 1:{noemer}.", stijl.naam),
            n => format!(
                "{n} regels getekend, stijl {}, schaal 1:{noemer}.",
                stijl.naam
            ),
        };
        if regels.iter().any(|r| r.tekst.contains("##")) {
            melding.push_str(" Vul de kleur en dikte op de plek van de ## zelf in.");
        }
        if !foute_lagen.is_empty() {
            const MEEST: usize = 5;
            let meer = match foute_lagen.len().saturating_sub(MEEST) {
                0 => String::new(),
                n => format!(" en nog {n}"),
            };
            let namen = foute_lagen[..foute_lagen.len().min(MEEST)].join(", ");
            melding.push_str(&format!(
                " Niet opgenomen, want de laagnaam klopt niet met de NLCS: {namen}{meer}."
            ));
        }
        if onbekend > 0 {
            melding.push_str(&format!(
                " {onbekend} objecten overgeslagen: die liggen niet op een NLCS-laag."
            ));
        }
        Ok(melding)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lijn(laag: &str) -> EntityType {
        let mut l = LwPolyline::from_points(vec![
            acadrust::types::Vector2::new(0.0, 0.0),
            acadrust::types::Vector2::new(5.0, 0.0),
        ]);
        l.common.layer = laag.into();
        EntityType::LwPolyline(l)
    }

    fn vak(laag: &str, patroon: &str) -> EntityType {
        let mut h = Hatch::with_pattern(HatchPattern::new(patroon));
        h.common.layer = laag.into();
        EntityType::Hatch(Box::new(h))
    }

    fn symbool(laag: &str, blok: &str) -> EntityType {
        let mut i = Insert::new(blok, Vector3::ZERO);
        i.common.layer = laag.into();
        EntityType::Insert(i)
    }

    fn voorbeeld() -> Vec<EntityType> {
        vec![
            symbool("N-WE-GR-BOOM-S", "NLCS_SYM_SGR-BOOM_LOOF-S"),
            vak("N-WE-VH-OPENVERHARDING_TEGEL-A", "AVH-TEGEL_300X300_HALFST"),
            vak(
                "N-WE-VH-OPENVERHARDING_BETONSTRAATSTEEN-A",
                "AVH-BSS_KEIFORMAAT_KEPER",
            ),
            symbool("N-WE-RI-KOLK-S", "N-SRI-KOLK-S"),
            lijn("N-WE-RI-DWA_TRANSPORTLEIDING_PVC_250-G"),
            lijn("N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-G"),
            lijn("N-WE-VH-KANTOPSLUITING_VOORKANTBAND-G"),
            lijn("N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-G"),
            lijn("N-WE-VH-KANTVERHARDING-G"),
            lijn("B-WE-OG-GEBOUW-G"),
            lijn("B-WE-OG-WEG-G"),
            lijn("X-XX-AL-VERWIJZING_DOORSNEDE-G"),
            lijn("0"),
        ]
    }

    fn gemaakt(legenda: &[&str]) -> (Vec<Regel>, usize) {
        met_stijl(legenda, &Legendastijl::default())
    }

    fn met_stijl(legenda: &[&str], stijl: &Legendastijl) -> (Vec<Regel>, usize) {
        let legenda: Vec<String> = legenda.iter().map(|r| r.to_string()).collect();
        regels(&voorbeeld(), &legenda, stijl, &|_| true, &|blok| {
            // De boom is 8 meter breed, de kolk 40 centimeter.
            let r = if blok.block_name.contains("BOOM") {
                4.0
            } else {
                0.2
            };
            Some([-r, -r, r, r])
        })
    }

    #[test]
    fn elke_soort_een_keer_en_op_volgorde() {
        let (regels, onbekend) = gemaakt(&[
            "trottoirband 130/150x250, grijs",
            "btt 300x300x50, kleur: grijs",
        ]);
        let teksten: Vec<&str> = regels.iter().map(|r| r.tekst.as_str()).collect();
        assert_eq!(
            teksten,
            [
                "bestaande situatie",
                "materiaalgrens",
                "trottoirband 130/150x250, grijs",
                "bss, kf, kv, kleur: ###",
                "btt 300x300x50, kleur: grijs",
                "boom loof",
                "DWA riool, PVC %%c250",
                "kolk",
            ]
        );
        assert_eq!(onbekend, 1);
    }

    #[test]
    fn overal_dezelfde_schrijfwijze() {
        for (van, naar) in [
            (
                "hwa kolkaansluitleiding pvc 125",
                "HWA kolkaansluitleiding, PVC %%c125",
            ),
            ("HWA huisaansluiting, PVC %%c125, incl. inlaat", ""),
            (
                "vwa perceelaansluitleiding gres 160mm",
                "DWA perceelaansluitleiding, gres %%c160",
            ),
            ("vuilwaterriool beton %%c500", "DWA riool, beton %%c500"),
            ("rwa uitlaatconstructie", "HWA uitlaatconstructie"),
            (
                "gas lage druk pe \u{f8}110 (vervalt)",
                "gas lage druk, PE %%c110 (vervalt)",
            ),
            ("hulp inlaat 125mm", "inlaat"),
            ("hulp inlaat kolk", ""),
            ("hulp ontstop", "ontstoppingsstuk"),
            ("kolk straat 02", "straatkolk, type ###"),
            (
                "kolk trottoir (tijdelijk)",
                "trottoirkolk, type ### (tijdelijk)",
            ),
            ("ophoogtebrengenput", "op hoogte brengen putrand met deksel"),
            ("weg lichtmast", "lichtmast"),
            ("meubilair wegmeubilair lichtmast", "lichtmast"),
            ("deksloof beton 200", ""),
            ("btt 300x300x60, kleur: grijs", ""),
        ] {
            let naar = if naar.is_empty() { van } else { naar };
            assert_eq!(netjes(van), naar);
            assert_eq!(netjes(naar), naar, "twee keer geeft hetzelfde");
        }
    }

    #[test]
    fn een_reeks_stenen_is_geen_symbool() {
        let blok = |naam: &str, laag: &str| {
            let mut blok = Insert::new(naam, Vector3::ZERO);
            blok.common.layer = laag.to_string();
            EntityType::Insert(blok)
        };
        let objecten = [
            blok(
                "*U310",
                "N-WE-VH-OPENVERHARDING_BETONSTRAATSTEEN_KEPER-A-200",
            ),
            blok("*U12", "N-WE-VH-KANTOPSLUITING_GELEIDEBAND-G"),
        ];
        assert_eq!(teksten(&objecten), ["kantopsluiting geleideband"]);
    }

    #[test]
    fn het_type_kolk_blijft_staan() {
        let oud = [
            "Straatkolk, type TBS 300".to_string(),
            "straatkolk, type ### (bestaand)".to_string(),
        ];
        let nieuw = type_uit(&oud, STRAATKOLK, false);
        assert_eq!(nieuw.as_deref(), Some("straatkolk, type TBS 300"));
        assert_eq!(type_uit(&oud, STRAATKOLK, true), None);
        assert_eq!(type_uit(&oud, TROTTOIRKOLK, false), None);
    }

    /// Alsof het uit een KLIC-melding komt.
    fn klic(mut e: EntityType, beheerder: &str) -> EntityType {
        let mut record = acadrust::xdata::ExtendedDataRecord::new(klic::XDATA_KLIC);
        record.add_value(acadrust::xdata::XDataValue::String(format!(
            "beheerder={beheerder}"
        )));
        e.common_mut().extended_data.add_record(record);
        e
    }

    fn teksten(objecten: &[EntityType]) -> Vec<String> {
        let stijl = Legendastijl::default();
        let maat = |_: &Insert| Some([-1.0, -1.0, 1.0, 1.0]);
        let (regels, _) = regels(objecten, &[], &stijl, &|_| true, &maat);
        regels.into_iter().map(|r| r.tekst).collect()
    }

    #[test]
    fn klic_met_de_netbeheerder_erbij() {
        let onbekend = |laag: &str| {
            let mut c = acadrust::entities::Circle::new();
            c.common.layer = laag.into();
            EntityType::Circle(c)
        };
        let objecten = [
            klic(lijn("B-OI-KL-DATA_GLASVEZEL-G"), "Ziggo B.V."),
            klic(lijn("B-OI-KL-DATA_GLASVEZEL-G"), "KPN B.V."),
            klic(lijn("B-OI-KL-DATA_GLASVEZEL-G"), "KPN B.V."),
            klic(
                lijn("B-OI-KL-ET_LS_LIANDER NV-G"),
                "Liander N.V. Pac 2Ai68G2",
            ),
            klic(lijn("B-OI-KL-ET_LS_STEDIN BV-G"), "Stedin B.V."),
            klic(lijn("B-OI-KL-ET_LS-M"), "Stedin B.V."),
            klic(lijn("B-OI-RI-DWA_RIOOLLEIDING_PVC-G"), "Gemeente Hier"),
            klic(onbekend("B-OI-RI-OVERIG_ONBEKEND-G"), "Gemeente Hier"),
            klic(
                symbool(
                    "B-OI-KL-GAS_HULPSTUK-S",
                    "NLCS_SYM_SKL-WTB_HULP_MATERIAAL-SO",
                ),
                "Stedin B.V.",
            ),
        ];
        assert_eq!(
            teksten(&objecten),
            [
                "DWA riool PVC (Gemeente Hier)",
                "onbekend punt (Gemeente Hier)",
                "data glasvezel (KPN, Ziggo)",
                "laagspanning (Liander)",
                "laagspanning (Stedin)",
                "gas materiaalovergang (Stedin)",
            ]
        );
    }

    #[test]
    fn bestaand_alleen_als_het_ook_nieuw_voorkomt() {
        let (oud, nieuw) = ("B-WE-GR-HAAG-G", "N-WE-GR-HAAG-G");
        assert_eq!(teksten(&[lijn(oud)]), ["haag"]);
        assert_eq!(
            teksten(&[lijn(oud), lijn(nieuw)]),
            ["haag (bestaand)", "haag"]
        );
    }

    #[test]
    fn bestaande_situatie_komt_uit_de_tekening() {
        let laag = |lagen: &[&str], geselecteerd| {
            bestaande_lijn(lagen.iter().copied(), geselecteerd).map(|e| e.common().layer.clone())
        };
        let bgt = "B-WE-OG-TOPOGRAFIE_BGT-G";
        let lagen = ["0", "N-WE-OG-TOPOGRAFIE_BGT-G", "B-WE-OG-BEBOUWING-G", bgt];
        assert_eq!(laag(&lagen, true).as_deref(), Some(bgt));
        assert_eq!(laag(&lagen, false).as_deref(), Some(bgt));
        assert_eq!(laag(&lagen[..3], true), None);
        assert_eq!(laag(&lagen[..3], false).as_deref(), Some(lagen[2]));
        let nieuw = bestaande_lijn(["0"].into_iter(), false).unwrap();
        assert_eq!(nieuw.common().layer, "B-WE-OG-TOPOGRAFIE-G");
        assert_eq!(nieuw.common().color, Color::ByLayer);
    }

    #[test]
    fn bestaande_situatie_ook_bij_een_hulplijn_of_tekst() {
        let op = |mut e: EntityType, laag: &str| {
            e.common_mut().layer = laag.to_string();
            e
        };
        let hulp = "B-WE-OG-CONSTRUCTIELIJN-G";
        let ondergrond = "B-WE-OG-TOPOGRAFIE-G";
        let xline = || EntityType::XLine(Default::default());
        let tekst = || EntityType::Text(Text::default());
        assert!(geeft_bestaand(&[lijn(ondergrond)]));
        assert!(!geeft_bestaand(&[lijn(hulp), op(xline(), hulp)]));
        assert!(!geeft_bestaand(&[op(xline(), ondergrond)]));
        assert!(!geeft_bestaand(&[op(tekst(), "B-WE-OG-TOPOGRAFIE-T25")]));
        // De hulplijn is ook geen voorbeeld voor de ondergrond.
        let voorbeeld = bestaande_lijn([hulp].into_iter(), false).unwrap();
        assert_eq!(voorbeeld.common().layer, ondergrond);
    }

    #[test]
    fn inritband_is_een_regel_met_alle_delen() {
        let laag = "N-WE-VH-KANTOPSLUITING_ELEMENT_INRIT-S";
        let deel = |kant: &str| {
            let naam = format!("SVH-INRITELEMENT_130 150_600X200X300_{kant}");
            symbool(laag, &naam)
        };
        let objecten = [
            deel("RECHTS"),
            deel("MIDDEN"),
            deel("LINKS"),
            deel("MIDDEN"),
        ];
        let (regels, _) = regels(&objecten, &[], &Legendastijl::default(), &|_| true, &|b| {
            let (x, y) = (b.insert_point.x, b.insert_point.y);
            Some([x, y, x + 0.3, y + 0.5])
        });
        assert_eq!(regels.len(), 1);
        assert_eq!(regels[0].tekst, "inritbanden 600x200x300");
        let stijl = Legendastijl::default();
        let t = teken(&regels, (0.0, 0.0), 0.2, &stijl, ["", ""]);
        let blokken: Vec<(&str, f64)> = t
            .objecten
            .iter()
            .filter_map(|e| match e {
                EntityType::Insert(i) => {
                    Some((i.block_name.rsplit_once('_').unwrap().1, i.insert_point.x))
                }
                _ => None,
            })
            .collect();
        let kanten: Vec<&str> = blokken.iter().map(|b| b.0).collect();
        assert_eq!(kanten, ["LINKS", "MIDDEN", "MIDDEN", "MIDDEN", "RECHTS"]);
        for paar in blokken.windows(2) {
            assert!((paar[1].1 - paar[0].1 - 0.3).abs() < 1e-9);
        }
        assert_eq!(
            inritband("SVH-INRITELEMENT_180 200_160X500X1000_HIJSOOG_LINKS"),
            Some(("inritbanden 160x500x1000 hijsoog".to_string(), 0))
        );
    }

    /// Een blok met attributen, zoals bij een streng.
    fn met_labels(laag: &str, labels: &[(&str, &str)]) -> EntityType {
        let EntityType::Insert(mut i) = symbool(laag, "*U1") else {
            unreachable!()
        };
        for (tag, waarde) in labels {
            let a = acadrust::entities::AttributeEntity {
                tag: tag.to_string(),
                value: waarde.to_string(),
                height: 0.36,
                ..Default::default()
            };
            i.attributes.push(a);
        }
        EntityType::Insert(i)
    }

    #[test]
    fn leidingen_van_een_stelsel_staan_op_een_regel() {
        let leiding = |wat: &str| lijn(&format!("N-WE-RI-{wat}-G"));
        let label = |stelsel: &str| {
            met_labels(
                &format!("N-WE-RI-{stelsel}_STROOMRICHTING-S"),
                &[
                    ("MAT", "PVC"),
                    ("DIA", "%%c250 - 1:1000 - 14m"),
                    ("JVA", ""),
                    ("BOBL", "-4.72"),
                    ("BOBR", "-4.74"),
                ],
            )
        };
        let objecten = [
            leiding("HWA_TRANSPORTLEIDING_PVC_250"),
            leiding("HWA_TRANSPORTLEIDING_PVC_315"),
            leiding("HWA_TRANSPORTLEIDING_PVC_400"),
            leiding("VWA_TRANSPORTLEIDING_PVC_250"),
            leiding("DRAINAGE_DRAIN_PVC_160"),
            leiding("DRAINAGE_DRAIN_PVC_200"),
            label("HWA"),
            label("HWA"),
            label("VWA"),
            met_labels(
                "N-WE-RI-DRAINAGE_ALGEMEEN-T25",
                &[("DRAIN_MAT_EN_DIA", "PP %%c160 - 42m")],
            ),
            met_labels("N-WE-RI-DRAINAGE_BOB-S", &[("DRAIN_BOB", "-2.53")]),
        ];
        let lijst = "incl. materiaal, diameter en b.o.b. maat";
        let drain = "drain, incl. materiaal, diameter en b.o.b. maat";
        assert_eq!(
            teksten(&objecten),
            [
                drain.to_string(),
                format!("DWA riool, {lijst}"),
                format!("HWA riool, {lijst}")
            ]
        );
        // Zonder de diameter in de tekening blijft elke diameter staan.
        assert_eq!(
            teksten(&objecten[..4]),
            [
                "DWA riool, PVC %%c250",
                "HWA riool, PVC %%c250",
                "HWA riool, PVC %%c315",
                "HWA riool, PVC %%c400"
            ]
        );
    }

    #[test]
    fn labels_staan_los_van_elkaar_op_de_lijn() {
        let objecten = [
            lijn("N-WE-RI-HWA_TRANSPORTLEIDING_PVC_250-G"),
            met_labels(
                "N-WE-RI-HWA_STROOMRICHTING-S",
                &[
                    ("MAT", "PVC"),
                    ("DIA", "250 - 9m"),
                    ("BOBL", "-4.72"),
                    ("BOBR", "-4.74"),
                ],
            ),
        ];
        for breed in [26.5, 18.0] {
            let stijl = Legendastijl {
                voorbeeld_breed: breed,
                titel: String::new(),
                ..Legendastijl::default()
            };
            let (regels, _) = regels(&objecten, &[], &stijl, &|_| true, &|_| None);
            let t = teken(&regels, (0.0, 0.0), 0.2, &stijl, ["", ""]);
            let blok = t.objecten.iter().find_map(|e| match e {
                EntityType::Insert(i) => Some(i),
                _ => None,
            });
            let vakken: Vec<(f64, f64, f64)> = blok
                .unwrap()
                .attributes
                .iter()
                .map(|a| {
                    let (x, y) = (a.insertion_point.x, a.insertion_point.y);
                    (x, x + tekstbreedte(a.get_value(), a.height), y)
                })
                .collect();
            assert_eq!(blok.unwrap().attributes[1].get_value(), "%%c250");
            for (i, a) in vakken.iter().enumerate() {
                assert!(a.0 >= -1e-9 && a.1 <= breed * 0.2 + 1e-9, "{vakken:?}");
                for b in &vakken[i + 1..] {
                    let naast = a.1 < b.0 || b.1 < a.0;
                    assert!(naast || (a.2 - b.2).abs() > 0.36, "{vakken:?}");
                }
            }
        }
    }

    #[test]
    fn putten_en_huisaansluitingen_staan_bij_hun_stelsel() {
        let put = |stelsel: &str| {
            symbool(
                &format!("N-WE-RI-{stelsel}_RIOOLPUT-S"),
                "SRI-PUT_INSPECTIE-SO",
            )
        };
        let hulp = |stelsel: &str, wat: &str| {
            symbool(
                &format!("N-WE-RI-{stelsel}_HULPSTUK-S"),
                &format!("SRI-HULP_{wat}-SO"),
            )
        };
        let nummer = |stelsel: &str, hoogte: &str| {
            met_labels(
                &format!("N-WE-RI-{stelsel}_PUTNUMMER-S"),
                &[("PUTNR", "P1"), ("PUTHGT", hoogte)],
            )
        };
        let objecten = [
            put("HWA"),
            put("VWA"),
            symbool("N-WE-RI-DRAINAGE_PUT-S", "SRI-DRAIN_PUT-SO"),
            nummer("HWA", "-3.17"),
            nummer("VWA", ""),
            nummer("DRAINAGE", "-3.15"),
            lijn("N-WE-RI-HWA_HUISAANSLUITING_PVC_125-G"),
            lijn("N-WE-RI-VWA_UITLEGGER-G"),
            lijn("N-WE-RI-HWA_PUTNUMMER-S"),
            hulp("HWA", "INLAAT_125MM"),
            hulp("HWA", "ONTSTOP"),
            hulp("VWA", "ONTSTOP"),
        ];
        let regels = |objecten: &[EntityType]| {
            let stijl = Legendastijl::default();
            let maat = |i: &Insert| {
                let p = i.insert_point;
                Some([p.x - 1.0, p.y - 0.5, p.x + 1.0, p.y + 0.5])
            };
            super::regels(objecten, &[], &stijl, &|_| true, &maat).0
        };
        let teksten: Vec<String> = regels(&objecten).into_iter().map(|r| r.tekst).collect();
        assert_eq!(
            teksten,
            [
                "drain put, incl. putnummer en dekselhoogte",
                "DWA huisaansluiting, incl. ontstoppingsstuk",
                "DWA inspectieput, incl. putnummer",
                "HWA huisaansluiting, PVC %%c125, incl. inlaat en ontstoppingsstuk",
                "HWA inspectieput, incl. putnummer en dekselhoogte",
            ]
        );
        // Het nummer staat op dezelfde plek als de put, de hulpstukken aan de
        // uiteinden van de lijn.
        let stijl = Legendastijl::default();
        let t = teken(&regels(&objecten), (0.0, 0.0), 0.2, &stijl, ["", ""]);
        let op = |deel: &str| -> Vec<(f64, f64)> {
            let blokken = t.objecten.iter().filter_map(|e| match e {
                EntityType::Insert(i) if i.common.layer.contains(deel) => {
                    Some((i.insert_point.x, i.insert_point.y))
                }
                _ => None,
            });
            blokken.collect()
        };
        assert_eq!(op("HWA_RIOOLPUT"), op("HWA_PUTNUMMER"));
        let hulpstukken = op("HWA_HULPSTUK");
        let rechts = stijl.voorbeeld_breed * 0.2 - 1.0;
        assert!((hulpstukken[0].0 - 1.0).abs() < 1e-9, "{hulpstukken:?}");
        assert!((hulpstukken[1].0 - rechts).abs() < 1e-9, "{hulpstukken:?}");
        // Zonder put of leiding houdt elk symbool zijn eigen regel.
        let los = [nummer("HWA", "-3.17"), hulp("HWA", "ONTSTOP")];
        let teksten: Vec<String> = regels(&los).into_iter().map(|r| r.tekst).collect();
        assert_eq!(teksten, ["HWA putnummer", "ontstoppingsstuk"]);
    }

    #[test]
    fn arcering_ligt_recht_in_de_hoek_van_het_vakje() {
        use acadrust::entities::HatchPatternLine;
        let graden = |g: f64| g.to_radians();
        let mut h = Hatch::with_pattern(HatchPattern::new("EIGEN_KEPER"));
        h.pattern.add_line(HatchPatternLine {
            angle: graden(45.0),
            base_point: Vector2::new(0.0, 0.0),
            offset: Vector2::new(0.105, 0.0),
            dash_lengths: vec![0.315, -0.105],
        });
        h.pattern.add_line(HatchPatternLine {
            angle: graden(135.0),
            base_point: Vector2::new(0.07, 0.07),
            offset: Vector2::new(0.0, 0.105),
            dash_lengths: vec![0.315, -0.105],
        });
        let recht = h.pattern.clone();
        h.set_pattern_angle(graden(33.0));
        zet_recht(&mut h, (10.0, 20.0));
        assert_eq!(h.pattern_angle, 0.0);
        for (nu, eerst) in h.pattern.lines.iter().zip(&recht.lines) {
            assert!((nu.angle - eerst.angle).abs() < 1e-9);
            assert!((nu.base_point.x - eerst.base_point.x - 10.0).abs() < 1e-9);
            assert!((nu.base_point.y - eerst.base_point.y - 20.0).abs() < 1e-9);
            assert!((nu.offset.x - eerst.offset.x).abs() < 1e-9);
        }
    }

    /// Elke afmeting in de bibliotheek, voor elke status.
    #[test]
    fn elke_inritband_uit_de_bibliotheek_heeft_drie_delen() {
        let map = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/nlcs/symbolen/autocad");
        let mut delen: BTreeMap<String, [usize; 3]> = BTreeMap::new();
        for groep in std::fs::read_dir(map).unwrap().flatten() {
            let Ok(bestanden) = std::fs::read_dir(groep.path()) else {
                continue;
            };
            for bestand in bestanden.flatten() {
                let pad = bestand.path();
                let naam = pad.file_stem().unwrap().to_string_lossy();
                if naam.contains("INRITELEMENT") {
                    let (tekst, deel) = inritband(&naam).unwrap_or_else(|| panic!("{naam}"));
                    delen.entry(tekst).or_default()[deel] += 1;
                }
            }
        }
        assert_eq!(delen.len(), 11);
        for (tekst, [links, midden, rechts]) in delen {
            assert!(links > 0 && links == midden && links == rechts, "{tekst}");
        }
    }

    #[test]
    fn foute_laagnaam_komt_niet_in_de_legenda() {
        let mut objecten = vec![
            lijn("N-WE-AS-ASWEG"),
            lijn("N-WE-AM-AS-G"),
            lijn("Kader"),
            lijn("N-WE-XX-M"),
        ];
        assert_eq!(zonder_foute_lagen(&mut objecten), ["N-WE-AS-ASWEG"]);
        // Kader telt straks mee bij wat niet op een NLCS-laag ligt.
        assert_eq!(objecten.len(), 2);
    }

    #[test]
    fn een_vlak_staat_er_niet_ook_als_lijn_in() {
        let niets: [&str; 0] = [];
        let tegel = "N-WE-VH-OPENVERHARDING_TEGEL_HALFST_60";
        for element in ["A-200", "A", "V", "G"] {
            assert_eq!(teksten(&[lijn(&format!("{tegel}-{element}"))]), niets);
        }
        assert_eq!(
            teksten(&[lijn("N-WE-VH-VERHARDING_SBS_KF_EV-A-parkeren")]),
            niets
        );
        assert_eq!(teksten(&[lijn("N-WE-VH-KANTVERHARDING-G")]).len(), 1);
        // Beplanting is een vlak; de rand alleen zegt niets.
        let rand = || lijn("N-WE-GR-BEPLANTING-G");
        let vulling = vak("N-WE-GR-BEPLANTING-A-200", "AGR-BEPLANTING_SOORT_01-SO");
        assert_eq!(teksten(&[rand(), lijn("N-WE-GR-BOMENGROND-G")]), niets);
        let (regels, _) = regels(
            &[rand(), vulling],
            &[],
            &Legendastijl::default(),
            &|_| true,
            &|_| None,
        );
        assert_eq!(regels.len(), 1);
        assert!(matches!(regels[0].voorbeeld, Voorbeeld::Vak(_)));
        // Een haag en een wortelscherm blijven een lijn, ook met een vulling.
        let haag = [vak("N-WE-GR-HAAG-A", "SOLID"), lijn("N-WE-GR-HAAG-G")];
        let (regels, _) = super::regels(&haag, &[], &Legendastijl::default(), &|_| true, &|_| None);
        assert_eq!(regels.len(), 1);
        assert!(matches!(regels[0].voorbeeld, Voorbeeld::Lijn(..)));
        assert_eq!(teksten(&[lijn("N-WE-GR-WORTELSCHERM-G")]), ["wortelscherm"]);
        // Een arcering op de laag van de band zelf laat de band staan.
        let band = "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G";
        assert!(teksten(&[lijn(band), vak(band, "ANSI31")])
            .iter()
            .any(|t| t.starts_with("trottoirband")));
    }

    #[test]
    fn laag_zonder_object_hoort_er_niet_in() {
        let niets: [&str; 0] = [];
        assert_eq!(teksten(&[vak("N-WE-AM-M", "ANSI31")]), niets);
        assert_eq!(teksten(&[lijn("N-WE-AM-G"), lijn("N-WE-AM-M")]), niets);
        assert_eq!(teksten(&[lijn("X-XX-AL-M-200"), vak("N-WE-AM-M-50", "ANSI31")]), niets);
        assert_eq!(teksten(&[lijn("N-WE-AM-AS-G")]), ["as van de weg"]);
    }

    #[test]
    fn symbolen_staan_recht() {
        let kwart = std::f64::consts::FRAC_PI_2;
        let mut pijl = Insert::new(
            "NLCS_SYM_SRI-STROOMRICHTING-SO",
            Vector3::new(5.0, 5.0, 0.0),
        );
        pijl.rotation = kwart;
        recht(&mut pijl);
        assert_eq!(pijl.rotation, 0.0);

        // Een tekst die in het blok zelf al 30 graden staat.
        let mut hoogte = Insert::new("NLCS_SYM_SRI-PUTDEKSELHOOGTE-SO", pijl.insert_point);
        hoogte.rotation = kwart;
        let mut tekst = acadrust::entities::AttributeEntity::new("PUTHGT".into(), "-1.02".into());
        tekst.rotation = kwart + 0.5;
        tekst.insertion_point = Vector3::new(5.0, 7.0, 0.0);
        hoogte.attributes.push(tekst);
        recht(&mut hoogte);
        let tekst = &hoogte.attributes[0];
        assert!(tekst.rotation.abs() < 1e-9 && (hoogte.rotation + 0.5).abs() < 1e-9);
        let plek = tekst.insertion_point;
        assert!((plek.x - 5.0 - 2.0 * 0.5_f64.cos()).abs() < 1e-9);
        assert!((plek.y - 5.0 + 2.0 * 0.5_f64.sin()).abs() < 1e-9);
    }

    #[test]
    fn vaste_afstand_en_grote_symbolen_onderaan() {
        let (regels, _) = gemaakt(&[]);
        let t = teken(
            &regels,
            (100.0, 50.0),
            0.2,
            &Legendastijl::default(),
            ["S", "T"],
        );
        let teksten: Vec<(String, f64, f64)> = t
            .objecten
            .iter()
            .filter_map(|e| match e {
                EntityType::Text(t) => {
                    Some((t.value.clone(), t.insertion_point.x, t.insertion_point.y))
                }
                _ => None,
            })
            .collect();
        // Titel, zeven gewone regels en de boom.
        assert_eq!(teksten.len(), 9);
        for w in teksten[1..8].windows(2) {
            assert!((w[0].2 - w[1].2 - 1.5).abs() < 1e-9, "{w:?}");
        }
        let boom = teksten.last().unwrap();
        assert_eq!(boom.0, "boom loof");
        assert!(teksten[7].2 - boom.2 > 4.0);
        // De tekst staat rechts van de brede boom.
        assert!(boom.1 > 108.0 && (teksten[1].1 - 106.45).abs() < 1e-9);
        // Geen enkel object ligt buiten de kolom.
        for e in &t.objecten {
            if let EntityType::LwPolyline(l) = e {
                assert!(l
                    .vertices
                    .iter()
                    .all(|v| (100.0..=105.3 + 1e-9).contains(&v.location.x)));
            }
        }
    }

    #[test]
    fn stijl_met_kopjes_eigen_woorden_en_volgorde() {
        let stijl = Legendastijl {
            titel: String::new(),
            kopjes: true,
            volgorde: vec!["RI".into(), "GR".into()],
            omschrijvingen: [
                ("kolk", "straatkolk"),
                ("materiaalgrens", "-"),
                ("riolering", "Riool"),
            ]
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .to_vec(),
            ..Default::default()
        };
        let (regels, _) = met_stijl(&[], &stijl);
        let t = teken(&regels, (0.0, 0.0), 0.2, &stijl, ["S", "T"]);
        let teksten: Vec<&str> = t
            .objecten
            .iter()
            .filter_map(|e| match e {
                EntityType::Text(t) => Some(t.value.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(
            teksten,
            [
                "%%UAlgemeen",
                "bestaande situatie",
                "%%URiool",
                "DWA riool, PVC %%c250",
                "straatkolk",
                "%%UGroen",
                "boom loof",
                "%%UVerhardingen",
                "trottoirband 130/150x250, kleur: ###",
                "bss, kf, kv, kleur: ###",
                "btt 300x300x##, kleur: ###",
            ]
        );
    }

    #[test]
    fn voorbeeld_past_in_het_plaatje() {
        let breed = Legendastijl {
            voorbeeld_breed: 100.0,
            stap: 40.0,
            kopjes: true,
            ..Default::default()
        };
        for stijl in [Legendastijl::default(), breed] {
            let items = als_schets(&voorbeeldtekening(&stijl), [400.0, 440.0]);
            let binnen =
                |p: &[f32; 2]| p[0] >= 0.0 && p[0] <= 400.0 && p[1] >= 0.0 && p[1] <= 440.0;
            let mut teksten = 0;
            for item in &items {
                match item {
                    SketchItem::Line { from, to, .. } => assert!(binnen(from) && binnen(to)),
                    SketchItem::Polyline { points, .. } => assert!(points.iter().all(binnen)),
                    SketchItem::Text { at, .. } => {
                        teksten += 1;
                        assert!(binnen(at));
                    }
                    SketchItem::Arc { center, .. } => assert!(binnen(center)),
                }
            }
            assert!(teksten >= 7);
        }
    }

    #[test]
    fn banden_uit_de_naam_van_het_object() {
        let tb = band("KANTOPSLUITING_TROTTOIRBAND_130X150").unwrap();
        assert_eq!(
            (tb.naam.as_str(), tb.kort.as_str()),
            ("trottoirband 130/150x250", "tb 130/150x250")
        );
        assert_eq!((tb.breedte, tb.hoogte), (0.15, 0.25));
        assert_eq!(
            band("KANTOPSLUITING_TROTTOIRBAND_130X150_160")
                .unwrap()
                .kort,
            "tb 130/150x160"
        );
        let ob = band("KANTOPSLUITING_OPSLUITBAND_100X200").unwrap();
        assert_eq!(
            (ob.kort.as_str(), ob.breedte, ob.hoogte),
            ("ob 100x200", 0.1, 0.2)
        );
        assert_eq!(band("KANTOPSLUITING_VOORKANTBAND"), None);
    }

    #[test]
    fn kleur_en_dikte_uit_een_bestaande_legenda() {
        let legenda = [
            "bss, kf, grijs, 5-streks in bocht",
            "bss, kf, kv, kleur: rood",
            "btt 300x300x50, kleur: grijs",
            "opsluitband 100x200, grijs",
            "sbs, df, kv, kleur: ###",
        ]
        .map(String::from);
        assert_eq!(kleur_uit(&legenda, "bss, kf, kv").as_deref(), Some("rood"));
        assert_eq!(kleur_uit(&legenda, "ob 100x200").as_deref(), Some("grijs"));
        assert_eq!(kleur_uit(&legenda, "sbs, df, kv"), None);
        assert_eq!(
            tegel_uit(&legenda, "btt 300x300"),
            Some((50, Some("grijs".into())))
        );
        assert_eq!(tegel_uit(&legenda, "btt 500x500"), None);
        let los = ["btt, 300x300x60, hv, rood".to_string()];
        assert_eq!(
            tegel_uit(&los, "btt 300x300"),
            Some((60, Some("rood".into())))
        );
        // Een legenda van een ander bureau, met materiaal en een toelichting.
        let ander = [
            "Opsluitband 100x200 mm,  beton, kleur grijs  -d = kleur donkergrijs",
            "Trottoirband 130/150x250 mm, beton, grijs",
        ]
        .map(String::from);
        assert_eq!(kleur_uit(&ander, "ob 100x200").as_deref(), Some("grijs"));
        assert_eq!(
            kleur_uit(&ander, "tb 130/150x250").as_deref(),
            Some("grijs")
        );
    }
}
