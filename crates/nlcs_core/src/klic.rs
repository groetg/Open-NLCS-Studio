//! Van een KLIC-levering (IMKL, `GI_gebiedsinformatielevering_….xml`) naar NLCS:
//! welke kabel, leiding of tekst op welk NLCS-object komt.
//!
//! De kleuren zijn die van de "Handreiking visualisatie" 2.0 van het PMKL
//! (docs.geostandaarden.nl/kl, gelezen op 2026-12-30). Een officiële tabel van
//! KLIC naar NLCS bestaat niet; de keuzes staan in `docs/klic.md`.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

/// Een begrip dat de NLCS niet kent, als aanvulling op een bestaand object.
pub const LOZE_LEIDING: &str = "LOZE LEIDING";
pub const VOORZORG: &str = "EIS VOORZORGSMAATREGEL";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Thema {
    Data,
    GasLaag,
    GasHoog,
    Gevaarlijk,
    Landelijk,
    Hoogspanning,
    Middenspanning,
    Laagspanning,
    Chemie,
    RioolVrij,
    RioolDruk,
    Warmte,
    Water,
    Wees,
    Overig,
}

impl Thema {
    fn van(code: &str) -> Self {
        match code {
            "datatransport" => Self::Data,
            "gasLageDruk" => Self::GasLaag,
            "gasHogeDruk" => Self::GasHoog,
            "buisleidingGevaarlijkeInhoud" => Self::Gevaarlijk,
            "landelijkHoogspanningsnet" => Self::Landelijk,
            "hoogspanning" => Self::Hoogspanning,
            "middenspanning" => Self::Middenspanning,
            "laagspanning" => Self::Laagspanning,
            "petrochemie" => Self::Chemie,
            "rioolVrijverval" => Self::RioolVrij,
            "rioolOnderOverOfOnderdruk" => Self::RioolDruk,
            "warmte" => Self::Warmte,
            "water" => Self::Water,
            "wees" => Self::Wees,
            _ => Self::Overig,
        }
    }

    pub fn naam(self) -> &'static str {
        match self {
            Self::Data => "data",
            Self::GasLaag => "gas lage druk",
            Self::GasHoog => "gas hoge druk",
            Self::Gevaarlijk => "buisleiding gevaarlijke inhoud",
            Self::Landelijk => "landelijk hoogspanningsnet",
            Self::Hoogspanning => "hoogspanning",
            Self::Middenspanning => "middenspanning",
            Self::Laagspanning => "laagspanning",
            Self::Chemie => "(petro)chemie",
            Self::RioolVrij => "riool vrij verval",
            Self::RioolDruk => "riool onder druk",
            Self::Warmte => "warmte",
            Self::Water => "water",
            Self::Wees => "weesleiding",
            Self::Overig => "overig",
        }
    }

    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::Data => [0, 255, 0],
            Self::GasLaag => [255, 215, 80],
            Self::GasHoog => [255, 175, 60],
            Self::Gevaarlijk => [255, 127, 0],
            Self::Landelijk | Self::Hoogspanning => [255, 0, 0],
            Self::Middenspanning => [200, 0, 0],
            Self::Laagspanning => [150, 0, 0],
            Self::Chemie => [182, 74, 0],
            Self::RioolVrij => [186, 56, 168],
            Self::RioolDruk => [128, 0, 128],
            Self::Warmte => [0, 128, 128],
            Self::Water => [0, 0, 255],
            Self::Wees => [145, 138, 111],
            Self::Overig => [111, 92, 16],
        }
    }

    /// Het object van het net zelf.
    fn net(self) -> &'static str {
        match self {
            Self::Data => "DATA",
            Self::GasLaag => "GAS_LD",
            Self::GasHoog | Self::Gevaarlijk => "GAS_HD",
            Self::Landelijk => "ET_ZHS",
            Self::Hoogspanning => "ET_HS",
            Self::Middenspanning => "ET_MS",
            Self::Laagspanning => "ET_LS",
            Self::Chemie => "CHEMIE",
            Self::RioolVrij => "OVERIG",
            Self::RioolDruk => "PERSLEIDING",
            Self::Warmte => "WARMTENET",
            Self::Water => "WATER",
            Self::Wees => "WEESLEIDING",
            // De NLCS kent dit niet; `Plek::ouder` geeft de eigenschappen.
            Self::Overig => "OVERIG",
        }
    }

    /// Het object waar hulpstukken en mantelbuizen onder vallen.
    fn stam(self) -> &'static str {
        match self {
            Self::GasLaag | Self::GasHoog | Self::Gevaarlijk => "GAS",
            _ => self.net(),
        }
    }

    fn elektra(self) -> bool {
        matches!(
            self,
            Self::Landelijk | Self::Hoogspanning | Self::Middenspanning | Self::Laagspanning
        )
    }

    fn riool(self) -> bool {
        matches!(self, Self::RioolVrij | Self::RioolDruk)
    }
}

/// Op welke laag iets komt.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Plek {
    pub hoofdgroep: &'static str,
    pub object: String,
    /// Staat `object` niet in de NLCS, dan het object dat er wel in staat en
    /// waarvan het de eigenschappen krijgt.
    pub ouder: Option<String>,
}

impl Plek {
    fn nlcs(hoofdgroep: &'static str, object: impl Into<String>) -> Self {
        Self {
            hoofdgroep,
            object: object.into(),
            ouder: None,
        }
    }

    fn erbij(self, naam: &str) -> Self {
        Self {
            hoofdgroep: self.hoofdgroep,
            object: format!("{}_{naam}", self.object),
            ouder: Some(self.ouder.unwrap_or(self.object)),
        }
    }
}

