//! Dwarsprofiel uit de situatie: leest wat een doorsnedelijn kruist en tekent
//! het profiel op schaal 1:50. De regels staan in gewone taal in
//! docs/dwarsdoorsnede.md.

use super::*;
use acadrust::entities::{
    AttachmentPoint, Circle, Dimension, DimensionLinear, Hatch, HatchPattern, LwVertex, MText,
};
use acadrust::types::{Transform, Transparency, Vector2};
use legenda::{band, kleur_uit, stenen, tegel_uit};
use ocs_plugin_api::host::Document;
use std::f64::consts::FRAC_PI_2;
use tekening::{nlcs_patroon, randen, tekstbreedte, Tekening};

pub(super) const CMD_VO: &str = "NLCS_DWARSPROFIEL_VO";
pub(super) const CMD_DO: &str = "NLCS_DWARSPROFIEL_DO";
/// Een auto op de weg.
pub(super) const ICOON_VO: &str = r##"<path d="M3.5 18.5H20.5M5 15.5V12L7.5 11.2L9.5 8H15L17.5 11.2L19 12V15.5Z"/><path stroke="#fefefe" stroke-width="1.2" d="M7 16.5H9M15 16.5H17"/>"##;
/// Een weg met banden en het pakket eronder.
pub(super) const ICOON_DO: &str = r##"<path d="M3.5 9H6V11L12 9.6L18 11V9H20.5"/><path stroke="#fefefe" stroke-width="1.2" d="M6 14L12 12.6L18 14M4.5 18H19.5"/>"##;

/// Waar het profiel voor is; de gebruiker kiest dat met de knop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ontwerp {
    /// Voorontwerp: waar elke strook voor is, met een auto, fietser en voetganger.
    Vo,
    /// Definitief ontwerp: het materiaal en de opbouw.
    Do,
}

impl Ontwerp {
    fn naam(self) -> &'static str {
        match self {
            Ontwerp::Vo => "VO",
            Ontwerp::Do => "DO",
        }
    }
}

/// De tool is nog niet voor iedereen: hij staat er alleen als in deze map met
/// instellingen `proef-dwarsprofiel.txt` staat (keuze van Guido, 2027-01-01).
pub(super) fn aan() -> bool {
    settings_dir().join("proef-dwarsprofiel.txt").is_file()
}

const NOEMER: &str = "50";
const STEEN_DIKTE: f64 = 0.08;
/// Als de legenda geen dikte noemt.
const TEGEL_DIKTE: f64 = 0.05;
/// Zo ver onder de bovenkant begint de schuine kant.
const ZICHT: f64 = 0.10;
/// Bovenkant (schuine kant) van de 130/150: 2 cm smaller dan de voet.
const BAND_SCHUIN: f64 = 0.02;
const STRAATLAAG: f64 = 0.05;
const FUNDERING: f64 = 0.25;
/// Een strek van een molgoot: een betonstraatsteen op zijn smalle breedte. De
/// middelste liggen lager dan de buitenste.
const STREK: f64 = 0.105;
const GOOT_DIEP: f64 = 0.01;
const GOOT_MAX: f64 = 1.0;
const HAAG_HOOG: f64 = 0.80;
const HAAG_MAX: f64 = 3.0;
/// Een "wal" tot deze breedte is een haag op de verkeerde laag.
const WAL_MAX: f64 = 1.5;
const TEELGROND: f64 = 0.50;
/// Dikte van een betonplaat of mammoettegel.
const PLAAT_DIKTE: f64 = 0.12;
/// Zo ver naast de doorsnede telt een boom mee om een strook groen te noemen.
const BOOM_VER: f64 = 10.0;
/// Aannames voor een leiding zonder maten in de situatie: diameter en dekking.
const RIOOL_AANNAME: (f64, f64) = (0.250, 1.20);
const PERS_AANNAME: (f64, f64) = (0.090, 1.00);
/// Zandbed: gemiddeld minstens dit, en nergens dunner dan het minimum.
const ZANDBED: f64 = 0.50;
const ZANDBED_MIN: f64 = 0.45;
/// Stelspecie: dikte onder de band, en hoe hoog ze achter de band oploopt.
const SPECIE: f64 = 0.05;
const SPECIE_ACHTER: f64 = 0.09;
/// De arcering van de specie fijner, anders vallen er maar een paar punten in.
const SPECIE_FIJN: f64 = 0.5;
const LETTER: f64 = 0.125;
/// Hoever balk en N.A.P.-lijn links en rechts voorbij de weg doorlopen.
const RAND_LINKS: f64 = 0.60;
const RAND_RECHTS: f64 = 1.70;
/// Rioolsleuf: zand onder de buis, zand naast de buis, en het talud (2:1).
const SLEUF_ONDER: f64 = 0.10;
const SLEUF_NAAST: f64 = 0.20;
const SLEUF_TALUD: f64 = 2.0;
/// Nutstrace: hoogte en diepte van de bovenkant onder het maaiveld.
const NUTS_HOOG: f64 = 0.80;
const NUTS_DIEP: f64 = 0.20;
/// Zand onder een trottoir.
const ZAND_TROTTOIR: f64 = 0.30;
/// Een bob-maat verder dan dit van een put hoort er niet bij.
const BOB_VER: f64 = 5.0;
/// Hoogtematen staan op een rij: zo ver mag een maat verder van de doorsnede staan
/// dan de dichtstbijzijnde, en zo ver naast zijn eigen lijn.
const MAAT_RIJ: f64 = 2.0;
const MAAT_NAAST: f64 = 1.0;
/// Een rij hoogtematen verder weg dan dit zegt niets over de doorsnede.
const MAAT_VER: f64 = 15.0;
/// Een band is nooit breder dan dit; een strook wel.
const BAND_MAX: f64 = 0.30;
/// Alleen kant verharding: twee lijnen minstens zo ver uit elkaar zijn een band,
/// en vanaf deze breedte een trottoirband.
const BAND_MIN: f64 = 0.04;
const TROTTOIRBAND_MIN: f64 = 0.12;
/// Een hoogteverschil kleiner dan dit over een band: die ligt gelijk.
const GELIJK: f64 = 0.03;
/// Grenzen om aan de breedte te zien waar een strook voor is.
const PARKEREN_MIN: f64 = 1.70;
const TROTTOIR_MIN: f64 = 0.90;
const TROTTOIR_MAX: f64 = 4.0;
/// Afschot als er geen hoogtes staan: de rijbaan van de as af, het trottoir naar
/// de weg toe.
const AFSCHOT_WEG: f64 = 0.025;
const AFSCHOT_TROTTOIR: f64 = 0.02;
/// Aankleding van de NLCS: in meters, met de voet op nul en het midden op nul,
/// behalve de auto van opzij; die begint op nul.
const LAAG_AANKLEDING: &str = "X-XX-AL-AANKLEDING-SD";
const AUTO_ACHTER: &str = "SAL-AANKLEDING_AUTO1_ACHTERAANZICHT-D";
const AUTO_VOOR: &str = "SAL-AANKLEDING_AUTO1_VOORAANZICHT-D";
const AUTO_OPZIJ: &str = "SAL-AANKLEDING_AUTO1_ZIJAANZICHT-D";
const AUTO_LANG: f64 = 4.56;
const AUTO_BREED: f64 = 1.90;
const FIETSER: &str = "SAL-AANKLEDING_FIETSTER_VOORAANZICHT-D";
/// Het hart van een fietser uit de rand van de rijbaan, en de rijbaan waar een
/// auto en een fietser naast elkaar passen.
const FIETSER_RAND: f64 = 0.75;
const RIJBAAN_SAMEN: f64 = 3.80;
const VOETGANGER: &str = "SAL-AANKLEDING_VOETGANGER_MAN_VOORAANZICHT-D";
/// Vrije hoogte voor de aankleding onder de N.A.P.-lijn.
const AANKLEDING_HOOG: f64 = 2.0;
/// De indeling volgt een profiel dat de gebruiker als voorbeeld gaf (2027-01-01).
/// Boven de N.A.P.-lijn: de balk, en daaronder de maten. Van boven naar beneden de
/// hele breedte per functie, de namen, elk onderdeel, en de banden.
const BALK: f64 = 1.70;
const RIJ_BREEDTE: f64 = 1.34;
const RIJ_NAAM: f64 = 0.96;
const RIJ_DEEL: f64 = 0.57;
const RIJ_BAND: f64 = 0.29;
/// Onder de N.A.P.-lijn: de bovenkant van de omschrijvingen, en de ruimte tussen de
/// laagste omschrijving en de weg.
const ONDER_NAP: f64 = 0.48;
const BOVEN_WEG: f64 = 0.45;
/// Het driehoekje van een hoogtemaat.
const PEIL_HOOG: f64 = 0.13;
const PEIL_BREED: f64 = 0.13;
/// Tekenschaal 1:50; NLCS-arceringen op papiermaat (-SOD) gaan daarmee mee.
const SCHAAL_FACTOR: f64 = 0.05;

// Lagen volgens NLCS 5.2. Een eigen object voor de straatlaag bestaat niet.
const LAAG_STRAATLAAG: &str = "N-WE-GW-GROND_ZAND";
const LAAG_FUNDERING: &str = "N-WE-VH-FUNDERING_GRANULAAT_MENG";
const LAAG_ZANDBED: &str = "N-WE-GW-GROND_ZAND_CUNETZAND";
const LAAG_SPECIE: &str = "N-WE-VH-FUNDERING_STELSPECIE";
const LAAG_BETON: &str = "N-WE-VH-BEDRIJFSVLOERPLAAT_BETON-V";
const LAAG_SLEUF: &str = "N-WE-GW-SLEUF";
// De NLCS kent geen VWA; vuilwater heet daar DWA.
const LAAG_RIOOL: &str = "N-WE-RI-DWA";
/// Niet op ZZ: die mag niet als hoofdgroep (Formele Beschrijving §5.1.3f).
const LAAG_AANPIJLING: &str = "N-WE-VH-AANPIJLING";
const LAAG_AANPIJLING_RIOOL: &str = "N-WE-RI-AANPIJLING";
const LAAG_HWA: &str = "N-WE-RI-HWA";
const LAAG_PERS: &str = "N-WE-RI-PERSLEIDING";
const LAAG_HAAG: &str = "N-WE-GR-HAAG";
const LAAG_GROEN: &str = "N-WE-GR-BEPLANTING";
const LAAG_TEELGROND: &str = "N-WE-GW-GROND_TEELAARDE";
const LAAG_MAAIVELD: &str = "N-WE-GW-MAAIVELD";
const LAAG_BSS: &str = "N-WE-VH-OPENVERHARDING_BETONSTRAATSTEEN";
const LAAG_TEGEL: &str = "N-WE-VH-OPENVERHARDING_TEGEL";
/// Een opsluitband die als losse lijnen op KANTVERHARDING staat.
const LAAG_OPSLUITBAND: &str = "N-WE-VH-KANTOPSLUITING_OPSLUITBAND";
const LAAG_TROTTOIRBAND: &str = "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND";

#[derive(Debug, Clone, Copy, PartialEq)]
enum Soort {
    As,
    KantVerharding,
    AchterkantBand,
    /// Zijkant van een molgoot.
    Goot,
    /// Zijkant van een betonplaat.
    Plaat,
    /// Een losse lijn op KANTVERHARDING: een grens zonder band.
    Lijn,
}

/// Een lijn uit de situatie die de doorsnedelijn kruist.
#[derive(Debug)]
struct Punt {
    /// Afstand langs de doorsnedelijn, vanaf het begin (links).
    s: f64,
    soort: Soort,
    hoogte: Option<f64>,
    /// De hoogte staat in de situatie en is niet afgeleid.
    gemeten: bool,
    /// De hoogte is een aanname: ook niet te berekenen uit maten ernaast.
    geschat: bool,
    /// Alleen uit kant verharding afgeleid; er staat geen band in de situatie.
    geraden: bool,
    /// Zelf toegevoegd: ook de lijn staat niet in de situatie.
    zonder_lijn: bool,
    laag: String,
}

impl Punt {
    fn nieuw(s: f64, soort: Soort, laag: String) -> Self {
        Punt {
            s,
            soort,
            hoogte: None,
            gemeten: false,
            geschat: false,
            geraden: false,
            zonder_lijn: false,
            laag,
        }
    }
}

fn soort_van_laag(laag: &str) -> Option<Soort> {
    if laag.ends_with("AM-AS-G") {
        Some(Soort::As)
    } else if laag.ends_with("KANTOPSLUITING_VOORKANTBAND-G") {
        Some(Soort::KantVerharding)
    } else if (laag.contains("KANTOPSLUITING_TROTTOIRBAND")
        || laag.contains("KANTOPSLUITING_OPSLUITBAND"))
        && laag.ends_with("-G")
    {
        Some(Soort::AchterkantBand)
    } else if laag.ends_with("GOOT_MOLGOOT-G") {
        Some(Soort::Goot)
    } else {
        None
    }
}

/// Waar een strook voor is.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Functie {
    Rijbaan,
    Parkeren,
    Trottoir,
    /// Te smal voor een trottoir.
    Tegels,
    Platen,
    Groen,
}

impl Functie {
    fn naam(self) -> &'static str {
        match self {
            Functie::Rijbaan => "rijbaan",
            Functie::Parkeren => "parkeren",
            Functie::Trottoir => "trottoir",
            Functie::Tegels => "tegels",
            Functie::Platen => "platen",
            Functie::Groen => "beplanting",
        }
    }
}

/// Wat er tussen twee lijnen ligt.
struct Strook<'a> {
    l: &'a Punt,
    r: &'a Punt,
    functie: Functie,
    /// Laag, patroon, schaal en hoek voor de balk; een plaat heeft er geen.
    arcering: Option<(String, HatchPattern, f64, f64)>,
    /// De omschrijving, en de dikte van de verharding.
    tekst: String,
    dikte: f64,
}

/// Een betonplaat of mammoettegel in de situatie: zijn hoeken, en de maat.
#[derive(Debug, Clone)]
pub(super) struct Plaat {
    hoeken: [(f64, f64); 4],
    soort: String,
    /// De maat in de naam van het blok is niet de maat waarop het getekend is.
    maat_klopt_niet: bool,
}

impl Plaat {
    /// `maten` zijn de uitersten van het blok zonder draaiing, vanaf het invoegpunt.
    fn geplaatst(maten: [f64; 4], blok: &Insert) -> Option<Self> {
        let (soort, maat) = plaat_soort(&blok.block_name)?;
        let [x1, y1, x2, y2] = maten;
        let mm = |lengte: f64| lengte * 1000.0;
        let is = |maat: u32, lengte: f64| (f64::from(maat) - mm(lengte)).abs() < 20.0;
        let (b, h) = (x2 - x1, y2 - y1);
        let klopt = maat.is_some_and(|(p, q)| (is(p, b) && is(q, h)) || (is(q, b) && is(p, h)));
        let soort = match maat {
            Some((p, q)) if klopt => format!("{soort} {p}x{q}"),
            _ => soort.to_string(),
        };
        let (sin, cos) = blok.rotation.sin_cos();
        let hoeken = [(x1, y1), (x2, y1), (x2, y2), (x1, y2)].map(|(x, y)| {
            (
                blok.insert_point.x + x * cos - y * sin,
                blok.insert_point.y + x * sin + y * cos,
            )
        });
        Some(Plaat {
            hoeken,
            soort,
            maat_klopt_niet: maat.is_some() && !klopt,
        })
    }
}

/// Soort en maat (mm) van een plaat uit de naam van zijn blok: van
/// `N-SVH-BETON_MAMMOETEGEL_1800X1800` mammoettegels en 1800 bij 1800.
fn plaat_soort(blok: &str) -> Option<(&'static str, Option<(u32, u32)>)> {
    let blok = blok.to_uppercase();
    let soort = if blok.contains("MAMMOE") {
        "mammoettegels"
    } else if blok.contains("BETONPLA") {
        "betonplaten"
    } else {
        return None;
    };
    let maat = blok.rsplit('_').next().and_then(|m| m.split_once('X'));
    let maat = maat.and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)));
    Some((soort, maat))
}

/// Van waar tot waar langs de doorsnede een plaat ligt; `None` als hij ernaast
/// ligt. Een doorsnede over de voeg tussen twee platen telt ook.
fn plaat_langs(plaat: &Plaat, a: Vector2, b: Vector2) -> Option<(f64, f64)> {
    let langs = plaat.hoeken.map(|p| plek_bij(a, b, p));
    let uiterst = |v: [f64; 4]| {
        (
            v.iter().copied().fold(f64::INFINITY, f64::min),
            v.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        )
    };
    let dwars = uiterst(langs.map(|p| p.1));
    (dwars.0 < 0.05 && dwars.1 > -0.05).then(|| uiterst(langs.map(|p| p.0)))
}

/// Een punt ten opzichte van de lijn a-b: de afstand erlangs, en ernaast.
fn plek_bij(a: Vector2, b: Vector2, p: (f64, f64)) -> (f64, f64) {
    let lengte = (b.x - a.x).hypot(b.y - a.y);
    let (rx, ry) = ((b.x - a.x) / lengte, (b.y - a.y) / lengte);
    let d = (p.0 - a.x, p.1 - a.y);
    (d.0 * rx + d.1 * ry, d.0 * ry - d.1 * rx)
}

/// Snijpunt van lijnstuk a-b met p-q, als afstand vanaf a.
fn snijpunt(a: Vector2, b: Vector2, p: Vector2, q: Vector2) -> Option<f64> {
    let (r, w) = ((b.x - a.x, b.y - a.y), (q.x - p.x, q.y - p.y));
    let noemer = r.0 * w.1 - r.1 * w.0;
    if noemer.abs() < 1e-12 {
        return None;
    }
    let d = (p.x - a.x, p.y - a.y);
    let t = (d.0 * w.1 - d.1 * w.0) / noemer;
    let u = (d.0 * r.1 - d.1 * r.0) / noemer;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then(|| t * r.0.hypot(r.1))
}

pub(crate) fn binnen(punten: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut in_vlak = false;
    for i in 0..punten.len() {
        let (a, b) = (punten[i], punten[(i + 1) % punten.len()]);
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
            in_vlak = !in_vlak;
        }
    }
    in_vlak
}

/// Verkanting in procenten, afgerond op een half procent.
fn verkanting(van: f64, naar: f64, breedte: f64) -> f64 {
    ((naar - van).abs() / breedte * 200.0).round() / 2.0
}

/// Hele meter boven N.A.P. voor de N.A.P.-lijn: de laagste die minstens `ruimte`
/// boven het hoogste punt van de weg ligt.
fn nap_niveau(hoogste: f64, ruimte: f64) -> f64 {
    (hoogste + ruimte).ceil()
}

/// Het stuk van een vorm tussen twee staande lijnen.
fn knip_breedte(vorm: &[(f64, f64)], van: f64, tot: f64) -> Vec<(f64, f64)> {
    let mut stuk = vorm.to_vec();
    for (grens, kant) in [(van, 1.0), (tot, -1.0)] {
        let binnen = |p: &(f64, f64)| (p.0 - grens) * kant >= 0.0;
        let mut nieuw = Vec::new();
        for (i, p) in stuk.iter().enumerate() {
            let q = &stuk[(i + 1) % stuk.len()];
            if binnen(p) {
                nieuw.push(*p);
            }
            if binnen(p) != binnen(q) {
                nieuw.push((grens, lineair(*p, *q, grens)));
            }
        }
        stuk = nieuw;
    }
    stuk
}

/// Hoever een laag buiten de band uitsteekt: de laag stopt waar zijn onderkant
/// de lijn onder 45 graden kruist, die onder aan de buitenkant van de band begint.
///
/// `diepte`: onderkant laag onder de onderkant band, ter plaatse van de
/// voorkant band; `helling`: hoeveel de laag per meter naar buiten zakt;
/// `band`: breedte van de band.
fn uitsteek(diepte: f64, helling: f64, band: f64) -> f64 {
    (diepte + helling * band) / (1.0 - helling)
}

/// Gemiddelde dikte van een laag met een vlakke onderkant; `boven` loopt van
/// links naar rechts.
fn gemiddelde_dikte(boven: &[(f64, f64)], onder: f64) -> f64 {
    let opp: f64 = boven
        .windows(2)
        .map(|w| (w[1].0 - w[0].0) * ((w[0].1 + w[1].1) / 2.0 - onder))
        .sum();
    opp / (boven[boven.len() - 1].0 - boven[0].0)
}

/// Breekt alinea's af op woorden, zoals een tekstvak van deze breedte dat doet.
fn breek_af(alineas: &[String], breedte: f64) -> Vec<String> {
    let mut regels = Vec::new();
    for alinea in alineas {
        let mut regel = String::new();
        for woord in alinea.split(' ') {
            let langer = if regel.is_empty() {
                woord.to_string()
            } else {
                format!("{regel} {woord}")
            };
            if !regel.is_empty() && tekstbreedte(&langer, LETTER) > breedte {
                regels.push(std::mem::replace(&mut regel, woord.to_string()));
            } else {
                regel = langer;
            }
        }
        regels.push(regel);
    }
    regels
}

fn of_onbekend(kleur: Option<String>) -> String {
    kleur.unwrap_or_else(|| "kleur:\u{a0}###".into())
}

