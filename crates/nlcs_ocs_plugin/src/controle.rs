//! NLCS-controle van de tekening, volgens "Checklist controle tooling NLCS
//! tekeningen" (requirementssoftware 5.2, §2.4). Hier de lagen en de objecten
//! met een eigen kleur, lijntype of dikte; alleen lagen waar iets op staat. Wat
//! erop staat gaat via `controle_inhoud.rs`, het rapport via `controle_rapport.rs`.

use super::controle_paneel::{paneel, Groep, GROEP, REGEL};
use super::controle_voorstel::{voorstellen, Voorstel};
use super::*;
use nlcs_core::properties::Eigenschappen;
use ocs_plugin_api::dialog::TextStyle;
use std::collections::BTreeMap;

pub(super) const CMD_CONTROLE: &str = "NLCS_CONTROLE";
pub(super) const PANEEL: &str = "nlcs_controle";
pub(super) const ICOON: &str =
    r##"<path d="M5 4H15L19 8V20H5Z"/><path stroke="#5faf5f" d="M8.5 13.5L11 16L15.5 10.5"/>"##;

pub(super) const RAPPORT: &str = "controle_rapport";
/// De keuzelijst met versies van de NLCS.
pub(super) const KEUZE: &str = "controle_versie";
/// Een knop per versie, als de tekening er nog geen heeft.
const KNOP: &str = "controle_met_";
/// Voert een voorstel uit: het nummer van de bevinding, `punt_` en het nummer van
/// het punt, of `alles`.
pub(super) const LOS_OP: &str = "controle_los_";
/// De keuzelijst met waar iets heen kan, met de plek in de lijst erachter.
pub(super) const NAAR: &str = "controle_naar_";
pub(super) const ISOLEER: &str = "controle_isoleer_";
pub(super) const TOON_ALLES: &str = "controle_toon_alles";

/// Een OBJECT met hoogstens vijf SUBOBJECTEN (Formele Beschrijving §5.2.1,
/// kolom H t/m R).
const MAX_NIVEAUS: usize = 6;

/// De norm maakt zelf dit onderscheid: "moet" en "mag nooit" tegenover "is
/// toegestaan".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Soort {
    /// Mag niet volgens de NLCS.
    Fout,
    /// Anders dan de tabellen van de NLCS. Toegestaan, maar de checklist wil het
    /// wel gemeld hebben.
    Afwijking,
}

impl Soort {
    pub(super) const ALLE: [Self; 2] = [Self::Fout, Self::Afwijking];

    pub(super) fn kop(self) -> &'static str {
        match self {
            Self::Fout => "Fout: mag niet",
            Self::Afwijking => "Afwijking: toegestaan, wel gemeld",
        }
    }

    /// "1 fout", "3 afwijkingen".
    pub(super) fn aantal(self, n: usize) -> String {
        let (een, meer) = match self {
            Self::Fout => ("fout", "fouten"),
            Self::Afwijking => ("afwijking", "afwijkingen"),
        };
        format!("{n} {}", if n == 1 { een } else { meer })
    }
}

/// Een punt van de checklist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Punt {
    Laagnaam,
    Algemeen,
    /// Hoog in de lijst: hier is iets aan te doen, aan de rest meestal niet.
    Schaal,
    Kleur,
    Lijntype,
    Lijndikte,
    VolgensLaag,
    Element,
    Symbool,
    Teksthoogte,
    Stijlnaam,
    Lettertype,
}

impl Punt {
    pub(super) const ALLE: [Self; 12] = [
        Self::Laagnaam,
        Self::Algemeen,
        Self::Schaal,
        Self::Kleur,
        Self::Lijntype,
        Self::Lijndikte,
        Self::VolgensLaag,
        Self::Element,
        Self::Symbool,
        Self::Teksthoogte,
        Self::Stijlnaam,
        Self::Lettertype,
    ];