/// Het net zelf, zonder onderdeel.
fn plek_van(thema: Thema) -> Plek {
    match thema {
        Thema::Overig => Plek {
            hoofdgroep: "KL",
            object: "OVERIG".to_string(),
            ouder: Some("TRACE".to_string()),
        },
        _ if thema.riool() => Plek::nlcs("RI", thema.net()),
        _ => Plek::nlcs("KL", thema.net()),
    }
}

pub type Punt = [f64; 2];

#[derive(Debug, Clone, PartialEq)]
pub enum Vorm {
    Lijn(Vec<Punt>),
    /// Buitenrand, en daarna de gaten.
    Vlak(Vec<Vec<Punt>>),
    /// Vlak waar een eis voorzorgsmaatregel geldt.
    Voorzorg(Vec<Vec<Punt>>),
    /// Zonder symbool een klein rondje. De hoek linksom in radialen.
    Punt {
        symbool: Option<&'static str>,
        punt: Punt,
        hoek: f64,
    },
    Tekst {
        tekst: String,
        punt: Punt,
        hoek: f64,
        /// 0 is links of onder, 0,5 het midden, 1 rechts of boven.
        anker: [f64; 2],
    },
    /// De punt van de pijl op `punt`, wijzend in de richting `hoek`.
    Pijl {
        punt: Punt,
        hoek: f64,
    },
}

