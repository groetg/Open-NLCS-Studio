//! Stijl van de BGT: per onderdeel een andere kleur, lijndikte of ander
//! lijntype dan de NLCS, en per symbool een ander symbool. Een groep geldt voor
//! alles eronder. De gebruiker of het bedrijf bewaart de stijl; elke download en
//! elke wijziging van de stijl past hem toe.

use super::*;
use nlcs_core::bgt;
use ocs_plugin_api::dialog::{list_row_id, ControlWidth, DialogActionResponse, DialogEvent};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const CMD_STIJL: &str = "NLCS_BGT_STIJL";
/// Drie lijnen met elk een schuifje.
pub(super) const ICOON_STIJL: &str = r##"<path d="M4 7H20M4 12H20M4 17H20"/><path stroke="#5fbf5f" stroke-width="3.4" d="M8.5 5.6V8.4M15.5 10.6V13.4M10.5 15.6V18.4"/>"##;

const STRAATNAMEN: &str = "stijl_straatnamen";
const STRAATHOOGTE: &str = "stijl_straathoogte";
const STRAATKLEUR: &str = "stijl_straatkleur";
const HUISNUMMERS: &str = "stijl_huisnummers";
const DIKTEHULP: &str = "stijl_diktehulp";
const LIJST: &str = "stijl_lijst";
const ZOEK: &str = "stijl_zoek";
const KLEUR: &str = "stijl_kleur";
const KLEURVELD: &str = "stijl_kleurveld";
const VULKLEUR: &str = "stijl_vulkleur";
const VULKLEURVELD: &str = "stijl_vulkleurveld";
const DIKTE: &str = "stijl_dikte";
const LIJNTYPE: &str = "stijl_lijntype";
const SYMBOOL: &str = "stijl_symbool";
const BEELD: &str = "stijl_symboolbeeld";
const AFWIJKING: &str = "stijl_afwijking";
const TERUG: &str = "stijl_terug";
const VLAKKEN: &str = "stijl_vlakken";
const KANTEN: &str = "stijl_kanten";
/// Staat uit (Guido, 2026-12-30): het resultaat is nog niet goed genoeg.
const KANTEN_AAN: bool = false;
const WIJS_AAN: &str = "stijl_wijs_aan";
const TITEL: &str = "Stijl van de BGT";
const ALLES_TERUG: &str = "stijl_alles_terug";
const BEWAREN: &str = "stijl_bewaren";
/// De sleutel van de regel voor alle onderdelen.
const ALLES: &str = "alles";

/// Wat er in plaats van de waarde van een hogere groep geldt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Waarde<T> {
    /// Toch die van de NLCS, ook als de groep iets anders zegt.
    Nlcs,
    Eigen(T),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Regel {
    #[serde(skip_serializing_if = "Option::is_none")]
    kleur: Option<Waarde<Vulkleur>>,
    /// Van de gevulde vlakken; `Nlcs` is hier de kleur van PDOK.
    #[serde(skip_serializing_if = "Option::is_none")]
    vulkleur: Option<Waarde<Vulkleur>>,
    /// Stappen dikker (1) of dunner (-1) dan de NLCS.
    #[serde(skip_serializing_if = "Option::is_none")]
    dikte: Option<Waarde<i8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lijntype: Option<Waarde<String>>,
}

impl Regel {
    /// Wat hier ontbreekt, komt van `groep`.
    fn anders(self, groep: Option<&Regel>) -> Regel {
        let Some(groep) = groep else { return self };
        Regel {
            kleur: self.kleur.or_else(|| groep.kleur.clone()),
            vulkleur: self.vulkleur.or_else(|| groep.vulkleur.clone()),
            dikte: self.dikte.or_else(|| groep.dikte.clone()),
            lijntype: self.lijntype.or_else(|| groep.lijntype.clone()),
        }
    }

    fn samenvatting(&self) -> String {
        let mut uit = Vec::new();
        match self.kleur {
            Some(Waarde::Eigen(_)) => uit.push("andere kleur"),
            Some(Waarde::Nlcs) => uit.push("kleur NLCS"),
            None => {}
        }
        match self.vulkleur {
            Some(Waarde::Eigen(_)) => uit.push("andere vulkleur"),
            Some(Waarde::Nlcs) => uit.push("vulkleur PDOK"),
            None => {}
        }
        match self.dikte {
            Some(Waarde::Eigen(stap)) if stap < 0 => uit.push("dunner"),
            Some(Waarde::Eigen(_)) => uit.push("dikker"),
            Some(Waarde::Nlcs) => uit.push("dikte NLCS"),
            None => {}
        }
        match self.lijntype {
            Some(Waarde::Eigen(_)) => uit.push("ander lijntype"),
            Some(Waarde::Nlcs) => uit.push("lijntype NLCS"),
            None => {}
        }
        uit.join(", ")
    }
}

/// De afspraken: `regels` per sleutel (`alles`, een groep of een object), en
/// `symbolen` van het NLCS-symbool naar het symbool dat ervoor in de plaats komt.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Stijl {
    regels: BTreeMap<String, Regel>,
    symbolen: BTreeMap<String, String>,
    pub namen: Namen,
}

/// De teksten in de ondergrond.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Namen {
    pub straatnamen: bool,
    pub straat_hoogte: String,
    pub straat_kleur: u8,
    pub huisnummers: bool,
}

impl Default for Namen {
    fn default() -> Self {
        Self {
            straatnamen: true,
            straat_hoogte: "T35".to_string(),
            straat_kleur: hoogtekleur("T35"),
            huisnummers: true,
        }
    }
}

/// De kleur die in de NLCS-tabel bij een teksthoogte hoort.
fn hoogtekleur(code: &str) -> u8 {
    TEKST_HOOGTE_OPTIES
        .iter()
        .find(|optie| optie.code == code)
        .and_then(|optie| {
            object_tree()
                .iter()
                .find(|obj| obj.hoofdgroep == "ZZ" && obj.omschrijving == optie.marker)
        })
        .and_then(|obj| obj.eigenschappen.for_status("B"))
        .and_then(|eigen| u8::try_from(eigen.kleur).ok())
        .unwrap_or(7)
}

impl Namen {
    pub(super) fn hoogte_index(&self) -> usize {
        TEKST_HOOGTE_OPTIES
            .iter()
            .position(|optie| optie.code == self.straat_hoogte)
            .unwrap_or(2)
    }

    fn samenvatting(&self) -> String {
        let anders = Self::default();
        let mut uit = Vec::new();
        if !self.straatnamen {
            uit.push("geen straatnamen");
        } else if self.straat_hoogte != anders.straat_hoogte
            || self.straat_kleur != anders.straat_kleur
        {
            uit.push("aangepast");
        }
        if !self.huisnummers {
            uit.push("geen huisnummers");
        }
        uit.join(", ")
    }
}

fn eigen_pad() -> PathBuf {
    settings_dir().join("bgt-stijl.json")
}

fn bedrijfspad(map: &Path) -> PathBuf {
    map.join("ondergrond").join("stijl.json")
}

fn lees(pad: &Path) -> Option<Stijl> {
    serde_json::from_str(&std::fs::read_to_string(pad).ok()?).ok()
}

fn groepsleutel(groep: usize) -> String {
    format!("groep {}", bgt::GROEPEN[groep])
}

fn objectsleutel(hoofdgroep: &str, object: &str) -> String {
    format!("{hoofdgroep}-{object}")
}

impl Stijl {
    /// Wat het bedrijf heeft afgesproken; zonder afspraken leeg.
    fn standaard() -> Self {
        lees(&bedrijfspad(&bedrijfskopie_dir())).unwrap_or_default()
    }

    pub(super) fn laad() -> Self {
        lees(&eigen_pad()).unwrap_or_else(Self::standaard)
    }

    fn schrijf(&self, pad: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(pad.parent().unwrap_or(pad))
            .and_then(|()| std::fs::write(pad, json))
            .map_err(|e| format!("de stijl kon niet worden bewaard: {e}."))
    }

    /// Wat voor een object geldt: het object zelf, dan zijn groep, dan alles.
    fn regel(&self, hoofdgroep: &str, object: &str) -> Regel {
        self.regels
            .get(&objectsleutel(hoofdgroep, object))
            .cloned()
            .unwrap_or_default()
            .anders(
                self.regels
                    .get(&groepsleutel(bgt::groep(hoofdgroep, object))),
            )
            .anders(self.regels.get(ALLES))
    }

    fn zet(&mut self, sleutel: &str, wijzig: impl FnOnce(&mut Regel)) {
        let regel = self.regels.entry(sleutel.to_string()).or_default();
        wijzig(regel);
        if *regel == Regel::default() {
            self.regels.remove(sleutel);
        }
    }
}

/// De NLCS-dikte met een stap erbij of eraf. Meer dan één stap mag niet volgens
/// de NLCS; aan het eind van de reeks blijft de dikte gelijk.
fn met_stap(dikte: f64, stap: i8) -> f64 {
    let Some(i) = LIJNDIKTEN.iter().position(|d| (d - dikte).abs() < 0.001) else {
        return dikte;
    };
    let naar = i as i64 + i64::from(stap.signum());
    usize::try_from(naar)
        .ok()
        .and_then(|i| LIJNDIKTEN.get(i))
        .copied()
        .unwrap_or(dikte)
}