    pub(super) fn naam(self) -> &'static str {
        match self {
            Self::Laagnaam => "Laagnamen",
            Self::Algemeen => "Gebruik van X-XX-AL",
            Self::Kleur => "Kleuren van lagen",
            Self::Lijntype => "Lijntypes van lagen",
            Self::Lijndikte => "Lijndiktes",
            Self::VolgensLaag => "Objecten Volgens laag",
            Self::Element => "Elementsoort (-G, -S, -A, -T, -M, -V)",
            Self::Symbool => "Symbolen en arceringen",
            Self::Teksthoogte => "Teksthoogtes",
            Self::Stijlnaam => "Namen van tekst- en maatstijlen",
            Self::Lettertype => "Lettertypes",
            Self::Schaal => "Schaal in de laagnaam",
        }
    }

    /// Waarom het niet of juist wel mag. FB is de Formele Beschrijving NLCS 5.0.
    pub(super) fn regel(self, soort: Soort) -> &'static str {
        match (self, soort) {
            (Self::Laagnaam, Soort::Fout) => {
                "Een laagnaam bestaat uit status, discipline, hoofdgroep, object en element (FB 5.1)."
            }
            (Self::Laagnaam, Soort::Afwijking) => {
                "Eigen laagnamen zijn toegestaan als ze volgens de NLCS zijn opgebouwd (FB 5.1h)."
            }
            (Self::Algemeen, _) => "X, XX en AL mogen alleen samen worden gebruikt (FB 5.1.1 t/m 5.1.3).",
            (Self::Kleur, _) => {
                "Een andere kleur is toegestaan, maar wordt ontraden: tekeningen lijken dan minder op elkaar (FB 3.5.4b)."
            }
            (Self::Lijntype, Soort::Fout) => {
                "Het lijntype volgt uit de tabel; alles behalve G, GN en SN is doorgetrokken (FB 3.5.3)."
            }
            (Self::Lijntype, Soort::Afwijking) => {
                "Een eigen weergave is toegestaan, als die terug te zetten is naar de standaard (eisen aan software 2.2)."
            }
            (Self::Lijndikte, Soort::Fout) => {
                "Meer dan een stap dunner of dikker mag nooit (FB 3.5.2c)."
            }
            (Self::Lijndikte, Soort::Afwijking) => {
                "Een stap dunner of dikker is toegestaan als de tekening er duidelijker van wordt (FB 3.5.2c en d)."
            }
            (Self::VolgensLaag, Soort::Afwijking) => {
                "De kleur of het lijntype is gelijk aan de laag, maar staat vast bij het object. Verandert de laag, dan gaat het object niet mee. Zet het op Volgens laag (FB 3.1e)."
            }
            (Self::VolgensLaag, Soort::Fout) => {
                "Kleur, lijntype en lijndikte horen bij de laag en niet bij het object; alleen bepaalde symbolen, zoals verkeersborden, hebben eigen kleuren (FB 3.1e en 3.5.6f)."
            }
            (Self::Element, Soort::Fout) => {
                "Op elke laag hoort alleen de soort die achteraan in de naam staat (FB 5.1.5). Een maat mag nooit uit elkaar zijn gehaald (FB 3.1f)."
            }
            (Self::Element, Soort::Afwijking) => {
                "Vlakvullingen zijn toegestaan. De NLCS heeft er een eigen element voor, -V, maar verbiedt ze niet op een laag voor arceringen (FB 3.5.5g en 5.1.5)."
            }
            (Self::Symbool, Soort::Fout) => {
                "Een symbool of arcering heeft een NLCS-naam en staat op een laag van dezelfde hoofdgroep. -SO achteraan is alleen voor een vaste maat op papier (FB 5.2.2 en 5.2.3)."
            }
            (Self::Symbool, Soort::Afwijking) => {
                "Eigen symbolen en arceringen zijn toegestaan met een naam volgens de NLCS. Lever de definitie van een eigen arcering mee (FB 3.5.5 en 3.5.6). Een symbool hoort op de -S-laag van zijn eigen object (FB 5.2.3g)."
            }
            (Self::Teksthoogte, _) => {
                "De teksthoogte op papier hoort bij het element en bij de naam van de stijl, zoals 2,5 mm bij T25 (FB 4.5.12 en 4.6.2)."
            }
            (Self::Stijlnaam, _) => {
                "Tekst- en maatstijlen hebben een vaste opbouw van de naam (FB 4.5.12 en 4.6.7)."
            }
            (Self::Schaal, _) => {
                "De schaal achter een laagnaam is een vrije keuze (FB 5.1.7), maar hoort dan gelijk te zijn aan die van de stijl. Anders staan maten voor 1:500 aan als u de laag voor 1:200 aanzet. Een annotatief object schaalt mee en hoort nooit op een laag met een schaal."
            }
            (Self::Lettertype, _) => {
                "Een ander lettertype mag alleen buiten technische bijschriften, zoals in een tekeninghoofd (FB 4.6.1b)."
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Bevinding {
    /// De laag, of de stijl.
    pub(super) laag: String,
    pub(super) soort: Soort,
    pub(super) punt: Punt,
    pub(super) tekst: String,
    pub(super) handles: Vec<Handle>,
}

/// Wat de controle niet kon bekijken, met aantallen voor het rapport.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Overgeslagen {
    /// Lagen zonder goede naam, en wat erop staat.
    pub(super) foute_lagen: usize,
    pub(super) op_foute_lagen: usize,
    /// Dynamische en naamloze blokken (`*U12`).
    pub(super) naamloos: usize,
    /// Eigen lagen die niet in een tabel staan.
    pub(super) zonder_tabel: usize,
    /// Teksten waarvan de schaal niet zeker is.
    pub(super) zonder_schaal: usize,
}

impl Overgeslagen {
    pub(super) fn regels(&self) -> Vec<String> {
        let mut uit = Vec::new();
        if self.foute_lagen > 0 {
            uit.push(format!(
                "{} op {} met een foute naam: alleen de laagnaam is bekeken",
                objecten(self.op_foute_lagen),
                lagen_tekst(self.foute_lagen)
            ));
        }
        if self.zonder_tabel > 0 {
            uit.push(format!(
                "{} die niet in de tabellen van de NLCS staan: de kleur is niet te controleren, en bij -G ook lijntype en lijndikte niet",
                lagen_tekst(self.zonder_tabel)
            ));
        }
        if self.naamloos > 0 {
            uit.push(format!(
                "{} zonder eigen naam, zoals een dynamisch blok: niet te zien welk symbool het is",
                match self.naamloos {
                    1 => "1 blok".to_string(),
                    n => format!("{n} blokken"),
                }
            ));
        }
        if self.zonder_schaal > 0 {
            uit.push(format!(
                "de hoogte van {}: de schaal staat niet in de stijl en is niet zeker",
                match self.zonder_schaal {
                    1 => "1 tekst".to_string(),
                    n => format!("{n} teksten"),
                }
            ));
        }
        uit
    }
}

pub(super) fn hoofdletter(tekst: &str) -> String {
    let mut letters = tekst.chars();
    letters.next().map_or(String::new(), |eerste| {
        eerste.to_uppercase().chain(letters).collect()
    })
}

fn lagen_tekst(n: usize) -> String {
    match n {
        1 => "1 laag".to_string(),
        n => format!("{n} lagen"),
    }
}

/// Wat er de laatste keer gevonden is, voor de knop Toon.
#[derive(Default)]
pub(super) struct Uitslag {
    tab: u64,
    pub(super) versie: usize,
    pub(super) lagen: usize,
    pub(super) bevindingen: Vec<Bevinding>,
    /// Bij elke bevinding, op dezelfde plek.
    pub(super) voorstellen: Vec<Option<Voorstel>>,
    /// Stond bij de controle alles van de bevinding op haar laag? Bij een stijl
    /// niet, en dan zegt de laag van een object niets.
    op_laag: Vec<bool>,
    pub(super) overgeslagen: Overgeslagen,
    /// Wat er in het paneel open staat.
    pub(super) groep: Option<Groep>,
    pub(super) regel: Option<usize>,
    /// De regel waar het laatst naartoe is gezoomd, en op welke layout.
    getoond: Option<(usize, String)>,
    /// De laag die nu alleen te zien is, en of hij daarvoor uit en bevroren was.
    geisoleerd: Option<(String, bool, bool)>,
}

/// Staat dit object (nog) op `laag`?
fn staat_op(doc: &acadrust::CadDocument, handle: Handle, laag: &str) -> bool {
    doc.get_entity(handle)
        .is_some_and(|e| e.common().layer.eq_ignore_ascii_case(laag))
}

/// Waar deze objecten staan: eerst het model, dan de layouts in hun volgorde.
fn plekken(doc: &acadrust::CadDocument, handles: &[Handle]) -> Vec<Plek> {
    let gezocht: HashSet<Handle> = handles.iter().copied().collect();
    let mut layouts: Vec<_> = doc
        .objects
        .values()
        .filter_map(|object| match object {
            acadrust::objects::ObjectType::Layout(layout) => Some(layout),
            _ => None,
        })
        .collect();
    layouts.sort_by_key(|layout| (layout.name != "Model", layout.tab_order));
    let mut namen: Vec<_> = layouts
        .iter()
        .map(|layout| (layout.name.as_str(), layout.block_record))
        .collect();
    if namen.first().is_none_or(|(naam, _)| *naam != "Model") {
        let model = doc.block_records.get("*Model_Space").map(|r| r.handle);
        namen.insert(0, ("Model", model.unwrap_or(Handle::NULL)));
    }
    let plekken = namen.into_iter().filter_map(|(naam, blok)| {
        let record = doc.block_records.iter().find(|r| r.handle == blok)?;
        let alles = &record.entity_handles;
        let hier = alles.iter().filter(|h| gezocht.contains(h));
        Some(Plek {
            layout: naam.to_string(),
            handles: hier.copied().collect(),
            alles: alles.clone(),
        })
    });
    plekken.filter(|plek| !plek.handles.is_empty()).collect()
}

/// Het model of een layout, met de gezochte objecten en alles wat er staat.
struct Plek {
    layout: String,
    handles: Vec<Handle>,
    alles: Vec<Handle>,
}

impl Uitslag {
    /// De bevinding zonder wat sinds de controle naar een andere laag is
    /// gebracht of gewist. `None` als er niets van over is.
    fn actueel(&self, regel: usize, doc: &acadrust::CadDocument) -> Option<Bevinding> {
        let mut bevinding = self.bevindingen.get(regel)?.clone();
        if self.op_laag.get(regel) == Some(&true) {
            let laag = bevinding.laag.clone();
            bevinding.handles.retain(|h| staat_op(doc, *h, &laag));
            if bevinding.handles.is_empty() {
                return None;
            }
        }
        Some(bevinding)
    }

    /// De regels met knoppen van deze soort, in de volgorde van het paneel.
    fn op_volgorde(&self, soort: Soort) -> Vec<usize> {
        let mut regels: Vec<_> = (0..self.bevindingen.len())
            .filter(|i| self.bevindingen[*i].soort == soort)
            .filter(|i| soort == Soort::Fout || matches!(self.voorstellen.get(*i), Some(Some(_))))
            .collect();
        let plek = |i: &usize| {
            let groep = Groep::van(&self.bevindingen[*i]);
            Groep::ALLE.iter().position(|g| *g == groep)
        };
        // Stabiel: binnen een groep blijft de volgorde van de lijst.
        regels.sort_by_key(plek);
        regels
    }

    /// `regel` zelf, en wat er in het paneel na komt.
    fn hierna(&self, regel: usize) -> Vec<Bevinding> {
        let Some(bevinding) = self.bevindingen.get(regel) else {
            return Vec::new();
        };
        let regels = self.op_volgorde(bevinding.soort).into_iter();
        regels
            .skip_while(|i| *i != regel)
            .map(|i| self.bevindingen[i].clone())
            .collect()
    }

    /// Na opnieuw controleren: de eerste van `hierna` die er nog is, en anders
    /// de bovenste van dezelfde soort. De eerste van `hierna` is de opgeloste.
    fn volgende(&self, hierna: &[Bevinding]) -> Option<usize> {
        let (opgelost, rest) = hierna.split_first()?;
        let regels = self.op_volgorde(opgelost.soort);
        let zelfde = |i: usize, b: &Bevinding| {
            let nu = &self.bevindingen[i];
            nu.punt == b.punt && nu.laag == b.laag && nu.tekst == b.tekst
        };
        rest.iter()
            .find_map(|b| regels.iter().copied().find(|i| zelfde(*i, b)))
            .or_else(|| regels.first().copied())
    }

    /// Een andere keuze bij een voorstel.
    pub(super) fn kies(&mut self, regel: usize, keuze: usize) {
        if let Some(Some(Voorstel::Keuze { gekozen, .. })) = self.voorstellen.get_mut(regel) {
            *gekozen = keuze;
        }
    }

    pub(super) fn bevindingen(&self) -> &[Bevinding] {
        &self.bevindingen
    }
    /// De fouten met hun voorstel, voor de tests.
    #[cfg(test)]
    pub(super) fn fouten(&self) -> Vec<String> {
        let paren = self.bevindingen.iter().zip(&self.voorstellen);
        paren
            .filter(|(b, _)| b.soort == Soort::Fout)
            .map(|(b, v)| {
                let voorstel = v.as_ref().map(Voorstel::tekst).unwrap_or_default();
                format!("{}: {} => {voorstel}", b.laag, b.tekst)
            })
            .collect()
    }
    pub(super) fn versie(&self) -> usize {
        self.versie
    }
    pub(super) fn overgeslagen(&self) -> &Overgeslagen {
        &self.overgeslagen
    }
}

/// De tekenhoogten en `M`: die krijgen hun eigenschappen van ZZ.
fn markering(element: &str) -> Option<String> {
    match element {
        "M" => Some("(M)".to_string()),
        _ => {
            let hoogte = element.strip_prefix('T')?;
            let (heel, deel) = hoogte.split_at_checked(1)?;
            Some(format!("(T{heel}.{deel})"))
        }
    }
}

/// Of de NLCS deze bewerking bij de hoofdgroep kent, zoals OPNIEUW STELLEN bij VH.
/// 5.0.2 heeft geen lijst met bewerkingen; het gaat hier alleen om een advies.
fn is_bewerking(hoofdgroep: &str, naam: &str) -> bool {
    include_str!("../../../data/nlcs/tabellen/bewerkingen-5-2.csv")
        .lines()
        .skip(1)
        .filter_map(|regel| regel.trim().split_once(','))
        .any(|(groep, bewerking)| groep == hoofdgroep && bewerking.eq_ignore_ascii_case(naam))
}

fn op_naam(hoofdgroep: &str, naam: &str) -> Option<&'static nlcs_core::object::NlcsObject> {
    object_tree()
        .iter()
        .find(|obj| obj.hoofdgroep == hoofdgroep && obj.omschrijving.eq_ignore_ascii_case(naam))
}