/// Waar een onderdeel bij hoort: elk op een eigen laag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rol {
    Net,
    Maatvoering,
    Tekst,
    Voorzorg,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Onderdeel {
    /// Index in `Levering::beheerders`; `None` voor het gebied van de melding.
    pub beheerder: Option<usize>,
    pub thema: Thema,
    pub plek: Plek,
    pub rol: Rol,
    pub vorm: Vorm,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Beheerder {
    pub code: String,
    pub naam: String,
    /// Netten met een eis voorzorgsmaatregel.
    pub voorzorg: Vec<Thema>,
    /// De bestanden met die eis, zoals `bronnen/KL1021/….pdf`.
    pub bestanden: Vec<String>,
    /// Kabels en leidingen in de levering.
    pub leidingen: usize,
    pub buiten_gebruik: usize,
    pub wees: usize,
}

impl Beheerder {
    /// De naam zoals hij in een laagnaam mag: zonder tekens die daar iets
    /// anders betekenen, en zonder het adres dat sommigen erachter zetten.
    pub fn laagdeel(&self) -> String {
        let naam = self.naam.to_uppercase();
        let naam = naam.split(" PAC ").next().unwrap_or_default();
        let schoon: String = naam
            .chars()
            .filter(|c| *c != '.')
            .map(|c| if c.is_alphanumeric() { c } else { ' ' })
            .collect();
        schoon.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

#[derive(Debug, Clone, Default)]
pub struct Levering {
    pub meldnummer: String,
    pub datum: String,
    pub compleet: bool,
    pub beheerders: Vec<Beheerder>,
    pub onderdelen: Vec<Onderdeel>,
    /// Profielschetsen en andere pdf's bij een plek in de tekening.
    pub detailbestanden: usize,
    /// Topografie van een netbeheerder; die tekenen we niet.
    pub eigen_topografie: usize,
    /// Kabels en leidingen waarvan de levering geen ligging geeft.
    pub zonder_ligging: usize,
}

// ---------------------------------------------------------------------------
// XML

/// Een object uit de levering: de naam, en van elk element de tekst of de
/// verwijzing, op volgorde.
struct Kenmerk<'a> {
    soort: &'a str,
    id: Cow<'a, str>,
    velden: Vec<(&'a str, Cow<'a, str>)>,
    /// Drie getallen per punt in plaats van twee.
    met_hoogte: bool,
}

impl Kenmerk<'_> {
    fn alle<'s>(&'s self, naam: &'static str) -> impl Iterator<Item = &'s str> {
        self.velden
            .iter()
            .filter(move |(veld, _)| *veld == naam)
            .map(|(_, waarde)| waarde.as_ref())
    }

    fn veld(&self, naam: &'static str) -> &str {
        self.alle(naam).find(|w| !w.is_empty()).unwrap_or_default()
    }

    /// De laatste waarde van een codelijst: het stuk achter de laatste streep.
    fn code(&self, naam: &'static str) -> &str {
        self.veld(naam).rsplit('/').next().unwrap_or_default()
    }

    fn getal(&self, naam: &'static str) -> Option<f64> {
        self.veld(naam).parse().ok()
    }

    /// KLIC draait met de klok mee, een tekening ertegenin.
    fn hoek(&self, naam: &'static str) -> f64 {
        -self.getal(naam).unwrap_or(0.0).to_radians()
    }

    fn punten(&self, tekst: &str) -> Vec<Punt> {
        let getallen: Vec<f64> = tekst
            .split_whitespace()
            .filter_map(|g| g.parse().ok())
            .collect();
        getallen
            .chunks_exact(if self.met_hoogte { 3 } else { 2 })
            .map(|p| [p[0], p[1]])
            .collect()
    }

    fn punt(&self) -> Option<Punt> {
        self.punten(self.veld("pos")).first().copied()
    }

    fn lijnen(&self) -> Vec<Vec<Punt>> {
        aaneen(
            self.alle("posList")
                .map(|tekst| self.punten(tekst))
                .filter(|lijn| lijn.len() > 1)
                .collect(),
        )
    }

    fn vlakken(&self) -> Vec<Vec<Vec<Punt>>> {
        let mut vlakken: Vec<Vec<Vec<Punt>>> = Vec::new();
        for (veld, waarde) in &self.velden {
            match *veld {
                "Polygon" => vlakken.push(Vec::new()),
                "posList" => {
                    let ring = self.punten(waarde);
                    if let Some(vlak) = vlakken.last_mut().filter(|_| ring.len() > 2) {
                        vlak.push(ring);
                    }
                }
                _ => {}
            }
        }
        vlakken.retain(|vlak| !vlak.is_empty());
        vlakken
    }
}

/// Rijgt lijnen aaneen die op elkaar aansluiten.
fn aaneen(lijnen: Vec<Vec<Punt>>) -> Vec<Vec<Punt>> {
    let zelfde = |a: Option<&Punt>, b: Option<&Punt>| match (a, b) {
        (Some(a), Some(b)) => (a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3,
        _ => false,
    };
    let mut uit: Vec<Vec<Punt>> = Vec::new();
    for mut lijn in lijnen {
        if let Some(vorige) = uit.last_mut() {
            if zelfde(vorige.last(), lijn.last()) {
                lijn.reverse();
            }
            if zelfde(vorige.last(), lijn.first()) {
                vorige.extend(lijn.into_iter().skip(1));
                continue;
            }
        }
        uit.push(lijn);
    }
    uit
}

fn zonder_voorvoegsel(naam: &str) -> &str {
    naam.rsplit(':').next().unwrap_or(naam)
}

fn zonder_codes(tekst: &str) -> Cow<'_, str> {
    if !tekst.contains('&') {
        return Cow::Borrowed(tekst);
    }
    let mut uit = String::with_capacity(tekst.len());
    let mut rest = tekst;
    while let Some(plek) = rest.find('&') {
        uit.push_str(&rest[..plek]);
        rest = &rest[plek..];
        let teken = rest.find(';').filter(|eind| *eind < 12).and_then(|eind| {
            let teken = match &rest[1..eind] {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                code => {
                    let code = code.strip_prefix('#')?;
                    let getal = match code.strip_prefix('x') {
                        Some(hex) => u32::from_str_radix(hex, 16),
                        None => code.parse(),
                    };
                    char::from_u32(getal.ok()?)?
                }
            };
            Some((teken, eind))
        });
        match teken {
            Some((teken, eind)) => {
                uit.push(teken);
                rest = &rest[eind + 1..];
            }
            None => {
                uit.push('&');
                rest = &rest[1..];
            }
        }
    }
    uit.push_str(rest);
    Cow::Owned(uit)
}

/// Naam en waarde van elk kenmerk in een begintag.
fn kenmerken(tag: &str) -> impl Iterator<Item = (&str, &str)> {
    let mut rest = tag;
    std::iter::from_fn(move || {
        let is = rest.find('=')?;
        let naam = rest[..is].trim();
        let na = rest[is + 1..].trim_start();
        let teken = na.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let eind = na[1..].find(teken)? + 1;
        rest = &na[eind + 1..];
        Some((zonder_voorvoegsel(naam), &na[1..eind]))
    })
}

/// Leest elk object uit de verzameling. Een object staat in een `member` van de
/// `FeatureCollection`, dus op diepte 3.
fn lees_kenmerken(xml: &str) -> Result<Vec<Kenmerk<'_>>, String> {
    const DIEPTE: usize = 3;
    let stuk = || "het bestand is niet compleet.".to_string();
    let mut uit = Vec::new();
    let mut nu: Option<Kenmerk> = None;
    let mut diepte = 0;
    let mut rest = xml;
    while let Some(begin) = rest.find('<') {
        let tekst = rest[..begin].trim();
        if let Some((_, waarde)) = nu.as_mut().and_then(|k| k.velden.last_mut()) {
            if waarde.is_empty() && !tekst.is_empty() {
                *waarde = zonder_codes(tekst);
            }
        }
        rest = &rest[begin..];
        let over = [("<!--", "-->"), ("<?", "?>"), ("<![CDATA[", "]]>")]
            .into_iter()
            .find(|(voor, _)| rest.starts_with(voor));
        if let Some((voor, na)) = over {
            let eind = rest.find(na).ok_or_else(stuk)?;
            if voor == "<![CDATA[" {
                if let Some((_, waarde)) = nu.as_mut().and_then(|k| k.velden.last_mut()) {
                    if waarde.is_empty() {
                        *waarde = Cow::Borrowed(rest[voor.len()..eind].trim());
                    }
                }
            }
            rest = &rest[eind + na.len()..];
            continue;
        }
        let eind = rest.find('>').ok_or_else(stuk)?;
        let tag = &rest[1..eind];
        rest = &rest[eind + 1..];
        if tag.starts_with('/') {
            if diepte == DIEPTE {
                uit.extend(nu.take());
            }
            diepte = diepte.checked_sub(1).ok_or_else(stuk)?;
            continue;
        }
        if tag.starts_with('!') {
            continue;
        }
        let leeg = tag.ends_with('/');
        let tag = tag.trim_end_matches('/');
        let (naam, inhoud) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
        let naam = zonder_voorvoegsel(naam);
        diepte += 1;
        if diepte == DIEPTE {
            let id = kenmerken(inhoud).find(|(naam, _)| *naam == "id");
            nu = Some(Kenmerk {
                soort: naam,
                id: id.map_or(Cow::Borrowed(""), |(_, id)| zonder_codes(id)),
                velden: Vec::new(),
                met_hoogte: false,
            });
        } else if let Some(k) = nu.as_mut() {
            let mut waarde = Cow::Borrowed("");
            for (kenmerk, inhoud) in kenmerken(inhoud) {
                match kenmerk {
                    "href" => waarde = zonder_codes(inhoud.trim_start_matches('#')),
                    "srsDimension" => k.met_hoogte |= inhoud.trim() == "3",
                    _ => {}
                }
            }
            k.velden.push((naam, waarde));
        }
        if leeg {
            if diepte == DIEPTE {
                uit.extend(nu.take());
            }
            diepte -= 1;
        }
    }
    if diepte != 0 {
        return Err(stuk());
    }
    Ok(uit)
}