/// Hoe een laag er zonder stijl uitziet: de NLCS, met de afspraak van het
/// bedrijf en de eigen keuze voor die laag.
struct Basis {
    kleur: u16,
    dikte: f64,
    nlcs_dikte: f64,
    lijntype: String,
    /// Het bedrijf staat geen afwijking van deze laag toe.
    vast: bool,
}

fn basis(laag: &LayerName) -> Option<Basis> {
    let laag = LayerName {
        object: versie::objectnaam(&laag.hoofdgroep, &laag.object),
        ..laag.clone()
    };
    let spec = status::spec_voor(&laag, "B")?;
    let standaard = laag_standaard(&spec)?;
    let store = eigen_keuzes(&spec, &override_store_path());
    let geldt = effective_properties(&standaard.geldt, store.get(&spec.layer_name), None);
    Some(Basis {
        kleur: geldt.kleur.value,
        dikte: geldt.lijndikte.value,
        nlcs_dikte: standaard.nlcs.lijndikte,
        lijntype: geldt.lijntype.value.trim().to_string(),
        vast: standaard.vast,
    })
}

/// Een naam uit de NLCS, leesbaar en zonder het deel dat al in de groep staat.
fn leesbaar(naam: &str) -> String {
    const VOORAAN: [&str; 9] = [
        "MEUBILAIR_WEGMEUBILAIR_",
        "MEUBILAIR_",
        "CONSTRUCTIEVE AFSCHEIDING_",
        "BEPLANTING_CULTUUR_",
        "KUNSTWERK_",
        "BEBOUWING_",
        "TERREIN_",
        "WATER_",
        "AS_",
    ];
    let naam = VOORAAN
        .iter()
        .find_map(|deel| naam.strip_prefix(deel))
        .unwrap_or(naam);
    let mut letters = naam.chars();
    let eerste: String = letters.next().into_iter().collect();
    format!("{eerste}{}", letters.as_str().to_lowercase()).replace('_', ", ")
}