/// Een tegelarcering met de doorgaande voegen haaks op de looprichting, en een hele
/// tegel tegen de rand op `hoek`. Zo laat de balk zien of de breedte een tegelmaat is.
/// `None`: het zijn geen tegels, of de bibliotheek kent het patroon niet.
fn tegels_vanaf(patroon: &str, schaal: f64, hoek: (f64, f64)) -> Option<HatchPattern> {
    if !stenen(patroon)?.starts_with("btt") {
        return None;
    }
    let mut tegels = nlcs_patroon(patroon, schaal).ok()?;
    tegels.update(Vector2::ZERO, FRAC_PI_2, 1.0);
    for lijn in &mut tegels.lines {
        lijn.base_point = lijn.base_point + Vector2::new(hoek.0, hoek.1);
    }
    Some(tegels)
}

/// De eerste regel van een verharding, en de dikte in meters.
fn verharding(patroon: &str, legenda: &[String]) -> Option<(String, f64)> {
    let steen = stenen(patroon)?;
    if !steen.starts_with("btt") {
        let kleur = of_onbekend(kleur_uit(legenda, &steen));
        return Some((format!("{steen}, {kleur}"), STEEN_DIKTE));
    }
    let (dikte, kleur) =
        tegel_uit(legenda, &steen).unwrap_or(((TEGEL_DIKTE * 1000.0) as u32, None));
    Some((
        format!("{steen}x{dikte}, {}", of_onbekend(kleur)),
        f64::from(dikte) / 1000.0,
    ))
}

/// Een leiding ter plaatse van de doorsnede.
#[derive(Debug, PartialEq)]
struct Leiding {
    /// Zoals hij in het profiel heet: HWA, VWA of persleiding.
    naam: &'static str,
    laag: &'static str,
    /// Afstand langs de doorsnedelijn.
    s: f64,
    /// Buitenmaat; `None` als de situatie hem niet noemt.
    diameter: Option<f64>,
    /// De binnenonderkant van de buis, als die in de situatie staat.
    bob: Option<f64>,
}

/// Een hoogte staat altijd met + of - in het profiel, ook +0.00.
fn hoogtemaat(hoogte: f64) -> String {
    // Het afronden vooraf voorkomt -0.00.
    format!("{:+.2}", (hoogte * 100.0).round() / 100.0 + 0.0)
}

/// Bob op de plek van de doorsnede: rechte lijn tussen de putten aan weerszijden.
fn bob_bij_doorsnede(bob: [f64; 2], afstand: [f64; 2]) -> f64 {
    bob[0] + (bob[1] - bob[0]) * afstand[0] / (afstand[0] + afstand[1])
}

/// Soort, laag, materiaal en diameter (mm) van een leiding, uit de naam van zijn
/// object: `HWA`, `DWA_TRANSPORTLEIDING_PVC_250`, `PERSLEIDING_160`. Goten,
/// aansluitingen en putten zijn geen leiding.
type LeidingSoort = (&'static str, &'static str, Option<String>, Option<f64>);

fn leiding_soort(object: &str) -> Option<LeidingSoort> {
    let mut delen = object.split('_');
    let (naam, laag) = match delen.next()? {
        "HWA" | "RWA" => ("HWA", LAAG_HWA),
        "DWA" | "VWA" => ("VWA", LAAG_RIOOL),
        "PERSLEIDING" => ("persleiding", LAAG_PERS),
        _ => return None,
    };
    let (mut materiaal, mut mm) = (None, None);
    for deel in delen {
        if let Ok(maat) = deel.parse::<f64>() {
            mm = Some(maat);
        } else if ["PVC", "BETON", "PE", "HDPE", "PP", "GRES", "GVK"].contains(&deel) {
            materiaal = Some(deel.to_string());
        } else if deel != "TRANSPORTLEIDING" {
            return None;
        }
    }
    Some((naam, laag, materiaal, mm))
}

impl Leiding {
    /// Leest de leidingen die de doorsnedelijn kruisen. Diameter en materiaal
    /// staan in de laagnaam; de bob-maat die het dichtst bij een eind van de buis
    /// staat, hoort bij de put daar.
    fn lees(doc: &Document, a: Vector2, b: Vector2) -> Result<Vec<Self>, String> {
        let afstand = |p: Vector2, q: Vector2| (p.x - q.x).hypot(p.y - q.y);
        let langs = |punten: &[LwVertex]| -> f64 {
            punten
                .windows(2)
                .map(|v| afstand(v[0].location, v[1].location))
                .sum()
        };
        let bob = |put: Vector2| {
            let maten = doc.model_space_entities().filter_map(|e| match e {
                EntityType::Insert(i) if i.block_name.contains("SRI-BOB") => {
                    let hoogte = i.attributes.first()?.get_value().replace(',', ".");
                    let plek = Vector2::new(i.insert_point.x, i.insert_point.y);
                    Some((afstand(put, plek), hoogte.parse::<f64>().ok()?))
                }
                _ => None,
            });
            maten
                .min_by(|p, q| p.0.total_cmp(&q.0))
                .filter(|m| m.0 < BOB_VER)
                .map(|m| m.1)
        };
        let mut leidingen: Vec<Leiding> = Vec::new();
        for e in doc.model_space_entities() {
            let EntityType::LwPolyline(l) = e else {
                continue;
            };
            let Some((naam, laag, materiaal, mm)) = LayerName::parse(&l.common.layer)
                .ok()
                .filter(|laag| laag.hoofdgroep == "RI" && laag.variant.as_deref() == Some("G"))
                .and_then(|laag| leiding_soort(&laag.object))
            else {
                continue;
            };
            let kruist = l.vertices.windows(2).enumerate();
            let Some((i, s)) = kruist
                .filter_map(|(i, v)| Some((i, snijpunt(a, b, v[0].location, v[1].location)?)))
                .next()
            else {
                continue;
            };
            if let Some(materiaal) = materiaal.filter(|m| m != "PVC" && naam != "persleiding") {
                return Err(format!(
                    "het riool is van {materiaal}; alleen PVC kan nog getekend worden."
                ));
            }
            let f = s / afstand(a, b);
            let kruising = Vector2::new(a.x + (b.x - a.x) * f, a.y + (b.y - a.y) * f);
            let voor = langs(&l.vertices[..=i]) + afstand(l.vertices[i].location, kruising);
            let na = afstand(kruising, l.vertices[i + 1].location) + langs(&l.vertices[i + 1..]);
            let bobs = [
                bob(l.vertices[0].location),
                bob(l.vertices[l.vertices.len() - 1].location),
            ];
            let bob = match bobs {
                [Some(p), Some(q)] if naam != "persleiding" => {
                    Some(bob_bij_doorsnede([p, q], [voor, na]))
                }
                _ => None,
            };
            let dubbel = |l: &Leiding| l.naam == naam && (l.s - s).abs() < 0.05;
            if !leidingen.iter().any(dubbel) {
                leidingen.push(Leiding {
                    naam,
                    laag,
                    s,
                    diameter: mm.map(|mm| mm / 1000.0),
                    bob,
                });
            }
        }
        leidingen.sort_by(|p, q| p.s.total_cmp(&q.s));
        Ok(leidingen)
    }

    fn aanname(&self) -> (f64, f64) {
        if self.laag == LAAG_PERS {
            PERS_AANNAME
        } else {
            RIOOL_AANNAME
        }
    }

    fn buitenmaat(&self) -> f64 {
        self.diameter.unwrap_or(self.aanname().0)
    }

    /// Buitenonderkant van de buis. Zonder bob volgt die uit de dekking onder het
    /// `maaiveld`.
    fn onderkant(&self, maaiveld: f64) -> f64 {
        match self.bob {
            // Wanddikte van PVC: SDR 34.
            Some(bob) => bob - self.buitenmaat() / 34.0,
            None => maaiveld - self.aanname().1 - self.buitenmaat(),
        }
    }

    /// Alleen wat in de situatie staat; een aanname noemen we niet.
    fn regels(&self) -> Vec<String> {
        let mut regels = vec![match self.diameter {
            Some(d) => format!("{} %%c{:.0}", self.naam, d * 1000.0),
            None => self.naam.to_string(),
        }];
        regels.extend(self.bob.map(hoogtemaat));
        regels
    }
}

/// Strook voor kabels en leidingen die de doorsnedelijn kruist: laag zonder
/// element, en van waar tot waar. De breedte is die van de brede polylijn.
fn lees_nuts(doc: &Document, a: Vector2, b: Vector2) -> Option<(String, f64, f64)> {
    doc.model_space_entities().find_map(|e| {
        let EntityType::LwPolyline(l) = e else {
            return None;
        };
        let laag = l
            .common
            .layer
            .strip_suffix("-G")
            .filter(|l| l.ends_with("KL-STROOK"))?;
        let s = l
            .vertices
            .windows(2)
            .find_map(|v| snijpunt(a, b, v[0].location, v[1].location))?;
        let breed = if l.constant_width > 0.0 {
            l.constant_width
        } else {
            l.vertices[0].start_width
        };
        Some((laag.to_string(), s - breed / 2.0, s + breed / 2.0))
    })
}

/// Doorsnede van de rioolsleuf tot hoogte `boven`: linksonder, rechtsonder,
/// rechtsboven, linksboven. `x` is het hart, `onder` de onderkant van de buis.
fn sleuf(x: f64, onder: f64, diameter: f64, boven: f64) -> [(f64, f64); 4] {
    let bodem = onder - SLEUF_ONDER;
    let b = diameter / 2.0 + SLEUF_NAAST;
    let t = b + (boven - bodem) / SLEUF_TALUD;
    [
        (x - b, bodem),
        (x + b, bodem),
        (x + t, boven),
        (x - t, boven),
    ]
}

/// De sleuven van alle buizen samen, tot hoogte `boven`. Buizen die dicht bij
/// elkaar liggen, delen een sleuf met een getrapte bodem. Per sleuf de rand, van
/// linksboven via de bodem naar rechtsboven. Elke buis is (hart, onderkant,
/// diameter); een buis die boven `boven` ligt, heeft geen sleuf nodig.
fn sleuven(buizen: &[(f64, f64, f64)], boven: f64) -> Vec<Vec<(f64, f64)>> {
    // Per buis de rand als een lijn van links naar rechts.
    let randen: Vec<[(f64, f64); 4]> = buizen
        .iter()
        .filter(|(_, onder, _)| onder - SLEUF_ONDER < boven - 1e-6)
        .map(|(x, onder, diameter)| {
            let [lo, ro, rb, lb] = sleuf(*x, *onder, *diameter, boven);
            [lb, lo, ro, rb]
        })
        .collect();
    let op = |rand: &[(f64, f64); 4], x: f64| {
        rand.windows(2)
            .find(|w| w[0].0 <= x && x <= w[1].0)
            .map_or(boven, |w| lineair(w[0], w[1], x))
    };
    let diepste = |x: f64| randen.iter().map(|r| op(r, x)).fold(boven, f64::min);
    let mut xs: Vec<f64> = randen.iter().flatten().map(|p| p.0).collect();
    for (i, p) in randen.iter().enumerate() {
        for q in &randen[i + 1..] {
            for v in p.windows(2) {
                for w in q.windows(2) {
                    let punt = |p: (f64, f64)| Vector2::new(p.0, p.1);
                    let van = v[0];
                    if let Some(l) = snijpunt(punt(v[0]), punt(v[1]), punt(w[0]), punt(w[1])) {
                        let lengte = (v[1].0 - van.0).hypot(v[1].1 - van.1);
                        xs.push(van.0 + (v[1].0 - van.0) * l / lengte);
                    }
                }
            }
        }
    }
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    let mut uit: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut open = false;
    for (i, x) in xs.iter().enumerate() {
        let y = diepste(*x);
        let hierna_diep = xs
            .get(i + 1)
            .is_some_and(|volgende| diepste((x + volgende) / 2.0) < boven - 1e-6);
        if !open && hierna_diep {
            uit.push(Vec::new());
        }
        if open || hierna_diep {
            if let Some(rand) = uit.last_mut() {
                rand.push((*x, y));
            }
        }
        open = hierna_diep;
    }
    // Punten midden op een recht stuk zijn niet nodig.
    for rand in &mut uit {
        let mut i = 1;
        while i + 1 < rand.len() {
            if (lineair(rand[i - 1], rand[i + 1], rand[i].0) - rand[i].1).abs() < 1e-6 {
                rand.remove(i);
            } else {
                i += 1;
            }
        }
    }
    uit
}

/// De hoogte op `x` van de lijn door `a` en `b`.
fn lineair(a: (f64, f64), b: (f64, f64), x: f64) -> f64 {
    if (b.0 - a.0).abs() < 1e-9 {
        return a.1.min(b.1);
    }
    a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)
}

/// Het deel van een vorm boven (`richting` 1) of onder (-1) hoogte `y`.
fn knip(vorm: &[(f64, f64)], y: f64, richting: f64) -> Vec<(f64, f64)> {
    let binnen = |p: (f64, f64)| (p.1 - y) * richting >= 0.0;
    let mut uit = Vec::new();
    for i in 0..vorm.len() {
        let (p, q) = (vorm[i], vorm[(i + 1) % vorm.len()]);
        if binnen(p) {
            uit.push(p);
        }
        if binnen(p) != binnen(q) {
            uit.push((p.0 + (q.0 - p.0) * (y - p.1) / (q.1 - p.1), y));
        }
    }
    uit
}

fn nap_tekst(niveau: f64) -> String {
    if niveau == 0.0 {
        "N.A.P.".into()
    } else {
        format!("N.A.P. {niveau:+.2} m")
    }
}

/// Een opsluitband ligt gelijk met de verharding ernaast. Staat er bij de band of
/// bij zijn voorkant geen hoogtemaat, dan geldt die van de ander.
fn opsluitband_gelijk(punten: &mut [Punt]) {
    for i in 0..punten.len() {
        if !punten[i].laag.contains("OPSLUITBAND") {
            continue;
        }
        let ver = |j: usize| (punten[j].s - punten[i].s).abs();
        let naast = [i.wrapping_sub(1), i + 1]
            .into_iter()
            .filter(|j| *j < punten.len())
            .min_by(|p, q| ver(*p).total_cmp(&ver(*q)));
        let Some(j) = naast.filter(|j| ver(*j) < BAND_MAX) else {
            continue;
        };
        let samen = [punten[i].hoogte, punten[j].hoogte];
        punten[i].hoogte = samen[0].or(samen[1]);
        punten[j].hoogte = samen[1].or(samen[0]);
    }
}

/// Vult hoogtes aan die niet in de situatie staan: een opsluitband ligt gelijk met
/// de verharding ernaast, de kanten van een molgoot liggen even hoog, en verder een
/// rechte lijn tussen de maten links en rechts. Niet over een trottoirband heen,
/// want daar zit een sprong.
fn vul_hoogtes_aan(punten: &mut [Punt]) {
    opsluitband_gelijk(punten);
    for i in 1..punten.len() {
        if is_goot(&punten[i - 1..=i]) {
            let samen = punten[i - 1].hoogte.or(punten[i].hoogte);
            punten[i - 1].hoogte = punten[i - 1].hoogte.or(samen);
            punten[i].hoogte = punten[i].hoogte.or(samen);
        }
    }
    let sprong = |w: &[Punt]| is_band(w) && w.iter().any(|p| p.laag.contains("TROTTOIRBAND"));
    let mut vak = vec![0; punten.len()];
    for i in 1..punten.len() {
        vak[i] = vak[i - 1] + usize::from(sprong(&punten[i - 1..=i]));
    }
    let bekend: Vec<(usize, f64, f64)> = (0..punten.len())
        .filter_map(|i| Some((i, punten[i].s, punten[i].hoogte?)))
        .collect();
    for i in 0..punten.len() {
        if punten[i].hoogte.is_some() || punten[i].laag.contains("OPSLUITBAND") {
            continue;
        }
        let hier = |b: &&(usize, f64, f64)| vak[b.0] == vak[i];
        let voor = bekend.iter().filter(hier).rfind(|b| b.0 < i);
        let na = bekend.iter().filter(hier).find(|b| b.0 > i);
        if let (Some(v), Some(n)) = (voor, na) {
            punten[i].hoogte = Some(lineair((v.1, v.2), (n.1, n.2), punten[i].s));
        }
    }
    opsluitband_gelijk(punten);
}

/// Een band: voorkant en achterkant vlak naast elkaar.
fn is_band(w: &[Punt]) -> bool {
    w[1].s - w[0].s < BAND_MAX
        && matches!(
            [w[0].soort, w[1].soort],
            [Soort::KantVerharding, Soort::AchterkantBand]
                | [Soort::AchterkantBand, Soort::KantVerharding]
        )
}

fn is_goot(w: &[Punt]) -> bool {
    w[0].soort == Soort::Goot && w[1].soort == Soort::Goot && w[1].s - w[0].s < GOOT_MAX
}

/// Een haag, van waar tot waar, en of hij op de laag van een wal staat.
fn lees_haag(doc: &Document, a: Vector2, b: Vector2) -> Vec<(f64, f64, bool)> {
    let mut hagen = Vec::new();
    for (op_wal, deel, breedst) in [(false, "GR-HAAG", HAAG_MAX), (true, "GW-WAL-G", WAL_MAX)] {
        let mut kanten: Vec<f64> = Vec::new();
        for e in doc.model_space_entities() {
            let EntityType::LwPolyline(l) = e else {
                continue;
            };
            if !l.common.layer.contains(deel) || !l.common.layer.ends_with("-G") {
                continue;
            }
            let sluit = l
                .is_closed
                .then(|| [&l.vertices[l.vertices.len() - 1], &l.vertices[0]]);
            let stukken = l.vertices.windows(2).map(|v| [&v[0], &v[1]]).chain(sluit);
            kanten.extend(stukken.filter_map(|[p, q]| snijpunt(a, b, p.location, q.location)));
        }
        kanten.sort_by(f64::total_cmp);
        kanten.dedup_by(|p, q| (*p - *q).abs() < 0.01);
        let mut i = 0;
        while i + 1 < kanten.len() {
            if kanten[i + 1] - kanten[i] <= breedst {
                hagen.push((kanten[i], kanten[i + 1], op_wal));
                i += 1;
            }
            i += 1;
        }
    }
    hagen.sort_by(|p, q| p.0.total_cmp(&q.0));
    hagen
}

/// Het midden van een tekst. Het beginpunt ligt bij een staande tekst aan de
/// rechterkant, en dus soms dichter bij een andere lijn.
fn tekstmidden(t: &acadrust::entities::Text) -> (f64, f64) {
    if let Some(p) = t.alignment_point.filter(|p| p.x != 0.0 || p.y != 0.0) {
        return (p.x, p.y);
    }
    let (u, v) = (tekstbreedte(&t.value, t.height) / 2.0, t.height / 2.0);
    let (sin, cos) = t.rotation.sin_cos();
    (
        t.insertion_point.x + u * cos - v * sin,
        t.insertion_point.y + u * sin + v * cos,
    )
}

fn lees_punten(doc: &Document, a: Vector2, b: Vector2) -> Vec<Punt> {
    let lengte = (b.x - a.x).hypot(b.y - a.y);

    let mut punten: Vec<Punt> = Vec::new();
    for e in doc.model_space_entities() {
        let EntityType::LwPolyline(l) = e else {
            continue;
        };
        let Some(soort) = soort_van_laag(&l.common.layer) else {
            continue;
        };
        for v in l.vertices.windows(2) {
            if let Some(s) = snijpunt(a, b, v[0].location, v[1].location) {
                punten.push(Punt::nieuw(s, soort, l.common.layer.clone()));
            }
        }
    }
    // Een voorkant zonder band ernaast, maar met een lijn op KANTVERHARDING: dat
    // is een opsluitband. De breedte volgt uit de tekening.
    let kruisingen: Vec<f64> = doc
        .model_space_entities()
        .filter_map(|e| match e {
            EntityType::LwPolyline(l) if l.common.layer.ends_with("VH-KANTVERHARDING-G") => Some(l),
            _ => None,
        })
        .flat_map(|l| l.vertices.windows(2))
        .filter_map(|v| snijpunt(a, b, v[0].location, v[1].location))
        .collect();
    let voorkanten: Vec<f64> = punten
        .iter()
        .filter(|p| p.soort == Soort::KantVerharding)
        .map(|p| p.s)
        .collect();
    for voor in voorkanten {
        let vlakbij = |s: f64| (s - voor).abs() < BAND_MAX;
        let heeft_band = punten
            .iter()
            .any(|p| p.soort == Soort::AchterkantBand && vlakbij(p.s));
        let achter = kruisingen
            .iter()
            .copied()
            .filter(|s| vlakbij(*s) && (s - voor).abs() > 0.03)
            .min_by(|p, q| (p - voor).abs().total_cmp(&(q - voor).abs()));
        let (false, Some(s)) = (heeft_band, achter) else {
            continue;
        };
        let object = opsluitband_object((s - voor).abs());
        let laag = format!("{LAAG_OPSLUITBAND}_{object}-G");
        punten.push(Punt::nieuw(s, Soort::AchterkantBand, laag));
    }
    punten.sort_by(|p, q| p.s.total_cmp(&q.s));
    raad_banden(&mut punten, kruisingen);

    // Alleen de maten in de rij die het dichtst bij de doorsnede staat: verderop
    // horen ze bij een andere plek in de situatie.
    let mut maten: Vec<(f64, f64, f64)> = Vec::new();
    for e in doc.model_space_entities() {
        let EntityType::Text(t) = e else { continue };
        if !t.common.layer.contains("HOOGTELABEL-T") {
            continue;
        }
        let Ok(hoogte) = t.value.trim().replace(',', ".").parse::<f64>() else {
            continue;
        };
        let (s, dwars) = plek_bij(a, b, tekstmidden(t));
        // Maten naast de lijn horen er niet bij, zoals die in een al getekende doorsnede.
        if (0.0..=lengte).contains(&s) && dwars.abs() < MAAT_VER {
            maten.push((s, dwars.abs(), hoogte));
        }
    }
    let dichtst = maten.iter().map(|m| m.1).fold(f64::INFINITY, f64::min);
    maten.retain(|m| m.1 <= dichtst + MAAT_RIJ);
    // Elke hoogtemaat hoort bij de dichtstbijzijnde lijn; heeft een lijn er
    // meer, dan telt de maat die het dichtst bij de doorsnede staat.
    let mut beste = vec![f64::INFINITY; punten.len()];
    for (s, dwars, hoogte) in maten {
        let afstand = |i: &usize| (punten[*i].s - s).abs();
        let Some(i) = (0..punten.len())
            .min_by(|i, j| afstand(i).total_cmp(&afstand(j)))
            .filter(|i| afstand(i) < MAAT_NAAST)
        else {
            continue;
        };
        if dwars < beste[i] {
            beste[i] = dwars;
            punten[i].hoogte = Some(hoogte);
            punten[i].gemeten = true;
        }
    }
    // Ligt een geraden trottoirband volgens de maten gelijk, dan is het een opsluitband.
    for i in 1..punten.len() {
        let w = &punten[i - 1..=i];
        let achter = if w[0].soort == Soort::AchterkantBand {
            i - 1
        } else {
            i
        };
        let gelijk =
            matches!((w[0].hoogte, w[1].hoogte), (Some(p), Some(q)) if (p - q).abs() < GELIJK);
        if is_band(w) && punten[achter].geraden && gelijk {
            let object = opsluitband_object(w[1].s - w[0].s);
            punten[achter].laag = format!("{LAAG_OPSLUITBAND}_{object}-G");
        }
    }
    punten
}