/// Een laagnaam die goed is opgebouwd.
pub(super) struct Naam {
    /// Zoals hij in de tekening staat.
    pub(super) laagnaam: String,
    pub(super) laag: LayerName,
    pub(super) element: String,
    pub(super) object: Option<&'static nlcs_core::object::NlcsObject>,
    /// Waarom het object een aanvulling is.
    aanvulling: Option<String>,
}

/// Het element achteraan. `LayerName::parse` kent de vlakvormende elementen
/// (GV, SV, T**V, §5.1.5) niet; `Err` is een element dat niet bestaat.
fn element_van(laag: &mut LayerName) -> Result<String, String> {
    if let Some(element) = &laag.variant {
        if markering(element).is_some_and(|naam| op_naam("ZZ", &naam).is_none()) {
            return Err(format!(
                "teksthoogte {element} bestaat niet in de NLCS, wel T18, T25, T30, T35, T50 en T70"
            ));
        }
        return Ok(element.clone());
    }
    // Tekst of maat direct achter de hoofdgroep (§5.1.4j): N-WE-VH-T25.
    if markering(&laag.object).is_some_and(|naam| op_naam("ZZ", &naam).is_some()) {
        return Ok(std::mem::take(&mut laag.object));
    }
    // Daarachter mag nog een schaal staan (§5.1.7): N-WE-VH-M-200.
    if let Some((element, schaal)) = splits_schaal(&laag.object) {
        if markering(element).is_some_and(|naam| op_naam("ZZ", &naam).is_some()) {
            let element = element.to_string();
            laag.schaal = Some(schaal.to_string());
            laag.object.clear();
            return Ok(element);
        }
    }
    let Some((object, laatste)) = laag.object.rsplit_once('-') else {
        return Err("het element aan het eind ontbreekt, zoals -G of -T25".to_string());
    };
    let tekst = laatste.strip_suffix('V').and_then(markering);
    let vlakvormend = matches!(laatste, "GV" | "SV")
        || (laatste.starts_with('T') && tekst.is_some_and(|naam| op_naam("ZZ", &naam).is_some()));
    if vlakvormend {
        let element = laatste.trim_end_matches('V').to_string();
        laag.object = object.to_string();
        return Ok(element);
    }
    // Langer is een bewerking, zoals -OPNIEUW STELLEN.
    Err(if laatste == "T" {
        "bij -T hoort de teksthoogte, zoals -T18 of -T25".to_string()
    } else if laatste.len() <= 4 {
        format!("het element -{laatste} bestaat niet")
    } else {
        "het element aan het eind ontbreekt, zoals -G of -T25".to_string()
    })
}

pub(super) fn beoordeel_naam(laagnaam: &str) -> Result<Naam, String> {
    use nlcs_core::layer_name::LayerNameError as E;
    let mut laag = LayerName::parse(laagnaam).map_err(|fout| {
        match fout {
            E::UnknownStatus(_) => "geen NLCS-laagnaam: begint niet met een status",
            E::InvalidSubstatus { .. } => "de substatus is geen getal van 01 t/m 99",
            E::MissingDiscipline(_) | E::UnknownDiscipline { .. } => "de discipline ontbreekt",
            E::MissingHoofdgroep(_) | E::UnknownHoofdgroep { .. } => "de hoofdgroep ontbreekt",
            E::EmptyObject(_) => "het object ontbreekt",
        }
        .to_string()
    })?;
    if !discipline_codes().contains(&laag.discipline) {
        return Err(format!("discipline {} bestaat niet", laag.discipline));
    }
    if laag.hoofdgroep == "ZZ" {
        return Err(
            "ZZ mag niet als hoofdgroep; gebruik die waar het bij hoort, zoals VH".to_string(),
        );
    }
    if !hoofdgroep_codes().contains(&laag.hoofdgroep) {
        return Err(format!("hoofdgroep {} bestaat niet", laag.hoofdgroep));
    }
    let samen = [
        laag.status == "X",
        laag.discipline == "XX",
        laag.hoofdgroep == "AL",
    ];
    if samen.contains(&true) && samen.contains(&false) {
        return Err("X, XX en AL mogen alleen samen: X-XX-AL".to_string());
    }
    let element = element_van(&mut laag)?;
    let object = op_naam(&laag.hoofdgroep, &laag.object);
    let mut aanvulling = None;
    if object.is_none() && !laag.object.is_empty() {
        let (basis, bewerking) = laag.object.split_once('-').unwrap_or((&laag.object, ""));
        let delen: Vec<_> = basis.split('_').collect();
        if delen.iter().any(|deel| deel.trim().is_empty()) {
            return Err("er staat een leeg deel in de objectnaam".to_string());
        }
        if delen.len() > MAX_NIVEAUS {
            return Err(format!(
                "het object heeft {} niveaus, de NLCS kent er hoogstens {MAX_NIVEAUS}",
                delen.len()
            ));
        }
        let ouder = (1..=delen.len())
            .rev()
            .map(|n| delen[..n].join("_"))
            .find(|naam| op_naam(&laag.hoofdgroep, naam).is_some());
        // Na het streepje hoort een bewerking; vaak was een subobject bedoeld.
        let advies = match bewerking.is_empty() || is_bewerking(&laag.hoofdgroep, bewerking) {
            true => "",
            false => {
                ". Na een streepje hoort een bewerking; gebruik voor een subobject een underscore"
            }
        };
        let reden = match ouder {
            Some(ouder) if ouder == basis => {
                format!("bewerking {bewerking} staat niet in de NLCS bij {ouder}")
            }
            Some(ouder) => format!("subobject van {ouder}, niet in de NLCS"),
            None => format!(
                "object {} staat niet in de NLCS bij hoofdgroep {}",
                laag.object, laag.hoofdgroep
            ),
        };
        aanvulling = Some(format!("{reden}{advies}"));
    } else if object.is_some_and(|obj| obj.is_eigen()) {
        aanvulling = Some(match object.is_some_and(is_van_bedrijf) {
            true => "eigen object van het bedrijf".to_string(),
            false => "eigen object".to_string(),
        });
    }
    Ok(Naam {
        laagnaam: laagnaam.to_string(),
        laag,
        element,
        object,
        aanvulling,
    })
}

/// Wat voor een laag hoort te gelden.
pub(super) struct Hoort {
    pub(super) nlcs: Eigenschappen,
    /// Met de afspraak van het bedrijf en de eigen keuze erin.
    pub(super) eigen: Eigenschappen,
    vulling: bool,
}

pub(super) fn hoort(naam: &Naam, laagnaam: &str, eigen: &GlobalOverrideStore) -> Option<Hoort> {
    let obj = match markering(&naam.element) {
        Some(markering) => op_naam("ZZ", &markering)?,
        None => naam.object?,
    };
    let (status_label, status_code) = STATUS_UI
        .iter()
        .copied()
        .find(|(_, code)| *code == naam.laag.status)?;
    let vulling = naam.element == "V";
    let standaard = laag_standaard(&LayerSpec {
        status_label,
        status_code,
        obj,
        layer_name: laagnaam.to_string(),
        vlakvulling: vulling,
    })?;
    let nlcs = standaard.nlcs;
    let keuze = eigen.get(laagnaam).filter(|_| !standaard.vast);
    let mut eigen = effective_properties(&standaard.geldt, keuze, None).as_eigenschappen();
    eigen.vulkleur = match keuze.and_then(|keuze| keuze.kleur) {
        Some(kleur) => u8::try_from(kleur).ok().map(Vulkleur::Aci),
        None => standaard.geldt.vulkleur,
    };
    Some(Hoort {
        nlcs,
        eigen,
        vulling,
    })
}

fn kleur_tekst(kleur: Color) -> String {
    match kleur {
        Color::Index(aci) => format!("kleur {aci}"),
        Color::Rgb { r, g, b } => format!("RGB-kleur {r},{g},{b}"),
        _ => "geen vaste kleur".to_string(),
    }
}

/// `None` als de dikte gelijk is aan `nlcs`. Een stap dunner of dikker mag, meer
/// niet (Formele Beschrijving §3.5.2c). Een lijn in doorsnede mag ook een pen
/// dunner zijn dan in aanzicht, voor lijnen die dichtlopen (§3.5.2f).
pub(super) fn dikte_oordeel(
    nlcs: f64,
    element: &str,
    dikte: LineWeight,
) -> Option<(Soort, String)> {
    let plek = LIJNDIKTEN.iter().position(|d| (d - nlcs).abs() < 0.001)?;
    let dunner = if element == "GD" { 2 } else { 1 };
    let mag = &LIJNDIKTEN[plek.saturating_sub(dunner)..(plek + 2).min(LIJNDIKTEN.len())];
    let LineWeight::Value(waarde) = dikte else {
        return Some((
            Soort::Fout,
            format!("geen vaste lijndikte, hoort {nlcs:.2}"),
        ));
    };
    let dikte = f64::from(waarde) / 100.0;
    if (dikte - nlcs).abs() < 0.001 {
        return None;
    }
    if mag.iter().any(|d| (d - dikte).abs() < 0.001) {
        return Some((
            Soort::Afwijking,
            format!("lijndikte {dikte:.2}, standaard {nlcs:.2}"),
        ));
    }
    // Zonder deze uitleg zou er staan dat 0.15 tussen 0.13 en 0.25 niet mag.
    if !LIJNDIKTEN.iter().any(|d| (d - dikte).abs() < 0.001) {
        let pennen: Vec<_> = mag.iter().map(|d| format!("{d:.2}")).collect();
        let kies = match pennen.split_last() {
            Some((laatste, rest)) if !rest.is_empty() => {
                format!("{} of {laatste}", rest.join(", "))
            }
            _ => pennen.concat(),
        };
        return Some((
            Soort::Fout,
            format!("{dikte:.2} is geen NLCS-pendikte; kies {kies}"),
        ));
    }
    Some((
        Soort::Fout,
        format!(
            "lijndikte {dikte:.2}, hoort {nlcs:.2} (mag {:.2} t/m {:.2} zijn)",
            mag[0],
            mag[mag.len() - 1]
        ),
    ))
}

