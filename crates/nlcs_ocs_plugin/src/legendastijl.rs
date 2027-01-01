//! Het uiterlijk van de legenda. Er zijn kant-en-klare stijlen, stijlen van het
//! bedrijf en eigen stijlen. Een stijl regelt de maten, de volgorde, de
//! omschrijvingen en de kleuren die altijd gelden. De lagen blijven die van de
//! NLCS.
//!
//! In de bedrijfsmap staat elke stijl in een eigen bestand onder
//! `legenda/stijlen`. `legenda/afspraak.json` zegt welke stijl de standaard is en
//! of andere stijlen ook mogen.

use super::*;
use ocs_plugin_api::dialog::{ControlWidth, DialogActionResponse, DialogEvent};
use serde::{Deserialize, Serialize};
use stijl::{keuze, knop, label, vink};

pub(super) const CMD_LEGENDA_STIJL: &str = "NLCS_LEGENDA_STIJL";

/// Volgorde van de hoofdgroepen: van boven naar beneden in de straat. De rest
/// volgt op alfabet.
const VOLGORDE: [&str; 10] = ["AM", "VH", "VW", "GR", "MW", "WH", "GW", "RI", "KL", "OV"];
/// Als eigen omschrijving: deze regel komt niet in de legenda.
const WEGLATEN: &str = "-";

/// Maten zijn in mm op papier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Legendastijl {
    pub naam: String,
    pub titel: String,
    pub onderstreept: bool,
    /// Code van de teksthoogte: `T50`.
    pub titelhoogte: String,
    pub teksthoogte: String,
    /// Van regel tot regel.
    pub stap: f64,
    pub voorbeeld_breed: f64,
    pub vak_hoog: f64,
    /// Tussen het voorbeeld en de tekst.
    pub tussenruimte: f64,
    /// Een lijn om de vakjes met arcering.
    pub vakrand: bool,
    /// Een kopje boven elke discipline.
    pub kopjes: bool,
    /// Hoofdgroepen; wat ontbreekt, volgt op alfabet.
    pub volgorde: Vec<String>,
    /// Wat de plugin schrijft, en wat er in plaats daarvan moet staan.
    pub omschrijvingen: Vec<(String, String)>,
    /// Omschrijving en kleur, bijvoorbeeld "bss, kf, kv" en "rood".
    pub kleuren: Vec<(String, String)>,
}

impl Default for Legendastijl {
    fn default() -> Self {
        Self {
            naam: "Standaard".into(),
            titel: "Verklaring:".into(),
            onderstreept: true,
            titelhoogte: "T50".into(),
            teksthoogte: "T25".into(),
            stap: 7.5,
            voorbeeld_breed: 26.5,
            vak_hoog: 6.25,
            tussenruimte: 5.75,
            vakrand: true,
            kopjes: false,
            volgorde: VOLGORDE.map(String::from).to_vec(),
            omschrijvingen: Vec::new(),
            kleuren: Vec::new(),
        }
    }
}

/// De stijlen die bij de plugin horen.
fn ingebouwd() -> Vec<Legendastijl> {
    vec![
        Legendastijl::default(),
        Legendastijl {
            naam: "Compact".into(),
            titel: "Legenda".into(),
            titelhoogte: "T35".into(),
            stap: 5.5,
            voorbeeld_breed: 18.0,
            vak_hoog: 4.0,
            tussenruimte: 4.0,
            ..Default::default()
        },
        Legendastijl {
            naam: "Met kopjes".into(),
            titel: "Legenda".into(),
            kopjes: true,
            ..Default::default()
        },
    ]
}

fn millimeters(code: &str) -> f64 {
    TEKST_HOOGTE_OPTIES
        .iter()
        .find(|o| o.code == code)
        .map_or(2.5, |o| o.height_mm)
}

/// "VerHardingen" wordt "Verhardingen".
fn groepsnaam(hoofdgroep: &str) -> String {
    let naam = HOOFDGROEP_CHECKBOXES
        .iter()
        .find(|(code, _)| *code == hoofdgroep)
        .map_or(hoofdgroep, |(_, naam)| naam)
        .to_lowercase();
    let mut tekens = naam.chars();
    match tekens.next() {
        Some(eerste) => eerste.to_uppercase().chain(tekens).collect(),
        None => naam,
    }
}

/// Vervangt hele woorden of zinsdelen, elk stuk tekst hooguit een keer. De
/// langste gaat voor; hoofdletters tellen niet.
fn vervang<'a>(tekst: &str, paren: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    let klein = |t: &str| -> Vec<char> {
        t.chars()
            .map(|c| c.to_lowercase().next().unwrap_or(c))
            .collect()
    };
    let mut paren: Vec<(Vec<char>, &str)> = paren
        .map(|(van, naar)| (klein(van.trim()), naar))
        .filter(|(van, _)| !van.is_empty())
        .collect();
    paren.sort_by_key(|(van, _)| std::cmp::Reverse(van.len()));
    let tekens: Vec<char> = tekst.chars().collect();
    let laag = klein(tekst);
    let los = |i: Option<usize>| {
        i.and_then(|i| laag.get(i))
            .is_none_or(|c| !c.is_alphanumeric())
    };
    let mut uit = String::new();
    let mut i = 0;
    while i < tekens.len() {
        let gevonden = paren.iter().find(|(van, _)| {
            laag[i..].starts_with(van) && los(i.checked_sub(1)) && los(Some(i + van.len()))
        });
        match gevonden {
            Some((van, naar)) => {
                uit.push_str(naar);
                i += van.len();
            }
            None => {
                uit.push(tekens[i]);
                i += 1;
            }
        }
    }
    uit
}

impl Legendastijl {
    /// Met maten die passen: een vakje raakt het volgende niet.
    pub fn geldig(mut self) -> Self {
        let bekend = |code: &str| TEKST_HOOGTE_OPTIES.iter().any(|o| o.code == code);
        if !bekend(&self.titelhoogte) {
            self.titelhoogte = "T50".into();
        }
        if !bekend(&self.teksthoogte) {
            self.teksthoogte = "T25".into();
        }
        let laagste = millimeters(&self.teksthoogte) + 1.5;
        self.stap = self.stap.clamp(laagste, 40.0);
        self.voorbeeld_breed = self.voorbeeld_breed.clamp(5.0, 100.0);
        self.vak_hoog = self.vak_hoog.clamp(1.0, self.stap - 1.0);
        self.tussenruimte = self.tussenruimte.clamp(0.0, 50.0);
        self
    }