// ---------------------------------------------------------------------------
// Van IMKL naar NLCS

fn materiaal(k: &Kenmerk) -> Option<&'static str> {
    match k.code("buismateriaalType") {
        "PVC" | "SPVC" | "HPVC" => Some("PVC"),
        "PE" | "polyetheen" | "HPE" | "LPE" => Some("PE"),
        "concrete" | "beton" => Some("BETON"),
        "gres" | "vitrifiedClay" => Some("GRES"),
        _ => None,
    }
}

/// Het net van een rioolleiding: gemengd, vuilwater of hemelwater.
fn stelsel(k: &Kenmerk, thema: Thema) -> &'static str {
    match (thema, k.code("sewerWaterType")) {
        (Thema::RioolDruk, _) => "PERSLEIDING",
        (_, "combined") => "GWA",
        (_, "sanitary") => "DWA",
        (_, "storm") => "HWA",
        _ => "OVERIG",
    }
}

fn plek_van_leiding(k: &Kenmerk, thema: Thema) -> Plek {
    let buiten_gebruik = k.code("currentStatus") == "disused";
    let net = plek_van(thema);
    if thema.riool() && k.soort != "Mantelbuis" {
        let stelsel = stelsel(k, thema);
        if buiten_gebruik {
            return Plek::nlcs("RI", format!("{stelsel}_LOZELEIDING"));
        }
        if stelsel == "PERSLEIDING" {
            return net;
        }
        let materiaal = materiaal(k).map_or(String::new(), |m| format!("_{m}"));
        return Plek::nlcs("RI", format!("{stelsel}_RIOOLLEIDING{materiaal}"));
    }
    if thema == Thema::Wees {
        return net;
    }
    if buiten_gebruik && !thema.riool() {
        return match thema {
            Thema::Data => Plek::nlcs("KL", format!("DATA_{LOZE_LEIDING}")),
            _ if thema.elektra() => Plek::nlcs("KL", format!("ET_{LOZE_LEIDING}")),
            _ => net.erbij(LOZE_LEIDING),
        };
    }
    match k.soort {
        "Mantelbuis" if thema == Thema::Overig => Plek::nlcs("KL", "MANTELBUIS"),
        "Mantelbuis" => Plek::nlcs(net.hoofdgroep, format!("{}_MANTELBUIS", thema.stam())),
        "Kabelbed" if thema == Thema::Data => Plek::nlcs("KL", "DATA_KABELBUNDEL"),
        "Kabelbed" if thema == Thema::Laagspanning => Plek::nlcs("KL", "ET_LS_KABELBUNDEL"),
        "Duct" if thema == Thema::Data => Plek::nlcs("KL", "DATA_KABELKOKER"),
        "Telecommunicatiekabel" if thema == Thema::Data => {
            match k.code("telecommunicationsCableMaterialType") {
                "opticalFiber" => Plek::nlcs("KL", "DATA_GLASVEZEL"),
                "coaxial" => Plek::nlcs("KL", "DATA_CAI"),
                _ => net,
            }
        }
        "OlieGasChemicalienPijpleiding"
            if matches!(thema, Thema::Gevaarlijk | Thema::Chemie | Thema::Overig) =>
        {
            match k.code("oilGasChemicalsProductType") {
                "naturalGas" | "biogas" => Plek::nlcs("KL", "GAS_HD"),
                "crude" | "refinedProducts" | "gasoline" | "diesel" | "kerosene" | "jetFuel" => {
                    Plek::nlcs("KL", "OLIE")
                }
                "" | "empty" | "unknown" => net,
                _ => Plek::nlcs("KL", "CHEMIE"),
            }
        }
        _ => net,
    }
}