/// De lijndikte en het lijntype die voor dit element altijd gelden, ook op een
/// laag die niet in de tabellen staat (Formele Beschrijving §3.5.9).
pub(super) fn vaste_waarden(element: &str, status: &str) -> (Option<f64>, Option<String>) {
    let leeg = Eigenschappen {
        lijndikte: f64::NAN,
        kleur: 0,
        lijntype: String::new(),
        vulkleur: None,
    };
    let vast = leeg.voor_element(element, status);
    (
        Some(vast.lijndikte).filter(|dikte| dikte.is_finite()),
        Some(vast.lijntype).filter(|lijntype| !lijntype.is_empty()),
    )
}

fn zelfde_lijntype(a: &str, b: &str) -> bool {
    let gewoon = |naam: &str| match naam.trim() {
        "" => "CONTINUOUS".to_string(),
        naam => naam.to_uppercase(),
    };
    gewoon(a) == gewoon(b)
}

/// Wat er aan een laag anders is dan in de tabel.
fn laag_oordeel(
    laag: &acadrust::tables::Layer,
    element: &str,
    hoort: &Hoort,
) -> Vec<(Soort, Punt, String)> {
    let mut uit = Vec::new();
    let kleur = |van: &Eigenschappen| match hoort.vulling {
        true => van.vulkleur.map(NlcsOpentoolPlugin::vulkleur_naar_lagkleur),
        false => Some(Color::from_index(van.kleur as i16)),
    };
    // Van de gebruiker zelf of een afspraak van het bedrijf.
    let bewust = |eigen: bool| if eigen { " (eigen keuze)" } else { "" };
    if let Some(nlcs) = kleur(&hoort.nlcs).filter(|nlcs| *nlcs != laag.color) {
        let eigen = bewust(kleur(&hoort.eigen) == Some(laag.color));
        let nlcs = kleur_tekst(nlcs).replace("kleur ", "");
        let tekst = format!("{}, standaard {nlcs}{eigen}", kleur_tekst(laag.color));
        uit.push((Soort::Afwijking, Punt::Kleur, tekst));
    }
    if !zelfde_lijntype(&laag.line_type, &hoort.nlcs.lijntype) {
        let nlcs = match hoort.nlcs.lijntype.trim() {
            "" => "CONTINUOUS",
            naam => naam,
        };
        let (soort, woord) = match zelfde_lijntype(&laag.line_type, &hoort.eigen.lijntype) {
            true => (Soort::Afwijking, "standaard"),
            false => (Soort::Fout, "hoort"),
        };
        let eigen = bewust(soort == Soort::Afwijking);
        let tekst = format!("lijntype {}, {woord} {nlcs}{eigen}", laag.line_type);
        uit.push((soort, Punt::Lijntype, tekst));
    }
    if let Some((soort, tekst)) = dikte_oordeel(hoort.nlcs.lijndikte, element, laag.line_weight) {
        uit.push((soort, Punt::Lijndikte, tekst));
    }
    uit
}

/// Objecten die zelf een kleur, lijntype of dikte hebben in plaats van
/// "Volgens laag". Is die gelijk aan de laag, dan is het een afwijking: nu nog
/// niet te zien, maar het object gaat niet mee als de laag verandert (§3.1e).
fn eigen_uiterlijk(
    entiteit: &EntityType,
    laag: &acadrust::tables::Layer,
    dikte: impl Fn(LineWeight) -> Option<Soort>,
) -> [Option<Soort>; 3] {
    let gemeen = entiteit.common();
    let lijn = matches!(
        entiteit,
        EntityType::Line(_)
            | EntityType::LwPolyline(_)
            | EntityType::Polyline2D(_)
            | EntityType::Arc(_)
            | EntityType::Circle(_)
            | EntityType::Ellipse(_)
            | EntityType::Spline(_)
    );
    let vast = |naam: &str| !matches!(naam.to_uppercase().as_str(), "" | "BYLAYER" | "BYBLOCK");
    let soort = |gelijk: bool| match gelijk {
        true => Soort::Afwijking,
        false => Soort::Fout,
    };
    // Verkeersborden hebben vaste kleuren en mogen die houden (§3.5.6f).
    let bord = matches!(entiteit, EntityType::Insert(blok)
        if symboolstam(symboolnaam_van_blok(&blok.block_name)).starts_with("SVW-VERKEERSTEKEN"));
    let kleur = (!bord && matches!(gemeen.color, Color::Index(_) | Color::Rgb { .. }))
        .then(|| soort(gemeen.color == laag.color));
    let lijntype = (lijn && vast(&gemeen.linetype))
        .then(|| soort(zelfde_lijntype(&gemeen.linetype, &laag.line_type)));
    let eigen_dikte = lijn
        && matches!(gemeen.line_weight, LineWeight::Value(_))
        && gemeen.line_weight != laag.line_weight;
    [
        kleur,
        lijntype,
        eigen_dikte.then(|| dikte(gemeen.line_weight)).flatten(),
    ]
}

pub(super) fn objecten(aantal: usize) -> String {
    match aantal {
        1 => "1 object".to_string(),
        n => format!("{n} objecten"),
    }
}

/// De objecten in de tekening en op de layouts, per laag. Wat in een blok zit,
/// doet niet mee, en een kijkvenster ook niet.
fn per_laag(doc: &acadrust::CadDocument) -> BTreeMap<String, Vec<&EntityType>> {
    let ruimtes: HashSet<Handle> = doc
        .block_records
        .iter()
        .filter(|blok| blok.is_layout() || blok.is_model_space() || blok.is_paper_space())
        .map(|blok| blok.handle)
        .collect();
    let mut lagen: BTreeMap<String, Vec<&EntityType>> = BTreeMap::new();
    for entiteit in doc.entities() {
        let gemeen = entiteit.common();
        let los = gemeen.owner_handle.is_null() || ruimtes.contains(&gemeen.owner_handle);
        let telt = !matches!(
            entiteit,
            EntityType::Viewport(_) | EntityType::Block(_) | EntityType::BlockEnd(_)
        );
        if los && telt {
            lagen
                .entry(gemeen.layer.clone())
                .or_default()
                .push(entiteit);
        }
    }
    lagen
}

/// Alle bevindingen, fouten eerst, hoeveel lagen er gecontroleerd zijn en wat er
/// is overgeslagen.
pub(super) fn controleer(
    doc: &acadrust::CadDocument,
    eigen: &GlobalOverrideStore,
) -> (Vec<Bevinding>, usize, Overgeslagen) {
    let mut uit = Vec::new();
    let mut over = Overgeslagen::default();
    let mut aantal = 0;
    let mut inhoud = controle_inhoud::Inhoud::nieuw(doc);
    for (laagnaam, entiteiten) in per_laag(doc) {
        // Defpoints maakt het programma zelf; een laag met | is van een xref.
        if laagnaam.eq_ignore_ascii_case("Defpoints") || laagnaam.contains('|') {
            continue;
        }
        aantal += 1;
        let handles: Vec<Handle> = entiteiten.iter().map(|e| e.common().handle).collect();
        let mut meld = |soort, punt, tekst: String, handles: &[Handle]| {
            uit.push(Bevinding {
                laag: laagnaam.clone(),
                soort,
                punt,
                tekst,
                handles: handles.to_vec(),
            });
        };
        if laagnaam == "0" || beoordeel_naam(&laagnaam).is_err() {
            over.foute_lagen += 1;
            over.op_foute_lagen += handles.len();
        }
        if laagnaam == "0" {
            meld(
                Soort::Fout,
                Punt::Laagnaam,
                "staat op laag 0 in plaats van op een NLCS-laag".to_string(),
                &handles,
            );
            continue;
        }
        let naam = match beoordeel_naam(&laagnaam) {
            Ok(naam) => naam,
            Err(reden) => {
                let punt = match reden.starts_with("X, XX") {
                    true => Punt::Algemeen,
                    false => Punt::Laagnaam,
                };
                meld(Soort::Fout, punt, reden, &handles);
                continue;
            }
        };
        if let Some(reden) = &naam.aanvulling {
            meld(Soort::Afwijking, Punt::Laagnaam, reden.clone(), &handles);
        }
        let Some(laag) = doc.layers.get(&laagnaam) else {
            continue;
        };
        let hoort = hoort(&naam, &laagnaam, eigen);
        if let Some(hoort) = &hoort {
            for (soort, punt, tekst) in laag_oordeel(laag, &naam.element, hoort) {
                meld(soort, punt, tekst, &handles);
            }
        }
        let (vaste_dikte, vast_lijntype) = vaste_waarden(&naam.element, &naam.laag.status);
        if hoort.is_none() {
            over.zonder_tabel += 1;
            if let Some(nlcs) = vast_lijntype.filter(|n| !zelfde_lijntype(n, &laag.line_type)) {
                let tekst = format!("lijntype {}, hoort {nlcs}", laag.line_type);
                meld(Soort::Fout, Punt::Lijntype, tekst, &handles);
            }
            let dikte = vaste_dikte.and_then(|d| dikte_oordeel(d, &naam.element, laag.line_weight));
            if let Some((soort, tekst)) = dikte {
                meld(soort, Punt::Lijndikte, tekst, &handles);
            }
        }
        // Een lijndikte mag ook per object een stap afwijken (§3.5.2d).
        let dikte = |dikte| {
            // Zonder tabel telt de dikte van de laag.
            let van_laag = match laag.line_weight {
                LineWeight::Value(waarde) => Some(f64::from(waarde) / 100.0),
                _ => None,
            };
            let nlcs = hoort
                .as_ref()
                .map(|hoort| hoort.nlcs.lijndikte)
                .or(vaste_dikte)
                .or(van_laag);
            match nlcs {
                Some(nlcs) => dikte_oordeel(nlcs, &naam.element, dikte).map(|(soort, _)| soort),
                None => Some(Soort::Fout),
            }
        };
        let mut anders: BTreeMap<(Soort, &str), Vec<Handle>> = BTreeMap::new();
        for entiteit in &entiteiten {
            let eigen = eigen_uiterlijk(entiteit, laag, dikte);
            for (wat, soort) in ["kleur", "lijntype", "lijndikte"].into_iter().zip(eigen) {
                if let Some(soort) = soort {
                    let handle = entiteit.common().handle;
                    anders.entry((soort, wat)).or_default().push(handle);
                }
            }
        }
        for ((soort, wat), handles) in anders {
            let (punt, tekst) = match (soort, wat) {
                (Soort::Fout, _) => (Punt::VolgensLaag, "in plaats van Volgens laag"),
                (_, "lijndikte") => (Punt::Lijndikte, "een stap dunner of dikker"),
                _ => (Punt::VolgensLaag, "nu nog gelijk aan de laag"),
            };
            let tekst = format!("{} met een eigen {wat}, {tekst}", objecten(handles.len()));
            meld(soort, punt, tekst, &handles);
        }
        uit.extend(inhoud.laag(&naam, &entiteiten));
    }
    over.naamloos = inhoud.naamloos;
    let (teksten, zonder_schaal) = inhoud.teksten_zonder_schaal();
    over.zonder_schaal = zonder_schaal;
    uit.extend(teksten);
    uit.extend(inhoud.stijlen(doc));
    uit.sort_by_key(|bevinding| (bevinding.soort, bevinding.punt));
    (uit, aantal, over)
}