    pub fn titel_mm(&self) -> f64 {
        millimeters(&self.titelhoogte)
    }
    pub fn tekst_mm(&self) -> f64 {
        millimeters(&self.teksthoogte)
    }

    /// Alle hoofdgroepen op volgorde.
    fn alle_groepen(&self) -> Vec<String> {
        let mut alle: Vec<String> = Vec::new();
        let rest = HOOFDGROEP_CHECKBOXES.iter().map(|(code, _)| *code);
        for code in self.volgorde.iter().map(String::as_str).chain(rest) {
            if code != "AL" && !alle.iter().any(|c| c == code) {
                alle.push(code.to_string());
            }
        }
        alle
    }

    /// Op welke plek een hoofdgroep komt; 0 is voor de algemene lijnen.
    pub fn plek(&self, hoofdgroep: &str) -> usize {
        let alle = self.alle_groepen();
        let plek = alle.iter().position(|h| h == hoofdgroep);
        plek.unwrap_or(alle.len()) + 1
    }

    /// Het kopje boven een groep; leeg is de groep met algemene lijnen.
    pub fn kopje(&self, hoofdgroep: &str) -> String {
        self.schrijf(&match hoofdgroep {
            "" => "Algemeen".to_string(),
            groep => groepsnaam(groep),
        })
    }

    /// Of deze regel buiten de legenda moet blijven.
    pub fn laat_weg(&self, tekst: &str) -> bool {
        let tekst = tekst.to_lowercase();
        self.omschrijvingen
            .iter()
            .filter(|(_, naar)| naar == WEGLATEN)
            // Ook als de stijl nog een oude omschrijving noemt, zoals "kolk straat".
            .flat_map(|(van, _)| [van.to_lowercase(), legenda::netjes(van).to_lowercase()])
            .filter_map(|van| tekst.strip_prefix(van.trim()))
            .any(|rest| rest.is_empty() || rest.starts_with(','))
    }

    /// De omschrijving zoals deze stijl hem schrijft.
    pub fn schrijf(&self, tekst: &str) -> String {
        let paren = self.omschrijvingen.iter().filter(|(_, n)| n != WEGLATEN);
        let paren: Vec<_> = paren
            .map(|(van, naar)| (van, legenda::netjes(van), naar.as_str()))
            .collect();
        vervang(
            tekst,
            paren
                .iter()
                .flat_map(|(van, nu, naar)| [(van.as_str(), *naar), (nu.as_str(), *naar)]),
        )
    }

    /// Een regel uit een legenda, terug naar hoe de plugin hem schrijft.
    pub fn herken(&self, tekst: &str) -> String {
        let paren = self.omschrijvingen.iter().filter(|(_, n)| n != WEGLATEN);
        vervang(
            tekst,
            paren.map(|(van, naar)| (naar.as_str(), van.as_str())),
        )
    }

    /// De vaste kleuren, geschreven als regels van een legenda.
    pub fn kleurregels(&self) -> impl Iterator<Item = String> + '_ {
        self.kleuren
            .iter()
            .map(|(wat, kleur)| format!("{}, kleur: {kleur}", self.herken(wat)))
    }

    fn bestandsnaam(&self) -> String {
        let veilig = |c: char| {
            if c.is_alphanumeric() || " -_".contains(c) {
                c
            } else {
                '_'
            }
        };
        format!(
            "{}.json",
            self.naam.trim().chars().map(veilig).collect::<String>()
        )
    }

    fn bewaar(&self, map: &Path) -> Result<(), String> {
        schrijf_json(&map.join(self.bestandsnaam()), self)
    }
}

fn schrijf_json(pad: &Path, waarde: &impl Serialize) -> Result<(), String> {
    let json = serde_json::to_string_pretty(waarde).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(pad.parent().unwrap_or(pad))
        .and_then(|()| std::fs::write(pad, json))
        .map_err(|e| format!("de stijl kon niet worden bewaard: {e}."))
}

fn lees_json<T: for<'a> Deserialize<'a>>(pad: &Path) -> Option<T> {
    serde_json::from_str(&std::fs::read_to_string(pad).ok()?).ok()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Bron {
    Plugin,
    Bedrijf,
    Eigen,
}

/// Wat het bedrijf heeft afgesproken.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Afspraak {
    /// De naam van de stijl waar iedereen mee begint.
    standaard: Option<String>,
    /// Alleen de stijlen van het bedrijf mogen gebruikt worden.
    vast: bool,
}

fn eigen_map() -> PathBuf {
    settings_dir().join("legendastijlen")
}
fn bedrijfsstijlen(map: &Path) -> PathBuf {
    map.join("legenda").join("stijlen")
}
fn afspraakpad(map: &Path) -> PathBuf {
    map.join("legenda").join("afspraak.json")
}
fn keuzepad() -> PathBuf {
    settings_dir().join("legendastijl.txt")
}

fn stijlen_in(map: &Path) -> Vec<Legendastijl> {
    let bestanden = std::fs::read_dir(map).into_iter().flatten().flatten();
    let mut stijlen: Vec<Legendastijl> = bestanden
        .map(|b| b.path())
        .filter(|pad| pad.extension().is_some_and(|e| e == "json"))
        .filter_map(|pad| {
            let stijl: Legendastijl = lees_json(&pad)?;
            // Een conflictkopie van een synchronisatieprogramma heet anders.
            (pad.file_name()?.to_str()? == stijl.bestandsnaam()).then(|| stijl.geldig())
        })
        .collect();
    stijlen.sort_by_key(|s| s.naam.to_lowercase());
    stijlen
}

/// De stijlen waaruit deze gebruiker mag kiezen, en de afspraak van het bedrijf.
fn beschikbaar() -> (Vec<(Bron, Legendastijl)>, Afspraak) {
    let kopie = bedrijfskopie_dir();
    let mut afspraak: Afspraak = lees_json(&afspraakpad(&kopie)).unwrap_or_default();
    let van = |bron, stijlen: Vec<Legendastijl>| stijlen.into_iter().map(move |s| (bron, s));
    let mut alle: Vec<_> = van(Bron::Bedrijf, stijlen_in(&bedrijfsstijlen(&kopie))).collect();
    // Zonder een enkele bedrijfsstijl valt er niets vast te leggen.
    afspraak.vast &= !alle.is_empty();
    if !afspraak.vast {
        alle.extend(van(Bron::Plugin, ingebouwd()));
        alle.extend(van(Bron::Eigen, stijlen_in(&eigen_map())));
    }
    (alle, afspraak)
}