/// Het object en het symbool van een hulpstuk, put, kast, mast of station.
fn plek_van_punt(k: &Kenmerk, thema: Thema) -> (Plek, Option<&'static str>) {
    let kl = |object: &str| Plek::nlcs("KL", object);
    let stam = thema.stam();
    let soort = match k.soort {
        "Appurtenance" => k.code("appurtenanceType"),
        soort => soort,
    };
    if thema.riool() {
        let ri = |object: String, symbool| (Plek::nlcs("RI", object), symbool);
        return match soort {
            "kolk" => ri("HWA_KOLK".to_string(), Some("SRI-KOLK-SO")),
            "Mangat" | "manhole" => ri(format!("{stam}_RIOOLPUT"), Some("SRI-PUT_INSPECTIE-SO")),
            "Kast" if thema == Thema::RioolDruk => {
                ri("PERSLEIDING_GEMAAL_BESTURINGSKAST".to_string(), None)
            }
            "TechnischGebouw" if thema == Thema::RioolDruk => {
                ri("PERSLEIDING_GEMAAL".to_string(), None)
            }
            _ if thema == Thema::RioolDruk => ri("PERSLEIDING_HULPSTUK".to_string(), None),
            // Een gemeente levert ook putten en inlaten als "overig".
            _ => ri("OVERIG".to_string(), None),
        };
    }
    if thema.elektra() {
        let hulp = |deel: &str, symbool| (kl(&format!("{stam}_HULPSTUK{deel}")), Some(symbool));
        return match soort {
            "mof" => hulp("_MOF", "SKL-ET_HULP_MOF-SO"),
            "deliveryPoint" | "puntVanLevering" => {
                hulp("_AANSLUITPUNT", "SKL-ET_HULP_AANSLUITPUNT-SO")
            }
            "aarding" => (kl("ET_AARDING"), Some("SKL-ET_AARDING-SO")),
            "streetLight" => (kl("ET_LS"), Some("SKL-ET_LS_MAST-SO")),
            "Mast" | "Toren" if thema == Thema::Laagspanning => {
                (kl("ET_LS"), Some("SKL-ET_LS_MAST-SO"))
            }
            "Mast" | "Toren" => (kl("ET_HS_HOOGSPANNINGSMAST"), Some("SKL-ET_HS_MAST-SO")),
            "Kast" => (kl("ET"), Some("SKL-ET_TERREINKAST-SO")),
            "TechnischGebouw" if thema == Thema::Laagspanning => {
                (kl("ET_MS_TRANSFORMATORSTATION"), None)
            }
            "TechnischGebouw" => (kl(&format!("{stam}_TRANSFORMATORSTATION")), None),
            _ => (kl(&format!("{stam}_HULPSTUK")), None),
        };
    }
    if thema == Thema::Data {
        return match soort {
            "mof" => (kl("DATA_HULPSTUK_MOF"), Some("SKL-DATA_HULP_MOF-SO")),
            "deliveryPoint" | "puntVanLevering" => (kl("DATA_HULPSTUK_AANSLUITPUNT"), None),
            "handhole" | "Mangat" => (
                kl("DATA_KAST"),
                Some("SKL-DATA_GLASVEZEL_KABELPUT_RECHTHOEKIG-SO"),
            ),
            "Kast" => (kl("DATA_KAST"), Some("SKL-DATA_TERREINKAST-SO")),
            "Mast" | "Toren" => (kl("DATA_ZENDMAST"), Some("SKL-DATA_ZENDMAST-SO")),
            "TechnischGebouw" => (kl("DATA_KAST"), None),
            _ => (kl("DATA_HULPSTUK"), None),
        };
    }
    if matches!(thema, Thema::Wees | Thema::Overig) {
        return (plek_van(thema), None);
    }
    let gas = stam == "GAS";
    let water = thema == Thema::Water;
    let hulpstuk = kl(&format!("{stam}_HULPSTUK"));
    match soort {
        "fireHydrant" if water => (
            kl("WATER_BRANDLEIDING_BRANDHYDRANT"),
            Some("SKL-WATER_BRANDHYDRANT-SO"),
        ),
        "Kast" if gas => (kl("GAS_TERREINKAST"), Some("SKL-GAS_TERREINKAST-SO")),
        "TechnischGebouw" if gas => (kl("GAS_STATION"), None),
        "Mangat" if gas => (kl("GAS_PUT"), Some("SKL-GAS_PUT-SO")),
        "Mangat" if water => (kl("WATER_PUT"), Some("SKL-WATERLEIDINGPUT-SO")),
        "afsluiter" if gas || water => (
            kl(&format!("{stam}_HULPSTUK_AFSLUITER")),
            Some("SKL-WTB_HULP_AFSLUITER-SO"),
        ),
        "deliveryPoint" | "puntVanLevering" if gas || water => (
            kl(&format!("{stam}_HULPSTUK_AANSLUITPUNT")),
            Some("SKL-WTB_HULP_AANSLUITPUNT-SO"),
        ),
        "eindkap" if gas || water => (hulpstuk, Some("SKL-WTB_HULP_EINDKAP-SO")),
        "diameterovergang" if gas || water => (hulpstuk, Some("SKL-WTB_HULP_VERLOOPSTUK-SO")),
        "materiaalovergang" if gas || water => (hulpstuk, Some("SKL-WTB_HULP_MATERIAAL-SO")),
        _ if thema == Thema::Warmte => (kl("WARMTENET_COMPONENT"), None),
        _ => (hulpstuk, None),
    }
}

/// `nl.imkl-KL1040.UNET_…` hoort bij `KL1040`.
fn code_van(id: &str) -> &str {
    let na = id.strip_prefix("nl.imkl-").unwrap_or(id);
    na.split(['.', '_']).next().unwrap_or(na)
}

const LEIDINGEN: [&str; 10] = [
    "Elektriciteitskabel",
    "Telecommunicatiekabel",
    "OlieGasChemicalienPijpleiding",
    "Rioolleiding",
    "Waterleiding",
    "ThermischePijpleiding",
    "Mantelbuis",
    "Kabelbed",
    "Duct",
    "Overig",
];