/// Lijnen op KANTVERHARDING waar geen band bij staat. Twee vlak naast elkaar zijn
/// een band, met de voorkant aan de kant van de as. Een losse lijn is een grens, en
/// helemaal aan de buitenkant de rand van de verharding: daar hoort een opsluitband.
fn raad_banden(punten: &mut Vec<Punt>, mut kruisingen: Vec<f64>) {
    let Some(as_s) = punten.iter().find(|p| p.soort == Soort::As).map(|p| p.s) else {
        return;
    };
    kruisingen.sort_by(|p, q| (p - as_s).abs().total_cmp(&(q - as_s).abs()));
    // Wat al als band, goot of as bekend is, telt niet nog eens.
    let bezet: Vec<(f64, f64)> = punten
        .iter()
        .map(|p| (p.s, p.s))
        .chain(
            punten
                .windows(2)
                .filter(|w| is_band(w) || is_goot(w))
                .map(|w| (w[0].s, w[1].s)),
        )
        .collect();
    kruisingen.retain(|s| {
        !bezet
            .iter()
            .any(|(van, tot)| van - BAND_MIN < *s && *s < tot + BAND_MIN)
    });
    for kant in [-1.0, 1.0] {
        let mut rij: Vec<f64> = Vec::new();
        for s in kruisingen.iter().filter(|s| (**s - as_s) * kant > 0.0) {
            // Twee keer dezelfde lijn over elkaar.
            if rij.last().is_none_or(|v| (s - v).abs() >= BAND_MIN) {
                rij.push(*s);
            }
        }
        let mut i = 0;
        while i < rij.len() {
            let voor = rij[i];
            let achter = rij
                .get(i + 1)
                .copied()
                .filter(|a| (a - voor).abs() < BAND_MAX);
            i += 1;
            let Some(achter) = achter else {
                // Vlak naast iets anders is het geen eigen grens.
                if punten.iter().all(|p| (p.s - voor).abs() >= BAND_MAX) {
                    let laag = "N-WE-VH-KANTVERHARDING-G".to_string();
                    punten.push(Punt::nieuw(voor, Soort::Lijn, laag));
                }
                continue;
            };
            i += 1;
            let breed = (achter - voor).abs();
            let laag = match breed {
                b if b < TROTTOIRBAND_MIN => {
                    format!("{LAAG_OPSLUITBAND}_{}-G", opsluitband_object(breed))
                }
                b if b < 0.175 => format!("{LAAG_TROTTOIRBAND}_130X150-G"),
                _ => format!("{LAAG_TROTTOIRBAND}_180X200-G"),
            };
            punten.push(Punt::nieuw(
                voor,
                Soort::KantVerharding,
                "N-WE-VH-KANTOPSLUITING_VOORKANTBAND-G".to_string(),
            ));
            punten.push(Punt {
                geraden: true,
                ..Punt::nieuw(achter, Soort::AchterkantBand, laag)
            });
        }
        punten.sort_by(|p, q| p.s.total_cmp(&q.s));
        let buitenste = if kant < 0.0 { 0 } else { punten.len() - 1 };
        let naast = if kant < 0.0 {
            1
        } else {
            buitenste.saturating_sub(1)
        };
        let los = match punten[buitenste].soort {
            Soort::Lijn => true,
            Soort::KantVerharding => {
                let (i, j) = (buitenste.min(naast), buitenste.max(naast));
                j >= punten.len() || i == j || !is_band(&punten[i..=j])
            }
            _ => false,
        };
        if los {
            punten[buitenste].soort = Soort::KantVerharding;
            let s = punten[buitenste].s + kant * 0.10;
            let laag = format!("{LAAG_OPSLUITBAND}_100X200-G");
            punten.push(Punt {
                geraden: true,
                zonder_lijn: true,
                ..Punt::nieuw(s, Soort::AchterkantBand, laag)
            });
            punten.sort_by(|p, q| p.s.total_cmp(&q.s));
        }
    }
}

/// Hoogtes die ook niet uit de maten ernaast te berekenen zijn: vanaf de
/// dichtstbijzijnde hoogte verder met het gewone afschot, en een trottoirband met
/// 10 cm zicht. Staat er geen enkele hoogte, dan is de as nul.
fn schat_hoogtes(punten: &mut [Punt]) {
    let Some(i_as) = punten.iter().position(|p| p.soort == Soort::As) else {
        return;
    };
    if punten.iter().all(|p| p.hoogte.is_none()) {
        punten[i_as].hoogte = Some(0.0);
        punten[i_as].geschat = true;
    }
    let is_achter = |p: &Punt| p.soort == Soort::AchterkantBand;
    let weg_l = punten[..i_as].iter().rfind(|p| is_achter(p)).map(|p| p.s);
    let weg_r = punten[i_as..].iter().find(|p| is_achter(p)).map(|p| p.s);
    // Hoeveel het stijgt van links naar rechts.
    let stijging: Vec<f64> = punten
        .windows(2)
        .map(|w| {
            let naar_buiten = if w[0].s < punten[i_as].s { -1.0 } else { 1.0 };
            if is_goot(w) {
                0.0
            } else if is_band(w) {
                let trottoirband = w.iter().any(|p| p.laag.contains("TROTTOIRBAND"));
                // De achterkant van de band is de hoge kant.
                let omhoog = if is_achter(&w[1]) { 1.0 } else { -1.0 };
                if trottoirband {
                    omhoog * ZICHT
                } else {
                    0.0
                }
            } else {
                let buiten = weg_l.is_some_and(|s| w[0].s < s) || weg_r.is_some_and(|s| w[1].s > s);
                let helling = if buiten {
                    AFSCHOT_TROTTOIR
                } else {
                    -AFSCHOT_WEG
                };
                naar_buiten * helling * (w[1].s - w[0].s)
            }
        })
        .collect();
    let bekend: Vec<usize> = (0..punten.len())
        .filter(|i| punten[*i].hoogte.is_some())
        .collect();
    for i in 0..punten.len() {
        if punten[i].hoogte.is_some() {
            continue;
        }
        let Some(j) = bekend.iter().copied().min_by(|p, q| {
            (punten[*p].s - punten[i].s)
                .abs()
                .total_cmp(&(punten[*q].s - punten[i].s).abs())
        }) else {
            continue;
        };
        let verschil = if i > j {
            stijging[j..i].iter().sum::<f64>()
        } else {
            -stijging[i..j].iter().sum::<f64>()
        };
        punten[i].hoogte = punten[j].hoogte.map(|h| h + verschil);
        punten[i].geschat = true;
    }
}

/// De gangbare maat van een opsluitband met deze breedte (m).
fn opsluitband_object(breedte: f64) -> &'static str {
    match (breedte * 1000.0).round() as u32 {
        0..=70 => "60X200",
        71..=90 => "80X200",
        91..=110 => "100X200",
        111..=135 => "120X250",
        _ => "150X250",
    }
}

/// De arcering die in de situatie op dit punt ligt, met laag en patroon. Alleen
/// het patroon zegt welke steen het is; een vulling, op -V of op -A, dus niet.
/// Die komt er alleen uit als er verder niets ligt, voor een duidelijke melding.
fn verharding_op(doc: &Document, x: f64, y: f64) -> Option<&Hatch> {
    let mut vulling = None;
    for e in doc.model_space_entities() {
        let EntityType::Hatch(h) = e else {
            continue;
        };
        if !h.common.layer.ends_with("-A") && !(h.is_solid && h.common.layer.ends_with("-V")) {
            continue;
        }
        // Een gat telt weer als buiten.
        let om_het_punt = randen(h).iter().filter(|rand| binnen(rand, x, y)).count();
        if om_het_punt % 2 == 1 {
            if !h.is_solid {
                return Some(h);
            }
            vulling = vulling.or(Some(h.as_ref()));
        }
    }
    vulling
}

/// Omschrijving met aanwijslijn: een staande lijn vanaf `punt` omhoog, de tekst
/// als een tekstvak ernaast, en een streep onder de eerste regel. Het tekstvak
/// loopt hooguit tot `tot_x`; langere regels breken daarop af.
struct Aanwijzing {
    alineas: Vec<String>,
    punt: (f64, f64),
    tot_x: f64,
}

impl Aanwijzing {
    fn kant(&self) -> f64 {
        (self.tot_x - self.punt.0).signum()
    }
    fn begin(&self) -> f64 {
        self.punt.0 + self.kant() * 0.07
    }
    fn vak(&self) -> f64 {
        // Net iets ruimer dan de langste regel, anders breekt die zelf af.
        let langste = self
            .alineas
            .iter()
            .map(|r| tekstbreedte(r, LETTER))
            .fold(0.0, f64::max)
            + 0.05;
        langste.min((self.tot_x - self.begin()).abs())
    }
    fn regels(&self) -> Vec<String> {
        breek_af(&self.alineas, self.vak())
    }
}

/// Hoogtes ten opzichte van de N.A.P.-lijn: de bovenkant van de omschrijvingen van
/// smalle onderdelen (banden, goten), van die van vlakken, en de onderkant van de
/// laagste. De vlakken staan altijd boven de smalle onderdelen, zodat teksten elkaar
/// niet raken.
///
/// Voor meer profielen in een tekening: geef het grootste aantal regels van
/// allemaal, dan worden ze even hoog.
fn tekst_hoogtes(regels_smal: usize, regels_vlak: usize) -> (f64, f64, f64) {
    let hoog = |n: usize| {
        if n == 0 {
            0.0
        } else {
            LETTER * (1.0 + (n - 1) as f64 * 5.0 / 3.0) + 0.12
        }
    };
    let vlak = -ONDER_NAP;
    let smal = vlak - hoog(regels_vlak);
    (smal, vlak, smal - hoog(regels_smal))
}

/// Wat er van de host nodig is om te tekenen.
struct Middelen {
    maatstijl: String,
    /// Per hoogte van de trottoirband (mm) het blok van de doorsnede.
    bandblokken: HashMap<u32, String>,
    /// De letter bij de doorsnedelijn, en de tekststijl van de titel.
    letter: Option<String>,
    titelstijl: String,
    /// Betonplaten in de situatie.
    platen: Vec<Plaat>,
}

impl Tekening {
    fn aanwijzing(&mut self, a: &Aanwijzing, boven: f64) {
        let (kant, begin, regels) = (a.kant(), a.begin(), a.regels());
        let x = a.punt.0;
        // De streep is zo breed als de langste van de eerste twee regels.
        let breed = regels
            .iter()
            .take(2)
            .map(|r| tekstbreedte(r, LETTER))
            .fold(0.0, f64::max);
        let streep = boven - 1.33 * LETTER;
        let lijn = format!("{LAAG_AANPIJLING}-GD");
        self.lijn(&lijn, &[a.punt, (x, boven + 0.07)]);
        self.lijn(
            &lijn,
            &[(x - kant * 0.14, streep), (begin + kant * breed, streep)],
        );
        let t = MText {
            value: a.alineas.join("\\P").replace('\u{a0}', "\\~"),
            insertion_point: Vector3::new(begin, boven, 0.0),
            height: LETTER,
            rectangle_width: a.vak(),
            style: self.tekststijl.clone(),
            attachment_point: if kant < 0.0 {
                AttachmentPoint::TopRight
            } else {
                AttachmentPoint::TopLeft
            },
            ..MText::default()
        };
        self.voeg_toe(
            EntityType::MText(Box::new(t)),
            &format!("{LAAG_AANPIJLING}-T25"),
        );
    }
    /// Een hoogtemaat: een driehoekje met de punt op de plek, en de maat op een streep
    /// aan de kant van `kant` (-1 is links).
    fn peilmaat(&mut self, x: f64, y: f64, maat: &str, kant: f64) {
        let laag = "X-XX-AL-HOOGTELABEL";
        let mut punt = LwVertex::new(Vector2::new(x, y));
        punt.end_width = PEIL_BREED;
        let boven = LwVertex::new(Vector2::new(x, y + PEIL_HOOG));
        let driehoek = LwPolyline {
            vertices: vec![punt, boven],
            ..LwPolyline::default()
        };
        self.voeg_toe(EntityType::LwPolyline(driehoek), &format!("{laag}-GD"));
        let breed = tekstbreedte(maat, LETTER);
        let streep = y + PEIL_HOOG;
        self.lijn(
            &format!("{laag}-GD"),
            &[
                (x - kant * PEIL_BREED / 2.0, streep),
                (x + kant * (0.03 + breed), streep),
            ],
        );
        let begin = x + if kant < 0.0 { -0.03 - breed } else { 0.03 };
        self.tekst(&format!("{laag}-T25"), maat, begin, streep + 0.03, false);
    }
    /// De breedte van `x1` tot `x2` met een naam in plaats van de maat. Past de naam
    /// niet tussen de pijlen, dan staat hij onder de lijn.
    fn naam_op_maat(&mut self, stijl: &str, x1: f64, x2: f64, y: f64, lijn_y: f64, naam: &str) {
        self.maat(stijl, x1, x2, y, lijn_y, None);
        let past = tekstbreedte(naam, LETTER) < x2 - x1;
        if let Some(EntityType::Dimension(d)) = self.objecten.last_mut() {
            let basis = d.base_mut();
            basis.text = naam.to_string();
            if !past {
                basis.text_middle_point.y = lijn_y - 0.11;
            }
        }
    }
    /// `tekst_x`: plek van de tekst als die niet tussen de pijlen past.
    fn maat(&mut self, stijl: &str, x1: f64, x2: f64, y: f64, lijn_y: f64, tekst_x: Option<f64>) {
        let mut d = DimensionLinear::new(Vector3::new(x1, y, 0.0), Vector3::new(x2, y, 0.0));
        d.definition_point = Vector3::new(x2, lijn_y, 0.0);
        d.base.definition_point = d.definition_point;
        d.base.text_middle_point =
            Vector3::new(tekst_x.unwrap_or((x1 + x2) / 2.0), lijn_y + 0.11, 0.0);
        d.base.text_user_positioned = true;
        d.base.style_name = stijl.to_string();
        self.voeg_toe(
            EntityType::Dimension(Box::new(Dimension::Linear(d))),
            "X-XX-AL-REFERENTIE-M",
        );
    }
}

/// Aan welke kant van een smalle strook de enige hoogtemaat staat: -1 links, 1 rechts.
/// De verkanting komt daar dan boven, en de aanpijling aan de andere kant.
fn maat_in_smalle_strook(l: &Punt, r: &Punt) -> Option<f64> {
    match (l.gemeten, r.gemeten) {
        _ if r.s - l.s >= 1.2 => None,
        (true, false) => Some(-1.0),
        (false, true) => Some(1.0),
        _ => None,
    }
}

/// De omtrek van het zand onder een trottoir. De opbouw van de rijbaan gaat voor
/// en loopt door; het zand van het trottoir stopt daartegen.
///
/// `weg` is de buitenkant van die opbouw, van boven naar beneden: twee punten van
/// de specie, de bovenhoek en de onderhoek van de fundering, en de bovenhoek van
/// het zandbed. `boven` is de onderkant van de straatlaag, `band` de buitenste
/// onderhoek van de opsluitband. `None`: de band past niet boven de fundering.
fn trottoirzand(
    weg: [(f64, f64); 5],
    boven: [(f64, f64); 2],
    band: (f64, f64),
    bodem: f64,
) -> Option<Vec<(f64, f64)>> {
    let [_, specie, _, f, z] = weg;
    let (xv, xa) = (boven[1].0, band.0);
    let richting = (z.0 - boven[0].0).signum();
    let voorbij = |a: f64, b: f64| (a - b) * richting > 0.0;
    let mut zand = vec![boven[0]];
    if voorbij(xa, z.0) {
        zand.extend(weg);
        zand.extend([(z.0, bodem), (xa, bodem)]);
    } else {
        // Smal trottoir: het zand ligt helemaal op de opbouw van de rijbaan.
        let op = if voorbij(xa, f.0) {
            zand.extend(&weg[..4]);
            f.1 + (z.1 - f.1) * (xa - f.0) / (z.0 - f.0)
        } else {
            zand.extend(&weg[..2]);
            specie.1
        };
        zand.push((xa, op));
        // Boven de fundering zelf moet de hele band passen.
        let hoogste = if voorbij(f.0, xv) { specie.1 } else { op };
        if !voorbij(xv, specie.0) || band.1 < hoogste {
            return None;
        }
    }
    zand.extend([band, (xv, band.1), boven[1]]);
    Some(zand)
}

/// Een strook naast de weg, zoals hij getekend wordt.
struct Naast {
    /// De rand van het zand of de teelgrond.
    omtrek: Vec<(f64, f64)>,
    groen: bool,
    /// Bovenkant van de verharding, van de weg af naar buiten.
    boven: [(f64, f64); 2],
    bodem: f64,
    dikte: f64,
    plaat: bool,
}

fn randen_met_gaten<'a>(
    rand: &'a [(f64, f64)],
    gaten: &'a [Vec<(f64, f64)>],
) -> Vec<&'a [(f64, f64)]> {
    std::iter::once(rand)
        .chain(gaten.iter().map(Vec::as_slice))
        .collect()
}

/// Waar de aanwijslijn een buis raakt: op de bob, of anders in het hart.
fn buisstreep(l: &Leiding, buis_onder: f64, diameter: f64) -> f64 {
    match l.bob {
        Some(_) => buis_onder + diameter / 34.0,
        None => buis_onder + diameter / 2.0,
    }
}

/// Per leiding of de tekst links staat, en de hoogte van de streep eronder. De
/// aanwijslijn loopt niet door een andere buis; de teksten staan onder elkaar en
/// onder het zandbed (`onder`).
fn leidingteksten(
    leidingen: &[Leiding],
    buizen: &[(f64, f64, f64)],
    as_x: f64,
    onder: f64,
) -> Vec<(usize, bool, f64)> {
    let streep = |i: usize| buisstreep(&leidingen[i], buizen[i].1, buizen[i].2);
    let vrij = |i: usize, links: bool| {
        let y = streep(i);
        !buizen.iter().enumerate().any(|(j, (x, laag, d))| {
            let ernaast = if links {
                *x < buizen[i].0
            } else {
                *x > buizen[i].0
            };
            j != i && ernaast && laag - 0.02 < y && y < laag + d + 0.02
        })
    };
    let mut kant: Vec<(usize, bool)> = Vec::new();
    for i in 0..buizen.len() {
        let liefst_links = match buizen.len() {
            1 => buizen[i].0 < as_x,
            aantal => 2 * i + 1 < aantal,
        };
        let links = if vrij(i, liefst_links) || !vrij(i, !liefst_links) {
            liefst_links
        } else {
            !liefst_links
        };
        kant.push((i, links));
    }
    let mut uit = Vec::new();
    for links in [true, false] {
        let mut hier: Vec<usize> = kant.iter().filter(|k| k.1 == links).map(|k| k.0).collect();
        hier.sort_by(|a, b| streep(*b).total_cmp(&streep(*a)));
        let mut boven = onder - 0.05;
        for i in hier {
            let regels = leidingen[i].regels().len();
            let hoog = 0.05 + LETTER * (1.0 + (regels - 1) as f64 * 5.0 / 3.0);
            let y = streep(i).min(boven - hoog - 0.03);
            uit.push((i, links, y));
            boven = y - 0.04;
        }
    }
    uit
}

/// Wat er op een strook rijdt, staat of loopt: symbool en plek langs de doorsnede.
fn aankleding(functie: Functie, l: f64, r: f64) -> Vec<(&'static str, f64)> {
    let (breed, hart) = (r - l, (l + r) / 2.0);
    match functie {
        // Rechts een auto van je af, links een fietser naar je toe.
        Functie::Rijbaan if breed >= RIJBAAN_SAMEN => {
            let auto = (l + breed * 0.75).min(r - AUTO_BREED / 2.0 - 0.2);
            vec![(FIETSER, l + FIETSER_RAND), (AUTO_ACHTER, auto)]
        }
        Functie::Rijbaan if breed >= AUTO_BREED + 0.4 => vec![(AUTO_ACHTER, hart)],
        // Haaks parkeren zie je van opzij, langs parkeren van voren.
        Functie::Parkeren if breed >= AUTO_LANG + 0.1 => vec![(AUTO_OPZIJ, hart - AUTO_LANG / 2.0)],
        Functie::Parkeren if (AUTO_BREED..AUTO_LANG - 1.0).contains(&breed) => {
            vec![(AUTO_VOOR, hart)]
        }
        Functie::Trottoir => vec![(VOETGANGER, hart)],
        _ => Vec::new(),
    }
}