/// De plek van de stijl waarmee begonnen wordt als de gebruiker niets koos.
fn standaard_in(alle: &[(Bron, Legendastijl)], afspraak: &Afspraak) -> usize {
    let bedrijf = alle.iter().position(|(bron, stijl)| {
        *bron == Bron::Bedrijf && Some(&stijl.naam) == afspraak.standaard.as_ref()
    });
    bedrijf
        .or_else(|| alle.iter().position(|(bron, _)| *bron == Bron::Plugin))
        .unwrap_or(0)
}

fn huidig_in(alle: &[(Bron, Legendastijl)], afspraak: &Afspraak) -> usize {
    let gekozen = std::fs::read_to_string(keuzepad()).unwrap_or_default();
    alle.iter()
        .position(|(bron, stijl)| sleutel(*bron, &stijl.naam) == gekozen.trim())
        .unwrap_or_else(|| standaard_in(alle, afspraak))
}

fn sleutel(bron: Bron, naam: &str) -> String {
    let bron = match bron {
        Bron::Plugin => "plugin",
        Bron::Bedrijf => "bedrijf",
        Bron::Eigen => "eigen",
    };
    format!("{bron}/{naam}")
}

/// Bewaart welke stijl de gebruiker wil. Kiest hij de standaard, dan volgt hij
/// die ook als het bedrijf later een andere kiest.
fn kies(bron: Bron, naam: &str) -> Result<(), String> {
    let (alle, afspraak) = beschikbaar();
    let standaard = &alle[standaard_in(&alle, &afspraak)];
    if (standaard.0, standaard.1.naam.as_str()) == (bron, naam) {
        let _ = std::fs::remove_file(keuzepad());
        return Ok(());
    }
    std::fs::create_dir_all(settings_dir())
        .and_then(|()| std::fs::write(keuzepad(), sleutel(bron, naam)))
        .map_err(|e| format!("de keuze kon niet worden bewaard: {e}."))
}

/// De stijl die nu geldt.
pub(super) fn huidig() -> Legendastijl {
    let (mut alle, afspraak) = beschikbaar();
    let plek = huidig_in(&alle, &afspraak);
    alle.swap_remove(plek).1
}

const STIJL: &str = "legenda_stijl";
const NAAM: &str = "legenda_naam";
const TITEL: &str = "legenda_titel";
const ONDERSTREEPT: &str = "legenda_onderstreept";
const TITELHOOGTE: &str = "legenda_titelhoogte";
const TEKSTHOOGTE: &str = "legenda_teksthoogte";
const STAP: &str = "legenda_stap";
const BREED: &str = "legenda_breed";
const HOOG: &str = "legenda_hoog";
const TUSSEN: &str = "legenda_tussen";
const VAKRAND: &str = "legenda_vakrand";
const KOPJES: &str = "legenda_kopjes";
const LIJST: &str = "legenda_volgorde";
const OMHOOG: &str = "legenda_omhoog";
const OMLAAG: &str = "legenda_omlaag";
const OMSCHRIJVINGEN: &str = "legenda_omschrijvingen";
const KLEUREN: &str = "legenda_kleuren";
const OVERNEMEN: &str = "legenda_overnemen";
const BEELD: &str = "legenda_beeld";
const BEWAREN: &str = "legenda_bewaren";
const IS_STANDAARD: &str = "legenda_standaard";
const ALLEEN_BEDRIJF: &str = "legenda_alleen_bedrijf";
const VERWIJDEREN: &str = "legenda_verwijderen";
const MELDING: &str = "legenda_melding";

const BEELD_BREED: f32 = 400.0;
const BEELD_HOOG: f32 = 440.0;

/// Een regel per paar: `btt = betontegel`.
fn als_regels(paren: &[(String, String)]) -> String {
    let regels: Vec<_> = paren.iter().map(|(a, b)| format!("{a} = {b}")).collect();
    regels.join("\n")
}

fn uit_regels(tekst: &str) -> Vec<(String, String)> {
    tekst
        .lines()
        .filter_map(|regel| regel.split_once('='))
        .map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))
        .filter(|(a, b)| !a.is_empty() && !b.is_empty())
        .collect()
}

/// De kleuren uit de legenda in de tekening: van "bss, kf, kv, kleur: rood"
/// blijft "bss, kf, kv" met "rood" over.
fn kleuren_uit(regels: &[String]) -> Vec<(String, String)> {
    let mut kleuren: Vec<(String, String)> = Vec::new();
    for regel in regels {
        let Some((wat, kleur)) = regel.rsplit_once(',') else {
            continue;
        };
        let kleur = kleur.trim().trim_start_matches("kleur:").trim();
        // Alleen een volledige omschrijving: van een steen ook het verband, van
        // een band of tegel de maat.
        let klein = wat.trim().to_lowercase();
        let begint = |met: &[&str]| met.iter().any(|m| klein.starts_with(m));
        let volledig = if begint(&["bss", "sbs"]) {
            [" kv", " hv", " ev"].iter().any(|v| klein.ends_with(v))
        } else {
            begint(&["btt", "trottoirband", "opsluitband", "goot"])
        };
        // "vrijgekomen (...)" hoort bij dit ene werk.
        if !volledig || kleur.is_empty() || kleur.contains(['#', '(']) {
            continue;
        }
        if !kleuren.iter().any(|(w, _)| w.eq_ignore_ascii_case(wat)) {
            kleuren.push((wat.trim().to_string(), kleur.to_string()));
        }
    }
    kleuren
}

pub(super) struct StijlOpdracht {
    stijl: Legendastijl,
    bron: Bron,
    /// De stijl is nieuw of gewijzigd.
    bewaren: bool,
    /// Alleen als de beheerder de afspraak heeft veranderd.
    afspraak: Option<Afspraak>,
    verwijderen: bool,
}

