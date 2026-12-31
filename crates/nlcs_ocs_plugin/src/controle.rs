//! NLCS-controle van de tekening, volgens "Checklist controle tooling NLCS
//! tekeningen" (requirementssoftware 5.2, §2.4). Hier de lagen en de objecten
//! met een eigen kleur, lijntype of dikte; alleen lagen waar iets op staat. Wat
//! erop staat gaat via `controle_inhoud.rs`, het rapport via `controle_rapport.rs`.

use super::*;
use nlcs_core::properties::Eigenschappen;
use ocs_plugin_api::dialog::{RowIcon, TextStyle};
use std::collections::BTreeMap;

pub(super) const CMD_CONTROLE: &str = "NLCS_CONTROLE";
pub(super) const PANEEL: &str = "nlcs_controle";
pub(super) const ICOON: &str =
    r##"<path d="M5 4H15L19 8V20H5Z"/><path stroke="#5faf5f" d="M8.5 13.5L11 16L15.5 10.5"/>"##;

const RAPPORT: &str = "controle_rapport";

/// Zoveel regels toont het paneel; een langere lijst werkt niet prettig.
const MAX_REGELS: usize = 200;
/// Een OBJECT met hoogstens vijf SUBOBJECTEN (Formele Beschrijving §5.2.1,
/// kolom H t/m R).
const MAX_NIVEAUS: usize = 6;

/// De norm maakt zelf dit onderscheid: "moet" en "mag nooit" tegenover "is
/// toegestaan".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Soort {
    /// Mag niet volgens de NLCS.
    Fout,
    /// Anders dan de tabellen van de NLCS, en dat mag.
    Afwijking,
}

impl Soort {
    pub(super) const ALLE: [Self; 2] = [Self::Fout, Self::Afwijking];