/// Het profiel langs `ab`, met de as en de N.A.P.-lijn op `plek`. Ook: waar de
/// gebruiker op moet letten.
///
/// Hoeveel ruimte de omschrijvingen onder de N.A.P.-lijn vragen, blijkt pas als de
/// tekst is ingedeeld; daarom twee keer.
fn teken(
    doc: &Document,
    ab: [Vector2; 2],
    plek: (f64, f64),
    tekststijl: &str,
    middelen: &Middelen,
    ontwerp: Ontwerp,
) -> Result<(Tekening, Vec<String>), String> {
    let met = |ruimte| teken_met(doc, ab, plek, tekststijl, middelen, ontwerp, ruimte);
    let (_, _, nodig) = met(0.0)?;
    let (tekening, let_op, _) = met(nodig)?;
    Ok((tekening, let_op))
}

/// Als [`teken`], met de N.A.P.-lijn minstens `ruimte` boven de weg. Geeft ook
/// terug hoeveel ruimte er nodig is.
fn teken_met(
    doc: &Document,
    [a, b]: [Vector2; 2],
    (as_x, nap_y): (f64, f64),
    tekststijl: &str,
    middelen: &Middelen,
    ontwerp: Ontwerp,
    ruimte: f64,
) -> Result<(Tekening, Vec<String>, f64), String> {
    let legenda = legenda::lees_legenda(doc, &legendastijl::huidig());
    let mut let_op = Vec::new();
    let mut punten = lees_punten(doc, a, b);
    let lengte = (b.x - a.x).hypot(b.y - a.y);
    let op_lijn = |s: f64| {
        (
            a.x + (b.x - a.x) * s / lengte,
            a.y + (b.y - a.y) * s / lengte,
        )
    };
    let as_s = punten
        .iter()
        .find(|p| p.soort == Soort::As)
        .ok_or("de lijn kruist geen as (laag ...-AM-AS-G).")?
        .s;
    // De kanten van betonplaten verdelen een strook in stukken.
    let platen: Vec<(f64, f64, &Plaat)> = middelen
        .platen
        .iter()
        .filter_map(|p| {
            let (van, tot) = plaat_langs(p, a, b)?;
            Some((van, tot, p))
        })
        .collect();
    for s in platen.iter().flat_map(|p| [p.0, p.1]) {
        let binnen =
            punten.first().is_some_and(|p| p.s < s) && punten.last().is_some_and(|p| p.s > s);
        if binnen && punten.iter().all(|p| (p.s - s).abs() > 0.05) {
            punten.push(Punt::nieuw(s, Soort::Plaat, String::new()));
        }
    }
    punten.sort_by(|p, q| p.s.total_cmp(&q.s));
    vul_hoogtes_aan(&mut punten);
    let hoogtes_bekend = punten.iter().any(|p| p.gemeten);
    schat_hoogtes(&mut punten);
    let punten = punten;
    if let Some(p) = punten.iter().find(|p| p.hoogte.is_none()) {
        return Err(format!(
            "bij {} op {:.2} m uit de as staat geen hoogtemaat.",
            p.laag,
            p.s - as_s
        ));
    }
    let hoogte = |p: &Punt| p.hoogte.unwrap_or_default();
    // In een voorontwerp staan het materiaal en de opbouw nog niet vast; het
    // profiel laat dan zien waar elke strook voor is.
    let functies = ontwerp == Ontwerp::Vo;
    let hoogste = punten.iter().map(hoogte).fold(f64::NEG_INFINITY, f64::max);
    let niveau = if hoogtes_bekend {
        nap_niveau(hoogste, ruimte)
    } else {
        hoogste + ruimte
    };
    let x = |s: f64| as_x + s - as_s;
    let y = |h: f64| nap_y + h - niveau;

    // Het maaiveld ter plaatse; naast de verharding loopt het vlak door.
    let maaiveld = |s: f64| {
        let i = punten.iter().position(|p| p.s >= s);
        match i {
            Some(0) => hoogte(&punten[0]),
            Some(i) => {
                let (l, r) = (&punten[i - 1], &punten[i]);
                lineair((l.s, hoogte(l)), (r.s, hoogte(r)), s)
            }
            None => punten.last().map_or(0.0, hoogte),
        }
    };

    let leidingen = Leiding::lees(doc, a, b)?;
    let nuts = lees_nuts(doc, a, b);
    let hagen = lees_haag(doc, a, b);

    // De weg loopt van de band links tot en met de band rechts van de as.
    let i_as = punten
        .iter()
        .position(|p| p.soort == Soort::As)
        .unwrap_or_default();
    let is_achter = |p: &Punt| p.soort == Soort::AchterkantBand;
    let i_l = (0..i_as)
        .rev()
        .find(|i| is_achter(&punten[*i]))
        .ok_or("links van de as staat geen band of kant verharding.")?;
    let i_r = (i_as..punten.len())
        .find(|i| is_achter(&punten[*i]))
        .ok_or("rechts van de as staat geen band of kant verharding.")?;
    let buiten = |p: &Punt| p.s < punten[i_l].s || p.s > punten[i_r].s;
    let op_trottoir = |l: &Punt, r: &Punt| buiten(l) || buiten(r);
    if punten[i_l..=i_r].iter().any(|p| p.soort == Soort::Plaat) {
        return Err("in de rijbaan liggen betonplaten; dat kan nog niet in een profiel.".into());
    }
    // De rijbaan zelf stopt bij een molgoot of band; wat daarnaast ligt, is parkeren.
    let rand_rijbaan = |p: &&Punt| p.soort != Soort::As;
    let rijbaan = (
        punten[..i_as]
            .iter()
            .rfind(rand_rijbaan)
            .map_or(as_s, |p| p.s),
        punten[i_as..]
            .iter()
            .find(rand_rijbaan)
            .map_or(as_s, |p| p.s),
    );
    let bomen: Vec<f64> = doc
        .model_space_entities()
        .filter_map(|e| match e {
            EntityType::Insert(i) if i.common.layer.contains("GR-BOOM") => {
                let (s, dwars) = plek_bij(a, b, (i.insert_point.x, i.insert_point.y));
                (dwars.abs() < BOOM_VER).then_some(s)
            }
            _ => None,
        })
        .collect();

    // Alles tussen twee lijnen dat geen band of goot is, is een strook.
    let mut stroken: Vec<Strook> = Vec::new();
    let mut aangenomen: Vec<String> = Vec::new();
    for w in punten.windows(2) {
        if is_band(w) || is_goot(w) {
            continue;
        }
        let (l, r) = (&w[0], &w[1]);
        let hart = (l.s + r.s) / 2.0;
        let buiten_weg = op_trottoir(l, r);
        let naast_plaat = l.soort == Soort::Plaat || r.soort == Soort::Plaat;
        let plaat = platen.iter().find(|p| p.0 < hart && hart < p.1);
        let m = op_lijn(hart);
        let ligt_er = verharding_op(doc, m.0, m.1).filter(|h| !h.is_solid);
        // Zonder band in de situatie zegt alleen de breedte waar een strook voor is.
        let breed = r.s - l.s;
        let onzeker = ligt_er.is_none()
            && [l, r].into_iter().any(|p| {
                p.soort == Soort::Lijn
                    || punten
                        .iter()
                        .any(|q| q.geraden && (q.s - p.s).abs() < BAND_MAX)
            });
        let functie = if !buiten_weg {
            if (rijbaan.0 < hart && hart < rijbaan.1) || (onzeker && breed < PARKEREN_MIN) {
                Functie::Rijbaan
            } else {
                Functie::Parkeren
            }
        } else if plaat.is_some() {
            Functie::Platen
        } else if ligt_er.is_none()
            && (naast_plaat
                || (onzeker && breed > TROTTOIR_MAX)
                || bomen.iter().any(|s| l.s < *s && *s < r.s))
        {
            Functie::Groen
        } else if onzeker && breed < TROTTOIR_MIN {
            Functie::Tegels
        } else {
            Functie::Trottoir
        };
        let mut neem_aan = |wat: &str| {
            let regel = format!("{} {wat}", functie.naam());
            if !aangenomen.contains(&regel) {
                aangenomen.push(regel);
            }
        };
        let gewoon = |laag: &str, patroon: &str, schaal: f64| -> Result<_, String> {
            let patroon = nlcs_patroon(patroon, schaal)?;
            Ok(Some((format!("{laag}-A"), patroon, schaal, 0.0)))
        };
        let (arcering, tekst, dikte) = match (functie, ligt_er) {
            (Functie::Platen, _) => {
                let maat = plaat.map_or_else(String::new, |p| p.2.soort.clone());
                (None, maat, PLAAT_DIKTE)
            }
            // Het materiaal komt niet in beeld en hoeft dus ook niet bekend te zijn.
            (_, Some(_)) if functies => (None, String::new(), STEEN_DIKTE),
            (_, Some(h)) => {
                let (tekst, dikte) = verharding(&h.pattern.name, &legenda).ok_or_else(|| {
                    format!(
                        "de verharding {} kan nog niet in een profiel.",
                        h.pattern.name
                    )
                })?;
                let arcering = (
                    h.common.layer.clone(),
                    h.pattern.clone(),
                    h.pattern_scale,
                    h.pattern_angle,
                );
                (Some(arcering), tekst, dikte)
            }
            (Functie::Groen, None) => {
                neem_aan("met teelgrond");
                let arcering = gewoon(LAAG_GROEN, "AGR-BEPLANTING_SOORT_01-SO", SCHAAL_FACTOR)?;
                (arcering, "beplanting".to_string(), 0.0)
            }
            (Functie::Trottoir | Functie::Tegels, None) => {
                neem_aan("van betontegels, dik 50");
                let arcering = gewoon(LAAG_TEGEL, "AVH-TEGEL_300X300_HALFST", 1.0)?;
                let tekst = format!("betontegels, dik {:.0}", TEGEL_DIKTE * 1000.0);
                (arcering, tekst, TEGEL_DIKTE)
            }
            (Functie::Rijbaan | Functie::Parkeren, None) => {
                let patroon = if functie == Functie::Rijbaan {
                    neem_aan("van bss, kf in keperverband");
                    "AVH-BSS_KEIFORMAAT_KEPER"
                } else {
                    neem_aan("van bss, kf in elleboogverband");
                    "AVH-BSS_KEIFORMAAT_ELLEBOOG"
                };
                let (tekst, dikte) = verharding(patroon, &legenda).unwrap_or_default();
                (gewoon(LAAG_BSS, patroon, 1.0)?, tekst, dikte)
            }
        };
        stroken.push(Strook {
            l,
            r,
            functie,
            arcering,
            tekst,
            dikte,
        });
    }
    if !functies && !aangenomen.is_empty() {
        let_op.push(format!(
            "geen arcering in de situatie, dus aangenomen: {}",
            aangenomen.join("; ")
        ));
    }
    if !functies && stroken.iter().any(|s| s.functie == Functie::Platen) {
        let_op.push("de dikte van de platen is een aanname".to_string());
        if platen.iter().any(|p| p.2.maat_klopt_niet) {
            let_op.push(
                "de platen zijn op een andere maat getekend dan in de naam van hun blok staat; het profiel volgt de tekening"
                    .to_string(),
            );
        }
    }
    let mut maten = HashMap::new();
    for p in punten.iter().filter(|p| is_achter(p)) {
        let object = LayerName::parse(&p.laag)
            .map(|l| l.object)
            .unwrap_or_default();
        let maat =
            band(&object).ok_or_else(|| format!("onbekende maat van de band op {}.", p.laag))?;
        maten.insert(p.laag.clone(), maat);
    }
    let afgeleid = punten
        .iter()
        .filter(|p| !p.gemeten && !p.geschat && !p.laag.contains("OPSLUITBAND"))
        .filter(|p| !(p.soort == Soort::Goot || p.soort == Soort::Plaat))
        .count();
    if afgeleid > 0 {
        let_op.push(format!(
            "bij {afgeleid} lijnen staat geen hoogtemaat; die hoogte is berekend uit de maten ernaast"
        ));
    }
    if !hoogtes_bekend {
        let_op.push(
            "bij de doorsnede staan geen hoogtematen; het hoogteverloop is helemaal een aanname"
                .to_string(),
        );
    } else if punten.iter().any(|p| p.geschat) {
        let_op.push(
            "aan een kant ontbreken hoogtematen; daar is het gewone afschot aangenomen".to_string(),
        );
    }
    let mut geraden: Vec<&str> = punten
        .iter()
        .filter(|p| p.geraden)
        .filter_map(|p| Some(maten.get(&p.laag)?.naam.as_str()))
        .collect();
    geraden.sort_unstable();
    geraden.dedup();
    if !geraden.is_empty() {
        let_op.push(format!(
            "er staat alleen kant verharding, dus de banden zijn aangenomen: {}",
            geraden.join(", ")
        ));
    }
    if hagen.iter().any(|h| h.2) {
        let_op.push(
            "de haag staat in de situatie op de laag van een wal (GW-WAL); in de NLCS is dat GR-HAAG"
                .to_string(),
        );
    }
    let banden: Vec<_> = punten
        .windows(2)
        .filter(|w| is_band(w))
        .map(|w| {
            if w[0].soort == Soort::AchterkantBand {
                (&w[0], &w[1], true)
            } else {
                (&w[1], &w[0], false)
            }
        })
        .collect();
    let goten: Vec<_> = punten
        .windows(2)
        .filter(|w| is_goot(w))
        .map(|w| {
            let streks = ((w[1].s - w[0].s) / STREK).round().max(1.0) as usize;
            (&w[0], &w[1], streks)
        })
        .collect();

    let mut t = Tekening {
        schaal: SCHAAL_FACTOR,
        tekststijl: tekststijl.to_string(),
        objecten: Vec::new(),
    };
    let (eerste, laatste) = (&punten[0], &punten[punten.len() - 1]);
    let uiterst = |s: f64| {
        hagen
            .iter()
            .fold((s, s), |u, h| (u.0.min(h.0), u.1.max(h.1)))
    };
    let (links, rechts) = (x(uiterst(eerste.s).0), x(uiterst(laatste.s).1));
    let (weg_l, weg_r) = (x(punten[i_l].s), x(punten[i_r].s));
    if stroken
        .iter()
        .any(|s| !op_trottoir(s.l, s.r) && s.dikte != STEEN_DIKTE)
    {
        return Err("in de rijbaan liggen tegels; dat kan nog niet in een profiel.".to_string());
    }

    // Omschrijvingen. Dezelfde opbouw of band wordt maar een keer omschreven.
    let mm = |m: f64| (m * 1000.0).round();
    let mut gehad: Vec<Vec<String>> = Vec::new();
    // Eerst wat er staat en waar de lijn komt; dan pas aan welke kant de tekst past.
    let mut plekken: Vec<(f64, f64, Vec<String>)> = Vec::new();
    for (van, tot, _) in &hagen {
        let grond = format!("teelgrond, dik {}", mm(TEELGROND));
        let boven = y(maaiveld((van + tot) / 2.0)) + HAAG_HOOG * 0.75;
        plekken.push((
            x(tot - (tot - van) * 0.1),
            boven,
            vec!["haag".into(), grond],
        ));
    }
    if functies {
        plekken.clear();
    }
    for Strook {
        l,
        r,
        functie,
        tekst,
        dikte,
        ..
    } in stroken.iter().filter(|_| !functies)
    {
        // Vrij van de hoogtemaat aan de rechterkant en van de verkanting.
        let plek = match maat_in_smalle_strook(l, r) {
            Some(kant) => (l.s + r.s) / 2.0 - kant * (r.s - l.s) / 3.0,
            None => (r.s - 0.52).max((l.s + r.s) / 2.0),
        };
        let mut alineas = vec![tekst.clone()];
        let straatlaag = format!("straatlaag zand, dik {}", mm(STRAATLAAG));
        match functie {
            Functie::Groen => alineas.push(format!("teelgrond, dik {}", mm(TEELGROND))),
            Functie::Rijbaan | Functie::Parkeren => alineas.extend([
                straatlaag,
                format!("menggranulaat 0/31,5, dik {}", mm(FUNDERING)),
                format!("zand in zandbed, dik {}", mm(ZANDBED)),
            ]),
            Functie::Trottoir | Functie::Tegels | Functie::Platen => alineas.extend([
                straatlaag,
                format!("zand in zandbed, dik {}", mm(ZAND_TROTTOIR)),
            ]),
        }
        plekken.push((x(plek), y(maaiveld(plek)) - dikte / 2.0, alineas));
    }
    plekken.sort_by(|p, q| p.0.total_cmp(&q.0));
    // Ligt een verharding er vaker, dan de eerste keer dat de tekst links van de
    // lijn past zonder een andere tekst te raken.
    let mut gekozen: Vec<(f64, f64, Vec<String>)> = Vec::new();
    for (i, plek) in plekken.iter().enumerate() {
        if gekozen.iter().any(|p| p.2 == plek.2) {
            continue;
        }
        let nodig = plek
            .2
            .iter()
            .map(|r| tekstbreedte(r, LETTER))
            .fold(0.0, f64::max)
            + 0.4;
        let begin = gekozen.last().map_or(links - RAND_LINKS, |p| p.0);
        // Alleen tot aan de volgende andere tekst, zodat de volgorde blijft.
        let gelijk = plekken[i..]
            .iter()
            .take_while(|p| p.2 == plek.2 || gekozen.iter().any(|g| g.2 == p.2));
        let past = gelijk
            .filter(|p| p.2 == plek.2)
            .find(|p| p.0 - begin >= nodig);
        gekozen.push(past.unwrap_or(plek).clone());
    }
    let plekken = gekozen;
    // Links van de lijn als de tekst daar past, anders rechts, anders waar de
    // meeste ruimte is.
    let mut vlakken: Vec<Aanwijzing> = Vec::new();
    let mut vrij = links - RAND_LINKS;
    for (i, (plek, hoog, alineas)) in plekken.iter().enumerate() {
        let maak = |tot_x: f64| Aanwijzing {
            alineas: alineas.clone(),
            punt: (*plek, *hoog),
            tot_x,
        };
        let volgende = plekken
            .get(i + 1)
            .map_or(rechts + RAND_RECHTS, |p| p.0 - 0.17);
        let nodig = maak(f64::MAX).vak() + 0.07;
        let (ruim_l, ruim_r) = (plek - vrij, volgende - plek);
        let naar_links = ruim_l >= nodig || (ruim_r < nodig && ruim_l >= ruim_r);
        let gekozen = maak(if naar_links { vrij } else { volgende });
        vrij = if naar_links {
            plek + 0.24
        } else {
            gekozen.begin() + gekozen.vak() + 0.15
        };
        vlakken.push(gekozen);
    }
    let mut smal: Vec<Aanwijzing> = Vec::new();
    // De as telt mee: die loopt door tot de balk.
    let mut lijnen: Vec<f64> = vlakken.iter().map(|v| v.punt.0).chain([as_x]).collect();
    lijnen.extend(
        banden
            .iter()
            .map(|(achter, voor, _)| (x(achter.s) + x(voor.s)) / 2.0),
    );
    lijnen.extend(goten.iter().map(|(l, r, _)| (x(l.s) + x(r.s)) / 2.0));
    // Smalle onderdelen: hart, aanwijspunt, tekst, en of de tekst liefst links staat.
    let mut smalle: Vec<(f64, f64, Vec<String>, bool)> = Vec::new();
    for (achter, voor, is_links) in banden.iter().rev() {
        let maat = &maten[&achter.laag];
        // De banden van de rijbaan staan op menggranulaat, in specie. Een band in
        // zand vermelden we niet apart.
        let in_wat = if functies || op_trottoir(achter, voor) {
            ""
        } else {
            "in\u{a0}specie"
        };
        // Een aangenomen maat komt niet in het profiel, en in een VO telt alleen wat het is.
        let tekst = if achter.geraden || functies {
            let soort = maat.naam.split(' ').next().unwrap_or_default();
            vec![soort.to_string(), in_wat.to_string()]
        } else {
            let kleur = of_onbekend(kleur_uit(&legenda, &maat.kort));
            let komma = if in_wat.is_empty() { "" } else { ", " };
            vec![maat.kort.clone(), format!("{kleur}{komma}{in_wat}")]
        };
        smalle.push((
            (x(achter.s) + x(voor.s)) / 2.0,
            y(hoogte(achter)) - 0.05,
            tekst.into_iter().filter(|r| !r.is_empty()).collect(),
            *is_links,
        ));
    }
    for (l, r, streks) in &goten {
        let kleur = of_onbekend(kleur_uit(&legenda, "molgoot"));
        smalle.push((
            (x(l.s) + x(r.s)) / 2.0,
            y(hoogte(l)) - 0.04,
            if functies {
                vec!["molgoot".to_string()]
            } else {
                vec![
                    format!("{streks} strek bss, kf"),
                    format!("molgoot, {kleur}"),
                ]
            },
            l.s < as_s,
        ));
    }
    for (hier, punt_y, alineas, is_links) in smalle {
        if gehad.contains(&alineas) {
            continue;
        }
        gehad.push(alineas.clone());
        // De tekst staat aan de buitenkant, tot de volgende staande lijn. Past
        // hij daar niet op twee regels, dan aan de kant met de meeste ruimte.
        let tot_l = lijnen
            .iter()
            .copied()
            .filter(|l| *l < hier - 0.01)
            .fold(links - RAND_LINKS, f64::max)
            + 0.10;
        let tot_r = lijnen
            .iter()
            .copied()
            .filter(|l| *l > hier + 0.01)
            .fold(rechts + RAND_RECHTS, f64::min)
            - 0.10;
        let maak = |tot_x| Aanwijzing {
            alineas: alineas.clone(),
            punt: (hier, punt_y),
            tot_x,
        };
        let (eerst, anders) = if is_links {
            (tot_l, tot_r)
        } else {
            (tot_r, tot_l)
        };
        let mut keus = maak(eerst);
        if keus.regels().len() > 2 && (anders - hier).abs() > (eerst - hier).abs() {
            keus = maak(anders);
        }
        smal.push(keus);
    }
    let meeste = |lijst: &[Aanwijzing]| lijst.iter().map(|a| a.regels().len()).max().unwrap_or(0);
    let (boven_smal, boven_vlak, onder_tekst) = tekst_hoogtes(meeste(&smal), meeste(&vlakken));
    let vrij_boven_weg = if functies { AANKLEDING_HOOG } else { BOVEN_WEG };
    let nodig = vrij_boven_weg - onder_tekst;
    let (balk1, balk2) = (nap_y + BALK, nap_y + BALK + 1.0);

    // De breedte per functie: de rijbaan met zijn goten, en elke andere strook.
    let mut groepen: Vec<(Functie, f64, f64)> = Vec::new();
    for s in &stroken {
        match groepen.last_mut() {
            Some(g) if g.0 == s.functie && (g.2 - s.l.s).abs() < 1e-9 => g.2 = s.r.s,
            _ => groepen.push((s.functie, s.l.s, s.r.s)),
        }
    }
    for (l, r, _) in &goten {
        for g in groepen.iter_mut().filter(|g| g.0 == Functie::Rijbaan) {
            if (g.1 - r.s).abs() < 1e-9 {
                g.1 = l.s;
            } else if (g.2 - l.s).abs() < 1e-9 {
                g.2 = r.s;
            }
        }
    }
    // De rijbaan houdt zijn eigen fundering, ook waar die onder een parkeervak
    // doorloopt (45 graden). Een parkeervak kan dan een andere krijgen.
    let uitloop = STRAATLAAG + FUNDERING;
    let grenzen: Vec<f64> = groepen
        .windows(2)
        .filter_map(|w| {
            let half = |g: &(Functie, f64, f64)| uitloop.min((g.2 - g.1) / 2.0);
            match (w[0].0, w[1].0) {
                (Functie::Rijbaan, Functie::Parkeren) => Some(x(w[1].1) + half(&w[1])),
                (Functie::Parkeren, Functie::Rijbaan) => Some(x(w[0].2) - half(&w[0])),
                _ => None,
            }
        })
        .collect();

    // Opbouw onder de verharding.
    let weg: Vec<(f64, f64)> = punten[i_l..=i_r]
        .iter()
        .filter(|p| p.soort != Soort::AchterkantBand)
        .map(|p| (x(p.s), y(hoogte(p))))
        .collect();
    let zak = |diepte: f64| weg.iter().map(|p| (p.0, p.1 - diepte)).collect::<Vec<_>>();
    let n = weg.len();
    // Per kant: buitenkant band, onderkant band, en hoe de weg daar wegzakt.
    let hoogte_band = |i: usize| maten[&punten[i].laag].hoogte;
    let kanten = [
        (
            weg_l,
            y(hoogte(&punten[i_l])) - hoogte_band(i_l),
            weg[0],
            weg[1],
            -1.0,
        ),
        (
            weg_r,
            y(hoogte(&punten[i_r])) - hoogte_band(i_r),
            weg[n - 1],
            weg[n - 2],
            1.0,
        ),
    ];
    // Het punt waar de onderkant van een laag aan een kant stopt.
    let hoekpunt = |kant: usize, diepte: f64| {
        let (buiten, onder_band, rand, naast, richting) = kanten[kant];
        let helling = (naast.1 - rand.1) / (naast.0 - rand.0).abs();
        let onderkant = rand.1 - diepte;
        let band = (buiten - rand.0).abs();
        let u = uitsteek(onder_band - onderkant, helling, band);
        (buiten + richting * u, onderkant - helling * (band + u))
    };
    let d_straat = STEEN_DIKTE + STRAATLAAG;
    let d_fund = d_straat + FUNDERING;

    let mut straat = zak(d_straat);
    straat.insert(0, (weg[0].0, weg[0].1 - STEEN_DIKTE));
    straat.push((weg[n - 1].0, weg[n - 1].1 - STEEN_DIKTE));

    // Fundering: tegen de onderkant van de straatlaag, en onder de banden door.
    let (fl, fr) = (hoekpunt(0, d_fund), hoekpunt(1, d_fund));
    // Onder en achter de band ligt de specie; de fundering sluit daarop aan.
    let specie = |kant: usize| {
        let (buiten, ob, rand, _, richting) = kanten[kant];
        let uit = |d: f64| buiten + richting * d;
        [
            (rand.0, ob - SPECIE),
            (uit(SPECIE + SPECIE_ACHTER), ob - SPECIE),
            (uit(SPECIE_ACHTER), ob),
        ]
    };
    let (sl, sr) = (specie(0), specie(1));
    let mut fundering = vec![(fl.0, kanten[0].1), sl[2], sl[1], sl[0]];
    fundering.extend(zak(d_straat));
    fundering.extend([sr[0], sr[1], sr[2], (fr.0, kanten[1].1), fr]);
    fundering.extend(zak(d_fund)[1..n - 1].iter().rev());
    fundering.push(fl);

    // Zandbed: de onderkant is vlak, de bovenkant ligt in het profiel van de
    // fundering. De onderkant zakt tot het zand overal minstens ZANDBED_MIN en
    // gemiddeld minstens ZANDBED dik is. Dieper is ook breder (45 graden),
    // vandaar de herhaling.
    let zandhoek = |kant: usize, onder: f64| {
        let (buiten, onder_band, rand, naast, richting) = kanten[kant];
        let helling = (naast.1 - rand.1) / (naast.0 - rand.0).abs();
        let u = onder_band - onder;
        (
            buiten + richting * u,
            rand.1 - d_fund - helling * ((buiten - rand.0).abs() + u),
        )
    };
    let zand_boven = |onder: f64| {
        let mut b = vec![zandhoek(0, onder)];
        b.extend(&zak(d_fund)[1..n - 1]);
        b.push(zandhoek(1, onder));
        b
    };
    let dunste =
        |b: &[(f64, f64)], onder: f64| b.iter().map(|p| p.1).fold(f64::INFINITY, f64::min) - onder;
    let mut onder = fl.1.min(fr.1) - ZANDBED_MIN;
    for _ in 0..100 {
        let b = zand_boven(onder);
        onder -= (ZANDBED_MIN - dunste(&b, onder))
            .max(ZANDBED - gemiddelde_dikte(&b, onder))
            .max(0.0);
    }
    let mut zandbed = zand_boven(onder);
    let (zl, zr) = (zandbed[0], zandbed[n - 1]);
    zandbed.extend([(zr.0, onder), (zl.0, onder)]);

    // Naast de weg: trottoir, platen en groen, van de weg af naar buiten. De
    // onderkant van het zand en de teelgrond is vlak.
    let mut naast: Vec<Naast> = Vec::new();
    for kant in [1, 0] {
        let mut rij: Vec<&Strook> = stroken
            .iter()
            .filter(|s| match kant {
                1 => s.l.s >= punten[i_r].s,
                _ => s.r.s <= punten[i_l].s,
            })
            .collect();
        if kant == 0 {
            rij.reverse();
        }
        let (f, z, sp) = if kant == 1 {
            (fr, zr, sr)
        } else {
            (fl, zl, sl)
        };
        let richting = kanten[kant].4;
        for (nr, strook) in rij.into_iter().enumerate() {
            let (binnen, voor) = if kant == 1 {
                (strook.l, strook.r)
            } else {
                (strook.r, strook.l)
            };
            // De band die direct aan deze kant tegen de strook staat: buitenkant,
            // onderkant.
            let band_bij = |p: &Punt| {
                banden
                    .iter()
                    .find(|(achter, v, _)| v.s == p.s && op_trottoir(achter, v))
                    .map(|(achter, ..)| {
                        (x(achter.s), y(hoogte(achter)) - maten[&achter.laag].hoogte)
                    })
            };
            let (xb, yb) = (x(binnen.s), y(hoogte(binnen)));
            let (xv, yv) = (x(voor.s), y(hoogte(voor)));
            let groen = strook.functie == Functie::Groen;
            let (d, dik) = if groen {
                (0.0, TEELGROND)
            } else {
                (strook.dikte + STRAATLAAG, ZAND_TROTTOIR)
            };
            let bodem = (yb + yv) / 2.0 - d - dik;
            let boven = [(xb, yb - d), (xv, yv - d)];
            let buitenband = band_bij(voor);
            if strook.functie == Functie::Trottoir
                && buitenband.is_none()
                && voor.soort != Soort::Lijn
            {
                return Err("het trottoir heeft geen opsluitband aan de buitenkant.".to_string());
            }
            let omtrek = if nr == 0 {
                let op_band = kanten[kant].1;
                let weg = [(xb, op_band + SPECIE_ACHTER), sp[2], (f.0, op_band), f, z];
                let zand = trottoirzand(weg, boven, buitenband.unwrap_or(boven[1]), bodem);
                if zand.is_none() && !functies {
                    return Err("wat naast de weg ligt, komt in de fundering van de rijbaan; dat kan nog niet.".to_string());
                }
                zand.unwrap_or_default()
            } else {
                // Los van de weg: tussen, en onder, de eigen banden.
                let binnenband = band_bij(binnen);
                let mut rand = vec![boven[0], boven[1]];
                if let Some((xa, ob)) = buitenband {
                    rand.extend([(xv, ob), (xa, ob)]);
                }
                rand.push((buitenband.map_or(xv, |b| b.0), bodem));
                rand.push((binnenband.map_or(xb, |b| b.0), bodem));
                if let Some((xa, ob)) = binnenband {
                    rand.extend([(xa, ob), (xb, ob)]);
                }
                let begin = binnenband.map_or(xb, |b| b.0);
                if !functies && (z.0 - begin) * richting > 0.05 && bodem < z.1 {
                    let_op.push(format!(
                        "de grond onder {} loopt door het zandbed van de rijbaan",
                        strook.functie.naam()
                    ));
                }
                rand
            };
            if strook.functie == Functie::Trottoir && (yv - yb) < 0.0 {
                let_op.push("het trottoir loopt af van de rijbaan af".to_string());
            }
            naast.push(Naast {
                omtrek,
                groen,
                boven: [(xb, yb), (xv, yv)],
                bodem,
                dikte: strook.dikte,
                plaat: strook.functie == Functie::Platen,
            });
        }
    }
    // Zonder opbouw is er onder de verharding alleen ruimte nodig voor de verkanting.
    let laagste = punten.iter().map(hoogte).fold(f64::INFINITY, f64::min);
    let onder = if functies { y(laagste) - 0.45 } else { onder };
    let grond = naast.iter().filter(|_| !functies);
    let diepste_grond = grond.map(|n| n.bodem).fold(onder, f64::min);
    let mut diepste = diepste_grond;

    // Leidingen: hart en onderkant op papier. Wat onder het zandbed ligt, krijgt een
    // sleuf; buizen vlak bij elkaar delen er een.
    let buizen: Vec<(f64, f64, f64)> = leidingen
        .iter()
        .map(|l| (x(l.s), y(l.onderkant(maaiveld(l.s))), l.buitenmaat()))
        .collect();
    for (l, (_, buis_onder, d)) in leidingen.iter().zip(&buizen) {
        if !functies && l.laag != LAAG_PERS && buis_onder + d >= onder {
            return Err(format!(
                "het riool ({}) ligt in het zandbed van de weg; dat kan nog niet.",
                l.regels().join(" ")
            ));
        }
    }
    let sleufranden = if functies {
        Vec::new()
    } else {
        sleuven(&buizen, onder)
    };
    if sleufranden
        .iter()
        .any(|r| r[0].0 <= zl.0 || r[r.len() - 1].0 >= zr.0)
    {
        return Err(
            "de sleuf van het riool komt naast het zandbed van de weg uit; dat kan nog niet."
                .to_string(),
        );
    }
    let cirkels: Vec<Vec<(f64, f64)>> = buizen
        .iter()
        .map(|(hart, buis_onder, d)| {
            (0..72)
                .map(|i| (f64::from(i) * 5.0).to_radians())
                .map(|h| {
                    (
                        hart + d / 2.0 * h.cos(),
                        buis_onder + d / 2.0 + d / 2.0 * h.sin(),
                    )
                })
                .collect()
        })
        .collect();
    diepste = sleufranden
        .iter()
        .flatten()
        .map(|p| p.1)
        .chain(buizen.iter().map(|b| b.1 - 0.05))
        .fold(diepste, f64::min);
    for (soort, laag, (diameter, dekking)) in [
        ("het riool", "", RIOOL_AANNAME),
        ("de persleiding", LAAG_PERS, PERS_AANNAME),
    ] {
        let hier = || {
            leidingen
                .iter()
                .filter(|l| (l.laag == LAAG_PERS) != laag.is_empty())
        };
        let mut wat = Vec::new();
        if hier().any(|l| l.diameter.is_none()) {
            wat.push(format!("rond {:.0}", diameter * 1000.0));
        }
        if hier().any(|l| l.bob.is_none()) {
            wat.push(format!("een dekking van {dekking:.2} m").replace('.', ","));
        }
        if !wat.is_empty() {
            let_op.push(format!(
                "van {soort} staan niet alle maten in de situatie; aangenomen: {}",
                wat.join(" en ")
            ));
        }
    }

    // Hagen: een rechthoek op het maaiveld, met teelgrond eronder.
    for (van, tot, _) in &hagen {
        let grond = y(maaiveld((van + tot) / 2.0));
        let (x1, x2) = (x(*van), x(*tot));
        let raakt_weg = x2 > zl.0 && x1 < zr.0;
        let bodem = if raakt_weg {
            (grond - TEELGROND).max(zl.1.max(zr.1))
        } else {
            grond - TEELGROND
        };
        let rechthoek = |a: f64, b: f64| [(x1, a), (x2, a), (x2, b), (x1, b), (x1, a)];
        if !functies {
            t.vlak(
                &format!("{LAAG_TEELGROND}-AD"),
                nlcs_patroon("AGW-GROND_TEELAARDE-SOD", SCHAAL_FACTOR)?,
                SCHAAL_FACTOR,
                0.0,
                [x1, bodem, x2, grond],
            );
            t.lijn(&format!("{LAAG_TEELGROND}-GD"), &rechthoek(bodem, grond));
            diepste = diepste.min(bodem);
        }
        t.lijn(
            &format!("{LAAG_HAAG}-GD"),
            &rechthoek(grond, grond + HAAG_HOOG),
        );
    }
    // Maaiveld tussen de verharding en wat daarnaast staat.
    for (rand, uit) in [(eerste, links), (laatste, rechts)] {
        if (uit - x(rand.s)).abs() > 0.01 {
            let hoog = y(hoogte(rand));
            t.lijn(
                &format!("{LAAG_MAAIVELD}-GD"),
                &[(uit, hoog), (x(rand.s), hoog)],
            );
        }
    }

    // Nutstrace, onder de andere arceringen door.
    // Buiten de verharding is er geen maaiveldhoogte om vanaf te meten.
    let onder_verharding = |(_, s1, s2): &(String, f64, f64)| {
        let hart = (s1 + s2) / 2.0;
        punten.windows(2).find(|w| w[0].s <= hart && hart <= w[1].s)
    };
    let strook = nuts.as_ref().and_then(|n| Some((n, onder_verharding(n)?)));
    if nuts.is_some() && strook.is_none() {
        let_op.push("het nutstrac\u{e9} ligt naast de verharding en is niet getekend".to_string());
    }
    if let Some(((laag, s1, s2), w)) = strook {
        // Een strook kent geen arcering, wel een vulkleur (252).
        let (gd, vulling, tekst) = (
            format!("{laag}-GD"),
            format!("{laag}-V"),
            format!("{laag}-T25"),
        );
        // Het maaiveld is de verharding boven het hart van de strook.
        let hart = (s1 + s2) / 2.0;
        let maaiveld =
            hoogte(&w[0]) + (hoogte(&w[1]) - hoogte(&w[0])) * (hart - w[0].s) / (w[1].s - w[0].s);
        let (x1, x2, boven) = (x(*s1), x(*s2), y(maaiveld) - NUTS_DIEP);
        let onder = boven - NUTS_HOOG;
        t.vlak(
            &vulling,
            HatchPattern::solid(),
            1.0,
            0.0,
            [x1, onder, x2, boven],
        );
        // Doorschijnend: de vulkleur is dezelfde als die van de arceringen.
        t.laatste(|c| c.transparency = Transparency::from_percent_points(50.0));
        t.lijn(
            &gd,
            &[
                (x1, onder),
                (x2, onder),
                (x2, boven),
                (x1, boven),
                (x1, onder),
            ],
        );
        let plek = onder.min(diepste_grond) - 0.20;
        t.tekst(&tekst, "nutstrac\u{e9}", (x1 + x2) / 2.0, plek, true);
        diepste = diepste.min(plek);
    }

    // Zand of teelgrond naast de weg, met de tegels en platen.
    for n in &naast {
        let (laag, patroon) = if n.groen {
            (LAAG_TEELGROND, "AGW-GROND_TEELAARDE-SOD")
        } else {
            (LAAG_ZANDBED, "AGW-GROND_ZAND_CUNETZAND-SOD")
        };
        if !functies {
            t.vorm(
                &format!("{laag}-AD"),
                nlcs_patroon(patroon, SCHAAL_FACTOR)?,
                SCHAAL_FACTOR,
                0.0,
                &[&n.omtrek],
            );
            let mut dicht = n.omtrek.clone();
            dicht.push(n.omtrek[0]);
            t.lijn(&format!("{laag}-GD"), &dicht);
        }
        if n.groen {
            t.lijn(&format!("{LAAG_MAAIVELD}-GD"), &n.boven);
            continue;
        }
        let [l, r] = n.boven;
        let vorm = [l, r, (r.0, r.1 - n.dikte), (l.0, l.1 - n.dikte), l];
        if n.plaat {
            t.vorm(LAAG_BETON, HatchPattern::solid(), 1.0, 0.0, &[&vorm[..4]]);
        }
        t.lijn("N-WE-VH-KANTVERHARDING-GD", &vorm);
    }
    // Opsluitbanden: een rechthoek. Trottoirbanden volgen hieronder.
    for (achter, voor, _) in &banden {
        if achter.laag.contains("TROTTOIRBAND") {
            continue;
        }
        let (xa, xv, boven) = (x(achter.s), x(voor.s), y(hoogte(achter)));
        let onderkant = boven - maten[&achter.laag].hoogte;
        let [x1, y1, x2, y2] = [xa.min(xv), onderkant, xa.max(xv), boven];
        t.vlak(
            LAAG_BETON,
            HatchPattern::solid(),
            1.0,
            0.0,
            [x1, y1, x2, y2],
        );
        t.lijn(
            &format!("{}D", achter.laag),
            &[(x1, y1), (x2, y1), (x2, y2), (x1, y2), (x1, y1)],
        );
    }

    // Een buis is een gat in het zand; hij kan deels in het zandbed liggen.
    let stukken = |richting: f64| -> Vec<Vec<(f64, f64)>> {
        cirkels
            .iter()
            .map(|c| knip(c, onder, richting))
            .filter(|c| c.len() > 2)
            .collect()
    };
    let (gaten_zandbed, gaten_sleuf) = (stukken(1.0), stukken(-1.0));
    let mut kanten_fundering = vec![f64::NEG_INFINITY];
    kanten_fundering.extend(&grenzen);
    kanten_fundering.push(f64::INFINITY);
    let funderingen = kanten_fundering
        .windows(2)
        .map(|w| knip_breedte(&fundering, w[0], w[1]))
        .map(|stuk| (LAAG_FUNDERING, "AVH-FUNDERING_GRAN-SOD", stuk));
    let zand = (
        LAAG_ZANDBED,
        "AGW-GROND_ZAND_CUNETZAND-SOD",
        zandbed.clone(),
    );
    for (laag, patroon, rand) in std::iter::once(zand)
        .chain(funderingen)
        .filter(|_| !functies)
    {
        let (gd, ad) = (format!("{laag}-GD"), format!("{laag}-AD"));
        t.vorm(
            &ad,
            nlcs_patroon(patroon, SCHAAL_FACTOR)?,
            SCHAAL_FACTOR,
            0.0,
            &randen_met_gaten(
                &rand,
                if laag == LAAG_ZANDBED {
                    &gaten_zandbed
                } else {
                    &[]
                },
            ),
        );
        let mut dicht = rand.clone();
        dicht.push(rand[0]);
        t.lijn(&gd, &dicht);
    }
    if !functies {
        t.lijn(&format!("{LAAG_STRAATLAAG}-GD"), &straat);
    }

    // De NLCS heeft geen eigen patroon voor specie; zandcement komt het dichtst
    // in de buurt en hoort bij dezelfde groep (AVH-FUNDERING).
    let (specie_gd, specie_ad) = (format!("{LAAG_SPECIE}-GD"), format!("{LAAG_SPECIE}-AD"));
    for (kant, sp) in [sl, sr].iter().enumerate().filter(|_| !functies) {
        let (buiten, ob, rand, ..) = kanten[kant];
        let begin = (rand.0, ob);
        let rand = [
            begin,
            sp[0],
            sp[1],
            (buiten, ob + SPECIE_ACHTER),
            (buiten, ob),
            begin,
        ];
        let patroon = nlcs_patroon(
            "AVH-FUNDERING_ZANDCEMENTSTA-SOD",
            SCHAAL_FACTOR * SPECIE_FIJN,
        )?;
        t.vorm(
            &specie_ad,
            patroon,
            SCHAAL_FACTOR * SPECIE_FIJN,
            0.0,
            &[&rand[..5]],
        );
        t.lijn(&specie_gd, &rand);
    }

    // De sleuven onder het zandbed. Een sleuf kent geen arcering: het zand staat op
    // de laag van het zand.
    for rand in &sleufranden {
        let (van, tot) = (rand[0].0, rand[rand.len() - 1].0);
        let hier: Vec<_> = gaten_sleuf
            .iter()
            .filter(|gat| van < gat[0].0 && gat[0].0 < tot)
            .cloned()
            .collect();
        t.vorm(
            &format!("{LAAG_ZANDBED}-AD"),
            nlcs_patroon("AGW-GROND_ZAND_CUNETZAND-SOD", SCHAAL_FACTOR)?,
            SCHAAL_FACTOR,
            0.0,
            &randen_met_gaten(rand, &hier),
        );
        t.lijn(&format!("{LAAG_SLEUF}-GD"), rand);
    }
    for (l, (hart, buis_onder, d)) in leidingen.iter().zip(&buizen) {
        let midden = Vector3::new(*hart, buis_onder + d / 2.0, 0.0);
        let buis = Circle::from_center_radius(midden, d / 2.0);
        t.voeg_toe(EntityType::Circle(buis), &format!("{}-GD", l.laag));
    }
    // Naam en bob op een streep, buiten de sleuven en onder het zandbed.
    let (sleuf_l, sleuf_r) = sleufranden.iter().fold((as_x, as_x), |u, r| {
        (u.0.min(r[0].0), u.1.max(r[r.len() - 1].0))
    });
    let (sleuf_l, sleuf_r) = buizen.iter().fold((sleuf_l, sleuf_r), |u, b| {
        (u.0.min(b.0 - b.2), u.1.max(b.0 + b.2))
    });
    for (nr, links_ervan, streep) in leidingteksten(&leidingen, &buizen, as_x, onder) {
        let l = &leidingen[nr];
        let (hart, buis_onder, d) = buizen[nr];
        let regels = l.regels();
        let (kant, rand) = if links_ervan {
            (-1.0, sleuf_l)
        } else {
            (1.0, sleuf_r)
        };
        let begin = rand + kant * 0.25;
        let breed = regels
            .iter()
            .map(|r| tekstbreedte(r, LETTER))
            .fold(0.0, f64::max);
        let bij_buis = buisstreep(l, buis_onder, d);
        // Eerst recht de sleuf uit, dan schuin naar de tekst.
        let mut lijn = vec![(hart, bij_buis)];
        if (streep - bij_buis).abs() > 1e-6 {
            lijn.push((rand + kant * 0.05, bij_buis));
            lijn.push((begin, streep));
        }
        lijn.push((begin + kant * breed, streep));
        t.lijn(&format!("{LAAG_AANPIJLING_RIOOL}-GD"), &lijn);
        let t25 = MText {
            value: regels.join("\\P"),
            insertion_point: Vector3::new(begin, streep + 0.05, 0.0),
            height: LETTER,
            rectangle_width: breed + 0.05,
            style: tekststijl.to_string(),
            attachment_point: if links_ervan {
                AttachmentPoint::BottomRight
            } else {
                AttachmentPoint::BottomLeft
            },
            ..MText::default()
        };
        let laag = match l.bob {
            Some(_) => format!("{}_BOB-T25", l.laag),
            None => format!("{}-T25", l.laag),
        };
        t.voeg_toe(EntityType::MText(Box::new(t25)), &laag);
        diepste = diepste.min(streep - 0.05);
    }

    // N.A.P.-lijn met tekst.
    t.lijn(
        "X-XX-AL-NAP-GD",
        &[(links - RAND_LINKS, nap_y), (rechts + RAND_RECHTS, nap_y)],
    );
    t.tekst(
        "X-XX-AL-VERWIJZING_DOORSNEDE-T25",
        &if hoogtes_bekend {
            nap_tekst(niveau)
        } else {
            "hoogte onbekend".to_string()
        },
        links - RAND_LINKS,
        nap_y + 0.05,
        false,
    );

    // Verharding: boven- en onderkant doorlopend, zijkanten dicht. Bij een molgoot
    // onderbroken: daar liggen de streks elk op hun eigen hoogte.
    let mut stuk: Vec<(f64, f64)> = Vec::new();
    for (i, p) in weg.iter().enumerate() {
        stuk.push(*p);
        let bij_goot = goten.iter().any(|(l, ..)| (x(l.s) - p.0).abs() < 1e-9);
        if i + 1 == n || bij_goot {
            let mut omtrek = stuk.clone();
            omtrek.extend(stuk.iter().rev().map(|p| (p.0, p.1 - STEEN_DIKTE)));
            omtrek.push(stuk[0]);
            if stuk.len() > 1 {
                t.lijn("N-WE-VH-KANTVERHARDING-GD", &omtrek);
            }
            stuk.clear();
        }
    }
    for (l, r, streks) in &goten {
        let (van, tot) = ((x(l.s), y(hoogte(l))), (x(r.s), y(hoogte(r))));
        let breed = (tot.0 - van.0) / *streks as f64;
        for i in 0..*streks {
            let (x1, x2) = (van.0 + breed * i as f64, van.0 + breed * (i + 1) as f64);
            let diep = if i == 0 || i + 1 == *streks {
                0.0
            } else {
                GOOT_DIEP
            };
            let boven = lineair(van, tot, (x1 + x2) / 2.0) - diep;
            let steen = boven - STEEN_DIKTE;
            t.lijn(
                &format!("{}D", l.laag),
                &[
                    (x1, steen),
                    (x2, steen),
                    (x2, boven),
                    (x1, boven),
                    (x1, steen),
                ],
            );
        }
    }

    // Omschrijvingen, onder de N.A.P.-lijn.
    for (lijst, boven) in [(&smal, boven_smal), (&vlakken, boven_vlak)] {
        for a in lijst {
            t.aanwijzing(a, nap_y + boven);
        }
    }

    let op_de_strook: Vec<(Functie, f64, f64)> = stroken
        .iter()
        .filter(|s| s.functie != Functie::Rijbaan)
        .map(|s| (s.functie, s.l.s, s.r.s))
        .collect();
    // Gaat het om de functies, dan staan de namen in de balk.
    let rij = |hoogte: f64| nap_y + hoogte;
    for (functie, l, r) in groepen.iter().filter(|_| functies) {
        t.tekst(
            "X-XX-AL-REFERENTIE-T25",
            functie.naam(),
            (x(*l) + x(*r)) / 2.0,
            (balk1 + balk2 - LETTER) / 2.0,
            true,
        );
    }
    for (functie, l, r) in &groepen {
        if matches!(functie, Functie::Rijbaan | Functie::Parkeren) {
            let boven = rij(if functies { RIJ_NAAM } else { RIJ_BREEDTE });
            t.maat(&middelen.maatstijl, x(*l), x(*r), balk1, boven, None);
        }
    }
    if !functies {
        // Een band hoort bij de strook die verder van de weg af ligt.
        let mut met_band = groepen.clone();
        for (achter, voor, _) in &banden {
            let (van, tot) = (achter.s.min(voor.s), achter.s.max(voor.s));
            let begint = met_band.iter().position(|g| (g.1 - tot).abs() < 1e-9);
            let eindigt = met_band.iter().position(|g| (g.2 - van).abs() < 1e-9);
            let rechts = van > as_s;
            match (begint, eindigt) {
                (Some(i), None) => met_band[i].1 = van,
                (Some(i), _) if rechts => met_band[i].1 = van,
                (_, Some(i)) => met_band[i].2 = tot,
                _ => {}
            }
        }
        let hagen = hagen.iter().map(|h| ("haag", h.0, h.1));
        let namen = met_band.iter().map(|g| (g.0.naam(), g.1, g.2));
        for (naam, l, r) in namen.chain(hagen) {
            t.naam_op_maat(&middelen.maatstijl, x(l), x(r), balk1, rij(RIJ_NAAM), naam);
        }
    }
    for Strook {
        l,
        r,
        functie,
        arcering,
        ..
    } in stroken
    {
        let (x1, x2) = (x(l.s), x(r.s));
        match arcering {
            _ if functies && functie != Functie::Groen => {}
            Some((laag, patroon, schaal, hoek)) => {
                let vlak = [x1, balk1, x2, balk2];
                // Tegels beginnen heel aan de kant van de weg.
                let rand = if l.s < as_s { x2 } else { x1 };
                let (patroon, hoek) = match tegels_vanaf(&patroon.name, schaal, (rand, balk1)) {
                    Some(tegels) => (tegels, FRAC_PI_2),
                    None => (patroon, hoek),
                };
                t.vlak(&format!("{laag}D"), patroon, schaal, hoek, vlak);
            }
            None => {
                let vlak = [x1, balk1, x2, balk2];
                t.vlak(LAAG_BETON, HatchPattern::solid(), 1.0, 0.0, vlak);
            }
        }
        if functie != Functie::Groen && !l.geschat && !r.geschat {
            let pct = verkanting(hoogte(l), hoogte(r), r.s - l.s);
            let midden = (y(hoogte(l)) + y(hoogte(r))) / 2.0;
            let (px, py) = match maat_in_smalle_strook(l, r) {
                // Onder de verharding als er een auto of voetganger op staat.
                _ if functies => ((x1 + x2) / 2.0, midden - 0.32),
                Some(kant) if kant < 0.0 => (x1 + 0.28, midden + 0.40),
                Some(_) => (x2 - 0.28, midden + 0.40),
                None => ((x1 + x2) / 2.0, midden + 0.08),
            };
            let pct = format!("{pct}%").replace('.', ",");
            t.tekst("N-WE-VH-VERKANTING-T25", &pct, px, py, true);
        }
        t.maat(&middelen.maatstijl, x1, x2, balk1, rij(RIJ_DEEL), None);
    }
    for (l, r, streks) in &goten {
        let (x1, x2) = (x(l.s), x(r.s));
        t.maat(&middelen.maatstijl, x1, x2, balk1, rij(RIJ_DEEL), None);
        for i in 1..*streks {
            let voeg = x1 + (x2 - x1) * i as f64 / *streks as f64;
            t.lijn(&format!("{}D", l.laag), &[(voeg, balk1), (voeg, balk2)]);
        }
    }
    for (van, tot, _) in &hagen {
        let (x1, x2) = (x(*van), x(*tot));
        t.vlak(
            &format!("{LAAG_GROEN}-AD"),
            nlcs_patroon("AGR-HEESTERS-SO", SCHAAL_FACTOR)?,
            SCHAAL_FACTOR,
            0.0,
            [x1, balk1, x2, balk2],
        );
        for kant in [x1, x2] {
            t.lijn("X-XX-AL-PROFIELBALK-GD", &[(kant, balk1), (kant, balk2)]);
        }
        t.maat(&middelen.maatstijl, x1, x2, balk1, rij(RIJ_DEEL), None);
    }
    for (achter, voor, is_links) in banden {
        let (xa, xv) = (x(achter.s), x(voor.s));
        let trottoirband = achter.laag.contains("TROTTOIRBAND");
        if trottoirband {
            let (boven, hoog) = (y(hoogte(achter)), maten[&achter.laag].hoogte);
            if let Some(blok) = middelen.bandblokken.get(&((hoog * 1000.0).round() as u32)) {
                let mut i = Insert::new(blok.clone(), Vector3::new(xa, boven, 0.0));
                if is_links {
                    i.set_x_scale(-1.0);
                }
                t.voeg_toe(
                    EntityType::Insert(i),
                    "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND-SD",
                );
            } else {
                // Geen symbool van deze maat: de vorm zelf.
                let top = if is_links {
                    xv - BAND_SCHUIN
                } else {
                    xv + BAND_SCHUIN
                };
                let onder = boven - hoog;
                let vorm = [
                    (xa, onder),
                    (xv, onder),
                    (xv, boven - ZICHT),
                    (top, boven),
                    (xa, boven),
                    (xa, onder),
                ];
                t.vorm(LAAG_BETON, HatchPattern::solid(), 1.0, 0.0, &[&vorm[..5]]);
                t.lijn(&format!("{}D", achter.laag), &vorm);
            }
        }
        let schuin = if is_links {
            xv - BAND_SCHUIN
        } else {
            xv + BAND_SCHUIN
        };
        t.vlak(
            LAAG_BETON,
            HatchPattern::solid(),
            1.0,
            0.0,
            [xa.min(xv), balk1, xa.max(xv), balk2],
        );
        if trottoirband {
            t.lijn(
                "X-XX-AL-PROFIELBALK-GD",
                &[(schuin, balk1), (schuin, balk2)],
            );
        }
        if achter.zonder_lijn {
            continue;
        }
        let naast = if is_links { xv + 0.50 } else { xv - 0.50 };
        t.maat(
            &middelen.maatstijl,
            xa.min(xv),
            xa.max(xv),
            balk1,
            rij(RIJ_BAND),
            Some(naast),
        );
    }

    if functies {
        let mut vlakken: Vec<(Functie, f64, f64)> = vec![(Functie::Rijbaan, rijbaan.0, rijbaan.1)];
        vlakken.extend(op_de_strook);
        for (functie, l, r) in vlakken {
            let mut staat = aankleding(functie, l, r);
            if staat.is_empty() && functie == Functie::Parkeren {
                // Een goot langs het vak hoort bij de ruimte voor de auto.
                let links = goten.iter().find(|g| g.1.s == l).map_or(l, |g| g.0.s);
                let rechts = goten.iter().find(|g| g.0.s == r).map_or(r, |g| g.1.s);
                staat = aankleding(functie, links, rechts);
            }
            for (symbool, s) in staat {
                let hoog = y(maaiveld(s));
                let plek = Vector3::new(x(s), hoog, 0.0);
                let mut blok = Insert::new(symbool.to_string(), plek);
                // Van opzij staat de auto met beide wielen op de helling.
                if symbool == AUTO_OPZIJ {
                    blok.rotation = (y(maaiveld(s + AUTO_LANG)) - hoog).atan2(AUTO_LANG);
                }
                t.voeg_toe(EntityType::Insert(blok), LAAG_AANKLEDING);
            }
        }
    }

    // Hoogtematen: bij een band naar buiten toe, bij de as links ervan, en bij de
    // kant van een verharding aan de kant van de verharding.
    for (i, p) in punten.iter().enumerate() {
        if p.laag.contains("OPSLUITBAND") || !p.gemeten {
            continue;
        }
        let maat = hoogtemaat(hoogte(p));
        let naast_band = |j: usize| {
            punten
                .get(j)
                .is_some_and(|q| is_achter(q) && (q.s - p.s).abs() < BAND_MAX)
        };
        let naar_links = match p.soort {
            Soort::As => true,
            Soort::AchterkantBand => i == i_l,
            Soort::KantVerharding => naast_band(i + 1),
            // Naast de goot, vrij van de streks.
            Soort::Goot => goten.iter().any(|(l, ..)| l.s == p.s),
            Soort::Plaat | Soort::Lijn => false,
        };
        let kant = if naar_links { -1.0 } else { 1.0 };
        t.peilmaat(x(p.s), y(hoogte(p)), &maat, kant);
    }

    // Profielbalk en as, na de vlakken zodat de lijnen zichtbaar blijven.
    t.lijn(
        "X-XX-AL-PROFIELBALK-GD",
        &[(links - RAND_LINKS, balk1), (rechts + RAND_RECHTS, balk1)],
    );
    t.lijn(
        "X-XX-AL-PROFIELBALK-GD",
        &[(links - RAND_LINKS, balk2), (rechts + RAND_RECHTS, balk2)],
    );
    for p in punten.iter().filter(|p| p.soort != Soort::As) {
        t.lijn(
            "X-XX-AL-PROFIELBALK-GD",
            &[(x(p.s), balk1), (x(p.s), balk2)],
        );
    }
    t.lijn("N-WE-AM-AS-GD", &[(as_x, diepste - 0.15), (as_x, balk2)]);
    t.tekst("X-XX-AL-REFERENTIE-T25", "as-weg", as_x, balk2 + 0.05, true);

    let titel = match &middelen.letter {
        Some(letter) => format!("Dwarsprofiel {letter}-{letter}'"),
        None => "Dwarsprofiel".to_string(),
    };
    let (titel_x, titel_y) = (links - RAND_LINKS, diepste - 0.50);
    let laag = "X-XX-AL-VERWIJZING_DOORSNEDE";
    t.tekst(&format!("{laag}-T50"), &titel, titel_x, titel_y, false);
    if let Some(EntityType::Text(tekst)) = t.objecten.last_mut() {
        tekst.height = LETTER * 2.0;
        tekst.style.clone_from(&middelen.titelstijl);
    }
    t.tekst(
        &format!("{laag}-T25"),
        &format!("schaal 1:{NOEMER}"),
        titel_x,
        titel_y - 0.27,
        false,
    );
    Ok((t, let_op, nodig))
}