struct StijlVenster {
    alle: Vec<(Bron, Legendastijl)>,
    afspraak: Afspraak,
    beheer: bool,
    /// Welke van `alle` geladen is.
    geladen: usize,
    stijl: Legendastijl,
    /// Voor het hele bedrijf bewaren.
    bedrijf: bool,
    is_standaard: bool,
    vast: bool,
    groep: usize,
    melding: String,
    verwijderen: bool,
    /// Kleuren uit de legenda in deze tekening.
    gevonden: Vec<(String, String)>,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl StijlVenster {
    fn nieuw(
        beheer: bool,
        gevonden: Vec<(String, String)>,
        keuze: Arc<Mutex<Option<Aangewezen>>>,
    ) -> Self {
        let (alle, afspraak) = beschikbaar();
        let geladen = huidig_in(&alle, &afspraak);
        let mut venster = Self {
            vast: afspraak.vast,
            alle,
            afspraak,
            beheer,
            geladen,
            stijl: Legendastijl::default(),
            bedrijf: false,
            is_standaard: false,
            groep: 0,
            melding: String::new(),
            verwijderen: false,
            gevonden,
            keuze,
        };
        venster.laad(geladen);
        venster
    }

    fn laad(&mut self, plek: usize) {
        self.geladen = plek;
        let (bron, stijl) = &self.alle[plek];
        self.stijl = stijl.clone();
        self.bedrijf = self.beheer && (*bron == Bron::Bedrijf || self.afspraak.vast);
        self.is_standaard =
            *bron == Bron::Bedrijf && self.afspraak.standaard.as_ref() == Some(&stijl.naam);
        self.groep = 0;
    }

    fn mag_wijzigen(&self) -> bool {
        self.beheer || !self.afspraak.vast
    }

    fn doel(&self) -> Bron {
        if self.bedrijf {
            Bron::Bedrijf
        } else {
            Bron::Eigen
        }
    }

    fn gewijzigd(&self) -> bool {
        self.stijl != self.alle[self.geladen].1
    }

    /// Staat de geladen stijl op een plek die deze gebruiker mag wijzigen?
    fn mag_weg(&self) -> bool {
        match self.alle[self.geladen].0 {
            Bron::Plugin => false,
            Bron::Bedrijf => self.beheer,
            Bron::Eigen => true,
        }
    }

    /// Een stijl die niet van de gebruiker is, krijgt bij de eerste wijziging een
    /// eigen naam.
    fn eigen_naam(&mut self) {
        let (bron, stijl) = &self.alle[self.geladen];
        let van_ander = *bron == Bron::Plugin || (*bron == Bron::Bedrijf && !self.beheer);
        if !van_ander || self.stijl.naam != stijl.naam || !self.gewijzigd() {
            return;
        }
        let bezet = |naam: &str| self.alle.iter().any(|(_, s)| s.naam == naam);
        let namen = (1..).map(|n| match n {
            1 => "Eigen legenda".to_string(),
            n => format!("Eigen legenda {n}"),
        });
        if let Some(naam) = namen.into_iter().find(|naam| !bezet(naam)) {
            self.stijl.naam = naam;
        }
    }

    /// Wat er mis is als de gebruiker nu bewaart.
    fn fout(&self) -> Option<String> {
        if !self.gewijzigd() && (self.doel() == self.alle[self.geladen].0 || !self.bedrijf) {
            return None;
        }
        let naam = self.stijl.naam.trim();
        if naam.is_empty() {
            return Some("Geef de stijl een naam.".to_string());
        }
        let zelfde = |s: &Legendastijl| {
            s.bestandsnaam().to_lowercase() == self.stijl.bestandsnaam().to_lowercase()
        };
        if ingebouwd().iter().any(&zelfde) {
            return Some(format!(
                "{naam} is een stijl van de plugin zelf. Kies een andere naam."
            ));
        }
        self.alle
            .iter()
            .enumerate()
            .any(|(i, (bron, s))| i != self.geladen && *bron == self.doel() && zelfde(s))
            .then(|| format!("Er is al een andere stijl met de naam {naam}."))
    }

    fn uitleg(&self) -> String {
        if !self.melding.is_empty() {
            return self.melding.clone();
        }
        if !self.mag_wijzigen() {
            return "Uw bedrijf staat alleen deze stijlen toe. U kunt er een kiezen.".to_string();
        }
        match (self.alle[self.geladen].0, self.gewijzigd()) {
            (_, true) => format!("Wordt bewaard als \u{201c}{}\u{201d}.", self.stijl.naam),
            (Bron::Plugin, _) => {
                "Dit is een stijl van de plugin. Wijzigt u iets, dan wordt het uw eigen stijl."
                    .to_string()
            }
            _ => "Wijzig de naam om er een nieuwe stijl van te maken.".to_string(),
        }
    }

    fn stijlnamen(&self) -> Vec<String> {
        self.alle
            .iter()
            .map(|(bron, stijl)| match bron {
                Bron::Plugin => stijl.naam.clone(),
                Bron::Bedrijf => format!("{} [bedrijf]", stijl.naam),
                Bron::Eigen => format!("{} [eigen]", stijl.naam),
            })
            .collect()
    }

    /// Alles wat van de stijl afhangt. De velden waarin getypt wordt alleen bij
    /// het laden van een andere stijl, anders verspringt de cursor.
    fn waarden(&self, met_velden: bool) -> HashMap<String, DialogValue> {
        let s = &self.stijl;
        let tekst = |t: &str| DialogValue::Text(t.to_string());
        let mut uit: HashMap<String, DialogValue> = [
            (BEELD, DialogValue::Sketch(self.beeld())),
            (MELDING, tekst(&self.uitleg())),
            (NAAM, tekst(&s.naam)),
            (LIJST, self.groepenlijst()),
        ]
        .into_iter()
        .map(|(id, waarde)| (id.to_string(), waarde))
        .collect();
        for (id, zichtbaar) in [
            (IS_STANDAARD, self.bedrijf),
            (ALLEEN_BEDRIJF, self.bedrijf),
            (VERWIJDEREN, self.mag_weg()),
        ] {
            uit.insert(format!("{id}:visible"), DialogValue::Visible(zichtbaar));
        }
        if met_velden {
            let hoogte = |code: &str| DialogValue::Choice {
                index: hoogte_index(code),
                text: hoogten()[hoogte_index(code)].clone(),
            };
            uit.extend(
                [
                    (TITEL, tekst(&s.titel)),
                    (ONDERSTREEPT, DialogValue::Bool(s.onderstreept)),
                    (TITELHOOGTE, hoogte(&s.titelhoogte)),
                    (TEKSTHOOGTE, hoogte(&s.teksthoogte)),
                    (STAP, DialogValue::Number(s.stap)),
                    (BREED, DialogValue::Number(s.voorbeeld_breed)),
                    (HOOG, DialogValue::Number(s.vak_hoog)),
                    (TUSSEN, DialogValue::Number(s.tussenruimte)),
                    (VAKRAND, DialogValue::Bool(s.vakrand)),
                    (KOPJES, DialogValue::Bool(s.kopjes)),
                    (OMSCHRIJVINGEN, tekst(&als_regels(&s.omschrijvingen))),
                    (KLEUREN, tekst(&als_regels(&s.kleuren))),
                    (IS_STANDAARD, DialogValue::Bool(self.is_standaard)),
                    (
                        BEWAREN,
                        DialogValue::Choice {
                            index: usize::from(self.bedrijf),
                            text: String::new(),
                        },
                    ),
                ]
                .map(|(id, waarde)| (id.to_string(), waarde)),
            );
        }
        uit
    }

    fn groepnamen(&self) -> Vec<String> {
        let groepen = self.stijl.alle_groepen();
        groepen
            .iter()
            .map(|g| format!("{g} \u{2014} {}", groepsnaam(g)))
            .collect()
    }

    fn groepenlijst(&self) -> DialogValue {
        DialogValue::ChoiceOptions {
            options: self.groepnamen(),
            selected_index: self.groep,
        }
    }

    /// De legenda zoals hij wordt, met een paar vaste regels.
    fn beeld(&self) -> Vec<SketchItem> {
        let tekening = legenda::voorbeeldtekening(&self.stijl.clone().geldig());
        legenda::als_schets(&tekening, [BEELD_BREED, BEELD_HOOG])
    }

    fn verplaats(&mut self, omhoog: bool) {
        let mut groepen = self.stijl.alle_groepen();
        let naar = if omhoog {
            self.groep.checked_sub(1)
        } else {
            Some(self.groep + 1).filter(|n| *n < groepen.len())
        };
        if let Some(naar) = naar {
            groepen.swap(self.groep, naar);
            self.groep = naar;
            self.stijl.volgorde = groepen;
        }
    }

    fn venster(&self) -> DialogDef {
        let s = &self.stijl;
        let getal = |id: &str, titel: &str, waarde, min, max| DialogControl::Number {
            id: id.to_string(),
            label: titel.to_string(),
            default: waarde,
            min: Some(min),
            max: Some(max),
            step: Some(0.25),
        };
        let uitleg = |tekst: &str| DialogControl::InfoText {
            text: tekst.to_string(),
            align_h: None,
        };
        let pagina = |controls| DialogControl::Column {
            controls,
            align_h: None,
            align_v: None,
        };
        let rij = |controls| DialogControl::Row {
            controls,
            align_h: None,
            align_v: Some(VerticalAlign::Bottom),
        };
        let kolom = |controls, deel| DialogControl::Sized {
            controls,
            width: ControlWidth::Fill(deel),
        };
        let lange_tekst = |id: &str, waarde: &[(String, String)]| DialogControl::TextArea {
            id: id.to_string(),
            label: String::new(),
            default: als_regels(waarde),
            lines: 13,
        };
        let uiterlijk = vec![
            DialogControl::Text {
                id: TITEL.to_string(),
                label: "Titel (leeg: geen titel)".to_string(),
                default: s.titel.clone(),
            },
            vink(ONDERSTREEPT, "Titel en kopjes onderstrepen", s.onderstreept),
            keuze(
                TITELHOOGTE,
                "Hoogte van de titel",
                hoogten(),
                hoogte_index(&s.titelhoogte),
            ),
            keuze(
                TEKSTHOOGTE,
                "Hoogte van de tekst",
                hoogten(),
                hoogte_index(&s.teksthoogte),
            ),
            getal(STAP, "Van regel tot regel (mm)", s.stap, 3.0, 40.0),
            getal(
                BREED,
                "Breedte van lijnen en vakjes (mm)",
                s.voorbeeld_breed,
                5.0,
                100.0,
            ),
            getal(HOOG, "Hoogte van de vakjes (mm)", s.vak_hoog, 1.0, 39.0),
            getal(
                TUSSEN,
                "Tussen voorbeeld en tekst (mm)",
                s.tussenruimte,
                0.0,
                50.0,
            ),
            vink(VAKRAND, "Lijn om de vakjes", s.vakrand),
        ];
        let volgorde = vec![
            vink(KOPJES, "Een kopje boven elke discipline", s.kopjes),
            uitleg(
                "Algemene lijnen staan altijd bovenaan. Kies een discipline en verplaats hem met \
                 de knoppen.",
            ),
            DialogControl::ListBox {
                id: LIJST.to_string(),
                label: String::new(),
                options: self.groepnamen(),
                default_selected: vec![self.groep],
                multi_select: false,
                height: Some(300.0),
            },
            rij(vec![knop(OMHOOG, "Omhoog"), knop(OMLAAG, "Omlaag")]),
        ];
        let omschrijvingen = vec![
            uitleg(
                "Een regel per omschrijving: links wat de plugin schrijft, rechts wat u wilt. Dat \
                 mag een woord zijn, een afkorting of een hele regel. Met een streepje rechts komt \
                 de regel niet in de legenda.\n\nbtt = betontegel\nas van de weg = hartlijn\n\
                 putnummer = -",
            ),
            lange_tekst(OMSCHRIJVINGEN, &s.omschrijvingen),
        ];
        let kleuren = vec![
            uitleg(
                "Kleuren die u altijd gebruikt, een per regel. Bij tegels hoort ook de dikte. \
                 Staat er al een legenda in de tekening, dan gaat die voor.\n\n\
                 bss, kf, kv = rood\nbtt 300x300x50 = grijs",
            ),
            lange_tekst(KLEUREN, &s.kleuren),
            knop(OVERNEMEN, "Kleuren uit deze tekening overnemen"),
        ];
        let mut bewaren = vec!["Alleen voor mijzelf".to_string()];
        if self.beheer {
            bewaren.push("Voor het hele bedrijf".to_string());
        }
        let links = vec![DialogControl::Tabs {
            id: "legenda_tabs".to_string(),
            labels: ["Uiterlijk", "Volgorde", "Omschrijvingen", "Kleuren"]
                .map(String::from)
                .to_vec(),
            pages: [uiterlijk, volgorde, omschrijvingen, kleuren]
                .map(pagina)
                .to_vec(),
            default_index: 0,
        }];
        let rechts = vec![DialogControl::Sketch {
            id: BEELD.to_string(),
            width: BEELD_BREED,
            height: BEELD_HOOG,
            items: self.beeld(),
        }];
        let mut dialoog = DialogDef::new("Stijl van de legenda")
            .submit_label("Bewaren en gebruiken")
            .cancel_label("Annuleren")
            .width(880.0)
            .with_control(rij(vec![
                kolom(
                    vec![keuze(STIJL, "Stijl", self.stijlnamen(), self.geladen)],
                    1,
                ),
                knop(VERWIJDEREN, "Stijl verwijderen"),
            ]))
            .with_control(DialogControl::Row {
                controls: vec![kolom(links, 1), kolom(rechts, 1)],
                align_h: None,
                align_v: Some(VerticalAlign::Top),
            })
            .with_control(rij(vec![
                kolom(
                    vec![DialogControl::Text {
                        id: NAAM.to_string(),
                        label: "Naam van de stijl".to_string(),
                        default: s.naam.clone(),
                    }],
                    1,
                ),
                kolom(
                    vec![keuze(
                        BEWAREN,
                        "Bewaren",
                        bewaren,
                        usize::from(self.bedrijf),
                    )],
                    1,
                ),
            ]))
            .with_control(vink(
                IS_STANDAARD,
                "Iedereen in het bedrijf begint met deze stijl",
                self.is_standaard,
            ))
            .with_control(vink(
                ALLEEN_BEDRIJF,
                "Alleen stijlen van het bedrijf toestaan",
                self.vast,
            ))
            .with_control(label(MELDING, self.uitleg()));
        dialoog.validate_on_submit = true;
        for (id, waarde) in self.waarden(false) {
            if let (DialogValue::Visible(false), Some(id)) = (waarde, id.strip_suffix(":visible")) {
                dialoog.hidden.push(id.to_string());
            }
        }
        if self.gevonden.is_empty() {
            dialoog.disabled.push(OVERNEMEN.to_string());
            dialoog.tooltips.insert(
                OVERNEMEN.to_string(),
                "In deze tekening staat nog geen legenda met kleuren.".to_string(),
            );
        }
        if !self.mag_wijzigen() {
            dialoog.disabled.extend(
                [
                    NAAM,
                    TITEL,
                    ONDERSTREEPT,
                    TITELHOOGTE,
                    TEKSTHOOGTE,
                    STAP,
                    BREED,
                    HOOG,
                    TUSSEN,
                    VAKRAND,
                    KOPJES,
                    OMHOOG,
                    OMLAAG,
                    OMSCHRIJVINGEN,
                    KLEUREN,
                    OVERNEMEN,
                    BEWAREN,
                ]
                .map(String::from),
            );
        }
        dialoog
    }

    fn neem_over(&mut self) {
        let mut erbij = 0;
        for (wat, kleur) in &self.gevonden {
            let bekend = |(w, _): &&(String, String)| w.eq_ignore_ascii_case(wat);
            if !self.stijl.kleuren.iter().any(|k| bekend(&k)) {
                self.stijl.kleuren.push((wat.clone(), kleur.clone()));
                erbij += 1;
            }
        }
        self.melding = format!("{erbij} kleuren uit deze tekening toegevoegd.");
    }
}

fn hoogten() -> Vec<String> {
    let mm = |o: &TekstHoogteOptie| format!("{:.1} mm", o.height_mm).replace('.', ",");
    TEKST_HOOGTE_OPTIES.iter().map(mm).collect()
}

fn hoogte_index(code: &str) -> usize {
    let plek = TEKST_HOOGTE_OPTIES.iter().position(|o| o.code == code);
    plek.unwrap_or(TEKST_HOOGTE_DEFAULT_INDEX)
}

impl InteractiveCommand for StijlVenster {
    fn prompt(&self) -> String {
        "NLCS: stel de stijl van de legenda in".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        Some(self.venster())
    }