fn symboolnaam(symbool: &str) -> String {
    let naam = symbool.split_once('-').map_or(symbool, |(_, naam)| naam);
    leesbaar(naam.strip_suffix("-SO").unwrap_or(naam))
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Rij {
    Alles,
    Namen,
    Groep(usize),
    Object(usize),
    Symbolen,
    Symbool(usize),
}

/// Het venster zoals het was toen de gebruiker op "Wijs aan" klikte.
#[derive(Clone)]
pub(super) struct Concept {
    stijl: Stijl,
    oud: Stijl,
    bedrijf: bool,
    vlakken: Vlakken,
    gekozen: Rij,
}

/// De gevulde vlakken in deze tekening. Hoort bij de tekening, niet bij de stijl.
#[derive(Clone, Copy, Default)]
struct Vlakken {
    /// Of ze in beeld waren; `None` als de tekening er geen heeft.
    waren: Option<bool>,
    tonen: bool,
}

impl Vlakken {
    fn van(host: &dyn HostApi) -> Self {
        let waren = NlcsOpentoolPlugin::vlakken_in_beeld(host);
        Self {
            waren,
            tonen: waren.unwrap_or_default(),
        }
    }

    fn wijziging(self) -> Option<bool> {
        self.waren
            .filter(|waren| *waren != self.tonen)
            .map(|_| self.tonen)
    }
}

/// Het NLCS-symbool waar een blok voor staat: het blok zelf, of het symbool dat
/// er volgens de vorige stijl door vervangen was.
fn nlcs_symbool(
    nlcs: &[(bgt::Plek, &'static str)],
    oud: &Stijl,
    naam: &str,
    laag: &LayerName,
) -> Option<&'static str> {
    let vervangen = |(_, symbool): &&(bgt::Plek, &'static str)| {
        oud.symbolen
            .get(*symbool)
            .is_some_and(|nieuw| nieuw.eq_ignore_ascii_case(naam))
    };
    let op_laag = |(plek, _): &&(bgt::Plek, &'static str)| {
        plek.hoofdgroep == laag.hoofdgroep && plek.object == laag.object
    };
    nlcs.iter()
        .filter(vervangen)
        .find(op_laag)
        .or_else(|| {
            nlcs.iter()
                .find(|(_, s)| versie::symboolnaam(s).eq_ignore_ascii_case(naam))
        })
        .or_else(|| nlcs.iter().find(vervangen))
        .map(|(_, symbool)| *symbool)
}

/// Uit `StijlDialoog`.
pub(super) struct StijlOpdracht {
    stijl: Stijl,
    /// De stijl die gold, om terug te zetten wat niet meer afwijkt.
    oud: Stijl,
    bedrijf: bool,
    vlakken: Option<bool>,
}

struct StijlDialoog {
    stijl: Stijl,
    oud: Stijl,
    beheer: bool,
    objecten: Vec<bgt::Plek>,
    /// De kleur zonder stijl, per object.
    kleuren: Vec<Option<Vulkleur>>,
    nlcs_symbolen: Vec<(bgt::Plek, &'static str)>,
    symbolen: Vec<SymbolEntry>,
    open: HashSet<usize>,
    symbolen_open: bool,
    zoek: String,
    rijen: Vec<Rij>,
    gekozen: Rij,
    lijntypen: lijntype::Lijst,
    /// Wat er bij "Bewaren" gekozen is.
    bedrijf: bool,
    vlakken: Vlakken,
    /// Het venster sluit om een object te laten aanwijzen.
    wijst_aan: bool,
    /// Het venster sluit om de kantopsluitingen te tekenen.
    tekent_kanten: bool,
    /// Waarom een aangewezen object niet gevonden is; staat er tot de volgende keuze.
    melding: Option<String>,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

pub(super) fn keuze(
    id: &str,
    label: &str,
    options: Vec<String>,
    default_index: usize,
) -> DialogControl {
    DialogControl::Choice {
        id: id.to_string(),
        label: label.to_string(),
        options,
        default_index,
    }
}

pub(super) fn vink(id: &str, label: &str, default: bool) -> DialogControl {
    DialogControl::Checkbox {
        id: id.to_string(),
        label: label.to_string(),
        default,
    }
}

pub(super) fn label(id: &str, tekst: String) -> DialogControl {
    DialogControl::Label {
        id: id.to_string(),
        text: tekst,
        align_h: None,
    }
}

pub(super) fn knop(id: &str, tekst: &str) -> DialogControl {
    DialogControl::Button {
        id: id.to_string(),
        label: tekst.to_string(),
        action: None,
        align_h: None,
        width: None,
    }
}

/// Welke regel in een keuzelijst geldt, en terug. Zegt een hogere groep iets, dan
/// staat "Zoals ..." bovenaan en "Volgens NLCS" eronder.
fn index_van<T>(waarde: Option<&Waarde<T>>, ouder: bool, eigen: impl Fn(&T) -> usize) -> usize {
    match waarde {
        None => 0,
        Some(Waarde::Nlcs) => usize::from(ouder),
        Some(Waarde::Eigen(waarde)) => 1 + usize::from(ouder) + eigen(waarde),
    }
}

fn waarde_bij<T>(index: usize, ouder: bool, eigen: impl Fn(usize) -> T) -> Option<Waarde<T>> {
    match index {
        0 => None,
        1 if ouder => Some(Waarde::Nlcs),
        _ => Some(Waarde::Eigen(eigen(index - 1 - usize::from(ouder)))),
    }
}

impl StijlDialoog {
    fn nieuw(
        stijl: Stijl,
        symbolen: Vec<SymbolEntry>,
        beheer: bool,
        keuze: Arc<Mutex<Option<Aangewezen>>>,
    ) -> Self {
        let objecten = bgt::onderdelen();
        let kleuren = objecten
            .iter()
            .map(|plek| {
                let laag = |element| {
                    LayerName::build(
                        "B",
                        None,
                        "WE",
                        plek.hoofdgroep,
                        plek.object,
                        Some(element),
                        None,
                    )
                };
                let basis = ["G", "S", "T18"].iter().find_map(|e| basis(&laag(e)))?;
                u8::try_from(basis.kleur).ok().map(Vulkleur::Aci)
            })
            .collect();
        let mut dialoog = Self {
            oud: stijl.clone(),
            stijl,
            beheer,
            objecten,
            kleuren,
            nlcs_symbolen: bgt::symbolen(),
            symbolen,
            open: HashSet::new(),
            symbolen_open: false,
            zoek: String::new(),
            rijen: Vec::new(),
            gekozen: Rij::Alles,
            lijntypen: lijntype::Lijst::nieuw(lijntype::PER_PAGINA_KORT),
            bedrijf: beheer,
            vlakken: Vlakken::default(),
            wijst_aan: false,
            tekent_kanten: false,
            melding: None,
            keuze,
        };
        dialoog.rijen = dialoog.zichtbaar();
        dialoog
    }

    /// Kiest een rij en klapt alleen de groep ervan open.
    fn ga_naar(&mut self, rij: Rij) {
        self.gekozen = rij;
        self.open.clear();
        self.symbolen_open = matches!(rij, Rij::Symbool(_));
        if let Rij::Object(i) = rij {
            let plek = self.objecten[i];
            self.open.insert(bgt::groep(plek.hoofdgroep, plek.object));
        }
        self.rijen = self.zichtbaar();
    }

    /// De rij van een object uit de tekening, of waarom die er niet is.
    fn rij_van(&self, entity: &EntityType) -> Result<Rij, String> {
        let naam = &entity.common().layer;
        let laag = ondergrond::ondergrondlaag(naam)
            .ok_or_else(|| format!("Laag {naam} hoort niet bij de bestaande ondergrond."))?;
        if laag.object == bgt::STRAATNAAM {
            return Ok(Rij::Namen);
        }
        if let EntityType::Insert(blok) = entity {
            let naam = symboolstam(symboolnaam_van_blok(&blok.block_name));
            let nlcs = nlcs_symbool(&self.nlcs_symbolen, &self.oud, naam, &laag);
            let plek = |nlcs| self.nlcs_symbolen.iter().position(|(_, s)| *s == nlcs);
            if let Some(i) = nlcs.and_then(plek) {
                return Ok(Rij::Symbool(i));
            }
        }
        self.objecten
            .iter()
            .position(|plek| plek.hoofdgroep == laag.hoofdgroep && plek.object == laag.object)
            .map(Rij::Object)
            .ok_or_else(|| format!("Laag {naam} komt niet uit de BGT."))
    }

    /// Waar "Alles terug" naartoe gaat: de stijl van het bedrijf. Een beheerder
    /// maakt die zelf en begint weer bij de NLCS.
    fn beginstijl(&self) -> Stijl {
        if self.beheer {
            Stijl::default()
        } else {
            Stijl::standaard()
        }
    }

    fn sleutel(&self, rij: Rij) -> Option<String> {
        match rij {
            Rij::Alles => Some(ALLES.to_string()),
            Rij::Groep(groep) => Some(groepsleutel(groep)),
            Rij::Object(i) => {
                let plek = self.objecten[i];
                Some(objectsleutel(plek.hoofdgroep, plek.object))
            }
            Rij::Namen | Rij::Symbolen | Rij::Symbool(_) => None,
        }
    }

    fn naam(&self, rij: Rij) -> String {
        match rij {
            Rij::Alles => "Alle onderdelen".to_string(),
            Rij::Namen => "Straatnamen en huisnummers".to_string(),
            Rij::Groep(groep) => bgt::GROEPEN[groep].to_string(),
            Rij::Object(i) => leesbaar(self.objecten[i].object),
            Rij::Symbolen => "Symbolen".to_string(),
            Rij::Symbool(i) => symboolnaam(self.nlcs_symbolen[i].1),
        }
    }

    /// De groepen boven een rij, de dichtstbijzijnde eerst.
    fn ouders(&self, rij: Rij) -> Vec<Rij> {
        match rij {
            Rij::Object(i) => {
                let plek = self.objecten[i];
                vec![
                    Rij::Groep(bgt::groep(plek.hoofdgroep, plek.object)),
                    Rij::Alles,
                ]
            }
            Rij::Groep(_) => vec![Rij::Alles],
            _ => Vec::new(),
        }
    }

    fn eigen_regel(&self, rij: Rij) -> Regel {
        self.sleutel(rij)
            .and_then(|sleutel| self.stijl.regels.get(&sleutel).cloned())
            .unwrap_or_default()
    }

    /// De naam van de groep waar een waarde vandaan komt, als die er een heeft.
    fn ouder_met(&self, rij: Rij, heeft: impl Fn(&Regel) -> bool) -> Option<String> {
        self.ouders(rij)
            .into_iter()
            .find(|ouder| heeft(&self.eigen_regel(*ouder)))
            .map(|ouder| self.naam(ouder))
    }

    fn past(&self, naam: &str, code: &str) -> bool {
        let tekst = format!("{naam} {code}").to_uppercase();
        self.zoek
            .to_uppercase()
            .split_whitespace()
            .all(|woord| tekst.contains(woord))
    }

    /// De rijen die nu in de lijst staan. Met een zoekwoord alleen de treffers,
    /// met hun groep erboven.
    fn zichtbaar(&self) -> Vec<Rij> {
        let zoekt = !self.zoek.trim().is_empty();
        let mut uit = Vec::new();
        if !zoekt {
            uit.push(Rij::Alles);
        }
        if self.past(&self.naam(Rij::Namen), "") {
            uit.push(Rij::Namen);
        }
        for groep in 0..bgt::GROEPEN.len() {
            let hele_groep = self.past(bgt::GROEPEN[groep], "");
            let leden: Vec<Rij> = self
                .objecten
                .iter()
                .enumerate()
                .filter(|(_, plek)| bgt::groep(plek.hoofdgroep, plek.object) == groep)
                .map(|(i, _)| Rij::Object(i))
                .filter(|rij| {
                    let code = self.sleutel(*rij).unwrap_or_default();
                    hele_groep || self.past(&self.naam(*rij), &code)
                })
                .collect();
            if leden.is_empty() {
                continue;
            }
            uit.push(Rij::Groep(groep));
            if zoekt || self.open.contains(&groep) {
                uit.extend(leden);
            }
        }
        let symbolen: Vec<Rij> = (0..self.nlcs_symbolen.len())
            .map(Rij::Symbool)
            .filter(|rij| match rij {
                Rij::Symbool(i) => self.past(&self.naam(*rij), self.nlcs_symbolen[*i].1),
                _ => false,
            })
            .collect();
        if !symbolen.is_empty() {
            uit.push(Rij::Symbolen);
            if zoekt || self.symbolen_open {
                uit.extend(symbolen);
            }
        }
        uit
    }

    fn rijtekst(&self, rij: Rij) -> String {
        let extra = match rij {
            Rij::Symbool(i) => match self.stijl.symbolen.get(self.nlcs_symbolen[i].1) {
                Some(_) => "ander symbool".to_string(),
                None => String::new(),
            },
            Rij::Namen => self.stijl.namen.samenvatting(),
            _ => self.eigen_regel(rij).samenvatting(),
        };
        let naam = self.naam(rij);
        if extra.is_empty() {
            naam
        } else {
            format!("{naam}  ({extra})")
        }
    }

    fn boom(&self) -> Vec<ListTreeRow> {
        let zoekt = !self.zoek.trim().is_empty();
        self.rijen
            .iter()
            .map(|rij| match rij {
                Rij::Alles | Rij::Namen => ListTreeRow::default(),
                Rij::Groep(groep) => ListTreeRow {
                    depth: 0,
                    expanded: Some(zoekt || self.open.contains(groep)),
                },
                Rij::Symbolen => ListTreeRow {
                    depth: 0,
                    expanded: Some(zoekt || self.symbolen_open),
                },
                Rij::Object(_) | Rij::Symbool(_) => ListTreeRow {
                    depth: 1,
                    expanded: None,
                },
            })
            .collect()
    }

    /// Het kleurstreepje voor een rij: de kleur die de laag krijgt.
    fn rijkleur(&self, rij: Rij) -> Option<[u8; 3]> {
        let regel = match rij {
            Rij::Object(i) => {
                let plek = self.objecten[i];
                self.stijl.regel(plek.hoofdgroep, plek.object)
            }
            Rij::Groep(_) => self.eigen_regel(rij).anders(self.stijl.regels.get(ALLES)),
            Rij::Alles => self.eigen_regel(rij),
            Rij::Namen => {
                let kleur = Vulkleur::Aci(self.stijl.namen.straat_kleur);
                return Some(NlcsOpentoolPlugin::vulkleur_rgb(kleur));
            }
            Rij::Symbolen | Rij::Symbool(_) => return None,
        };
        let kleur = match (regel.kleur, rij) {
            (Some(Waarde::Eigen(kleur)), _) => Some(kleur),
            (_, Rij::Object(i)) => self.kleuren[i],
            _ => None,
        };
        kleur.map(NlcsOpentoolPlugin::vulkleur_rgb)
    }

    /// De symbolen die in de plaats van een NLCS-symbool kunnen komen: eerst die
    /// van het bedrijf en de gebruiker, dan de NLCS-symbolen van dezelfde groep.
    fn vervangers(&self, symbool: &str) -> Vec<&SymbolEntry> {
        let groep = symbool.split('-').next().unwrap_or_default();
        self.symbolen
            .iter()
            .filter(|entry| {
                let naam = &entry.name;
                !naam.eq_ignore_ascii_case(symbool)
                    && symbol_status_prefix(naam).is_none()
                    && !symbol_is_cross_section(naam)
                    && (entry.eigen || naam.split('-').next() == Some(groep))
            })
            .collect()
    }

    fn uitleg(&self) -> String {
        if let Some(melding) = &self.melding {
            return melding.clone();
        }
        match self.gekozen {
            Rij::Alles => {
                "Geldt voor alles, tenzij een groep of onderdeel iets anders zegt.".into()
            }
            Rij::Namen => "De grootte volgt de schaal op het tabblad Tekenen.".into(),
            Rij::Groep(_) => "Geldt voor alles in deze groep.".into(),
            Rij::Object(_) => format!("Laag {}", self.sleutel(self.gekozen).unwrap_or_default()),
            Rij::Symbolen => "Open deze groep en kies een symbool om het te vervangen.".into(),
            Rij::Symbool(i) => {
                let (plek, symbool) = self.nlcs_symbolen[i];
                format!(
                    "{symbool}\nKleur en lijndikte stelt u in bij het onderdeel {}, in de groep {}.",
                    leesbaar(plek.object),
                    bgt::GROEPEN[bgt::groep(plek.hoofdgroep, plek.object)]
                )
            }
        }
    }

    /// De eigenschappen rechts, voor de gekozen rij.
    fn eigenschappen(&self) -> HashMap<String, DialogValue> {
        let rij = self.gekozen;
        let regel = self.eigen_regel(rij);
        let mut uit = HashMap::new();
        let mut zet = |id: &str, waarde| uit.insert(id.to_string(), waarde);
        let opties_van = |ouder: &Option<String>, bron: &str, eigen: &[&str]| -> Vec<String> {
            ouder
                .iter()
                .map(|naam| format!("Zoals {naam}"))
                .chain(std::iter::once(format!("Volgens {bron}")))
                .chain(eigen.iter().map(|tekst| tekst.to_string()))
                .collect()
        };
        let opties = |ouder: &Option<String>, eigen: &[&str]| opties_van(ouder, "NLCS", eigen);
        let lijn = self.sleutel(rij).is_some();
        zet("stijl_naam", DialogValue::Text(self.naam(rij)));
        zet("stijl_uitleg", DialogValue::Text(self.uitleg()));

        let ouder = self.ouder_met(rij, |r| r.kleur.is_some());
        zet(
            KLEUR,
            DialogValue::ChoiceOptions {
                selected_index: index_van(regel.kleur.as_ref(), ouder.is_some(), |_| 0),
                options: opties(&ouder, &["Andere kleur"]),
            },
        );
        let eigen_kleur = match &regel.kleur {
            Some(Waarde::Eigen(kleur)) => Some(*kleur),
            _ => None,
        };
        if let Some(kleur) = eigen_kleur {
            let kleur = NlcsOpentoolPlugin::vulkleur_naar_cadkleur(kleur);
            zet(KLEURVELD, DialogValue::CadColor(kleur));
        }
        let ouder = self.ouder_met(rij, |r| r.vulkleur.is_some());
        zet(
            VULKLEUR,
            DialogValue::ChoiceOptions {
                selected_index: index_van(regel.vulkleur.as_ref(), ouder.is_some(), |_| 0),
                options: opties_van(&ouder, "PDOK", &["Andere vulkleur"]),
            },
        );
        let eigen_vulkleur = match &regel.vulkleur {
            Some(Waarde::Eigen(kleur)) => Some(*kleur),
            _ => None,
        };
        if let Some(kleur) = eigen_vulkleur {
            let kleur = NlcsOpentoolPlugin::vulkleur_naar_cadkleur(kleur);
            zet(VULKLEURVELD, DialogValue::CadColor(kleur));
        }
        let ouder = self.ouder_met(rij, |r| r.dikte.is_some());
        zet(
            DIKTE,
            DialogValue::ChoiceOptions {
                selected_index: index_van(regel.dikte.as_ref(), ouder.is_some(), |stap| {
                    usize::from(*stap > 0)
                }),
                options: opties(&ouder, &["1 stapje dunner", "1 stapje dikker"]),
            },
        );
        let ouder = self.ouder_met(rij, |r| r.lijntype.is_some());
        zet(
            LIJNTYPE,
            DialogValue::ChoiceOptions {
                selected_index: index_van(regel.lijntype.as_ref(), ouder.is_some(), |_| 0),
                options: opties(&ouder, &["Ander lijntype"]),
            },
        );
        let lijntype = match &regel.lijntype {
            Some(Waarde::Eigen(naam)) => Some(naam.as_str()),
            _ => None,
        };

        let namen = &self.stijl.namen;
        zet(STRAATNAMEN, DialogValue::Bool(namen.straatnamen));
        zet(
            STRAATHOOGTE,
            DialogValue::Choice {
                index: namen.hoogte_index(),
                text: String::new(),
            },
        );
        let straatkleur = CadColor::Index(namen.straat_kleur);
        zet(STRAATKLEUR, DialogValue::CadColor(straatkleur));
        zet(HUISNUMMERS, DialogValue::Bool(namen.huisnummers));

        let mut symbool = None;
        if let Rij::Symbool(i) = rij {
            let nlcs = self.nlcs_symbolen[i].1;
            let vervangers = self.vervangers(nlcs);
            let nieuw = self.stijl.symbolen.get(nlcs);
            let plek = nieuw.and_then(|nieuw| {
                vervangers
                    .iter()
                    .position(|entry| entry.name.eq_ignore_ascii_case(nieuw))
            });
            let mut options = vec!["Volgens NLCS".to_string()];
            options.extend(vervangers.iter().map(|entry| entry.label()));
            zet(
                SYMBOOL,
                DialogValue::ChoiceOptions {
                    options,
                    selected_index: plek.map_or(0, |i| i + 1),
                },
            );
            symbool = Some(nieuw.map_or(nlcs, String::as_str));
        }
        let beeld = symbool
            .and_then(|naam| symbool_voor_status(versie::symboolnaam(naam), "B", &self.symbolen))
            .and_then(|entry| render_symbol_preview(&entry.path).ok());
        let afwijkend = eigen_kleur.is_some() || lijntype.is_some();
        for (id, zien) in [
            (STRAATNAMEN, rij == Rij::Namen),
            (STRAATHOOGTE, rij == Rij::Namen),
            (STRAATKLEUR, rij == Rij::Namen),
            (HUISNUMMERS, rij == Rij::Namen),
            (KLEUR, lijn),
            (KLEURVELD, eigen_kleur.is_some()),
            (VULKLEUR, lijn && self.pdok_vulkleur(rij) != Some(None)),
            (VULKLEURVELD, eigen_vulkleur.is_some()),
            (DIKTE, lijn),
            (DIKTEHULP, lijn),
            (LIJNTYPE, lijn),
            (lijntype::LABEL, false),
            (lijntype::POPUP, lijntype.is_some()),
            (SYMBOOL, symbool.is_some()),
            (BEELD, beeld.is_some()),
            (AFWIJKING, afwijkend),
            (TERUG, lijn || symbool.is_some() || rij == Rij::Namen),
        ] {
            zet(&format!("{id}:visible"), DialogValue::Visible(zien));
        }
        if let Some(beeld) = beeld {
            zet(BEELD, DialogValue::Sketch(beeld));
        }
        let gewijzigd = regel != Regel::default()
            || (rij == Rij::Namen && *namen != Namen::default())
            || matches!(rij, Rij::Symbool(i)
                if self.stijl.symbolen.contains_key(self.nlcs_symbolen[i].1));
        zet(&format!("{TERUG}:enabled"), DialogValue::Enabled(gewijzigd));
        uit.extend(lijntype::toon_huidig(lijntype, true));
        uit
    }

    /// De lijst links, met de gekozen rij.
    fn lijst(&self) -> HashMap<String, DialogValue> {
        let mut uit = HashMap::from([
            (
                LIJST.to_string(),
                DialogValue::ChoiceOptions {
                    options: self.rijen.iter().map(|rij| self.rijtekst(*rij)).collect(),
                    selected_index: self
                        .rijen
                        .iter()
                        .position(|rij| *rij == self.gekozen)
                        .unwrap_or(usize::MAX),
                },
            ),
            (format!("{LIJST}:tree"), DialogValue::ListTree(self.boom())),
        ]);
        let meeste = 2 + bgt::GROEPEN.len() + self.objecten.len() + 1 + self.nlcs_symbolen.len();
        for i in 0..meeste {
            let kleur = self.rijen.get(i).and_then(|rij| self.rijkleur(*rij));
            uit.insert(list_row_id(LIJST, i), DialogValue::RowAccent(kleur));
        }
        uit
    }

    fn alles(&self) -> DialogActionResponse {
        let mut uit = self.lijst();
        uit.extend(self.eigenschappen());
        DialogActionResponse::UpdateValues(uit)
    }

    fn zet(&mut self, wijzig: impl FnOnce(&mut Regel)) {
        if let Some(sleutel) = self.sleutel(self.gekozen) {
            self.stijl.zet(&sleutel, wijzig);
        }
    }

    /// De kleur waarmee "Andere kleur" begint: wat het onderdeel nu heeft.
    fn beginkleur(&self) -> Vulkleur {
        match self.gekozen {
            Rij::Object(i) => self.kleuren[i],
            _ => None,
        }
        .unwrap_or(Vulkleur::Aci(252))
    }

    /// De vulkleur van PDOK voor een onderdeel, `Some(None)` als er geen vlakken
    /// op komen; `None` voor een groep.
    fn pdok_vulkleur(&self, rij: Rij) -> Option<Option<Vulkleur>> {
        let Rij::Object(i) = rij else { return None };
        let plek = self.objecten[i];
        let kleur = bgt::vlakkleur(plek.hoofdgroep, plek.object);
        Some(kleur.map(|[r, g, b]| Vulkleur::Rgb(r, g, b)))
    }

    fn lijntypekeuzes(&self) -> Keuzes<String> {
        let (standaard, hoofdgroep) = match self.gekozen {
            Rij::Object(i) => {
                let plek = self.objecten[i];
                let laag = LayerName::build(
                    "B",
                    None,
                    "WE",
                    plek.hoofdgroep,
                    plek.object,
                    Some("G"),
                    None,
                );
                let lijntype = basis(&laag).map(|b| b.lijntype).unwrap_or_default();
                (lijntype, plek.hoofdgroep)
            }
            _ => ("CONTINUOUS".to_string(), ""),
        };
        let nu = match self.eigen_regel(self.gekozen).lijntype {
            Some(Waarde::Eigen(naam)) => naam,
            _ => standaard.clone(),
        };
        lijntype_keuzes(&standaard, &nu, hoofdgroep)
    }

    fn venster(&self) -> DialogDef {
        let mut bewaren = vec!["Alleen voor mijzelf".to_string()];
        if self.beheer {
            bewaren.push("Voor het hele bedrijf".to_string());
        }
        let kolom = |controls, deel| DialogControl::Sized {
            controls,
            width: ControlWidth::Fill(deel),
        };
        let mut links = vec![
            DialogControl::Row {
                controls: vec![
                    kolom(
                        vec![DialogControl::Text {
                            id: ZOEK.to_string(),
                            label: "Zoek".to_string(),
                            default: String::new(),
                        }],
                        3,
                    ),
                    knop(WIJS_AAN, "Wijs aan"),
                ],
                align_h: None,
                align_v: Some(VerticalAlign::Bottom),
            },
            DialogControl::ListBox {
                id: LIJST.to_string(),
                label: String::new(),
                options: self.rijen.iter().map(|rij| self.rijtekst(*rij)).collect(),
                default_selected: self
                    .rijen
                    .iter()
                    .position(|rij| *rij == self.gekozen)
                    .into_iter()
                    .collect(),
                multi_select: false,
                height: Some(430.0),
            },
        ];
        links.push(knop(
            ALLES_TERUG,
            if self.beginstijl() == Stijl::default() {
                "Alles terug naar NLCS"
            } else {
                "Alles terug naar de bedrijfsstijl"
            },
        ));
        let nu = self.eigenschappen();
        let keuzelijst = |id: &str, titel: &str| match nu.get(id) {
            Some(DialogValue::ChoiceOptions {
                options,
                selected_index,
            }) => keuze(id, titel, options.clone(), *selected_index),
            _ => keuze(id, titel, vec!["Volgens NLCS".to_string()], 0),
        };
        let rechts = vec![
            DialogControl::Label {
                id: "stijl_naam".to_string(),
                text: self.naam(self.gekozen),
                align_h: None,
            },
            label("stijl_uitleg", self.uitleg()),
            vink(
                STRAATNAMEN,
                "Straatnamen tonen",
                self.stijl.namen.straatnamen,
            ),
            keuze(
                STRAATHOOGTE,
                "Hoogte van de straatnamen",
                TEKST_HOOGTE_OPTIES
                    .iter()
                    .map(|optie| {
                        let mm = format!("{:.1}", optie.height_mm).replace('.', ",");
                        format!("{} ({mm} mm)", optie.code)
                    })
                    .collect(),
                self.stijl.namen.hoogte_index(),
            ),
            DialogControl::CadColorPicker {
                id: STRAATKLEUR.to_string(),
                label: "Kleur van de straatnamen".to_string(),
                default: CadColor::Index(self.stijl.namen.straat_kleur),
            },
            vink(
                HUISNUMMERS,
                "Huisnummers tonen",
                self.stijl.namen.huisnummers,
            ),
            keuzelijst(KLEUR, "Kleur"),
            DialogControl::CadColorPicker {
                id: KLEURVELD.to_string(),
                label: String::new(),
                default: CadColor::Index(252),
            },
            keuzelijst(VULKLEUR, "Gevulde vlakken"),
            DialogControl::CadColorPicker {
                id: VULKLEURVELD.to_string(),
                label: String::new(),
                default: CadColor::Index(252),
            },
            keuzelijst(DIKTE, "Lijndikte"),
            label(DIKTEHULP, DIKTE_REGEL.to_string()),
            keuzelijst(LIJNTYPE, "Lijntype"),
            lijntype::veld(),
            keuzelijst(SYMBOOL, "Symbool"),
            DialogControl::Sketch {
                id: BEELD.to_string(),
                width: SYMBOL_PREVIEW_WIDTH,
                height: SYMBOL_PREVIEW_HEIGHT,
                items: Vec::new(),
            },
            label(
                AFWIJKING,
                "Deze kleur of dit lijntype wijkt af van de NLCS.".to_string(),
            ),
            knop(TERUG, "Dit onderdeel terugzetten"),
        ];
        let mut dialoog = DialogDef::new(TITEL)
            .submit_label("Bewaren en toepassen")
            .cancel_label("Annuleren")
            .width(860.0)
            .with_control(DialogControl::InfoText {
                text: "Kies links een groep of onderdeel en stel rechts in wat er anders moet dan \
                       in de NLCS. De stijl geldt voor elke BGT die u hierna downloadt, en voor de \
                       ondergrond in deze tekening. Teksten en symbolen volgen de schaal op het \
                       tabblad Tekenen."
                    .to_string(),
                align_h: None,
            })
            .with_control(DialogControl::Row {
                controls: vec![kolom(links, 5), kolom(rechts, 4)],
                align_h: None,
                align_v: Some(VerticalAlign::Top),
            })
            .with_control(DialogControl::Row {
                controls: std::iter::once(vink(
                    VLAKKEN,
                    "Gevulde vlakken tonen in deze tekening",
                    self.vlakken.tonen,
                ))
                .chain(KANTEN_AAN.then(|| knop(KANTEN, "Kantopsluitingen tekenen")))
                .collect(),
                align_h: None,
                align_v: Some(VerticalAlign::Middle),
            })
            .with_control(keuze(
                BEWAREN,
                "Bewaren",
                bewaren,
                usize::from(self.bedrijf),
            ));
        dialoog.list_trees.insert(LIJST.to_string(), self.boom());
        for (i, rij) in self.rijen.iter().enumerate() {
            if let Some(kleur) = self.rijkleur(*rij) {
                dialoog.row_colors.insert(list_row_id(LIJST, i), kleur);
            }
        }
        for (id, waarde) in nu {
            match waarde {
                DialogValue::Visible(false) => {
                    let id = id.strip_suffix(":visible").unwrap_or(&id);
                    dialoog.hidden.push(id.to_string());
                }
                DialogValue::Enabled(false) => {
                    let id = id.strip_suffix(":enabled").unwrap_or(&id);
                    dialoog.disabled.push(id.to_string());
                }
                _ => {}
            }
        }
        if self.vlakken.waren.is_none() {
            dialoog.disabled.push(VLAKKEN.to_string());
        }
        dialoog.tooltips.insert(
            VLAKKEN.to_string(),
            "Uit bevriest de lagen met gevulde vlakken. Ze zijn er alleen als u ze bij het \
             downloaden hebt meegenomen."
                .to_string(),
        );
        dialoog.tooltips.insert(
            KANTEN.to_string(),
            "Tekent de voorkant van de band tussen een trottoir en een rijweg, drempel, \
             parkeervak, fietspad, groen of erf, en tussen een fietspad en een parkeervak. De BGT kent geen banden; dit is een aanname. De laag wordt \
             niet geplot."
                .to_string(),
        );
        dialoog.tooltips.insert(
            WIJS_AAN.to_string(),
            "Klik een object in de tekening; het onderdeel staat daarna klaar in dit venster."
                .to_string(),
        );
        dialoog.searchable.push(SYMBOOL.to_string());
        dialoog
            .placeholders
            .insert(ZOEK.to_string(), "Bijvoorbeeld hek of boom".to_string());
        dialoog
    }
}

impl InteractiveCommand for StijlDialoog {
    fn prompt(&self) -> String {
        "NLCS: stel de stijl van de BGT in".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        Some(self.venster())
    }

    fn on_dialog_action(&mut self, event: DialogEvent) -> DialogActionResponse {
        let DialogEvent {
            control_id,
            action,
            value,
            ..
        } = event;
        if control_id == WIJS_AAN {
            self.wijst_aan = true;
            return DialogActionResponse::Submit;
        }
        if control_id == KANTEN {
            self.tekent_kanten = true;
            return DialogActionResponse::Submit;
        }
        let typen = self.lijntypekeuzes();
        if let Some(uitkomst) = lijntype::in_venster(
            &mut self.lijntypen,
            &typen,
            false,
            &control_id,
            &action,
            value.as_ref(),
        ) {
            return match uitkomst {
                lijntype::Uitkomst::Lijst(mut waarden) => {
                    // Een groep heeft niet één lijntype in de NLCS.
                    if !matches!(self.gekozen, Rij::Object(_)) {
                        let leeg = DialogValue::Text(String::new());
                        waarden.insert(lijntype::NU.to_string(), leeg);
                    }
                    DialogActionResponse::UpdateValues(waarden)
                }
                lijntype::Uitkomst::Gekozen(naam) => {
                    self.zet(|regel| regel.lijntype = Some(Waarde::Eigen(naam)));
                    let mut uit = self.lijst();
                    uit.extend(self.eigenschappen());
                    uit.insert(lijntype::POPUP.to_string(), DialogValue::Bool(false));
                    DialogActionResponse::UpdateValues(uit)
                }
            };
        }
        let gekozen = self.gekozen;
        match (control_id.as_str(), action.as_str(), value) {
            (ZOEK, _, Some(DialogValue::Text(tekst))) => {
                self.zoek = tekst;
                self.rijen = self.zichtbaar();
                return DialogActionResponse::UpdateValues(self.lijst());
            }
            (LIJST, actie, Some(DialogValue::Choice { index, .. })) => {
                let Some(&rij) = self.rijen.get(index) else {
                    return DialogActionResponse::None;
                };
                if matches!(actie, "toggle" | "double_click") {
                    match rij {
                        Rij::Groep(groep) => {
                            if !self.open.remove(&groep) {
                                self.open.insert(groep);
                            }
                        }
                        Rij::Symbolen => self.symbolen_open = !self.symbolen_open,
                        _ => {}
                    }
                    self.rijen = self.zichtbaar();
                    return DialogActionResponse::UpdateValues(self.lijst());
                }
                self.gekozen = rij;
                self.melding = None;
            }
            (STRAATNAMEN, _, Some(DialogValue::Bool(aan))) => self.stijl.namen.straatnamen = aan,
            (HUISNUMMERS, _, Some(DialogValue::Bool(aan))) => self.stijl.namen.huisnummers = aan,
            (STRAATHOOGTE, _, Some(DialogValue::Choice { index, .. })) => {
                if let Some(optie) = TEKST_HOOGTE_OPTIES.get(index) {
                    let namen = &mut self.stijl.namen;
                    // Een zelf gekozen kleur blijft; anders hoort hij bij de hoogte.
                    if namen.straat_kleur == hoogtekleur(&namen.straat_hoogte) {
                        namen.straat_kleur = hoogtekleur(optie.code);
                    }
                    namen.straat_hoogte = optie.code.to_string();
                }
            }
            (STRAATKLEUR, _, Some(DialogValue::CadColor(kleur))) => {
                let aci = NlcsOpentoolPlugin::cadkleur_naar_aci(kleur);
                if let Some(aci) = aci.and_then(|aci| u8::try_from(aci).ok()) {
                    self.stijl.namen.straat_kleur = aci;
                }
            }
            (KLEUR, _, Some(DialogValue::Choice { index, .. })) => {
                let ouder = self.ouder_met(gekozen, |r| r.kleur.is_some()).is_some();
                let begin = self.beginkleur();
                self.zet(|regel| regel.kleur = waarde_bij(index, ouder, |_| begin));
            }
            (KLEURVELD, _, Some(DialogValue::CadColor(kleur))) => {
                let kleur = NlcsOpentoolPlugin::cadkleur_naar_vulkleur(kleur);
                self.zet(|regel| regel.kleur = kleur.map(Waarde::Eigen));
            }
            (VULKLEUR, _, Some(DialogValue::Choice { index, .. })) => {
                let ouder = self.ouder_met(gekozen, |r| r.vulkleur.is_some()).is_some();
                let begin = self.pdok_vulkleur(gekozen).flatten();
                let begin = begin.unwrap_or(Vulkleur::Aci(253));
                self.zet(|regel| regel.vulkleur = waarde_bij(index, ouder, |_| begin));
            }
            (VULKLEURVELD, _, Some(DialogValue::CadColor(kleur))) => {
                let kleur = NlcsOpentoolPlugin::cadkleur_naar_vulkleur(kleur);
                self.zet(|regel| regel.vulkleur = kleur.map(Waarde::Eigen));
            }
            (DIKTE, _, Some(DialogValue::Choice { index, .. })) => {
                let ouder = self.ouder_met(gekozen, |r| r.dikte.is_some()).is_some();
                self.zet(|regel| {
                    regel.dikte = waarde_bij(index, ouder, |i| if i == 0 { -1 } else { 1 });
                });
            }
            (LIJNTYPE, _, Some(DialogValue::Choice { index, .. })) => {
                let ouder = self.ouder_met(gekozen, |r| r.lijntype.is_some()).is_some();
                let begin = match typen.waarden[0].as_str() {
                    "" => "CONTINUOUS",
                    naam => naam,
                };
                self.zet(|regel| {
                    regel.lijntype = waarde_bij(index, ouder, |_| begin.to_string());
                });
            }
            (SYMBOOL, _, Some(DialogValue::Choice { index, .. })) => {
                let Rij::Symbool(i) = gekozen else {
                    return DialogActionResponse::None;
                };
                let nlcs = self.nlcs_symbolen[i].1;
                let nieuw = index
                    .checked_sub(1)
                    .and_then(|i| self.vervangers(nlcs).get(i).map(|entry| entry.name.clone()));
                match nieuw {
                    Some(nieuw) => self.stijl.symbolen.insert(nlcs.to_string(), nieuw),
                    None => self.stijl.symbolen.remove(nlcs),
                };
            }
            (TERUG, ..) => match gekozen {
                Rij::Symbool(i) => {
                    self.stijl.symbolen.remove(self.nlcs_symbolen[i].1);
                }
                Rij::Namen => self.stijl.namen = Namen::default(),
                _ => self.zet(|regel| *regel = Regel::default()),
            },
            (ALLES_TERUG, ..) => self.stijl = self.beginstijl(),
            _ => return DialogActionResponse::None,
        }
        self.alles()
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(velden) = antwoord else {
            return CommandStep::Cancel;
        };
        let bedrijf = matches!(
            velden.get(BEWAREN),
            Some(DialogValue::Choice { index: 1, .. })
        );
        if let Some(DialogValue::Bool(tonen)) = velden.get(VLAKKEN) {
            self.vlakken.tonen = *tonen;
        }
        if self.wijst_aan || self.tekent_kanten {
            let verder = if self.wijst_aan {
                Aangewezen::StijlWijsAan
            } else {
                Aangewezen::StijlKanten
            };
            *self.keuze.lock().unwrap() = Some(verder(Box::new(Concept {
                stijl: std::mem::take(&mut self.stijl),
                oud: std::mem::take(&mut self.oud),
                bedrijf,
                vlakken: self.vlakken,
                gekozen: self.gekozen,
            })));
            return CommandStep::Done;
        }
        let opdracht = StijlOpdracht {
            stijl: std::mem::take(&mut self.stijl),
            oud: std::mem::take(&mut self.oud),
            bedrijf,
            vlakken: self.vlakken.wijziging(),
        };
        *self.keuze.lock().unwrap() = Some(Aangewezen::Stijl(Box::new(opdracht)));
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

impl NlcsOpentoolPlugin {
    pub(super) fn start_stijl(state: &mut PluginState, host: &mut dyn HostApi) {
        *state.wizard.aangewezen.lock().unwrap() = None;
        state.wizard.stijl_wacht = None;
        state.wizard.bgt_wacht = false;
        let mut dialoog = StijlDialoog::nieuw(
            Stijl::laad(),
            alle_symbolen(),
            state.wizard.bedrijf_beheer,
            Arc::clone(&state.wizard.aangewezen),
        );
        dialoog.vlakken = Vlakken::van(host);
        host.start_interactive(Box::new(dialoog));
    }

    /// "Wijs aan": het venster is dicht; laat een object aanklikken. Daarna, of
    /// na Esc, gaat het weer open met `open_stijl_weer`.
    pub(super) fn wijs_stijl_aan(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        concept: Concept,
    ) {
        state.wizard.stijl_wacht = Some(concept);
        let _ = host.set_selection(&[]);
        // Met `needs_object_pick` raakt een klik in een gevuld vlak niets.
        host.start_interactive(Box::new(SelectieKiezer {
            vraag: "NLCS stijl: klik een lijn, vlak of symbool. Esc gaat terug naar het venster"
                .to_string(),
            klaar: Box::new(|handles| Aangewezen::StijlObject(handles[0])),
            direct: true,
            gekozen: Vec::new(),
            keuze: Arc::clone(&state.wizard.aangewezen),
        }));
    }

    /// Tekent de kantopsluitingen. Het venster komt alleen terug als het niet lukt
    /// of als er nog iets te bewaren is; anders is het resultaat meteen te zien.
    pub(super) fn stijl_kanten(state: &mut PluginState, host: &mut dyn HostApi, concept: Concept) {
        let uitkomst = Self::teken_kantopsluitingen(state, host, &concept.oud);
        if let Ok(melding) = &uitkomst {
            Self::info(state, host, &format!("NLCS: {melding}"));
            if concept.stijl == concept.oud && concept.vlakken.wijziging().is_none() {
                return;
            }
        }
        state.wizard.stijl_wacht = Some(concept);
        let (Ok(melding) | Err(melding)) = uitkomst;
        Self::open_stijl_weer(state, host, None, Some(melding));
    }

    pub(super) fn open_stijl_weer(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        aangewezen: Option<Handle>,
        melding: Option<String>,
    ) {
        let Some(concept) = state.wizard.stijl_wacht.take() else {
            return;
        };
        let _ = host.set_selection(&[]);
        let mut dialoog = StijlDialoog::nieuw(
            concept.stijl,
            alle_symbolen(),
            state.wizard.bedrijf_beheer,
            Arc::clone(&state.wizard.aangewezen),
        );
        dialoog.oud = concept.oud;
        dialoog.melding = melding;
        dialoog.vlakken = concept.vlakken;
        dialoog.bedrijf = concept.bedrijf && dialoog.beheer;
        let mut rij = concept.gekozen;
        if let Some(entity) = aangewezen.and_then(|h| host.document().get_entity(h)) {
            match dialoog.rij_van(entity) {
                Ok(gevonden) => rij = gevonden,
                Err(melding) => dialoog.melding = Some(melding),
            }
        }
        dialoog.ga_naar(rij);
        // Een nieuw venster begint boven in de lijst en zonder plaatje van het
        // symbool; schuiven en bijwerken kan pas als het er staat.
        let mut values = dialoog.lijst();
        values.extend(dialoog.eigenschappen());
        if let Some(plek) = dialoog.rijen.iter().position(|r| *r == rij) {
            values.insert(format!("{LIJST}:scroll"), DialogValue::ScrollToRow(plek));
        }
        host.start_interactive(Box::new(dialoog));
        if let Some(sender) = host.plugin_request_sender() {
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(300));
                let _ = sender.request(ocs_plugin_api::ipc::protocol::PluginRequest::UpdatePanel {
                    panel_id: TITEL.to_string(),
                    values,
                });
            });
        }
    }

    pub(super) fn neem_stijl_over(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opdracht: &StijlOpdracht,
    ) {
        let StijlOpdracht {
            stijl,
            oud,
            bedrijf,
            vlakken,
        } = opdracht;
        let bewaard = if *bedrijf {
            Self::beheerde_map(state)
                .ok_or_else(|| "u kunt de bedrijfsmap niet wijzigen.".to_string())
                .and_then(|map| stijl.schrijf(&bedrijfspad(&map)))
                .map(|()| {
                    // Anders gaat de oude eigen stijl van de beheerder voor.
                    let _ = std::fs::remove_file(eigen_pad());
                    Self::werk_bedrijf_nu_bij(state, host);
                    "De stijl van de BGT is bewaard voor het hele bedrijf."
                })
        } else if *stijl == Stijl::standaard() {
            // Zonder eigen bestand volgt de gebruiker het bedrijf weer.
            let _ = std::fs::remove_file(eigen_pad());
            Ok("Uw stijl van de BGT is bewaard.")
        } else {
            stijl
                .schrijf(&eigen_pad())
                .map(|()| "Uw stijl van de BGT is bewaard.")
        };
        match bewaard {
            Ok(melding) => Self::info(state, host, melding),
            Err(e) => return Self::error(state, host, &format!("NLCS stijl: {e}")),
        }
        if *bedrijf {
            let alle = alle_symbolen();
            let zelf: Vec<&str> = stijl
                .symbolen
                .values()
                .filter(|naam| {
                    let zelfde = |e: &&SymbolEntry| e.name.eq_ignore_ascii_case(naam);
                    let mut er = alle.iter().filter(zelfde).peekable();
                    er.peek().is_some() && er.all(|e| e.eigen && !e.bedrijf)
                })
                .map(String::as_str)
                .collect();
            if !zelf.is_empty() {
                Self::error(
                    state,
                    host,
                    &format!(
                        "NLCS stijl: deze symbolen staan alleen op uw computer: {}. Zet ze ook in \
                         de bedrijfsmap, anders krijgen collega's het NLCS-symbool.",
                        zelf.join(", ")
                    ),
                );
            }
        }
        host.begin_undo_group("NLCS stijl van de BGT");
        let schaal_index = Self::ondergrond_schaal(state);
        Self::pas_opmaak_toe(state, host, stijl, oud, *vlakken, schaal_index);
        host.end_undo_group();
        Self::update_panel_preview(state, host);
    }

    /// Past de stijl toe op de ondergrond in de tekening. Alleen wat in `stijl`
    /// staat verandert; wat `oud` had veranderd en nu niet meer afwijkt, gaat
    /// terug naar de NLCS. De rest blijft zoals het is.
    pub(super) fn zet_stijl(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        stijl: &Stijl,
        oud: &Stijl,
        schaal_index: usize,
    ) {
        let gevuld = Self::toont_vlakken(host);
        let lagen: Vec<_> = host
            .document()
            .layers
            .iter()
            .filter_map(|laag| Some((laag.clone(), ondergrond::ondergrondlaag(&laag.name)?)))
            .filter(|(_, laag)| laag.object != bgt::STRAATNAAM)
            .collect();
        for (nu, laag) in lagen {
            let regel = stijl.regel(&laag.hoofdgroep, &laag.object);
            let vorige = oud.regel(&laag.hoofdgroep, &laag.object);
            if regel == Regel::default() && vorige == Regel::default() {
                continue;
            }
            let Some(basis) = basis(&laag).filter(|basis| !basis.vast) else {
                continue;
            };
            if laag.variant.as_deref() == Some("V") {
                let kleur = match (&regel.vulkleur, &vorige.vulkleur) {
                    (Some(Waarde::Eigen(kleur)), _) => Some(*kleur),
                    (_, Some(Waarde::Eigen(_))) => bgt::vlakkleur(&laag.hoofdgroep, &laag.object)
                        .map(|[r, g, b]| Vulkleur::Rgb(r, g, b)),
                    _ => None,
                };
                Self::wijzig_laag(
                    state,
                    host,
                    &nu,
                    LayerConfig {
                        color: kleur.map(Self::vulkleur_naar_lagkleur),
                        ..Default::default()
                    },
                );
                continue;
            }
            let kleur = match (&regel.kleur, &vorige.kleur) {
                (Some(Waarde::Eigen(kleur)), _) => Some(Self::vulkleur_naar_lagkleur(*kleur)),
                (_, Some(Waarde::Eigen(_))) => {
                    let kleur = Color::from_index(basis.kleur as i16);
                    Some(ondergrond::kleur_in_beeld(&laag, kleur, gevuld))
                }
                _ => None,
            };
            let dikte = match (&regel.dikte, &vorige.dikte) {
                (Some(Waarde::Eigen(stap)), _) => Some(met_stap(basis.nlcs_dikte, *stap)),
                (_, Some(Waarde::Eigen(_))) => Some(basis.dikte),
                _ => None,
            };
            let mut lijntype = match (&regel.lijntype, &vorige.lijntype) {
                (Some(Waarde::Eigen(naam)), _) => Some(naam.clone()),
                (_, Some(Waarde::Eigen(_))) => Some(basis.lijntype.clone()),
                _ => None,
            }
            .map(|naam| {
                if naam.is_empty() {
                    "Continuous".to_string()
                } else {
                    naam
                }
            })
            .filter(|naam| !naam.eq_ignore_ascii_case(&nu.line_type));
            if let Some(naam) = &lijntype {
                if !matches!(Self::ensure_linetype_loaded(host, naam), Ok(true)) {
                    let melding = format!("NLCS stijl: lijntype {naam} kon niet worden geladen.");
                    Self::error(state, host, &melding);
                    lijntype = None;
                }
            }
            let config = LayerConfig {
                color: kleur,
                lineweight: dikte
                    .map(|dikte| LineWeight::from_value((dikte * 100.0).round() as i16)),
                linetype: lijntype,
                ..Default::default()
            };
            Self::wijzig_laag(state, host, &nu, config);
        }
        Self::vervang_symbolen(state, host, stijl, oud, schaal_index);
    }

    /// Past een laag aan, als er iets aan verandert.
    fn wijzig_laag(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        nu: &acadrust::tables::Layer,
        nieuw: LayerConfig,
    ) {
        let config = LayerConfig {
            name: nu.name.clone(),
            color: nieuw.color.filter(|kleur| *kleur != nu.color),
            lineweight: nieuw.lineweight.filter(|dikte| *dikte != nu.line_weight),
            ..nieuw
        };
        if config.color.is_none() && config.lineweight.is_none() && config.linetype.is_none() {
            return;
        }
        if let Err(e) = host.table_operation(TableOperation::LayerModify { config }) {
            let naam = &nu.name;
            let melding = format!("NLCS stijl: laag '{naam}' kon niet worden aangepast: {e}.");
            Self::error(state, host, &melding);
        }
    }

    fn vervang_symbolen(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        stijl: &Stijl,
        oud: &Stijl,
        schaal_index: usize,
    ) {
        if stijl.symbolen.is_empty() && oud.symbolen.is_empty() {
            return;
        }
        let nlcs = bgt::symbolen();
        let inserts: Vec<(Insert, String)> = host
            .document()
            .entities()
            .filter_map(|e| match e {
                EntityType::Insert(blok) => Some(blok),
                _ => None,
            })
            .filter_map(|blok| {
                let laag = ondergrond::ondergrondlaag(&blok.common.layer)?;
                let naam = symboolstam(symboolnaam_van_blok(&blok.block_name));
                let nlcs = nlcs_symbool(&nlcs, oud, naam, &laag)?;
                let doel = stijl.symbolen.get(nlcs).map_or(nlcs, String::as_str);
                let doel = versie::symboolnaam(doel);
                (!doel.eq_ignore_ascii_case(naam)).then(|| (blok.clone(), doel.to_string()))
            })
            .collect();
        if inserts.is_empty() {
            return;
        }
        let units = Self::insert_units(state, host);
        let symbolen = alle_symbolen();
        let mut blokken = HashMap::new();
        let mut vervangen = Vec::new();
        let mut ontbreekt = BTreeSet::new();
        for (blok, doel) in inserts {
            let nieuw = blokken
                .entry(doel.clone())
                .or_insert_with(|| {
                    Self::ondergrondblok(host, &doel, &symbolen, units, schaal_index)
                })
                .clone();
            let Some((bloknaam, factor, attributen)) = nieuw else {
                ontbreekt.insert(doel);
                continue;
            };
            // Tussen twee symbolen met een vaste maat op papier blijft de schaal.
            let op_papier = |naam: &str| symboolnaam_van_blok(naam).to_uppercase().ends_with("-SO");
            let blok = if op_papier(&blok.block_name) && op_papier(&bloknaam) {
                blok
            } else {
                blok.with_uniform_scale(factor)
            };
            vervangen.push((
                blok.common.handle,
                Self::vervangend_blok(&blok, bloknaam, attributen),
            ));
        }
        let (_, mislukt) = Self::wissel_objecten(host, Vec::new(), vervangen);
        if !ontbreekt.is_empty() {
            let namen: Vec<String> = ontbreekt.into_iter().collect();
            Self::error(
                state,
                host,
                &format!(
                    "NLCS stijl: deze symbolen zijn er niet of zijn niet te gebruiken: {}. Het \
                     oude symbool is blijven staan.",
                    namen.join(", ")
                ),
            );
        }
        if mislukt > 0 {
            let melding = format!("NLCS stijl: {mislukt} symbolen konden niet worden vervangen.");
            Self::error(state, host, &melding);
        }
    }
}

#[cfg(test)]
pub(super) fn proefstijl(json: &str) -> Stijl {
    serde_json::from_str(json).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stuur(dialoog: &mut StijlDialoog, id: &str, action: &str, value: DialogValue) {
        dialoog.on_dialog_action(DialogEvent {
            control_id: id.to_string(),
            action: action.to_string(),
            value: Some(value),
            current_values: HashMap::new(),
        });
    }

    fn index(index: usize) -> DialogValue {
        DialogValue::Choice {
            index,
            text: String::new(),
        }
    }

    #[test]
    fn hooguit_een_stap() {
        assert_eq!(met_stap(0.18, -1), 0.13);
        assert_eq!(met_stap(0.18, 3), 0.25);
        assert_eq!((met_stap(0.13, -1), met_stap(1.0, 1)), (0.13, 1.0));
    }

    #[test]
    fn onderdeel_gaat_voor_groep_en_groep_voor_alles() {
        let mut dialoog = StijlDialoog::nieuw(Stijl::default(), Vec::new(), false, Arc::default());
        // Alles 1 stapje dunner.
        stuur(&mut dialoog, DIKTE, "change", index(1));
        let groep = dialoog
            .rijen
            .iter()
            .position(|rij| dialoog.naam(*rij) == "Bebouwing")
            .unwrap();
        stuur(&mut dialoog, LIJST, "toggle", index(groep));
        assert_eq!(dialoog.gekozen, Rij::Alles, "openklappen kiest niets");
        stuur(&mut dialoog, LIJST, "change", index(groep));
        stuur(&mut dialoog, KLEUR, "change", index(1));
        let rood = DialogValue::CadColor(CadColor::Index(1));
        stuur(&mut dialoog, KLEURVELD, "change", rood);
        // Het eerste onderdeel houdt de dikte van de NLCS: "Zoals ..." staat bovenaan.
        stuur(&mut dialoog, LIJST, "change", index(groep + 1));
        stuur(&mut dialoog, DIKTE, "change", index(1));

        let regel = dialoog.stijl.regel("OG", "BEBOUWING");
        assert_eq!(regel.kleur, Some(Waarde::Eigen(Vulkleur::Aci(1))));
        assert_eq!(regel.dikte, Some(Waarde::Nlcs));
        let loods = dialoog.stijl.regel("OG", "BEBOUWING_LOODS");
        assert_eq!(loods.dikte, Some(Waarde::Eigen(-1)));
        assert_eq!(dialoog.stijl.regel("VH", "ROOSTER").kleur, None);

        let json = serde_json::to_string(&dialoog.stijl).unwrap();
        assert_eq!(proefstijl(&json), dialoog.stijl);
        stuur(&mut dialoog, TERUG, "click", DialogValue::Bool(true));
        let dikte = dialoog.stijl.regel("OG", "BEBOUWING").dikte;
        assert_eq!(dikte, Some(Waarde::Eigen(-1)));
    }

    #[test]
    fn straatnamen_en_huisnummers() {
        // Een stijl van voor deze keuzes toont gewoon de namen.
        assert_eq!(proefstijl(r#"{"regels":{}}"#).namen, Namen::default());
        let mut dialoog = StijlDialoog::nieuw(Stijl::default(), Vec::new(), false, Arc::default());
        stuur(&mut dialoog, LIJST, "change", index(1));
        assert_eq!(dialoog.gekozen, Rij::Namen);
        stuur(
            &mut dialoog,
            HUISNUMMERS,
            "change",
            DialogValue::Bool(false),
        );
        // De kleur volgt de hoogte, tot de gebruiker er zelf een kiest.
        stuur(&mut dialoog, STRAATHOOGTE, "change", index(1));
        assert_eq!(dialoog.stijl.namen.straat_kleur, 7);
        let rood = DialogValue::CadColor(CadColor::Index(1));
        stuur(&mut dialoog, STRAATKLEUR, "change", rood);
        stuur(&mut dialoog, STRAATHOOGTE, "change", index(2));
        let namen = &dialoog.stijl.namen;
        assert_eq!((namen.huisnummers, namen.straat_kleur), (false, 1));
        assert_eq!(
            dialoog.rijtekst(Rij::Namen),
            "Straatnamen en huisnummers  (aangepast, geen huisnummers)"
        );
        stuur(&mut dialoog, TERUG, "click", DialogValue::Bool(true));
        assert_eq!(dialoog.stijl, Stijl::default());
    }

    #[test]
    fn zoeken_en_een_ander_symbool() {
        let mut dialoog =
            StijlDialoog::nieuw(Stijl::default(), alle_symbolen(), false, Arc::default());
        stuur(
            &mut dialoog,
            ZOEK,
            "change",
            DialogValue::Text("sgr-boom-so".into()),
        );
        let namen: Vec<String> = dialoog.rijen.iter().map(|r| dialoog.naam(*r)).collect();
        assert_eq!(namen, ["Symbolen", "Boom"]);
        stuur(&mut dialoog, LIJST, "change", index(1));
        let plek = dialoog
            .vervangers("SGR-BOOM-SO")
            .iter()
            .position(|e| e.name == "SGR-BOOM_14")
            .unwrap();
        stuur(&mut dialoog, SYMBOOL, "change", index(plek + 1));
        assert_eq!(dialoog.stijl.symbolen["SGR-BOOM-SO"], "SGR-BOOM_14");
        stuur(&mut dialoog, SYMBOOL, "change", index(0));
        assert_eq!(dialoog.stijl, Stijl::default());
    }

    #[test]
    fn aangewezen_object_geeft_zijn_rij() {
        let stijl = proefstijl(r#"{"symbolen":{"SGR-BOOM-SO":"SGR-BOOM_14"}}"#);
        let mut dialoog = StijlDialoog::nieuw(stijl, Vec::new(), false, Arc::default());
        let op_laag = |mut entity: EntityType, laag: &str| {
            entity.common_mut().layer = laag.to_string();
            entity
        };
        let lijn = |laag: &str| {
            let punt = |x| Vector3::new(x, 0.0, 0.0);
            op_laag(
                EntityType::Line(Line::from_points(punt(0.0), punt(1.0))),
                laag,
            )
        };
        let rij = dialoog.rij_van(&lijn("B-WE-OG-WEG_INRIT-V")).unwrap();
        dialoog.ga_naar(rij);
        assert_eq!(dialoog.sleutel(rij).as_deref(), Some("OG-WEG_INRIT"));
        assert!(dialoog.rijen.contains(&rij), "de groep staat open");
        assert_eq!(
            dialoog.rij_van(&lijn("B-WE-OG-WEG_STRAATNAAM-T35")),
            Ok(Rij::Namen)
        );
        for anders in ["0", "N-WE-OG-WEG_INRIT-V"] {
            assert!(dialoog.rij_van(&lijn(anders)).is_err(), "{anders}");
        }
        // Een vervangen symbool hoort bij het symbool van de NLCS.
        let blok = Insert::new("SGR-BOOM_14", Vector3::ZERO);
        let boom = op_laag(EntityType::Insert(blok), "B-WE-GR-BOOM-S");
        let rij = dialoog.rij_van(&boom).unwrap();
        dialoog.ga_naar(rij);
        assert_eq!(dialoog.naam(rij), "Boom");
        assert!(matches!(rij, Rij::Symbool(_)) && dialoog.rijen.contains(&rij));
    }
}