/// Draait het profiel om het klikpunt.
fn draai(t: &mut Tekening, (x, y): (f64, f64), hoek: f64) {
    if hoek.abs() < 1e-9 {
        return;
    }
    let om = Vector3::new(x, y, 0.0);
    let draaiing = Transform::from_rotation_with_origin(Vector3::UNIT_Z, hoek, om);
    for e in &mut t.objecten {
        e.as_entity_mut().apply_transform(&draaiing);
    }
}

/// Vrije ruimte tussen het klikpunt en het profiel, in meters.
const ONDER_KLIK: f64 = 1.0;

/// Het hoogste punt van de profielbalk, die altijd bovenaan staat.
fn bovenkant(t: &Tekening) -> f64 {
    t.objecten
        .iter()
        .filter_map(|e| match e {
            EntityType::LwPolyline(l) if l.common.layer.contains("PROFIELBALK") => Some(l),
            _ => None,
        })
        .flat_map(|l| l.vertices.iter().map(|v| v.location.y))
        .fold(f64::MIN, f64::max)
}

/// Verder van het eind van de doorsnedelijn hoort een symbool er niet bij.
const LETTER_BIJ: f64 = 5.0;

/// Begin en eind van de aangewezen lijn. Van een symbool (de letter A) telt de
/// doorsnedelijn waarvan een uiteinde er het dichtst bij ligt.
fn doorsnedelijn(e: &EntityType, lijnen: &[EntityType]) -> Option<[acadrust::types::Vector2; 2]> {
    match e {
        EntityType::LwPolyline(l) => {
            let [eerste, .., laatste] = l.vertices.as_slice() else {
                return None;
            };
            Some([eerste.location, laatste.location])
        }
        EntityType::Line(l) => {
            Some([l.start, l.end].map(|p| acadrust::types::Vector2::new(p.x, p.y)))
        }
        EntityType::Insert(i) => {
            let afstand = |ab: &[acadrust::types::Vector2; 2]| {
                ab.iter()
                    .map(|p| (p.x - i.insert_point.x).hypot(p.y - i.insert_point.y))
                    .fold(f64::INFINITY, f64::min)
            };
            lijnen
                .iter()
                .filter_map(|e| doorsnedelijn(e, &[]))
                .filter(|ab| afstand(ab) <= LETTER_BIJ)
                .min_by(|a, b| afstand(a).total_cmp(&afstand(b)))
        }
        _ => None,
    }
}