    fn on_dialog_action(&mut self, event: DialogEvent) -> DialogActionResponse {
        let id = event.control_id.as_str();
        if id == "accept" {
            return match self.fout() {
                None => DialogActionResponse::Submit,
                Some(fout) => {
                    self.melding = fout;
                    DialogActionResponse::UpdateValues(self.waarden(false))
                }
            };
        }
        self.melding.clear();
        let hoogte = |index: usize| TEKST_HOOGTE_OPTIES.get(index).map(|o| o.code.to_string());
        let mut velden = false;
        let s = &mut self.stijl;
        match (id, event.value) {
            (STIJL, Some(DialogValue::Choice { index, .. })) if index < self.alle.len() => {
                self.laad(index);
                velden = true;
            }
            (NAAM, Some(DialogValue::Text(naam))) => {
                s.naam = naam;
                // Het veld zelf niet terugsturen terwijl er getypt wordt.
                let mut uit = self.waarden(false);
                uit.remove(NAAM);
                return DialogActionResponse::UpdateValues(uit);
            }
            (TITEL, Some(DialogValue::Text(titel))) => s.titel = titel,
            (ONDERSTREEPT, Some(DialogValue::Bool(aan))) => s.onderstreept = aan,
            (VAKRAND, Some(DialogValue::Bool(aan))) => s.vakrand = aan,
            (KOPJES, Some(DialogValue::Bool(aan))) => s.kopjes = aan,
            (TITELHOOGTE, Some(DialogValue::Choice { index, .. })) => {
                s.titelhoogte = hoogte(index).unwrap_or_default();
            }
            (TEKSTHOOGTE, Some(DialogValue::Choice { index, .. })) => {
                s.teksthoogte = hoogte(index).unwrap_or_default();
            }
            (STAP, Some(DialogValue::Number(mm))) => s.stap = mm,
            (BREED, Some(DialogValue::Number(mm))) => s.voorbeeld_breed = mm,
            (HOOG, Some(DialogValue::Number(mm))) => s.vak_hoog = mm,
            (TUSSEN, Some(DialogValue::Number(mm))) => s.tussenruimte = mm,
            (OMSCHRIJVINGEN, Some(DialogValue::Text(tekst))) => {
                s.omschrijvingen = uit_regels(&tekst);
            }
            (KLEUREN, Some(DialogValue::Text(tekst))) => s.kleuren = uit_regels(&tekst),
            (LIJST, Some(DialogValue::Choice { index, .. })) => {
                self.groep = index;
                return DialogActionResponse::None;
            }
            (OMHOOG, _) => self.verplaats(true),
            (OMLAAG, _) => self.verplaats(false),
            (OVERNEMEN, _) => {
                self.neem_over();
                velden = true;
            }
            (BEWAREN, Some(DialogValue::Choice { index, .. })) => {
                self.bedrijf = self.beheer && (index == 1 || self.afspraak.vast);
            }
            (IS_STANDAARD, Some(DialogValue::Bool(aan))) => self.is_standaard = aan,
            (ALLEEN_BEDRIJF, Some(DialogValue::Bool(aan))) => self.vast = aan,
            (VERWIJDEREN, _) if self.mag_weg() => {
                self.verwijderen = true;
                return DialogActionResponse::Submit;
            }
            _ => return DialogActionResponse::None,
        }
        self.eigen_naam();
        DialogActionResponse::UpdateValues(self.waarden(velden))
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        if !matches!(antwoord, DialogResponse::Submitted(_)) {
            return CommandStep::Cancel;
        }
        let bron = self.alle[self.geladen].0;
        // Een ongewijzigde stijl gaat alleen naar het bedrijf als daarom gevraagd is.
        let naar_bedrijf = self.bedrijf && bron != Bron::Bedrijf;
        let bewaren = (self.gewijzigd() || naar_bedrijf) && self.mag_wijzigen();
        let mut stijl = std::mem::take(&mut self.stijl).geldig();
        stijl.naam = stijl.naam.trim().to_string();
        let mut afspraak = self.afspraak.clone();
        if self.bedrijf {
            afspraak.vast = self.vast;
            if self.is_standaard {
                afspraak.standaard = Some(stijl.naam.clone());
            } else if afspraak.standaard.as_ref() == Some(&self.alle[self.geladen].1.naam) {
                afspraak.standaard = None;
            }
        }
        let opdracht = StijlOpdracht {
            bron: if bewaren { self.doel() } else { bron },
            stijl,
            bewaren,
            afspraak: (self.bedrijf && afspraak != self.afspraak).then_some(afspraak),
            verwijderen: self.verwijderen,
        };
        *self.keuze.lock().unwrap() = Some(Aangewezen::LegendaStijl(Box::new(opdracht)));
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

impl NlcsOpentoolPlugin {
    pub(super) fn start_legendastijl(state: &mut PluginState, host: &mut dyn HostApi) {
        *state.wizard.aangewezen.lock().unwrap() = None;
        let gevonden = kleuren_uit(&legenda::legenda_in_tekening(host.document(), &huidig()));
        host.start_interactive(Box::new(StijlVenster::nieuw(
            state.wizard.bedrijf_beheer,
            gevonden,
            Arc::clone(&state.wizard.aangewezen),
        )));
    }

    pub(super) fn neem_legendastijl_over(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opdracht: &StijlOpdracht,
    ) {
        match Self::bewaar_legendastijl(state, host, opdracht) {
            Ok(melding) => Self::info(state, host, &format!("NLCS legenda: {melding}")),
            Err(fout) => Self::error(state, host, &format!("NLCS legenda: {fout}")),
        }
    }

    fn bewaar_legendastijl(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opdracht: &StijlOpdracht,
    ) -> Result<String, String> {
        let naam = &opdracht.stijl.naam;
        let bedrijf = opdracht.bron == Bron::Bedrijf;
        let wijzigt = opdracht.bewaren || opdracht.verwijderen || opdracht.afspraak.is_some();
        let map = if bedrijf && wijzigt {
            Some(Self::beheerde_map(state).ok_or("u kunt de bedrijfsmap niet wijzigen.")?)
        } else {
            None
        };
        let stijlen = map.as_deref().map_or_else(eigen_map, bedrijfsstijlen);
        if opdracht.verwijderen {
            std::fs::remove_file(stijlen.join(opdracht.stijl.bestandsnaam()))
                .map_err(|e| format!("de stijl kon niet worden verwijderd: {e}."))?;
        } else if opdracht.bewaren {
            opdracht.stijl.bewaar(&stijlen)?;
        }
        if let (Some(map), Some(afspraak)) = (&map, &opdracht.afspraak) {
            schrijf_json(&afspraakpad(map), afspraak)?;
        }
        if map.is_some() {
            Self::werk_bedrijf_nu_bij(state, host);
        }
        if opdracht.verwijderen {
            return Ok(format!("de stijl {naam} is verwijderd."));
        }
        kies(opdracht.bron, naam)?;
        Ok(format!("nieuwe legenda's krijgen de stijl {naam}."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paren(lijst: &[(&str, &str)]) -> Vec<(String, String)> {
        let eigen = |(a, b): &(&str, &str)| (a.to_string(), b.to_string());
        lijst.iter().map(eigen).collect()
    }

    fn met_woorden() -> Legendastijl {
        Legendastijl {
            omschrijvingen: paren(&[
                ("btt", "betontegel"),
                ("bss", "betonstraatsteen"),
                ("kv", "keperverband"),
                ("trottoirband", "TB"),
                ("putnummer", "-"),
                ("bss, df", "-"),
            ]),
            ..Default::default()
        }
    }

    #[test]
    fn eigen_woorden_heen_en_terug() {
        let stijl = met_woorden();
        let regel = "bss, kf, kv, kleur: rood";
        let eigen = "betonstraatsteen, kf, keperverband, kleur: rood";
        assert_eq!(stijl.schrijf(regel), eigen);
        assert_eq!(stijl.herken(eigen), regel);
        // Alleen hele woorden.
        assert_eq!(stijl.schrijf("bttx, kvv"), "bttx, kvv");
        assert_eq!(stijl.herken("tb 130/150x250"), "trottoirband 130/150x250");
        // De langste gaat voor en het resultaat wordt niet nog eens vervangen.
        let kort = paren(&[("a", "b"), ("b", "a"), ("a b", "c")]);
        let kort = || kort.iter().map(|(a, b)| (a.as_str(), b.as_str()));
        assert_eq!(vervang("a, b, a b", kort()), "b, a, c");
    }

    #[test]
    fn streepje_laat_een_regel_weg() {
        let stijl = met_woorden();
        assert!(stijl.laat_weg("putnummer"));
        assert!(stijl.laat_weg("bss, df, kv, kleur: rood"));
        assert!(!stijl.laat_weg("bss, kf, kv, kleur: rood"));
        assert!(!stijl.laat_weg("putnummers"));
        assert_eq!(stijl.schrijf("putnummer"), "putnummer");
    }

    #[test]
    fn vaste_kleuren_werken_als_een_legenda() {
        let stijl = Legendastijl {
            kleuren: paren(&[
                ("betonstraatsteen, kf, kv", "rood"),
                ("btt 300x300x60", "wit"),
            ]),
            ..met_woorden()
        };
        let regels: Vec<String> = stijl.kleurregels().collect();
        assert_eq!(
            legenda::kleur_uit(&regels, "bss, kf, kv").as_deref(),
            Some("rood")
        );
        assert_eq!(
            legenda::tegel_uit(&regels, "btt 300x300"),
            Some((60, Some("wit".into())))
        );
    }

    #[test]
    fn kleuren_uit_een_legenda() {
        let regels = [
            "Verklaring:",
            "bss, kf, kv, kleur: rood",
            "bss, kf, kv, kleur: zwart",
            "btt 300x300x50, kleur: grijs",
            "opsluitband 100x200, grijs",
            "sbs, df, kv",
            "bss, df, kv, kleur: ###",
            "bestaande hoogte, oud",
            "bss, kf, grijs, 5-streks in bocht",
            "sbs, df, hv, vrijgekomen (zie bestek)",
        ]
        .map(String::from);
        let verwacht = [
            ("bss, kf, kv", "rood"),
            ("btt 300x300x50", "grijs"),
            ("opsluitband 100x200", "grijs"),
        ];
        assert_eq!(kleuren_uit(&regels), paren(&verwacht));
        assert_eq!(uit_regels(&als_regels(&paren(&verwacht))), paren(&verwacht));
        assert!(uit_regels("btt\n = x\nbtt =").is_empty());
    }

    #[test]
    fn maten_blijven_bruikbaar() {
        let raar = Legendastijl {
            teksthoogte: "T70".into(),
            titelhoogte: "?".into(),
            stap: 2.0,
            vak_hoog: 90.0,
            ..Default::default()
        }
        .geldig();
        assert_eq!((raar.stap, raar.vak_hoog), (8.5, 7.5));
        assert_eq!(raar.titelhoogte, "T50");
        for stijl in ingebouwd() {
            assert_eq!(stijl.clone().geldig(), stijl);
        }
        // Een ouder of met de hand gemaakt bestand mist soms velden.
        let half: Legendastijl = serde_json::from_str(r#"{"naam":"X","stap":9.0}"#).unwrap();
        assert_eq!((half.stap, half.vak_hoog), (9.0, 6.25));
    }

    /// Elke teksthoogte die te kiezen is, heeft een laag voor de legenda.
    #[test]
    fn elke_teksthoogte_heeft_een_laag() {
        for optie in TEKST_HOOGTE_OPTIES {
            let laag = LayerName::parse(&legenda::tekstlaag(optie.code)).unwrap();
            assert!(status::spec_voor(&laag, "X").is_some(), "{}", optie.code);
        }
    }

    #[test]
    fn keuze_en_afspraak_van_het_bedrijf() {
        let _ = std::fs::remove_dir_all(settings_dir());
        assert_eq!(huidig().naam, "Standaard");
        let eigen = Legendastijl {
            naam: "Van mij".into(),
            ..Default::default()
        };
        eigen.bewaar(&eigen_map()).unwrap();
        kies(Bron::Eigen, "Van mij").unwrap();
        assert_eq!(huidig().naam, "Van mij");

        // Het bedrijf krijgt een standaard: wie zelf koos, houdt zijn keuze.
        let kopie = bedrijfskopie_dir();
        for naam in ["Gemeente", "Provincie"] {
            let stijl = Legendastijl {
                naam: naam.into(),
                ..Default::default()
            };
            stijl.bewaar(&bedrijfsstijlen(&kopie)).unwrap();
        }
        let afspraak = |vast| Afspraak {
            standaard: Some("Provincie".into()),
            vast,
        };
        schrijf_json(&afspraakpad(&kopie), &afspraak(false)).unwrap();
        assert_eq!(huidig().naam, "Van mij");
        // Vast: alleen nog stijlen van het bedrijf, met de standaard voorop.
        schrijf_json(&afspraakpad(&kopie), &afspraak(true)).unwrap();
        assert_eq!(huidig().naam, "Provincie");
        assert_eq!(beschikbaar().0.len(), 2);
        kies(Bron::Bedrijf, "Gemeente").unwrap();
        assert_eq!(huidig().naam, "Gemeente");
        // Terug naar de standaard bewaart geen keuze.
        kies(Bron::Bedrijf, "Provincie").unwrap();
        assert!(!keuzepad().exists());
        let _ = std::fs::remove_dir_all(settings_dir());
    }

    fn stuur(v: &mut StijlVenster, id: &str, value: DialogValue) -> DialogActionResponse {
        v.on_dialog_action(DialogEvent {
            control_id: id.to_string(),
            action: "change".to_string(),
            value: Some(value),
            current_values: HashMap::new(),
        })
    }

    #[test]
    fn wijzigen_van_een_ingebouwde_stijl_geeft_een_eigen_stijl() {
        let _ = std::fs::remove_dir_all(settings_dir());
        let keuze = Arc::new(Mutex::new(None));
        let mut v = StijlVenster::nieuw(false, Vec::new(), Arc::clone(&keuze));
        assert!(v.fout().is_none());
        stuur(&mut v, STAP, DialogValue::Number(9.0));
        assert_eq!(v.stijl.naam, "Eigen legenda");
        // De naam van een ingebouwde stijl mag niet.
        stuur(&mut v, NAAM, DialogValue::Text("compact".into()));
        let accept = stuur(&mut v, "accept", DialogValue::Bool(true));
        assert!(matches!(accept, DialogActionResponse::UpdateValues(_)));
        assert!(v.melding.contains("andere naam"));
        stuur(&mut v, NAAM, DialogValue::Text("Straat".into()));
        let accept = stuur(&mut v, "accept", DialogValue::Bool(true));
        assert!(matches!(accept, DialogActionResponse::Submit));
        v.on_dialog_response(DialogResponse::Submitted(HashMap::new()));
        let Some(Aangewezen::LegendaStijl(opdracht)) = keuze.lock().unwrap().take() else {
            panic!("geen opdracht");
        };
        assert!(opdracht.bewaren && opdracht.bron == Bron::Eigen);
        assert_eq!(
            (opdracht.stijl.naam.as_str(), opdracht.stijl.stap),
            ("Straat", 9.0)
        );
    }

    #[test]
    fn discipline_verplaatsen() {
        let mut v = StijlVenster::nieuw(false, Vec::new(), Arc::new(Mutex::new(None)));
        v.laad(0);
        v.groep = 1;
        v.verplaats(true);
        assert_eq!((v.stijl.plek("VH"), v.stijl.plek("AM"), v.groep), (1, 2, 0));
        v.verplaats(true);
        assert_eq!(v.stijl.plek("VH"), 1);
        assert!(v.stijl.plek("KG") > v.stijl.plek("OV"));
    }
}