/// Leest een `GI_gebiedsinformatielevering`.
pub fn lees(xml: &str) -> Result<Levering, String> {
    let kenmerken = lees_kenmerken(xml)?;
    if !kenmerken
        .iter()
        .any(|k| k.soort == "GebiedsinformatieLevering")
    {
        return Err("dit is geen gebiedsinformatie van een KLIC-melding.".to_string());
    }
    let op_id: HashMap<&str, usize> = kenmerken
        .iter()
        .enumerate()
        .map(|(i, k)| (k.id.as_ref(), i))
        .collect();
    let zoek = |id: &str| op_id.get(id).map(|i| &kenmerken[*i]);

    let mut levering = Levering::default();
    let mut codes: BTreeMap<String, usize> = BTreeMap::new();
    for k in kenmerken.iter().filter(|k| k.soort == "Beheerder") {
        let code = match k.veld("bronhoudercode") {
            "" => code_van(&k.id),
            code => code,
        };
        codes.insert(code.to_string(), levering.beheerders.len());
        levering.beheerders.push(Beheerder {
            code: code.to_string(),
            naam: k.veld("naam").to_string(),
            ..Beheerder::default()
        });
    }
    for k in &kenmerken {
        let mut beheerder = |levering: &mut Levering| {
            let code = code_van(&k.id);
            *codes.entry(code.to_string()).or_insert_with(|| {
                levering.beheerders.push(Beheerder {
                    code: code.to_string(),
                    naam: code.to_string(),
                    ..Beheerder::default()
                });
                levering.beheerders.len() - 1
            })
        };
        let thema = || {
            let net = zoek(k.veld("inNetwork"));
            Thema::van(net.map_or("", |net| net.code("thema")))
        };
        match k.soort {
            "GebiedsinformatieLevering" => {
                levering.compleet = k.veld("indicatieLeveringCompleet") != "false";
                let datum = k.veld("datumLeveringSamengesteld");
                levering.datum = datum.get(..10).unwrap_or(datum).to_string();
            }
            "GebiedsinformatieAanvraag" => {
                levering.meldnummer = k.veld("klicMeldnummer").to_string();
            }
            "Graafpolygoon" | "Informatiepolygoon" | "Orientatiepolygoon" => {
                for vlak in k.vlakken() {
                    levering.onderdelen.push(Onderdeel {
                        beheerder: None,
                        thema: Thema::Overig,
                        plek: Plek::nlcs(
                            // ZZ zelf is geen hoofdgroep om op te tekenen (§5.1.3f).
                            "KL",
                            match k.soort {
                                "Graafpolygoon" => "GRENS_WERK",
                                _ => "GRENS_ONDERZOEK",
                            },
                        ),
                        rol: Rol::Net,
                        vorm: Vorm::Vlak(vlak),
                    });
                }
            }
            "ExtraDetailinfo" => levering.detailbestanden += 1,
            "EigenTopografie" => levering.eigen_topografie += 1,
            "EisVoorzorgsmaatregelBijlage" => {
                let beheerder = beheerder(&mut levering);
                let beheerder = &mut levering.beheerders[beheerder];
                let bestand = k.veld("bestandLocatie").to_string();
                if !bestand.is_empty() && !beheerder.bestanden.contains(&bestand) {
                    beheerder.bestanden.push(bestand);
                }
            }
            "AanduidingEisVoorzorgsmaatregel" => {
                let (thema, i) = (thema(), beheerder(&mut levering));
                let eisen = &mut levering.beheerders[i].voorzorg;
                if !eisen.contains(&thema) {
                    eisen.push(thema);
                }
                for vlak in k.vlakken() {
                    levering.onderdelen.push(Onderdeel {
                        beheerder: Some(i),
                        thema,
                        plek: plek_van(thema).erbij(VOORZORG),
                        rol: Rol::Voorzorg,
                        vorm: Vorm::Voorzorg(vlak),
                    });
                }
            }
            soort if LEIDINGEN.contains(&soort) => {
                let (thema, i) = (thema(), beheerder(&mut levering));
                let plek = plek_van_leiding(k, thema);
                let lijnen: Vec<_> = k
                    .alle("link")
                    .filter_map(zoek)
                    .flat_map(Kenmerk::lijnen)
                    .collect();
                let beheerder = &mut levering.beheerders[i];
                beheerder.leidingen += 1;
                let buiten_gebruik = k.code("currentStatus") == "disused";
                if thema == Thema::Wees {
                    beheerder.wees += 1;
                } else if buiten_gebruik {
                    beheerder.buiten_gebruik += 1;
                }
                if lijnen.is_empty() {
                    levering.zonder_ligging += 1;
                    continue;
                }
                let bijschrift = match (thema, buiten_gebruik) {
                    (Thema::Wees, _) => Some("WEESLEIDING"),
                    (_, true) => Some("BUITEN GEBRUIK"),
                    _ => None,
                };
                let mut erbij = |plek: Plek, rol, vorm| {
                    levering.onderdelen.push(Onderdeel {
                        beheerder: Some(i),
                        thema,
                        plek,
                        rol,
                        vorm,
                    });
                };
                for lijn in aaneen(lijnen) {
                    if let Some((punt, hoek)) = bijschrift.and_then(|_| halverwege(&lijn)) {
                        let vorm = Vorm::Tekst {
                            tekst: bijschrift.unwrap_or_default().to_string(),
                            punt,
                            hoek,
                            anker: [0.5, 0.0],
                        };
                        erbij(plek.clone(), Rol::Tekst, vorm);
                    }
                    erbij(plek.clone(), Rol::Net, Vorm::Lijn(lijn));
                }
                for vlak in k
                    .alle("extraGeometrie")
                    .filter_map(zoek)
                    .flat_map(Kenmerk::vlakken)
                {
                    erbij(plek.clone(), Rol::Net, Vorm::Vlak(vlak));
                }
            }
            "Appurtenance" | "Kast" | "Mangat" | "Mast" | "Toren" | "TechnischGebouw" => {
                let (thema, i) = (thema(), beheerder(&mut levering));
                let (plek, symbool) = plek_van_punt(k, thema);
                let punt = k.punt();
                let vlakken: Vec<_> = k
                    .alle("extraGeometrie")
                    .filter_map(zoek)
                    .flat_map(Kenmerk::vlakken)
                    .collect();
                let mut erbij = |rol, vorm| {
                    levering.onderdelen.push(Onderdeel {
                        beheerder: Some(i),
                        thema,
                        plek: plek.clone(),
                        rol,
                        vorm,
                    });
                };
                if let (Some(punt), "TechnischGebouw") = (punt, k.soort) {
                    let label = k.veld("label").trim();
                    if !label.is_empty() {
                        let vorm = Vorm::Tekst {
                            tekst: label.to_string(),
                            punt,
                            hoek: 0.0,
                            anker: [0.5, 0.5],
                        };
                        erbij(Rol::Tekst, vorm);
                    }
                }
                if vlakken.is_empty() {
                    if let Some(punt) = punt {
                        let hoek = k.hoek("rotatiehoekSymbool");
                        erbij(
                            Rol::Net,
                            Vorm::Punt {
                                symbool,
                                punt,
                                hoek,
                            },
                        );
                    }
                }
                for vlak in vlakken {
                    erbij(Rol::Net, Vorm::Vlak(vlak));
                }
            }
            "Maatvoering" | "Annotatie" | "DiepteTovMaaiveld" | "DiepteNAP" => {
                let (thema, i) = (thema(), beheerder(&mut levering));
                let rol = if k.soort == "Annotatie" {
                    Rol::Tekst
                } else {
                    Rol::Maatvoering
                };
                let mut erbij = |vorm| {
                    levering.onderdelen.push(Onderdeel {
                        beheerder: Some(i),
                        thema,
                        plek: plek_van(thema),
                        rol,
                        vorm,
                    });
                };
                let lijnen = k.lijnen();
                if let Some(punt) = k.punt() {
                    let hoek = k.hoek("rotatiehoek");
                    let diepte = k.getal("dieptePeil").map(|m| format!("{m:.2}"));
                    if k.code("maatvoeringsType") == "maatvoeringspijlpunt" {
                        erbij(Vorm::Pijl { punt, hoek });
                    } else {
                        let tekst = match (k.soort, diepte) {
                            ("DiepteTovMaaiveld", Some(m)) => format!("{m} m onder maaiveld"),
                            ("DiepteNAP", Some(m)) => format!("{m} m t.o.v. N.A.P."),
                            _ => k.veld("label").to_string(),
                        };
                        let anker = |naam: &'static str| k.code(naam).parse().unwrap_or(0.0);
                        if !tekst.trim().is_empty() {
                            erbij(Vorm::Tekst {
                                tekst,
                                punt,
                                hoek: match k.soort {
                                    "Maatvoering" | "Annotatie" => hoek,
                                    _ => k.hoek("rotatiehoekSymbool"),
                                },
                                anker: [
                                    anker("aangrijpingHorizontaal"),
                                    anker("aangrijpingVerticaal"),
                                ],
                            });
                        }
                    }
                }
                let pijl = k.code("annotatieType").starts_with("annotatiepijl");
                let beide = k.code("annotatieType") == "annotatiepijlDubbelgericht";
                for lijn in lijnen {
                    let richting =
                        |van: Punt, naar: Punt| (naar[1] - van[1]).atan2(naar[0] - van[0]);
                    let n = lijn.len();
                    if pijl {
                        let hoek = richting(lijn[n - 2], lijn[n - 1]);
                        erbij(Vorm::Pijl {
                            punt: lijn[n - 1],
                            hoek,
                        });
                    }
                    if beide {
                        let hoek = richting(lijn[1], lijn[0]);
                        erbij(Vorm::Pijl {
                            punt: lijn[0],
                            hoek,
                        });
                    }
                    erbij(Vorm::Lijn(lijn));
                }
            }
            _ => {}
        }
    }
    Ok(levering)
}