/// Hoeveel objecten er zijn bekeken.
pub(super) fn aantal_objecten(doc: &acadrust::CadDocument) -> usize {
    per_laag(doc).values().map(Vec::len).sum()
}

/// Voor de tests van onze eigen tools: wat de plugin tekent, geeft geen fouten.
#[cfg(test)]
pub(super) fn geen_fouten(doc: &acadrust::CadDocument) {
    let (bevindingen, ..) = controleer(doc, &GlobalOverrideStore::default());
    let fouten: Vec<_> = bevindingen
        .iter()
        .filter(|b| b.soort == Soort::Fout)
        .map(|b| format!("{}: {}", b.laag, b.tekst))
        .collect();
    assert!(fouten.is_empty(), "{fouten:#?}");
}

pub(super) fn samenvatting(bevindingen: &[Bevinding], lagen: usize) -> (String, TextStyle) {
    let tel = |soort| bevindingen.iter().filter(|b| b.soort == soort).count();
    if lagen == 0 {
        return (
            "Er staat nog niets in de tekening.".to_string(),
            TextStyle::Muted,
        );
    }
    let lagen = lagen_tekst(lagen);
    let (fout, stijl) = match tel(Soort::Fout) {
        0 => ("geen fouten".to_string(), TextStyle::Success),
        n => (Soort::Fout.aantal(n), TextStyle::Danger),
    };
    let mag = match tel(Soort::Afwijking) {
        0 => String::new(),
        1 => ", 1 toegestane afwijking".to_string(),
        n => format!(", {n} toegestane afwijkingen"),
    };
    (format!("{lagen}, {fout}{mag}"), stijl)
}

pub(super) fn tekst(text: String, style: TextStyle) -> DialogControl {
    DialogControl::StyledText {
        text,
        style,
        align_h: None,
    }
}

pub(super) fn leeg_paneel() -> PanelDef {
    PanelDef::new(PANEEL, "NLCS-controle")
        .with_style(PanelStyle::Form)
        .with_width(460.0)
        .with_icon(IconKind::Svg(include_bytes!(
            "../assets/icons/controle.svg"
        )))
}

/// De vraag naar de versie. De plugin raadt niet: in de tekening staat het niet
/// betrouwbaar.
fn versievraag() -> PanelDef {
    let mut paneel = leeg_paneel()
        .with_control(tekst(
            "Volgens welke NLCS is deze tekening gemaakt?".to_string(),
            TextStyle::Heading,
        ))
        .with_control(tekst(
            "NLCS 5.0.2 geldt tot digiGO 5.2 actueel maakt, verwacht op 2 maart 2027.".to_string(),
            TextStyle::Muted,
        ));
    for (i, versie) in versie::VERSIES.iter().enumerate() {
        paneel = paneel.with_control(DialogControl::Button {
            id: format!("{KNOP}{i}"),
            label: versie.naam.to_string(),
            action: None,
            align_h: None,
            width: None,
        });
    }
    paneel.with_control(tekst(
        "De keuze wordt in de tekening bewaard, en u tekent er ook mee verder. Wijzigen kan in dit paneel."
            .to_string(),
        TextStyle::Muted,
    ))
}

pub(super) fn knop(id: String, label: String, style: ButtonStyle) -> DialogControl {
    DialogControl::StyledButton {
        id,
        label,
        style,
        action: None,
        align_h: None,
        width: None,
    }
}

/// Bij welke regel deze keuzelijst hoort.
pub(super) fn keuze_regel(id: &str) -> Option<usize> {
    id.strip_prefix(NAAR)?.parse().ok()
}

fn zichtbaarheid(laag: &str, uit: bool, bevroren: bool) -> LayerConfig {
    LayerConfig {
        name: laag.to_string(),
        off: Some(uit),
        frozen: Some(bevroren),
        ..Default::default()
    }
}

pub(super) fn is_zeker(voorstel: &Option<Voorstel>) -> bool {
    voorstel.as_ref().is_some_and(Voorstel::zeker)
}

impl NlcsOpentoolPlugin {
    /// Voert een of meer voorstellen uit en controleert daarna opnieuw.
    fn los_op(state: &mut PluginState, host: &mut dyn HostApi, wat: &str) {
        let uitslag = &state.controle;
        if uitslag.tab != host.tab_id() {
            // De lijst is van een andere tekening.
            Self::start_controle(state, host);
            return;
        }
        let punt = wat
            .strip_prefix("punt_")
            .and_then(|i| Punt::ALLE.get(i.parse::<usize>().ok()?));
        let een = wat.parse::<usize>().ok();
        let paren = uitslag.bevindingen.iter().zip(&uitslag.voorstellen);
        let gevraagd: Vec<_> = paren
            .enumerate()
            .filter(|(i, (bevinding, voorstel))| match (een, punt) {
                (Some(een), _) => een == *i,
                (_, Some(punt)) => bevinding.punt == *punt && is_zeker(voorstel),
                _ => wat == "alles" && is_zeker(voorstel),
            })
            .filter_map(|(i, (_, v))| Some((i, v.clone()?)))
            .collect();
        if gevraagd.is_empty() {
            return;
        }
        let doc = host.document();
        let werk: Vec<_> = gevraagd
            .into_iter()
            .filter_map(|(i, v)| Some((uitslag.actueel(i, doc)?, v)))
            .collect();
        if werk.is_empty() {
            Self::lijst_verouderd(state, host, een);
            return;
        }
        let versie = uitslag.versie;
        let hierna = een.map(|een| uitslag.hierna(een));
        // Anders verdwijnt wat verplaatst is uit beeld.
        Self::toon_alle_lagen(state, host);
        let (gelukt, fouten) =
            versie::met_versie(versie, || Self::voer_voorstellen_uit(state, host, werk));
        Self::controleer_met(state, host, versie);
        // Wat is opgelost hoeft niet geselecteerd te blijven; het paneel
        // Eigenschappen zou ook de oude laag nog tonen.
        let _ = host.set_selection(&[]);
        if gelukt > 0 {
            let wat = match gelukt {
                1 => "1 voorstel".to_string(),
                n => format!("{n} voorstellen"),
            };
            Self::info(
                state,
                host,
                &format!("NLCS-controle: {wat} uitgevoerd. Terugdraaien kan met Ctrl+Z."),
            );
        }
        for reden in fouten {
            Self::error(state, host, &format!("NLCS-controle: {reden}."));
        }
        if let Some(hierna) = hierna.filter(|_| gelukt > 0) {
            Self::naar_volgende(state, host, &hierna);
        }
    }

    /// Opent na een opgeloste regel de volgende en brengt die in beeld.
    fn naar_volgende(state: &mut PluginState, host: &mut dyn HostApi, hierna: &[Bevinding]) {
        let uitslag = &mut state.controle;
        let Some(regel) = uitslag.volgende(hierna) else {
            return;
        };
        uitslag.groep = Some(Groep::van(&uitslag.bevindingen[regel]));
        uitslag.regel = Some(regel);
        let te_zien = !uitslag.bevindingen[regel].handles.is_empty();
        host.register_panel(paneel(uitslag));
        if te_zien {
            Self::toon_bevinding(state, host, &format!("bevinding_{regel}"));
        }
    }