    pub(super) fn kop(self) -> &'static str {
        match self {
            Self::Fout => "Fout: mag niet",
            Self::Afwijking => "Afwijking: mag wel",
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
    pub(super) const ALLE: [Self; 11] = [
        Self::Laagnaam,
        Self::Algemeen,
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
            (Self::VolgensLaag, _) => {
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
                "Eigen symbolen en arceringen zijn toegestaan met een naam volgens de NLCS. Lever de definitie van een eigen arcering mee (FB 3.5.5 en 3.5.6)."
            }
            (Self::Teksthoogte, _) => {
                "De teksthoogte op papier hoort bij het element, zoals 2,5 mm bij T25 (FB 4.6.2)."
            }
            (Self::Stijlnaam, _) => {
                "Tekst- en maatstijlen hebben een vaste opbouw van de naam (FB 4.5.12 en 4.6.7)."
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

/// Wat er de laatste keer gevonden is, voor de knop Toon.
#[derive(Default)]
pub(super) struct Uitslag {
    tab: u64,
    bevindingen: Vec<Bevinding>,
}

impl Uitslag {
    pub(super) fn bevindingen(&self) -> &[Bevinding] {
        &self.bevindingen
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
        aanvulling = Some(match ouder {
            Some(ouder) if ouder == basis => {
                format!("bewerking {bewerking} staat niet in de NLCS bij {ouder}")
            }
            Some(ouder) => format!("subobject van {ouder}, niet in de NLCS"),
            None => format!(
                "object {} staat niet in de NLCS bij hoofdgroep {}",
                laag.object, laag.hoofdgroep
            ),
        });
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
struct Hoort {
    nlcs: Eigenschappen,
    /// Met de afspraak van het bedrijf en de eigen keuze erin.
    eigen: Eigenschappen,
    vulling: bool,
}

fn hoort(naam: &Naam, laagnaam: &str, eigen: &GlobalOverrideStore) -> Option<Hoort> {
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
fn dikte_oordeel(nlcs: f64, element: &str, dikte: LineWeight) -> Option<(Soort, String)> {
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
    Some((
        Soort::Fout,
        format!(
            "lijndikte {dikte:.2}, hoort {nlcs:.2} (mag {:.2} t/m {:.2} zijn)",
            mag[0],
            mag[mag.len() - 1]
        ),
    ))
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
/// "Volgens laag", en daardoor anders zijn dan hun laag.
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
    let kleur =
        matches!(gemeen.color, Color::Index(_) | Color::Rgb { .. }) && gemeen.color != laag.color;
    let lijntype =
        lijn && vast(&gemeen.linetype) && !zelfde_lijntype(&gemeen.linetype, &laag.line_type);
    let eigen_dikte = lijn
        && matches!(gemeen.line_weight, LineWeight::Value(_))
        && gemeen.line_weight != laag.line_weight;
    [
        kleur.then_some(Soort::Fout),
        lijntype.then_some(Soort::Fout),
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

/// Alle bevindingen, fouten eerst, en hoeveel lagen er gecontroleerd zijn.
fn controleer(doc: &acadrust::CadDocument, eigen: &GlobalOverrideStore) -> (Vec<Bevinding>, usize) {
    let mut uit = Vec::new();
    let mut aantal = 0;
    let mut inhoud = controle_inhoud::Inhoud::nieuw();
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
        // Een lijndikte mag ook per object een stap afwijken (§3.5.2d).
        let dikte = |dikte| {
            let nlcs = hoort.as_ref().map(|hoort| hoort.nlcs.lijndikte);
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
            let (punt, tekst) = match soort {
                Soort::Fout => (Punt::VolgensLaag, "in plaats van Volgens laag"),
                Soort::Afwijking => (Punt::Lijndikte, "een stap dunner of dikker"),
            };
            let tekst = format!("{} met een eigen {wat}, {tekst}", objecten(handles.len()));
            meld(soort, punt, tekst, &handles);
        }
        uit.extend(inhoud.laag(&naam, &entiteiten));
    }
    uit.extend(inhoud.stijlen(doc));
    uit.sort_by_key(|bevinding| (bevinding.soort, bevinding.punt));
    (uit, aantal)
}

/// Hoeveel objecten er zijn bekeken.
pub(super) fn aantal_objecten(doc: &acadrust::CadDocument) -> usize {
    per_laag(doc).values().map(Vec::len).sum()
}

fn samenvatting(bevindingen: &[Bevinding], lagen: usize) -> (String, TextStyle) {
    let tel = |soort| bevindingen.iter().filter(|b| b.soort == soort).count();
    let lagen = match lagen {
        0 => {
            return (
                "Er staat nog niets in de tekening.".to_string(),
                TextStyle::Muted,
            )
        }
        1 => "1 laag".to_string(),
        n => format!("{n} lagen"),
    };
    let (fout, stijl) = match tel(Soort::Fout) {
        0 => ("geen fouten".to_string(), TextStyle::Success),
        n => (Soort::Fout.aantal(n), TextStyle::Danger),
    };
    let mag = match tel(Soort::Afwijking) {
        0 => String::new(),
        1 => ", 1 afwijking die mag".to_string(),
        n => format!(", {n} afwijkingen die mogen"),
    };
    (format!("{lagen}, {fout}{mag}"), stijl)
}

fn paneel(bevindingen: &[Bevinding], lagen: usize) -> PanelDef {
    let tekst = |text: String, style| DialogControl::StyledText {
        text,
        style,
        align_h: None,
    };
    let (kop, stijl) = samenvatting(bevindingen, lagen);
    let mut paneel = PanelDef::new(PANEEL, "NLCS-controle")
        .with_style(PanelStyle::Form)
        .with_width(460.0)
        .with_icon(IconKind::Svg(include_bytes!(
            "../assets/icons/controle.svg"
        )))
        .with_control(tekst(kop, stijl))
        .with_control(tekst(
            format!("Gecontroleerd op {NLCS_DATA_VERSIE}"),
            TextStyle::Muted,
        ));
    let mut vorige = None;
    for (i, bevinding) in bevindingen.iter().take(MAX_REGELS).enumerate() {
        let (soort, punt) = (bevinding.soort, bevinding.punt);
        let nu = Some((soort, punt));
        if nu != vorige {
            if vorige.map(|(soort, _)| soort) != Some(soort) {
                let aantal = bevindingen.iter().filter(|b| b.soort == soort).count();
                paneel = paneel.with_control(tekst(
                    format!("{} ({aantal})", soort.kop()),
                    TextStyle::Heading,
                ));
            }
            let stijl = match soort {
                Soort::Fout => TextStyle::Danger,
                Soort::Afwijking => TextStyle::Success,
            };
            paneel = paneel
                .with_control(tekst(punt.naam().to_string(), stijl))
                .with_control(tekst(punt.regel(soort).to_string(), TextStyle::Muted));
            vorige = nu;
        }
        paneel = paneel.with_control(DialogControl::ListRow {
            id: format!("bevinding_{i}"),
            title: bevinding.laag.clone(),
            detail: Some(bevinding.tekst.clone()),
            detail_style: TextStyle::Normal,
            mark: None,
            note: None,
            button: Some(format!("Toon {}", objecten(bevinding.handles.len()))),
            icon: Some(RowIcon::ZoomTo),
            tree: ListTreeRow::default(),
            heads_group: false,
        });
    }
    if let Some(rest) = bevindingen.len().checked_sub(MAX_REGELS).filter(|n| *n > 0) {
        paneel = paneel.with_control(tekst(
            format!("En nog {rest}. Los eerst de fouten hierboven op."),
            TextStyle::Muted,
        ));
    }
    if lagen > 0 {
        paneel = paneel.with_footer(DialogControl::Button {
            id: RAPPORT.to_string(),
            label: "Rapport opslaan (PDF)".to_string(),
            action: None,
            align_h: None,
            width: None,
        });
    }
    paneel.with_footer(DialogControl::Button {
        id: "controle_opnieuw".to_string(),
        label: "Opnieuw controleren".to_string(),
        action: Some(CMD_CONTROLE.to_string()),
        align_h: None,
        width: None,
    })
}

impl NlcsOpentoolPlugin {
    /// Het aantal lagen, of `None` als het paneel niet opengaat.
    pub(super) fn start_controle(state: &mut PluginState, host: &mut dyn HostApi) -> Option<usize> {
        let eigen = GlobalOverrideStore::load(&override_store_path()).unwrap_or_default();
        let (bevindingen, lagen) = controleer(host.document(), &eigen);
        let (kop, _) = samenvatting(&bevindingen, lagen);
        if !host.register_panel(paneel(&bevindingen, lagen)) {
            Self::error(state, host, "NLCS-controle: het paneel gaat niet open.");
            return None;
        }
        host.toggle_panel(PANEEL, Some(true));
        state.controle = Uitslag {
            tab: host.tab_id(),
            bevindingen,
        };
        Self::info(state, host, &format!("NLCS-controle: {kop}."));
        Some(lagen)
    }

    /// Een regel aangeklikt, of het vergrootglas erachter.
    pub(super) fn toon_bevinding(state: &mut PluginState, host: &mut dyn HostApi, id: &str) {
        if id == RAPPORT {
            Self::bewaar_controlerapport(state, host);
            return;
        }
        let uitslag = &state.controle;
        if uitslag.tab != host.tab_id() {
            // De lijst is van een andere tekening.
            Self::start_controle(state, host);
            return;
        }
        let Some(bevinding) = id
            .strip_prefix("bevinding_")
            .and_then(|i| i.parse::<usize>().ok())
            .and_then(|i| uitslag.bevindingen.get(i))
        else {
            return;
        };
        let laag = bevinding.laag.clone();
        let doc = host.document();
        let model: HashSet<Handle> = doc
            .model_space_entities()
            .map(|entiteit| entiteit.common().handle)
            .collect();
        let handles: Vec<Handle> = bevinding
            .handles
            .iter()
            .copied()
            .filter(|handle| model.contains(handle))
            .collect();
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
        let uit = doc
            .layers
            .get(&laag)
            .is_some_and(|laag| laag.flags.off || laag.flags.frozen);
        let Some([x0, y0, x1, y1]) = grens else {
            Self::info(
                state,
                host,
                &format!("NLCS-controle: {laag} staat alleen op een layout, of is er niet meer."),
            );
            return;
        };
        // Wat ruimte eromheen, ook bij een los punt of een rechte lijn.
        let rand = ((x1 - x0).max(y1 - y0) * 0.1).max(1.0);
        host.execute_command(&format!(
            "ZOOM W {},{} {},{}",
            x0 - rand,
            y0 - rand,
            x1 + rand,
            y1 + rand
        ));
        if uit {
            Self::info(
                state,
                host,
                &format!("NLCS-controle: laag {laag} staat uit, dus u ziet hem niet."),
            );
        } else if let Err(reden) = host.set_selection(&handles) {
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
        let doc = acadrust::DwgReader::from_file(&pad)
            .unwrap()
            .read()
            .unwrap();
        let (bevindingen, lagen) = controleer(&doc, &GlobalOverrideStore::default());
        println!("{pad}: {}", samenvatting(&bevindingen, lagen).0);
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
            };
            std::fs::write(doel, controle_rapport::rapport(&kop, &bevindingen)).unwrap();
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
        let (bevindingen, lagen) = controleer(&doc, &GlobalOverrideStore::default());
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
        let (bevindingen, _) = controleer(&doc, &eigen);
        assert_eq!(bevindingen[1].tekst, "kleur 50, standaard 40 (eigen keuze)");
    }
}