/// Laat eerst de doorsnedelijn aanwijzen en dan de plek van het profiel.
struct ProfielCommando {
    ontwerp: Ontwerp,
    lijn: Option<Handle>,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for ProfielCommando {
    fn prompt(&self) -> String {
        let wat = match self.lijn {
            None => "klik op de doorsnedelijn, of op de letter aan het eind ervan",
            Some(_) => "klik op een lege plek; het profiel komt daar recht onder",
        };
        format!("NLCS dwarsprofiel {}: {wat}", self.ontwerp.naam())
    }

    fn needs_object_pick(&self) -> bool {
        self.lijn.is_none()
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        self.lijn = (!handle.is_null()).then_some(handle);
        CommandStep::NeedPoint
    }

    fn on_object_pick_ref(&mut self, pick: ocs_plugin_api::host::ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }

    fn on_point(&mut self, plek: [f64; 3]) -> CommandStep {
        let Some(lijn) = self.lijn else {
            return CommandStep::NeedPoint;
        };
        *self.keuze.lock().unwrap() = Some(Aangewezen::Dwarsprofiel(self.ontwerp, lijn, plek));
        CommandStep::Done
    }
}

impl NlcsOpentoolPlugin {
    pub(super) fn start_dwarsprofiel(
        state: &PluginState,
        host: &mut dyn HostApi,
        ontwerp: Ontwerp,
    ) {
        *state.wizard.aangewezen.lock().unwrap() = None;
        host.start_interactive(Box::new(ProfielCommando {
            ontwerp,
            lijn: None,
            keuze: Arc::clone(&state.wizard.aangewezen),
        }));
    }