    /// Alles van een regel staat al ergens anders: opnieuw controleren, en door
    /// naar de regel na `opgelost`.
    fn lijst_verouderd(state: &mut PluginState, host: &mut dyn HostApi, opgelost: Option<usize>) {
        let hierna = opgelost.map(|regel| state.controle.hierna(regel));
        let _ = host.set_selection(&[]);
        let versie = state.controle.versie;
        Self::controleer_met(state, host, versie);
        Self::info(
            state,
            host,
            "NLCS-controle: dit staat niet meer op die laag. De lijst is bijgewerkt.",
        );
        if let Some(hierna) = hierna {
            Self::naar_volgende(state, host, &hierna);
        }
    }

    /// Controleert volgens de versie van de tekening, of vraagt daar eerst naar.
    /// Geeft het aantal lagen, of `None` als er niet is gecontroleerd.
    pub(super) fn start_controle(state: &mut PluginState, host: &mut dyn HostApi) -> Option<usize> {
        if let Some(versie) = versie::van_tekening(host) {
            return Self::controleer_met(state, host, versie);
        }
        if host.register_panel(versievraag()) {
            host.toggle_panel(PANEEL, Some(true));
        } else {
            Self::error(state, host, "NLCS-controle: het paneel gaat niet open.");
        }
        None
    }

    /// Controleert volgens de gekozen versie en bewaart die in de tekening.
    pub(super) fn kies_controleversie(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        versie: usize,
    ) {
        if versie >= versie::VERSIES.len() || versie::van_tekening(host) == Some(versie) {
            return;
        }
        // Eerst controleren: direct na het bewaren geeft de host in deze
        // aanroep een lege tekening terug (gezien in v2026.53).
        Self::controleer_met(state, host, versie);
        if let Err(reden) = versie::bewaar_in_tekening(host, versie) {
            Self::error(
                state,
                host,
                &format!("NLCS-controle: de versie is niet in de tekening bewaard: {reden}"),
            );
        }
    }

    fn controleer_met(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        versie: usize,
    ) -> Option<usize> {
        let eigen = GlobalOverrideStore::load(&override_store_path()).unwrap_or_default();
        let (bevindingen, voorstellen, lagen, overgeslagen) = versie::met_versie(versie, || {
            let doc = host.document();
            let (bevindingen, lagen, over) = controleer(doc, &eigen);
            let voorstellen = voorstellen(doc, &eigen, &bevindingen);
            (bevindingen, voorstellen, lagen, over)
        });
        let (kop, _) = samenvatting(&bevindingen, lagen);
        let doc = host.document();
        let op_laag = bevindingen
            .iter()
            .map(|b| !b.handles.is_empty() && b.handles.iter().all(|h| staat_op(doc, *h, &b.laag)))
            .collect();
        let tab = host.tab_id();
        let vorige = std::mem::take(&mut state.controle);
        state.controle = Uitslag {
            tab,
            geisoleerd: vorige.geisoleerd.filter(|_| vorige.tab == tab),
            groep: vorige.groep.filter(|_| vorige.tab == tab),
            regel: None,
            getoond: None,
            versie,
            lagen,
            bevindingen,
            voorstellen,
            op_laag,
            overgeslagen,
        };
        if !host.register_panel(paneel(&state.controle)) {
            Self::error(state, host, "NLCS-controle: het paneel gaat niet open.");
            return None;
        }
        host.toggle_panel(PANEEL, Some(true));
        Self::info(state, host, &format!("NLCS-controle: {kop}."));
        Some(lagen)
    }

    /// Een regel aangeklikt, of het vergrootglas erachter.
    pub(super) fn toon_bevinding(state: &mut PluginState, host: &mut dyn HostApi, id: &str) {
        if id == RAPPORT {
            Self::bewaar_controlerapport(state, host);
            return;
        }
        if let Some(wat) = id.strip_prefix(LOS_OP) {
            Self::los_op(state, host, wat);
            return;
        }
        if let Some(versie) = id.strip_prefix(KNOP).and_then(|i| i.parse().ok()) {
            Self::kies_controleversie(state, host, versie);
            return;
        }
        let uitslag = &state.controle;
        if uitslag.tab != host.tab_id() {
            // De lijst is van een andere tekening.
            Self::start_controle(state, host);
            return;
        }
        let nummer = |voor: &str| id.strip_prefix(voor)?.parse::<usize>().ok();
        if let Some(groep) = nummer(GROEP).and_then(|i| Groep::ALLE.get(i)) {
            let uitslag = &mut state.controle;
            uitslag.groep = Some(*groep).filter(|g| uitslag.groep != Some(*g));
            uitslag.regel = None;
            host.register_panel(paneel(uitslag));
            return;
        }
        if let Some(regel) = nummer(REGEL) {
            let uitslag = &mut state.controle;
            uitslag.regel = Some(regel).filter(|r| uitslag.regel != Some(*r));
            host.register_panel(paneel(uitslag));
            return;
        }
        if id == TOON_ALLES {
            Self::toon_alle_lagen(state, host);
            return;
        }
        let (isoleer, nummer) = match id.strip_prefix(ISOLEER) {
            Some(nummer) => (true, Some(nummer)),
            None => (false, id.strip_prefix("bevinding_")),
        };
        let Some(nummer) = nummer
            .and_then(|i| i.parse::<usize>().ok())
            .filter(|i| *i < uitslag.bevindingen.len())
        else {
            return;
        };
        let doc = host.document();
        let Some(bevinding) = uitslag.actueel(nummer, doc) else {
            Self::lijst_verouderd(state, host, Some(nummer));
            return;
        };
        let laag = bevinding.laag.clone();
        // Eerst de vorige isolatie opheffen: anders lijkt de laag hieronder uit.
        let geisoleerd = state.controle.geisoleerd.as_ref();
        if geisoleerd.is_some_and(|(al, ..)| isoleer || *al != laag) {
            Self::toon_alle_lagen(state, host);
        }
        let doc = host.document();
        let mut plekken = plekken(doc, &bevinding.handles);
        // Nog een keer op Zoom gaat naar de volgende plek; isoleren blijft waar
        // de gebruiker al kijkt.
        let vorige = match &state.controle.getoond {
            Some((regel, layout)) if *regel == nummer => {
                plekken.iter().position(|plek| plek.layout == *layout)
            }
            _ => None,
        };
        let aantal = plekken.len();
        let nu = vorige.map_or(0, |i| (i + usize::from(!isoleer)) % aantal.max(1));
        let elders: Vec<_> = plekken
            .iter()
            .cycle()
            .skip(nu + 1)
            .take(aantal.saturating_sub(1))
            .map(|plek| plek.layout.clone())
            .collect();
        let Plek {
            layout,
            handles,
            alles,
        } = match nu < aantal {
            true => plekken.swap_remove(nu),
            false => Plek {
                layout: "Model".to_string(),
                handles: Vec::new(),
                alles: Vec::new(),
            },
        };
        let mut grens: Option<[f64; 4]> = None;
        for vak in handles
            .iter()
            .filter_map(|handle| doc.get_entity(*handle))
            .map(|entiteit| entiteit.as_entity().bounding_box())
        {
            let hoeken = [vak.min.x, vak.min.y, vak.max.x, vak.max.y];
            if hoeken.iter().all(|w| w.is_finite()) {
                let [x0, y0, x1, y1] = grens.unwrap_or(hoeken);
                grens = Some([
                    x0.min(hoeken[0]),
                    y0.min(hoeken[1]),
                    x1.max(hoeken[2]),
                    y1.max(hoeken[3]),
                ]);
            }
        }
        let (uit, bevroren) = doc
            .layers
            .get(&laag)
            .map_or((false, false), |laag| (laag.flags.off, laag.flags.frozen));
        let Some([x0, y0, x1, y1]) = grens else {
            let _ = host.set_selection(&[]);
            Self::info(
                state,
                host,
                &format!("NLCS-controle: {laag} staat niet in het model of op een layout."),
            );
            return;
        };
        let op_laag: Vec<Handle> = alles
            .into_iter()
            .filter(|handle| staat_op(doc, *handle, &laag))
            .collect();
        if let Err(reden) = Self::naar_layout(host, &layout) {
            Self::error(state, host, &format!("NLCS-controle: {reden}"));
            return;
        }
        state.controle.getoond = Some((nummer, layout.clone()));
        // Wat ruimte eromheen, ook bij een los punt of een rechte lijn.
        let rand = ((x1 - x0).max(y1 - y0) * 0.1).max(1.0);
        let venster = [x0 - rand, y0 - rand, x1 + rand, y1 + rand];
        host.execute_command(&zoomvenster(venster));
        if (uit || bevroren) && !isoleer && state.controle.geisoleerd.is_none() {
            let _ = host.set_selection(&[]);
            Self::info(
                state,
                host,
                &format!("NLCS-controle: laag {laag} staat uit, dus u ziet hem niet."),
            );
            return;
        }
        let isoleren = |host: &mut dyn HostApi| {
            if uit || bevroren {
                // Tijdelijk aan: juist nu moet te zien zijn wat erop staat.
                host.table_operation(TableOperation::LayerModify {
                    config: zichtbaarheid(&laag, false, false),
                })?;
            }
            // LAYISO werkt op de lagen van de selectie.
            host.set_selection(&op_laag)?;
            host.run_command(CommandRequest::RunQuiet {
                line: "LAYISO".to_string(),
            })
        };
        if isoleer && !op_laag.is_empty() {
            match isoleren(host) {
                Ok(_) => state.controle.geisoleerd = Some((laag, uit, bevroren)),
                Err(reden) => Self::error(state, host, &format!("NLCS-controle: {reden}")),
            }
        }
        if let Err(reden) = host.set_selection(&handles) {
            Self::error(state, host, &format!("NLCS-controle: {reden}"));
            return;
        }
        // Van een blok kent acadrust alleen het invoegpunt (`Insert::bounding_box`)
        // en de tekening kan daar ver vandaan liggen. De host zoomt op wat er
        // echt te zien is; daarna wat ruimte eromheen.
        for line in ["ZOOM OBJECT", "ZOOM SCALE 0.5X"] {
            let _ = host.run_command(CommandRequest::RunQuiet {
                line: line.to_string(),
            });
        }
        if let (false, Some(volgende)) = (isoleer, elders.first()) {
            let hier = match layout.as_str() {
                "Model" => "in het model".to_string(),
                naam => format!("op layout {naam}"),
            };
            Self::info(
                state,
                host,
                &format!(
                    "NLCS-controle: u kijkt {hier}. Nog een klik op Zoom gaat naar {volgende}."
                ),
            );
        }
    }