/// Het punt halverwege een lijn, met een leesbare richting. `None` op een
/// korte lijn: daar past geen tekst bij.
fn halverwege(lijn: &[Punt]) -> Option<(Punt, f64)> {
    const KORTSTE: f64 = 5.0;
    let lengte = |a: &Punt, b: &Punt| (b[0] - a[0]).hypot(b[1] - a[1]);
    let totaal: f64 = lijn.windows(2).map(|s| lengte(&s[0], &s[1])).sum();
    if totaal < KORTSTE {
        return None;
    }
    let mut over = totaal / 2.0;
    for stuk in lijn.windows(2) {
        let (a, b) = (stuk[0], stuk[1]);
        let l = lengte(&a, &b);
        if l > 0.0 && l >= over {
            let deel = over / l;
            let mut hoek = (b[1] - a[1]).atan2(b[0] - a[0]);
            if hoek > std::f64::consts::FRAC_PI_2 + 1e-6 {
                hoek -= std::f64::consts::PI;
            } else if hoek <= -std::f64::consts::FRAC_PI_2 + 1e-6 {
                hoek += std::f64::consts::PI;
            }
            let punt = [a[0] + (b[0] - a[0]) * deel, a[1] + (b[1] - a[1]) * deel];
            return Some((punt, hoek));
        }
        over -= l;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Een zelfgemaakte melding met verzonnen beheerders.
    fn melding(objecten: &str) -> String {
        format!(
            "<?xml version='1.0'?><!-- proef --><gml:FeatureCollection xmlns:gml='x'>\
             <gml:featureMember><imkl:GebiedsinformatieLevering gml:id='a'>\
             <imkl:datumLeveringSamengesteld>2026-01-02T03:04:05</imkl:datumLeveringSamengesteld>\
             </imkl:GebiedsinformatieLevering></gml:featureMember>\
             <gml:featureMember><imkl:Beheerder gml:id='nl.imkl-KL1'>\
             <imkl:bronhoudercode>KL1</imkl:bronhoudercode>\
             <imkl:naam>Net &amp; Zoon B.V. Pac 1A-2</imkl:naam></imkl:Beheerder></gml:featureMember>\
             {objecten}</gml:FeatureCollection>"
        )
    }

    fn net(thema: &str) -> String {
        format!(
            "<m><Utiliteitsnet id='nl.imkl-KL1.{thema}'><thema xlink:href='http://w/{thema}'/>\
             </Utiliteitsnet></m>"
        )
    }

    fn leiding(soort: &str, thema: &str, extra: &str) -> Plek {
        let xml = melding(&format!(
            "{}<m><UtilityLink id='u'><posList>0 0 10 0</posList></UtilityLink></m>\
             <m><{soort} id='nl.imkl-KL1.x'><inNetwork href='nl.imkl-KL1.{thema}'/>\
             <link href='u'/>{extra}</{soort}></m>",
            net(thema)
        ));
        let levering = lees(&xml).unwrap();
        let lijn = levering
            .onderdelen
            .into_iter()
            .find(|o| matches!(o.vorm, Vorm::Lijn(_)));
        lijn.unwrap().plek
    }

    #[test]
    fn leidingen_op_hun_object() {
        let status = "<currentStatus href='http://w/disused'/>";
        for (soort, thema, extra, hoofdgroep, object, ouder) in [
            (
                "Elektriciteitskabel",
                "laagspanning",
                "",
                "KL",
                "ET_LS",
                None,
            ),
            (
                "Mantelbuis",
                "gasLageDruk",
                "",
                "KL",
                "GAS_MANTELBUIS",
                None,
            ),
            ("Waterleiding", "water", "", "KL", "WATER", None),
            (
                "Kabelbed",
                "datatransport",
                "",
                "KL",
                "DATA_KABELBUNDEL",
                None,
            ),
            ("Overig", "wees", "", "KL", "WEESLEIDING", None),
            ("Overig", "overig", "", "KL", "OVERIG", Some("TRACE")),
            (
                "Rioolleiding",
                "rioolVrijverval",
                "<sewerWaterType href='http://w/storm'/><buismateriaalType href='http://w/PVC'/>",
                "RI",
                "HWA_RIOOLLEIDING_PVC",
                None,
            ),
            (
                "Rioolleiding",
                "rioolOnderOverOfOnderdruk",
                "",
                "RI",
                "PERSLEIDING",
                None,
            ),
            (
                "Telecommunicatiekabel",
                "datatransport",
                status,
                "KL",
                "DATA_LOZE LEIDING",
                None,
            ),
            (
                "Waterleiding",
                "water",
                status,
                "KL",
                "WATER_LOZE LEIDING",
                Some("WATER"),
            ),
        ] {
            let plek = leiding(soort, thema, extra);
            assert_eq!(
                (plek.hoofdgroep, plek.object.as_str(), plek.ouder.as_deref()),
                (hoofdgroep, object, ouder)
            );
        }
    }

    #[test]
    fn beheerder_in_een_laagnaam() {
        let levering = lees(&melding("")).unwrap();
        assert_eq!(levering.beheerders[0].naam, "Net & Zoon B.V. Pac 1A-2");
        assert_eq!(levering.beheerders[0].laagdeel(), "NET ZOON BV");
        assert_eq!(levering.datum, "2026-01-02");
    }

    #[test]
    fn maat_draait_met_de_klok_mee() {
        let xml = melding(&format!(
            "{}<m><Maatvoering id='nl.imkl-KL1.m'><label>1.5</label>\
             <inNetwork href='nl.imkl-KL1.water'/><maatvoeringsType href='x/maatvoeringslabel'/>\
             <rotatiehoek>-90</rotatiehoek><aangrijpingHorizontaal href='x/0.5'/>\
             <aangrijpingVerticaal href='x/1'/><pos>5 6</pos></Maatvoering></m>",
            net("water")
        ));
        let onderdeel = lees(&xml).unwrap().onderdelen.remove(0);
        assert_eq!(onderdeel.rol, Rol::Maatvoering);
        let Vorm::Tekst {
            tekst, hoek, anker, ..
        } = onderdeel.vorm
        else {
            panic!()
        };
        assert_eq!((tekst.as_str(), anker), ("1.5", [0.5, 1.0]));
        assert!((hoek - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    }

    #[test]
    fn voorzorgsmaatregel_met_gat() {
        let xml = melding(&format!(
            "{}<m><AanduidingEisVoorzorgsmaatregel id='nl.imkl-KL1.e'>\
             <inNetwork href='nl.imkl-KL1.gasHogeDruk'/><MultiSurface><Polygon>\
             <exterior><posList>0 0 9 0 9 9 0 0</posList></exterior>\
             <interior><posList>1 1 2 1 2 2 1 1</posList></interior></Polygon>\
             <Polygon><exterior><posList>20 0 29 0 29 9 20 0</posList></exterior></Polygon>\
             </MultiSurface></AanduidingEisVoorzorgsmaatregel></m>",
            net("gasHogeDruk")
        ));
        let levering = lees(&xml).unwrap();
        let gaten: Vec<_> = levering
            .onderdelen
            .iter()
            .map(|o| match &o.vorm {
                Vorm::Voorzorg(ringen) => ringen.len(),
                _ => panic!(),
            })
            .collect();
        assert_eq!(gaten, [2, 1]);
        assert_eq!(levering.beheerders[0].voorzorg, [Thema::GasHoog]);
    }

    #[test]
    fn half_of_verkeerd_bestand() {
        let heel = melding("");
        assert!(lees(&heel[..heel.len() - 40]).is_err());
        assert!(lees("<a><b/></a>").is_err());
    }
}