    pub(super) fn maak_dwarsprofiel(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        ontwerp: Ontwerp,
        lijn: Handle,
        plek: [f64; 3],
    ) {
        host.begin_undo_group("NLCS dwarsprofiel");
        let uitkomst = Self::probeer_dwarsprofiel(state, host, ontwerp, lijn, plek);
        host.end_undo_group();
        match uitkomst {
            Ok(let_op) => {
                let mut melding = format!(
                    "NLCS dwarsprofiel {}: getekend op schaal 1:50.",
                    ontwerp.naam()
                );
                for punt in let_op {
                    melding.push_str(&format!(" Let op: {punt}."));
                }
                Self::info(
                    state,
                    host,
                    &format!("{melding} Dit is experimenteel: controleer de uitkomst."),
                );
            }
            Err(fout) => Self::error(state, host, &format!("NLCS dwarsprofiel: {fout}")),
        }
    }

    fn probeer_dwarsprofiel(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        ontwerp: Ontwerp,
        lijn: Handle,
        plek: [f64; 3],
    ) -> Result<Vec<String>, String> {
        let units = Self::insert_units(state, host);
        if units == 4 {
            return Err("dit werkt nu alleen in een tekening in meters.".to_string());
        }
        let gekozen = host.entities_batch(&[lijn])?.into_iter().next().flatten();
        let lijnen: Vec<EntityType> = host
            .document()
            .entities()
            .filter(|e| matches!(e, EntityType::LwPolyline(_) | EntityType::Line(_)))
            .filter(|e| e.common().layer.contains("VERWIJZING_DOORSNEDE"))
            .cloned()
            .collect();
        let ab = gekozen
            .as_ref()
            .and_then(|e| doorsnedelijn(e, &lijnen))
            .ok_or("klik op de doorsnedelijn, of op de letter aan het eind ervan.")?;

        let schaal_index = SCHAAL_UI
            .iter()
            .position(|(_, n)| *n == Some(NOEMER))
            .unwrap_or(1);
        let stijl = |code: &str| {
            let hoogte = TEKST_HOOGTE_OPTIES.iter().position(|o| o.code == code)?;
            tekst_stijl_voor(units, schaal_index, hoogte, false)
        };
        let (tekststijl, titelstijl) = stijl("T25")
            .zip(stijl("T50"))
            .ok_or("de tekststijl voor 1:50 ontbreekt.")?;
        let maatstijl = maatvoering_stijlen(units, schaal_index, false, false, 2, 2)
            .into_iter()
            .next()
            .ok_or("de maatstijl voor 1:50 ontbreekt.")?;

        // Eerst rekenen, dan pas iets in de tekening zetten.
        let mut middelen = Middelen {
            maatstijl: maatstijl.name.clone(),
            bandblokken: HashMap::new(),
            letter: Self::letter_bij(host, ab[0]),
            titelstijl: titelstijl.name.clone(),
            platen: Self::lees_platen(host),
        };
        let (proef, _) = teken(
            host.document(),
            ab,
            (plek[0], 0.0),
            &tekststijl.name,
            &middelen,
            ontwerp,
        )?;
        // Onder het klikpunt en niet erop: een klik te veel pakte anders de
        // N.A.P.-lijn op en verschoof die.
        let nap_y = plek[1] - ONDER_KLIK - bovenkant(&proef);

        Self::tekststijl_erbij(host, &tekststijl)?;
        Self::tekststijl_erbij(host, &titelstijl)?;
        Self::maatstijl_erbij(host, &maatstijl)?;
        let symbolen = alle_symbolen();
        for p in lees_punten(host.document(), ab[0], ab[1]) {
            let object = LayerName::parse(&p.laag)
                .map(|l| l.object)
                .unwrap_or_default();
            let Some(maat) = object
                .contains("TROTTOIRBAND")
                .then(|| band(&object))
                .flatten()
            else {
                continue;
            };
            let naam = maat
                .kort
                .trim_start_matches("tb ")
                .replace('/', " ")
                .replace('x', "X");
            let naam = format!("SVH-KANTOPSLUITING_TROTTOIRBAND_{naam}-D");
            if let Some((blok, _)) = Self::symboolblok(host, &symbolen, &naam) {
                middelen
                    .bandblokken
                    .insert((maat.hoogte * 1000.0).round() as u32, blok);
            }
        }
        let (mut tekening, mut let_op) = teken(
            host.document(),
            ab,
            (plek[0], nap_y),
            &tekststijl.name,
            &middelen,
            ontwerp,
        )?;
        // De aankleding staat er nog met de naam van het symbool; nu het echte blok.
        let mut blokken: HashMap<String, Option<String>> = HashMap::new();
        tekening.objecten.retain_mut(|e| {
            let EntityType::Insert(i) = e else {
                return true;
            };
            if i.common.layer != LAAG_AANKLEDING {
                return true;
            }
            let blok = blokken.entry(i.block_name.clone()).or_insert_with(|| {
                Self::symboolblok(host, &symbolen, &i.block_name).map(|(blok, _)| blok)
            });
            match blok {
                Some(blok) => {
                    i.block_name.clone_from(blok);
                    true
                }
                None => false,
            }
        });
        if blokken.values().any(Option::is_none) {
            let_op.push("een auto, fietser of voetganger ontbreekt in de symbolen".to_string());
        }
        // Recht voor de gebruiker, ook in een gedraaid assenstelsel.
        draai(&mut tekening, (plek[0], plek[1]), Self::ucs_hoek(host));
        Self::plaats_tekening(state, host, tekening)?;
        Ok(let_op)
    }

    /// De betonplaten en mammoettegels in de situatie; die staan er als blok in.
    fn lees_platen(host: &dyn HostApi) -> Vec<Plaat> {
        host.document()
            .model_space_entities()
            .filter_map(|e| match e {
                EntityType::Insert(i) if i.common.layer.contains("VERHARDING") => Some(i),
                _ => None,
            })
            .filter_map(|i| {
                plaat_soort(&i.block_name)?;
                let mut recht = i.clone();
                recht.rotation = 0.0;
                recht.insert_point = Vector3::ZERO;
                let [x1, y1, x2, y2] = Self::uitersten(host, &recht, 0)?;
                Plaat::geplaatst([x1, y1, x2, y2], i)
            })
            .collect()
    }

    /// Het blok van een NLCS-symbool, met zijn attributen.
    fn symboolblok(
        host: &mut dyn HostApi,
        symbolen: &[SymbolEntry],
        naam: &str,
    ) -> Option<(String, Vec<AttributeEntity>)> {
        let entry = symbolen
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case(naam))?;
        let plan = Self::prepare_direct_symbol(&entry.path, 1.0)?;
        Some((
            Self::zorg_voor_blok_in_groep(host, entry, plan.base, plan.entities)?,
            plan.attributes,
        ))
    }

    /// De letter die bij het begin van de doorsnedelijn staat.
    fn letter_bij(host: &dyn HostApi, begin: Vector2) -> Option<String> {
        let afstand = |i: &Insert| (i.insert_point.x - begin.x).hypot(i.insert_point.y - begin.y);
        host.document()
            .model_space_entities()
            .filter_map(|e| match e {
                EntityType::Insert(i)
                    if i.common.layer.contains("VERWIJZING_DOORSNEDE")
                        && i.attributes.len() == 1
                        && afstand(i) < LETTER_BIJ =>
                {
                    Some(i)
                }
                _ => None,
            })
            .min_by(|p, q| afstand(p).total_cmp(&afstand(q)))
            .map(|i| {
                i.attributes[0]
                    .get_value()
                    .trim_matches(['\'', ' '])
                    .to_string()
            })
            .filter(|letter| !letter.is_empty())
    }