    /// Zet het model of een layout voor, als dat nog niet zo is.
    fn naar_layout(host: &mut dyn HostApi, layout: &str) -> Result<(), String> {
        let open = match host.system_variable("CTAB") {
            Some(HostSettingValue::Text(naam)) => naam,
            _ => "Model".to_string(),
        };
        let mut regels = Vec::new();
        if open != layout {
            // Aanhalingstekens, want een layout heet vaak "blad 1 - A0".
            regels.push(format!("-LAYOUT S \"{layout}\""));
        } else if layout != "Model" && !Self::op_papier(host) {
            // In een viewport zou ZOOM alleen het model daarin verschuiven.
            regels.push("PSPACE".to_string());
        }
        for line in regels {
            let uitkomst = host.run_command(CommandRequest::RunQuiet { line })?;
            if let Some(reden) = uitkomst.error {
                return Err(reden);
            }
        }
        Ok(())
    }

    /// Zet de lagen terug die bij het isoleren uit gingen.
    fn toon_alle_lagen(state: &mut PluginState, host: &mut dyn HostApi) {
        let Some((laag, uit, bevroren)) = state.controle.geisoleerd.take() else {
            return;
        };
        let opdracht = CommandRequest::RunQuiet {
            line: "LAYUNISO".to_string(),
        };
        let mut uitkomst = host.run_command(opdracht).map(|_| ());
        if uit || bevroren {
            let config = zichtbaarheid(&laag, uit, bevroren);
            let terug = host.table_operation(TableOperation::LayerModify { config });
            uitkomst = uitkomst.and(terug.map(|_| ()));
        }
        if let Err(reden) = uitkomst {
            Self::error(state, host, &format!("NLCS-controle: {reden}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fout(naam: &str) -> String {
        beoordeel_naam(naam).err().unwrap_or_default()
    }

    #[test]
    fn laagnamen() {
        for goed in [
            "B-OI-KL-GAS_LD-G",
            "N03-WE-VH-KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN-G",
            "X-XX-AL-AANKLEDING-G",
            "N-WE-VH-T25",
            "N-WE-VH-M",
            "X-XX-AL-M",
            "X-XX-AL-M-200",
            "N-WE-VH-M-200",
            "N-WE-VH-T25-500",
            "N-WE-VH-GOOT-M-200",
            "N-WE-VH-HULPLIJN-G",
            "N-WE-VH-KANTOPSLUITING-GV",
            "N-WE-VH-KANTOPSLUITING-T25V",
        ] {
            let naam = beoordeel_naam(goed).unwrap_or_else(|reden| panic!("{goed}: {reden}"));
            assert_eq!(naam.aanvulling, None, "{goed}");
        }
        for (naam, reden) in [
            ("MUUR", "status"),
            ("B-QQ-KL-WATER-G", "discipline QQ"),
            ("B-OI-QQ-WATER-G", "hoofdgroep QQ"),
            ("B-OI-ZZ-GRENS-G", "ZZ mag niet"),
            ("N-WE-AL-AANKLEDING-G", "alleen samen"),
            ("X-WE-VH-KANTOPSLUITING-G", "alleen samen"),
            ("B-OI-KL-WATER", "ontbreekt"),
            ("B-OI-KL-WATER-T", "teksthoogte"),
            ("B-OI-KL-WATER-Q", "-Q bestaat niet"),
            ("N-WE-VH-G-200", "-200 bestaat niet"),
            ("N-WE-VH-T26-200", "-200 bestaat niet"),
            ("B-OI-KL-WATER_A_B_C_D_E_F-G", "7 niveaus"),
            ("B-OI-KL-WATER__A-G", "leeg deel"),
        ] {
            assert!(fout(naam).contains(reden), "{naam}: {}", fout(naam));
        }
        let naam = beoordeel_naam("B-OI-KL-WATER_LOZE LEIDING-G").unwrap();
        assert!(naam.aanvulling.unwrap().contains("subobject van WATER"));
    }

    /// Elke laag die de tabellen zelf voorschrijven, is goed.
    #[test]
    fn alle_nlcs_objecten_zijn_goed() {
        for obj in nlcs_boom().iter().filter(|obj| obj.hoofdgroep != "ZZ") {
            let (status, discipline) = match obj.hoofdgroep.as_str() {
                "AL" => ("X", "XX"),
                _ => ("N", "WE"),
            };
            let laag = format!(
                "{status}-{discipline}-{}-{}-G",
                obj.hoofdgroep, obj.omschrijving
            );
            let naam = beoordeel_naam(&laag).unwrap_or_else(|reden| panic!("{laag}: {reden}"));
            assert_eq!(naam.aanvulling, None, "{laag}");
        }
    }

    #[test]
    fn een_stap_dikker_of_dunner_mag() {
        let oordeel = |nlcs, element, dikte| {
            dikte_oordeel(nlcs, element, LineWeight::Value(dikte)).map(|(soort, _)| soort)
        };
        assert_eq!(oordeel(0.35, "G", 35), None);
        for dikte in [25, 50] {
            assert_eq!(oordeel(0.35, "G", dikte), Some(Soort::Afwijking));
        }
        for dikte in [18, 30, 70] {
            assert_eq!(oordeel(0.35, "G", dikte), Some(Soort::Fout));
        }
        assert_eq!(
            dikte_oordeel(0.35, "G", LineWeight::Value(70)).unwrap().1,
            "lijndikte 0.70, hoort 0.35 (mag 0.25 t/m 0.50 zijn)"
        );
        let geen_pen = |nlcs, element, dikte| {
            let (soort, tekst) = dikte_oordeel(nlcs, element, LineWeight::Value(dikte)).unwrap();
            assert_eq!(soort, Soort::Fout);
            tekst
        };
        assert_eq!(
            geen_pen(0.18, "A", 15),
            "0.15 is geen NLCS-pendikte; kies 0.13, 0.18 of 0.25"
        );
        assert_eq!(
            geen_pen(0.35, "GD", 40),
            "0.40 is geen NLCS-pendikte; kies 0.18, 0.25, 0.35 of 0.50"
        );
        assert_eq!(
            geen_pen(0.13, "G", 15),
            "0.15 is geen NLCS-pendikte; kies 0.13 of 0.18"
        );
        let vast = dikte_oordeel(0.35, "G", LineWeight::Default).unwrap();
        assert_eq!(vast.0, Soort::Fout);
        // In doorsnede 0.50; bij dichtlopende lijnen een pen dunner dan G.
        assert_eq!(oordeel(0.50, "GD", 25), Some(Soort::Afwijking));
        assert_eq!(oordeel(0.50, "GD", 18), Some(Soort::Fout));
    }

    /// Controleert een echte tekening: `NLCS_DWG=pad cargo test -- --ignored
    /// controleer_bestand --nocapture`.
    #[test]
    #[ignore = "vraagt een tekening in NLCS_DWG"]
    fn controleer_bestand() {
        let pad = std::env::var("NLCS_DWG").unwrap();
        let doc = match pad.to_lowercase().ends_with(".dxf") {
            true => acadrust::DxfReader::from_file(&pad)
                .unwrap()
                .read()
                .unwrap(),
            false => acadrust::DwgReader::from_file(&pad)
                .unwrap()
                .read()
                .unwrap(),
        };
        let versie = std::env::var("NLCS_VERSIE").map_or(versie::BIBLIOTHEEK, |sleutel| {
            let mut versies = versie::VERSIES.iter();
            versies.position(|v| v.sleutel == sleutel).unwrap()
        });
        let (bevindingen, lagen, over) =
            versie::met_versie(versie, || controleer(&doc, &GlobalOverrideStore::default()));
        println!("{pad}: {}", samenvatting(&bevindingen, lagen).0);
        for regel in over.regels() {
            println!("Niet gecontroleerd: {regel}");
        }
        for b in &bevindingen {
            println!(
                "{:?} {:?} {} [{}] {}",
                b.soort,
                b.punt,
                b.laag,
                b.handles.len(),
                b.tekst
            );
        }
        if let Ok(doel) = std::env::var("NLCS_PDF") {
            let kop = controle_rapport::Kop {
                tekening: "voorbeeld.dwg",
                datum: "30-12-2026",
                lagen,
                objecten: aantal_objecten(&doc),
                versie,
            };
            std::fs::write(doel, controle_rapport::rapport(&kop, &bevindingen, &over)).unwrap();
        }
    }

    /// Alles wat de plugin zelf aan lagen maakt, moet foutloos zijn.
    #[test]
    fn eigen_lagen_zijn_goed() {
        let mut lagen: Vec<String> = Vec::new();
        for bron in [include_str!("dwarsprofiel.rs"), include_str!("legenda.rs")] {
            let code = bron.split("#[cfg(test)]").next().unwrap();
            for tekst in code.split('"').skip(1).step_by(2) {
                if ["N-WE-", "B-WE-", "X-XX-"]
                    .iter()
                    .any(|b| tekst.starts_with(b))
                {
                    lagen.push(tekst.replace("{hoogte}", "T25"));
                }
            }
        }
        assert!(lagen.len() > 20);
        for laag in lagen {
            // Een naam zonder element krijgt dat er in de code achter.
            let met = format!("{laag}-GD");
            let goed = beoordeel_naam(&laag).or_else(|_| beoordeel_naam(&met));
            assert!(goed.is_ok(), "{laag}: {:?}", goed.err());
        }
    }

    fn laag(naam: &str, kleur: i16, dikte: i16, lijntype: &str) -> acadrust::tables::Layer {
        let mut laag = acadrust::tables::Layer::new(naam);
        laag.color = Color::from_index(kleur);
        laag.line_weight = LineWeight::Value(dikte);
        laag.line_type = lijntype.to_string();
        laag
    }

    #[test]
    fn vindt_verkeerde_eigenschappen() {
        let mut doc = acadrust::CadDocument::new();
        let naam = "B-OI-KL-GAS_LD-G";
        doc.layers.add(laag(naam, 50, 18, "KL-GAS_LD-SO")).unwrap();
        doc.layers
            .add(laag("B-OI-KL-WATER-G", 50, 35, "CONTINUOUS"))
            .unwrap();
        let mut lijn = acadrust::entities::Line::from_points(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(1.0, 0.0, 0.0),
        );
        lijn.common.layer = naam.to_string();
        doc.add_entity(EntityType::Line(lijn.clone())).unwrap();
        lijn.common.color = Color::from_index(1);
        doc.add_entity(EntityType::Line(lijn)).unwrap();

        // De lege laag WATER telt niet mee.
        let (bevindingen, lagen, over) = controleer(&doc, &GlobalOverrideStore::default());
        assert_eq!(over, Overgeslagen::default());
        assert_eq!(lagen, 1);
        let gevonden: Vec<_> = bevindingen
            .iter()
            .map(|b| (b.soort, b.punt, b.tekst.as_str()))
            .collect();
        assert_eq!(
            gevonden,
            [
                (
                    Soort::Fout,
                    Punt::VolgensLaag,
                    "1 object met een eigen kleur, in plaats van Volgens laag"
                ),
                (Soort::Afwijking, Punt::Kleur, "kleur 50, standaard 40"),
            ]
        );
        assert_eq!(bevindingen[0].handles.len(), 1);

        // Een eigen keuze in de plugin staat erbij.
        let mut eigen = GlobalOverrideStore::default();
        let keuze = nlcs_core::overrides::PropertyOverride {
            kleur: Some(50),
            ..Default::default()
        };
        eigen.set(naam, keuze);
        let (bevindingen, ..) = controleer(&doc, &eigen);
        assert_eq!(bevindingen[1].tekst, "kleur 50, standaard 40 (eigen keuze)");
    }
    /// Een lijn op `laag` in een nieuwe tekening.
    fn met_lijn(laag: acadrust::tables::Layer, pas: impl Fn(&mut EntityType)) -> Vec<Bevinding> {
        let mut doc = acadrust::CadDocument::new();
        let mut lijn = EntityType::Line(Line::new());
        lijn.common_mut().layer = laag.name.clone();
        pas(&mut lijn);
        doc.layers.add(laag).unwrap();
        doc.add_entity(lijn).unwrap();
        controleer(&doc, &GlobalOverrideStore::default()).0
    }

    #[test]
    fn eigen_kleur_gelijk_aan_de_laag_is_een_afwijking() {
        let kabel = || laag("B-OI-KL-GAS_LD-G", 40, 18, "KL-GAS_LD-SO");
        assert_eq!(met_lijn(kabel(), |_| ()), []);
        let uit = met_lijn(kabel(), |e| {
            e.common_mut().color = Color::from_index(40);
            e.common_mut().linetype = "KL-GAS_LD-SO".to_string();
        });
        let soorten: Vec<_> = uit.iter().map(|b| (b.soort, b.punt)).collect();
        assert_eq!(soorten, [(Soort::Afwijking, Punt::VolgensLaag); 2]);
        let uit = met_lijn(kabel(), |e| e.common_mut().color = Color::from_index(1));
        assert_eq!(uit[0].soort, Soort::Fout);

        // Een verkeersbord heeft vaste kleuren.
        let mut bord = Insert::new("N-SVW-VERKEERSTEKEN_BORD_A01_030-SO", Vector3::ZERO);
        bord.common.color = Color::from_index(1);
        let laag = laag("N-WE-VW-VERKEERSTEKEN_BORD-S", 7, 25, "CONTINUOUS");
        let eigen = eigen_uiterlijk(&EntityType::Insert(bord), &laag, |_| None);
        assert_eq!(eigen, [None; 3]);
    }

    #[test]
    fn eigen_laag_krijgt_de_vaste_waarden_van_het_element() {
        let naam = "N-WE-VH-VERHARDING_TEGEL-A";
        assert_eq!(
            vaste_waarden("A", "N"),
            (Some(0.18), Some("CONTINUOUS".into()))
        );
        assert_eq!(vaste_waarden("S", "B").0, Some(0.18));
        assert_eq!(vaste_waarden("G", "N"), (None, None));
        let punten = |dikte, lijntype| -> Vec<_> {
            met_lijn(laag(naam, 3, dikte, lijntype), |_| ())
                .iter()
                .map(|b| (b.soort, b.punt))
                .collect()
        };
        let eigen = (Soort::Afwijking, Punt::Laagnaam);
        assert_eq!(punten(18, "Continuous"), [eigen]);
        assert_eq!(
            punten(70, "ZZ-HIDDEN-SO"),
            [
                (Soort::Fout, Punt::Lijntype),
                (Soort::Fout, Punt::Lijndikte),
                eigen
            ]
        );
    }

    #[test]
    fn een_onbekende_bewerking_krijgt_advies() {
        let reden = |laag| {
            beoordeel_naam(laag)
                .ok()
                .unwrap()
                .aanvulling
                .unwrap_or_default()
        };
        for laag in [
            "N-WE-RI-HWA_KOLK-TROTTOIR-S",
            "N-WE-GW-GROND-GROENVAK-A",
            "N-WE-VH-VERHARDING_TEGEL-GRIJS60-A",
        ] {
            assert!(reden(laag).ends_with("underscore"), "{laag}");
        }
        for laag in [
            "N-WE-VH-KANTOPSLUITING_EIGEN-OPNIEUW STELLEN-G",
            "N-WE-VH-VERHARDING_TEGEL-A",
        ] {
            assert!(!reden(laag).contains("underscore"), "{laag}");
        }
    }

    #[test]
    fn overgeslagen_staat_erbij_met_aantallen() {
        assert!(Overgeslagen::default().regels().is_empty());
        let over = Overgeslagen {
            foute_lagen: 1,
            op_foute_lagen: 3,
            naamloos: 2,
            zonder_tabel: 4,
            zonder_schaal: 1,
        };
        let regels = over.regels();
        assert!(regels[0].starts_with("3 objecten op 1 laag"));
        assert!(regels[1].starts_with("4 lagen"));
        assert!(regels[2].starts_with("2 blokken"));
        assert!(regels[3].contains("1 tekst:"));
    }
    /// Een fietspadas is in 5.0.2 kleur 50 en in 5.2 kleur 40.
    #[test]
    fn controleert_volgens_de_gekozen_versie() {
        let mut doc = acadrust::CadDocument::new();
        let naam = "B-WE-AM-AS_PAD_FIETSPAD_RECHT-G";
        let mut lijn = EntityType::Line(Line::new());
        lijn.common_mut().layer = naam.to_string();
        let as_502 = versie::met_versie(0, || {
            let hoort = beoordeel_naam(naam).ok().unwrap().object.unwrap();
            hoort.eigenschappen.bestaand.clone()
        });
        doc.layers
            .add(laag(
                naam,
                50,
                (as_502.lijndikte * 100.0).round() as i16,
                &as_502.lijntype,
            ))
            .unwrap();
        doc.add_entity(lijn).unwrap();
        let kleuren = |versie| {
            let (uit, ..) =
                versie::met_versie(versie, || controleer(&doc, &GlobalOverrideStore::default()));
            uit.iter().filter(|b| b.punt == Punt::Kleur).count()
        };
        assert_eq!((kleuren(0), kleuren(1)), (0, 1));
    }

    #[test]
    fn een_symbool_uit_5_0_2_komt_uit_de_tabel() {
        versie::met_versie(0, || {
            let namen: HashSet<String> = alle_symbolen().into_iter().map(|s| s.name).collect();
            assert!(namen.contains("V-SRI-AFSCHEIDER_IBA-SO"));
        });
    }
}