    /// Maakt een maatstijl en zet daarna de vorige stijl van de gebruiker terug.
    fn maatstijl_erbij(host: &mut dyn HostApi, stijl: &MaatvoeringStijl) -> Result<(), String> {
        let vorige = host.document().header.current_dimstyle_name.clone();
        Self::ensure_nlcs_maatvoering_stijl(stijl, host)?;
        if vorige.is_empty() || vorige == stijl.name {
            return Ok(());
        }
        Self::wis_maatafwijkingen(&stijl.name, host);
        let terug = TableOperation::StyleSetCurrent {
            kind: TableStyleKind::Dim,
            name: vorige.clone(),
        };
        if host.table_operation(terug).is_ok() {
            let _ = host.run_command(CommandRequest::RunQuiet {
                line: format!("CDIMSTY {vorige}"),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verkanting_rondt_af_op_half_procent() {
        assert_eq!(verkanting(-1.00, -1.06, 2.5), 2.5);
        assert_eq!(verkanting(0.0, 0.03, 3.0), 1.0);
    }

    #[test]
    fn lagen_stoppen_op_de_lijn_onder_45_graden() {
        // Vlakke weg: precies zo ver als de laag onder de band zit.
        assert_eq!(uitsteek(0.23, 0.0, 0.15), 0.23);
        // Met verkanting ligt het eindpunt ook op die lijn.
        let u = uitsteek(0.23, 0.024, 0.15);
        assert!((u - (0.23 + 0.024 * (0.15 + u))).abs() < 1e-12);
    }

    #[test]
    fn opbouw_van_de_rijbaan_gaat_voor_het_trottoir() {
        let weg = [
            (0.0, -0.16),
            (0.09, -0.25),
            (0.3, -0.25),
            (0.3, -0.5),
            (0.9, -0.52),
        ];
        let zand = |breed: f64, ob: f64| {
            trottoirzand(weg, [(0.0, -0.1), (breed - 0.1, -0.1)], (breed, ob), -0.4)
        };
        // Breed: langs de hele opbouw, en daarnaast tot de eigen bodem.
        let breed = zand(1.9, -0.2).unwrap();
        assert_eq!(&breed[1..6], &weg);
        assert_eq!(breed[7], (1.9, -0.4));
        // Smal: het zand stopt op het zandbed van de rijbaan.
        let smal = zand(0.6, -0.2).unwrap();
        assert!(
            (smal[5].1 - -0.51).abs() < 1e-9 && smal[5].0 == 0.6,
            "{smal:?}"
        );
        assert!(smal.iter().all(|p| p.0 <= 0.6));
        // Heel smal: op de fundering, zolang de band daar boven past.
        assert_eq!(zand(0.25, -0.2).unwrap()[3], (0.25, -0.25));
        assert!(zand(0.25, -0.3).is_none());
        // Links van de weg is alles gespiegeld.
        let spiegel = |p: (f64, f64)| (-p.0, p.1);
        let links = trottoirzand(
            weg.map(spiegel),
            [(0.0, -0.1), (-0.5, -0.1)],
            (-0.6, -0.2),
            -0.4,
        );
        assert_eq!(
            links.unwrap(),
            smal.into_iter().map(spiegel).collect::<Vec<_>>()
        );
    }

    #[test]
    fn doorsnedelijn_via_de_lijn_of_de_letter() {
        let punt = acadrust::types::Vector2::new;
        let lijn = |a, b| EntityType::LwPolyline(LwPolyline::from_points(vec![a, b]));
        let ab = lijn(punt(0.0, 0.0), punt(10.0, 0.0));
        let lijnen = [lijn(punt(0.0, 30.0), punt(10.0, 30.0)), ab.clone()];
        let verwacht = Some([punt(0.0, 0.0), punt(10.0, 0.0)]);
        assert_eq!(doorsnedelijn(&ab, &lijnen), verwacht);
        let letter = |x, y| EntityType::Insert(Insert::new("A", Vector3::new(x, y, 0.0)));
        assert_eq!(doorsnedelijn(&letter(10.5, 0.5), &lijnen), verwacht);
        assert_eq!(doorsnedelijn(&letter(5.0, 15.0), &lijnen), None);
        assert_eq!(
            doorsnedelijn(&EntityType::Text(Default::default()), &lijnen),
            None
        );
    }

    #[test]
    fn midden_van_een_staande_tekst_ligt_links_van_het_beginpunt() {
        let t = acadrust::entities::Text {
            value: "-1.00".into(),
            insertion_point: Vector3::new(10.0, 5.0, 0.0),
            height: 0.5,
            rotation: FRAC_PI_2,
            ..Default::default()
        };
        let (x, y) = tekstmidden(&t);
        assert!((x - 9.75).abs() < 1e-9 && y > 5.5 && y < 6.2, "{x} {y}");
    }

    #[test]
    fn opsluitband_en_voorkant_delen_hun_hoogte() {
        let punt = |s, laag: &str, hoogte| Punt {
            s,
            soort: Soort::AchterkantBand,
            hoogte,
            gemeten: true,
            geschat: false,
            geraden: false,
            zonder_lijn: false,
            laag: laag.into(),
        };
        let ob = "N-WE-VH-KANTOPSLUITING_OPSLUITBAND_100X200-G";
        let tb = "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-G";
        let voor = "N-WE-VH-KANTOPSLUITING_VOORKANTBAND-G";
        for (h_voor, h_ob) in [(Some(1.0), None), (None, Some(1.0))] {
            let mut p = [
                punt(0.0, tb, None),
                punt(0.6, voor, h_voor),
                punt(0.7, ob, h_ob),
            ];
            opsluitband_gelijk(&mut p);
            assert_eq!(p.map(|p| p.hoogte), [None, Some(1.0), Some(1.0)]);
        }
    }

    #[test]
    fn zandbed_dikte_is_gemiddeld_over_de_breedte() {
        assert_eq!(
            gemiddelde_dikte(&[(0.0, 1.0), (2.0, 2.0), (4.0, 1.0)], 0.0),
            1.5
        );
    }

    #[test]
    fn een_vulling_verbergt_de_arcering_niet() {
        use acadrust::entities::{BoundaryEdge, BoundaryPath, PolylineEdge};
        let vlak = |laag: &str, solid: bool| {
            let mut h = match solid {
                true => Hatch::solid(),
                false => Hatch::with_pattern(HatchPattern::new("AVH-BSS_KEIFORMAAT_KEPER")),
            };
            h.common.layer = laag.into();
            let hoeken = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
            let punten = hoeken.map(|(x, y)| Vector2::new(x, y)).to_vec();
            let mut pad = BoundaryPath::external();
            pad.add_edge(BoundaryEdge::Polyline(PolylineEdge::new(punten, true)));
            h.add_path(pad);
            EntityType::Hatch(Box::new(h))
        };
        let (a, v) = (
            "N-WE-VH-OPENVERHARDING_BETONSTRAATSTEEN-A",
            "N-WE-VH-OPENVERHARDING_BETONSTRAATSTEEN-V",
        );
        let mut doc = Document::new();
        doc.add_entity(vlak(v, true)).unwrap();
        assert!(verharding_op(&doc, 2.0, 2.0).unwrap().is_solid);
        doc.add_entity(vlak(a, true)).unwrap();
        doc.add_entity(vlak(a, false)).unwrap();
        assert!(!verharding_op(&doc, 2.0, 2.0).unwrap().is_solid);
        assert!(verharding_op(&doc, 5.0, 2.0).is_none());
    }

    #[test]
    fn verharding_met_kleur_en_dikte_uit_de_legenda() {
        let legenda =
            ["bss, kf, kv, kleur: rood", "btt 300x300x60, kleur: grijs"].map(String::from);
        let tegel = "AVH-TEGEL_300X300_HALFST";
        assert_eq!(
            verharding("AVH-BSS_KEIFORMAAT_KEPER", &legenda).unwrap(),
            ("bss, kf, kv, rood".into(), 0.08)
        );
        assert_eq!(
            verharding(tegel, &legenda).unwrap(),
            ("btt 300x300x60, grijs".into(), 0.06)
        );
        assert_eq!(
            verharding(tegel, &[]).unwrap(),
            ("btt 300x300x50, kleur:\u{a0}###".into(), 0.05)
        );
        assert!(verharding("SOLID", &legenda).is_none());
    }

    #[test]
    fn tegels_liggen_haaks_op_de_looprichting_en_beginnen_heel() {
        let p = tegels_vanaf("AVH-TEGEL_300X300_HALFST", 1.0, (7.0, 2.0)).unwrap();
        let (dwars, langs): (Vec<_>, Vec<_>) = p
            .lines
            .iter()
            .partition(|l| l.angle.sin().abs() < 1e-9 || l.dash_lengths.is_empty());
        // De doorgaande voeg loopt over de breedte, elke 30 cm.
        assert!(dwars.len() == 1 && dwars[0].angle.sin().abs() < 1e-9);
        assert!((dwars[0].offset.y.abs() - 0.3).abs() < 1e-6);
        // De korte voegen staan op de rand, en in de volgende rij een halve tegel verder.
        assert!(langs.len() == 1 && (langs[0].base_point.x - 7.0).abs() < 1e-6);
        assert!((langs[0].offset.x.abs() - 0.15).abs() < 1e-6);
        assert!((langs[0].offset.y.abs() - 0.3).abs() < 1e-6);
        assert!(tegels_vanaf("AVH-BSS_KEIFORMAAT_KEPER", 1.0, (0.0, 0.0)).is_none());
    }

    #[test]
    fn tekst_breekt_af_op_de_breedte_van_het_vak() {
        let tekst = ["tb 130/150x250, in specie".to_string(), "zand".to_string()];
        assert_eq!(breek_af(&tekst, 5.0), tekst);
        assert_eq!(
            breek_af(&tekst, 1.25),
            ["tb 130/150x250,", "in specie", "zand"]
        );
        // Een woord dat niet past, blijft heel.
        assert_eq!(breek_af(&tekst[1..], 0.1), ["zand"]);
    }

    #[test]
    fn vlakken_staan_boven_banden_en_alles_onder_de_nap_lijn() {
        let (smal, vlak, onder) = tekst_hoogtes(2, 4);
        // De onderste regel van een vlak staat boven de bovenste van een band.
        assert!(vlak < 0.0 && vlak - LETTER * 6.0 > smal && smal - LETTER * 2.6 > onder);
        assert!(tekst_hoogtes(3, 6).2 < onder);
    }

    #[test]
    fn rijbaan_en_parkeren_hebben_elk_hun_eigen_fundering() {
        let middelen = Middelen {
            maatstijl: "M".into(),
            bandblokken: HashMap::new(),
            letter: Some("A".into()),
            titelstijl: "T".into(),
            platen: Vec::new(),
        };
        let lijn = [Vector2::new(0.0, 0.0), Vector2::new(16.0, 0.0)];
        let doc = kale_situatie();
        let (t, _) = teken(&doc, lijn, (10.0, 0.0), "T", &middelen, Ontwerp::Do).unwrap();
        let mut stukken: Vec<(f64, f64)> = t
            .objecten
            .iter()
            .filter_map(|e| match e {
                EntityType::Hatch(h) if h.common.layer == format!("{LAAG_FUNDERING}-AD") => {
                    let x = randen(h).into_iter().flatten().map(|p| p.0);
                    Some((
                        x.clone().fold(f64::MAX, f64::min),
                        x.fold(f64::MIN, f64::max),
                    ))
                }
                _ => None,
            })
            .collect();
        stukken.sort_by(|p, q| p.0.total_cmp(&q.0));
        assert!(stukken.len() == 2, "{stukken:?}");
        // Ze sluiten aan, en die van de rijbaan loopt door onder het parkeervak.
        assert!((stukken[0].1 - stukken[1].0).abs() < 1e-9);
        assert!(t
            .objecten
            .iter()
            .any(|e| matches!(e, EntityType::Text(t) if t.value == "Dwarsprofiel A-A'")));
    }

    #[test]
    fn profiel_draait_mee_met_het_assenstelsel() {
        let mut t = Tekening {
            schaal: SCHAAL_FACTOR,
            tekststijl: "T".into(),
            objecten: Vec::new(),
        };
        t.lijn("0", &[(11.0, 5.0), (12.0, 5.0)]);
        t.tekst("0", "a", 11.0, 5.0, false);
        draai(&mut t, (10.0, 5.0), FRAC_PI_2);
        let (EntityType::LwPolyline(l), EntityType::Text(tekst)) = (&t.objecten[0], &t.objecten[1])
        else {
            panic!("{:?}", t.objecten);
        };
        let eind = l.vertices[1].location;
        assert!((eind.x - 10.0).abs() < 1e-9 && (eind.y - 7.0).abs() < 1e-9);
        assert!((tekst.rotation - FRAC_PI_2).abs() < 1e-9);
        assert!((tekst.insertion_point.y - 6.0).abs() < 1e-9);
    }

    #[test]
    fn een_vorm_knippen_houdt_de_oppervlakte() {
        let vorm = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 1.0)];
        let opp = |v: &[(f64, f64)]| {
            let n = v.len();
            let som: f64 = (0..n)
                .map(|i| v[i].0 * v[(i + 1) % n].1 - v[(i + 1) % n].0 * v[i].1)
                .sum();
            som.abs() / 2.0
        };
        let links = knip_breedte(&vorm, f64::NEG_INFINITY, 1.0);
        let rechts = knip_breedte(&vorm, 1.0, f64::INFINITY);
        assert!((opp(&links) - 1.125).abs() < 1e-9 && (opp(&rechts) - 4.875).abs() < 1e-9);
    }

    #[test]
    fn hoogtematen_hebben_altijd_een_plus_of_min() {
        let maten = [0.8, -0.96, 0.0, -0.001].map(hoogtemaat);
        assert_eq!(maten, ["+0.80", "-0.96", "+0.00", "+0.00"]);
        let (teksten, _) = profiel(&kale_situatie(), Ontwerp::Do);
        assert!(teksten.iter().any(|t| t == "+1.12"), "{teksten:?}");
    }

    #[test]
    fn bob_wordt_geinterpoleerd_tussen_de_putten() {
        // Voorbeeld van Guido: 15 m en 45 m van de doorsnede.
        assert!((bob_bij_doorsnede([-2.50, -2.85], [15.0, 45.0]) + 2.5875).abs() < 1e-9);
        assert_eq!(bob_bij_doorsnede([-2.0, -3.0], [0.0, 10.0]), -2.0);
    }

    #[test]
    fn sleuf_heeft_zand_onder_en_naast_de_buis_en_talud_2_op_1() {
        let [lo, ro, rb, _] = sleuf(0.0, -2.0, 0.25, -1.1);
        assert!((lo.1 + 2.1).abs() < 1e-9 && (ro.0 - 0.325).abs() < 1e-9);
        assert!(((rb.1 - ro.1) / (rb.0 - ro.0) - 2.0).abs() < 1e-9);
    }

    /// Elke laag met een arcering hoort bij een object dat die in de NLCS heeft.
    #[test]
    fn alleen_objecten_met_een_arcering_in_de_nlcs() {
        let heeft = |laag: &str| {
            let laag = LayerName::parse(&format!("{laag}-AD")).unwrap();
            let spec = status::spec_voor(&laag, "N").unwrap();
            spec.obj.elementen.iter().any(|e| e == "A")
        };
        for laag in [
            LAAG_ZANDBED,
            LAAG_FUNDERING,
            LAAG_SPECIE,
            LAAG_TEELGROND,
            LAAG_GROEN,
            LAAG_BSS,
            LAAG_TEGEL,
        ] {
            assert!(heeft(laag), "{laag}");
        }
        assert!(!heeft(LAAG_SLEUF));
    }

    #[test]
    fn soort_en_maat_van_een_leiding_uit_de_laagnaam() {
        let soort = |object: &str| leiding_soort(object).map(|l| (l.0, l.2, l.3));
        assert_eq!(soort("HWA"), Some(("HWA", None, None)));
        assert_eq!(
            soort("DWA_TRANSPORTLEIDING_PVC_250"),
            Some(("VWA", Some("PVC".into()), Some(250.0)))
        );
        assert_eq!(soort("PERSLEIDING"), Some(("persleiding", None, None)));
        for geen in [
            "HWA_GOOT_MOLGOOT",
            "DWA_BOB",
            "HWA_PERCEELAANSLUITING",
            "PUT",
        ] {
            assert_eq!(soort(geen), None, "{geen}");
        }
    }

    #[test]
    fn maat_van_een_plaat_alleen_als_de_tekening_klopt() {
        assert_eq!(
            plaat_soort("N-SVH-BETON_MAMMOETEGEL_1800X1800"),
            Some(("mammoettegels", Some((1800, 1800))))
        );
        assert!(plaat_soort("SGR-BOOM-SO").is_none());
        let mut blok = Insert::new("N-SVH-BETON_MAMMOETEGEL_1800X1800", Vector3::ZERO);
        blok.rotation = FRAC_PI_2;
        let heel = Plaat::geplaatst([0.0, 0.0, 1.8, 1.8], &blok).unwrap();
        assert_eq!(heel.soort, "mammoettegels 1800x1800");
        let half = Plaat::geplaatst([0.0, 0.0, 0.9, 1.8], &blok).unwrap();
        assert!(half.soort == "mammoettegels" && half.maat_klopt_niet);
        // Een kwartslag gedraaid: 1,80 naar links en 0,90 omhoog.
        let (van, tot) =
            plaat_langs(&half, Vector2::new(-3.0, 0.5), Vector2::new(3.0, 0.5)).unwrap();
        assert!((van - 1.2).abs() < 1e-9 && (tot - 3.0).abs() < 1e-9);
        assert!(plaat_langs(&half, Vector2::new(-3.0, 2.0), Vector2::new(3.0, 2.0)).is_none());
    }

    #[test]
    fn buizen_vlak_bij_elkaar_delen_een_sleuf() {
        let samen = sleuven(&[(0.0, -2.0, 0.25), (1.0, -1.8, 0.25)], -1.1);
        assert_eq!(samen.len(), 1);
        assert_eq!(samen[0].iter().map(|p| p.1).fold(0.0, f64::min), -2.1);
        assert_eq!(
            sleuven(&[(0.0, -2.0, 0.25), (5.0, -1.8, 0.25)], -1.1).len(),
            2
        );
        // Een buis in het zandbed heeft geen sleuf nodig.
        assert!(sleuven(&[(0.0, -0.9, 0.09)], -1.1).is_empty());
    }

    /// Een halve straat zonder arceringen, bobs en buismaten: haag, opsluitband,
    /// parkeren, molgoot, rijbaan met as, trottoirband, trottoir.
    fn kale_situatie() -> Document {
        let mut doc = Document::new();
        let mut lijn = |laag: &str, x: f64| {
            let mut l = LwPolyline::from_points(vec![Vector2::new(x, -5.0), Vector2::new(x, 5.0)]);
            l.common.layer = laag.to_string();
            doc.add_entity(EntityType::LwPolyline(l)).unwrap();
        };
        let band = |maat: &str| format!("N-WE-VH-KANTOPSLUITING_{maat}-G");
        for (laag, x) in [
            ("N-WE-GR-HAAG-G".to_string(), 0.2),
            ("N-WE-GR-HAAG-G".to_string(), 1.0),
            (band("OPSLUITBAND_100X200"), 2.0),
            (band("VOORKANTBAND"), 2.1),
            ("N-WE-RI-HWA_GOOT_MOLGOOT-G".to_string(), 6.68),
            ("N-WE-RI-HWA_GOOT_MOLGOOT-G".to_string(), 7.1),
            ("N-WE-RI-HWA-G".to_string(), 8.8),
            ("N-WE-RI-PERSLEIDING-G".to_string(), 9.6),
            ("N-WE-AM-AS-G".to_string(), 10.0),
            (band("VOORKANTBAND"), 13.0),
            (band("TROTTOIRBAND_130X150"), 13.15),
            (band("VOORKANTBAND"), 15.15),
            ("N-WE-VH-KANTVERHARDING-G".to_string(), 15.25),
        ] {
            lijn(&laag, x);
        }
        // De laatste maat staat veel verder weg en hoort er niet bij.
        for (hoogte, x, y) in [
            ("+1.00", 2.1, 1.0),
            ("+0.95", 7.1, 1.0),
            ("+1.00", 13.0, 1.0),
            ("+1.12", 13.15, 1.0),
            ("+1.16", 15.15, 1.0),
            ("+4.00", 10.0, 4.5),
        ] {
            let mut t = acadrust::entities::Text::with_value(
                hoogte,
                Vector3::new(x - tekstbreedte(hoogte, LETTER) / 2.0, y, 0.0),
            );
            t.height = LETTER;
            t.common.layer = "N-WE-AL-HOOGTELABEL-T25".to_string();
            doc.add_entity(EntityType::Text(t)).unwrap();
        }
        doc
    }

    #[test]
    fn kale_situatie_krijgt_de_gewone_aannames() {
        let middelen = Middelen {
            maatstijl: "M".into(),
            bandblokken: HashMap::new(),
            letter: None,
            titelstijl: "T".into(),
            platen: Vec::new(),
        };
        let lijn = [Vector2::new(0.0, 0.0), Vector2::new(16.0, 0.0)];
        let (t, let_op) = teken(
            &kale_situatie(),
            lijn,
            (0.0, 0.0),
            "T",
            &middelen,
            Ontwerp::Do,
        )
        .unwrap();
        let teksten: Vec<String> = t
            .objecten
            .iter()
            .filter_map(|e| match e {
                EntityType::MText(m) => Some(m.value.replace("\\~", " ")),
                EntityType::Text(t) => Some(t.value.clone()),
                EntityType::Dimension(d) => Some(d.base().text.clone()).filter(|t| !t.is_empty()),
                _ => None,
            })
            .collect();
        let heeft = |deel: &str| teksten.iter().any(|t| t.contains(deel));
        for deel in [
            "haag",
            "teelgrond, dik 500",
            "bss, kf, kv",
            "bss, kf, ev",
            "betontegels, dik 50",
            "4 strek bss, kf\\Pmolgoot",
            "parkeren",
            "rijbaan",
            "trottoir",
        ] {
            assert!(heeft(deel), "{deel}: {teksten:?}");
        }
        // Zonder maten in de situatie alleen de naam van de leiding.
        assert!(
            teksten.contains(&"HWA".to_string()) && teksten.contains(&"persleiding".to_string())
        );
        assert!(!heeft("%%c") && !heeft("bob"));
        assert!(let_op.iter().any(|l| l.contains("dekking van 1,20 m")));

        // Het wegdek zonder maat bij de as ligt tussen goot (0,95) en band (1,00).
        let onder = |x: f64| lineair((7.1, 0.95), (13.0, 1.0), x);
        let buis = |laag: &str| {
            let c = t.objecten.iter().find_map(|e| match e {
                EntityType::Circle(c) if c.common.layer == laag => Some(c),
                _ => None,
            });
            c.map(|c| (c.center.y + c.radius, c.radius * 2.0)).unwrap()
        };
        let nap = teksten
            .iter()
            .find_map(|t| t.strip_prefix("N.A.P. "))
            .unwrap();
        let nul: f64 = nap.trim_end_matches(" m").parse().unwrap();
        for (laag, x, (diameter, dekking)) in [
            ("N-WE-RI-HWA-GD", 8.8, RIOOL_AANNAME),
            ("N-WE-RI-PERSLEIDING-GD", 9.6, PERS_AANNAME),
        ] {
            let (top, d) = buis(laag);
            assert!((d - diameter).abs() < 1e-9);
            assert!(
                (onder(x) - dekking - nul - top).abs() < 1e-6,
                "{laag} {top}"
            );
        }

        let vormen = |laag: &str| -> Vec<[f64; 4]> {
            t.objecten
                .iter()
                .filter_map(|e| match e {
                    EntityType::LwPolyline(l) if l.common.layer == laag => Some(l),
                    _ => None,
                })
                .filter(|l| l.vertices.len() == 5)
                .map(|l| {
                    let v = |i: usize| l.vertices[i].location;
                    [v(0).x, v(0).y, v(2).x, v(2).y]
                })
                .collect()
        };
        let haag = vormen("N-WE-GR-HAAG-GD");
        assert!((haag[0][3] - haag[0][1] - HAAG_HOOG).abs() < 1e-9);
        let stenen = vormen("N-WE-RI-HWA_GOOT_MOLGOOT-GD");
        assert_eq!(stenen.len(), 4);
        for steen in &stenen {
            assert!((steen[2] - steen[0] - STREK).abs() < 1e-6);
            assert!((steen[3] - steen[1] - STEEN_DIKTE).abs() < 1e-9);
        }
        assert!((stenen[0][3] - stenen[1][3] - GOOT_DIEP).abs() < 1e-9);
        assert_eq!(stenen[1][3], stenen[2][3]);
        assert_eq!(stenen[0][3], stenen[3][3]);
    }

    /// Een weg met alleen lijnen op kant verharding, op deze plekken, met hoogtes.
    fn kant_verharding(lijnen: &[f64], hoogtes: &[(&str, f64)]) -> Document {
        let mut doc = Document::new();
        let kant = lijnen.iter().map(|x| ("N-WE-VH-KANTVERHARDING-G", *x));
        for (laag, x) in kant.chain([("N-WE-AM-AS-G", 10.0)]) {
            let mut l = LwPolyline::from_points(vec![Vector2::new(x, -5.0), Vector2::new(x, 5.0)]);
            l.common.layer = laag.to_string();
            doc.add_entity(EntityType::LwPolyline(l)).unwrap();
        }
        for (hoogte, x) in hoogtes {
            let begin = x - tekstbreedte(hoogte, LETTER) / 2.0;
            let plek = Vector3::new(begin, 1.0, 0.0);
            let mut t = acadrust::entities::Text::with_value(*hoogte, plek);
            t.height = LETTER;
            t.common.layer = "N-WE-AL-HOOGTELABEL-T25".to_string();
            doc.add_entity(EntityType::Text(t)).unwrap();
        }
        doc
    }

    /// Alle teksten van het profiel, en wat de tool meldt.
    fn profiel(doc: &Document, ontwerp: Ontwerp) -> (Vec<String>, String) {
        let middelen = Middelen {
            maatstijl: "M".into(),
            bandblokken: HashMap::new(),
            letter: None,
            titelstijl: "T".into(),
            platen: Vec::new(),
        };
        let lijn = [Vector2::new(0.0, 0.0), Vector2::new(25.0, 0.0)];
        let (t, let_op) = teken(doc, lijn, (0.0, 0.0), "T", &middelen, ontwerp).unwrap();
        let teksten = t.objecten.iter().filter_map(|e| match e {
            EntityType::MText(m) => Some(m.value.replace("\\~", " ")),
            EntityType::Text(t) => Some(t.value.clone()),
            EntityType::Dimension(d) => Some(d.base().text.clone()).filter(|t| !t.is_empty()),
            _ => None,
        });
        (teksten.collect(), let_op.join("; "))
    }

    #[test]
    fn alleen_kant_verharding_wordt_band_parkeren_en_trottoir() {
        // Dubbele lijn, as, losse lijn, dubbele lijn (15 cm), dubbele lijn (10 cm).
        let lijnen = [7.25, 7.4, 12.6, 17.6, 17.75, 20.15, 20.25];
        let doc = kant_verharding(&lijnen, &[]);
        let punten = lees_punten(&doc, Vector2::new(0.0, 0.0), Vector2::new(25.0, 0.0));
        let banden: Vec<(i64, &str)> = punten
            .iter()
            .filter(|p| p.soort == Soort::AchterkantBand)
            .map(|p| {
                (
                    (p.s * 100.0).round() as i64,
                    p.laag.rsplit("KANTOPSLUITING_").next().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            banden,
            [
                (725, "TROTTOIRBAND_130X150-G"),
                (1775, "TROTTOIRBAND_130X150-G"),
                (2025, "OPSLUITBAND_100X200-G"),
            ]
        );
        let (teksten, let_op) = profiel(&doc, Ontwerp::Vo);
        for naam in ["rijbaan", "parkeren", "trottoir", "hoogte onbekend"] {
            assert!(teksten.iter().any(|t| t == naam), "{naam}: {teksten:?}");
        }
        // Wat aangenomen is, staat alleen in de melding.
        assert!(!teksten
            .iter()
            .any(|t| t.contains('%') || t.contains("130/150")));
        assert!(let_op.contains("trottoirband 130/150x250") && let_op.contains("hoogteverloop"));
    }

    #[test]
    fn voorontwerp_toont_functies_en_geen_materiaal() {
        let doc = kant_verharding(&[7.25, 7.4, 12.6, 17.6, 17.75, 20.15, 20.25], &[]);
        let middelen = Middelen {
            maatstijl: "M".into(),
            bandblokken: HashMap::new(),
            letter: None,
            titelstijl: "T".into(),
            platen: Vec::new(),
        };
        let lijn = [Vector2::new(0.0, 0.0), Vector2::new(25.0, 0.0)];
        let (t, let_op) = teken(&doc, lijn, (10.0, 0.0), "T", &middelen, Ontwerp::Vo).unwrap();
        let symbolen: Vec<(&str, i64)> = t
            .objecten
            .iter()
            .filter_map(|e| match e {
                EntityType::Insert(i) if i.common.layer == LAAG_AANKLEDING => Some((
                    i.block_name.as_str(),
                    (i.insert_point.x * 100.0).round() as i64,
                )),
                _ => None,
            })
            .collect();
        assert_eq!(
            symbolen,
            [
                (FIETSER, 815),
                (AUTO_ACHTER, 1130),
                (AUTO_OPZIJ, 1282),
                (VOETGANGER, 1895),
            ]
        );
        for laag in [
            LAAG_FUNDERING,
            LAAG_ZANDBED,
            LAAG_SPECIE,
            LAAG_BSS,
            LAAG_TEGEL,
        ] {
            let heeft = |e: &EntityType| e.common().layer.starts_with(&format!("{laag}-"));
            assert!(!t.objecten.iter().any(heeft), "{laag}");
        }
        let (teksten, _) = profiel(&doc, Ontwerp::Vo);
        assert!(!teksten
            .iter()
            .any(|t| t.contains("bss") || t.contains("dik ")));
        assert!(!let_op.join(" ").contains("bss"), "{let_op:?}");
        // Dezelfde situatie als DO: wel het materiaal, geen auto.
        let (teksten, let_op) = profiel(&doc, Ontwerp::Do);
        assert!(teksten.iter().any(|t| t.contains("bss")), "{teksten:?}");
        assert!(let_op.contains("bss, kf in keperverband"), "{let_op}");
    }

    #[test]
    fn vo_noemt_ook_bij_getekende_banden_geen_materiaal() {
        let (teksten, _) = profiel(&kale_situatie(), Ontwerp::Vo);
        for naam in ["rijbaan", "parkeren", "trottoir", "trottoirband", "molgoot"] {
            assert!(teksten.iter().any(|t| t == naam), "{naam}: {teksten:?}");
        }
        for fout in ["bss", "kleur", "130/150", "dik ", "menggranulaat"] {
            assert!(
                !teksten.iter().any(|t| t.contains(fout)),
                "{fout}: {teksten:?}"
            );
        }
    }

    #[test]
    fn een_geparkeerde_auto_mag_op_de_goot_staan() {
        // Het vak is 4,58 m, met de goot erbij 5,00 m.
        let middelen = Middelen {
            maatstijl: "M".into(),
            bandblokken: HashMap::new(),
            letter: None,
            titelstijl: "T".into(),
            platen: Vec::new(),
        };
        let lijn = [Vector2::new(0.0, 0.0), Vector2::new(16.0, 0.0)];
        let doc = kale_situatie();
        let (t, _) = teken(&doc, lijn, (10.0, 0.0), "T", &middelen, Ontwerp::Vo).unwrap();
        let plek = t.objecten.iter().find_map(|e| match e {
            EntityType::Insert(i) if i.block_name == AUTO_OPZIJ => Some(i.insert_point.x),
            _ => None,
        });
        assert!(plek.is_some_and(|x| (x - 2.32).abs() < 0.01), "{plek:?}");
    }

    #[test]
    fn aankleding_bestaat_in_de_nlcs_en_past_op_de_strook() {
        let symbolen = alle_symbolen();
        for naam in [AUTO_ACHTER, AUTO_VOOR, AUTO_OPZIJ, FIETSER, VOETGANGER] {
            assert!(symbolen.iter().any(|s| s.name == naam), "{naam}");
        }
        let wat = |f, breed| -> Vec<&str> {
            aankleding(f, 0.0, breed).into_iter().map(|a| a.0).collect()
        };
        assert_eq!(wat(Functie::Parkeren, 2.1), [AUTO_VOOR]);
        assert_eq!(wat(Functie::Rijbaan, 3.0), [AUTO_ACHTER]);
        assert!(wat(Functie::Rijbaan, 2.0).is_empty() && wat(Functie::Tegels, 0.6).is_empty());
    }

    #[test]
    fn een_gelijk_liggende_band_is_een_opsluitband() {
        let hoogtes = [
            ("+1.10", 7.25),
            ("+1.00", 7.4),
            ("+1.00", 12.6),
            ("+1.00", 12.75),
        ];
        let doc = kant_verharding(&[7.25, 7.4, 12.6, 12.75], &hoogtes);
        let punten = lees_punten(&doc, Vector2::new(0.0, 0.0), Vector2::new(25.0, 0.0));
        assert!(punten[0].laag.contains("TROTTOIRBAND_130X150"));
        assert!(punten[4].laag.contains("OPSLUITBAND_150X250"));
    }

    #[test]
    fn een_losse_rand_krijgt_een_opsluitband_zonder_maat() {
        let doc = kant_verharding(&[7.0, 13.0], &[("+1.00", 7.0), ("+1.00", 13.0)]);
        let punten = lees_punten(&doc, Vector2::new(0.0, 0.0), Vector2::new(25.0, 0.0));
        let plekken: Vec<f64> = punten.iter().map(|p| p.s).collect();
        for (plek, verwacht) in plekken.iter().zip([6.9, 7.0, 10.0, 13.0, 13.1]) {
            assert!((plek - verwacht).abs() < 1e-9, "{plekken:?}");
        }
        let (teksten, let_op) = profiel(&doc, Ontwerp::Vo);
        assert!(teksten.iter().any(|t| t == "opsluitband"), "{teksten:?}");
        assert!(let_op.contains("opsluitband 100x200"));
    }

    #[test]
    fn hoogtes_lopen_met_het_gewone_afschot_verder() {
        let doc = kant_verharding(&[7.25, 7.4, 12.6, 12.75, 14.75, 14.85], &[]);
        let mut punten = lees_punten(&doc, Vector2::new(0.0, 0.0), Vector2::new(25.0, 0.0));
        schat_hoogtes(&mut punten);
        let verwacht = [0.035, -0.065, 0.0, -0.065, 0.035, 0.075, 0.075];
        for (p, v) in punten.iter().zip(verwacht) {
            assert!((p.hoogte.unwrap() - v).abs() < 1e-9, "{punten:?}");
        }
    }

    #[test]
    fn nap_lijn_ligt_op_een_hele_meter_boven_de_teksten() {
        assert_eq!(nap_tekst(nap_niveau(-3.05, 2.4)), "N.A.P.");
        assert_eq!(nap_tekst(nap_niveau(12.30, 2.4)), "N.A.P. +15.00 m");
        assert_eq!(nap_tekst(nap_niveau(-4.5, 2.4)), "N.A.P. -2.00 m");
    }
}
