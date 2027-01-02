//! Bij elke fout uit de NLCS-controle een voorstel, en het uitvoeren ervan.
//! Wat niet zeker is, is een schatting met een keuzelijst: de gebruiker beslist.

use super::controle::{beoordeel_naam, dikte_oordeel, hoort, vaste_waarden};
use super::controle::{Bevinding, Naam, Punt, Soort};
use super::controle_inhoud::{maatstijl, tekststijl};
use super::controle_inhoud::{noemer_van, objecten_bij_symbool, soort_object, BETER_OP_S, HOOGTES};
use super::controle_schatting::{inhoud, objecten_van, schat, Basis, Gebruik};
use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Voorstel {
    /// De laag krijgt deze naam. Bestaat die al, dan gaan de objecten erheen.
    Hernoem(String),
    Lijntype(String),
    Lijndikte(f64),
    /// "kleur", "lijntype" of "lijndikte" weer volgens de laag.
    VolgensLaag(&'static str),
    /// Alleen de gevonden objecten naar deze laag.
    Verplaats(String),
    /// De hoogte op papier, en de schaal als de stijl die niet noemt.
    Teksthoogte(f64, Option<f64>),
    /// Hetzelfde symbool, in de versie voor deze status.
    Symbool(String),
    Stijlnaam(TableStyleKind, String),
    /// Elk object naar het element dat erbij past: lijnen op -G, tekst op -T25.
    Verdeel(Basis),
    /// Naar het object dat de gebruiker in het paneel kiest.
    Kies,
    /// Een van deze; de gebruiker kan een andere kiezen.
    Keuze {
        opties: Vec<(Voorstel, String)>,
        /// Het onderwerp is niet te zien; het is een algemeen object.
        onbekend: bool,
        gekozen: usize,
        /// Niet zeker: gaat niet mee met alles tegelijk.
        schatting: bool,
        /// Wat er op de laag staat.
        inhoud: String,
    },
    /// Alleen uitleg, geen knop.
    Advies(&'static str),
}

impl Voorstel {
    /// Of het zonder keuze van de gebruiker kan.
    pub(super) fn zeker(&self) -> bool {
        match self {
            Self::Kies | Self::Advies(_) => false,
            Self::Keuze { schatting, .. } => !schatting && self.actief().zeker(),
            _ => true,
        }
    }

    /// Wat er nu gekozen is.
    pub(super) fn actief(&self) -> &Self {
        match self {
            Self::Keuze {
                opties, gekozen, ..
            } => opties.get(*gekozen).map_or(self, |(voorstel, _)| voorstel),
            _ => self,
        }
    }

    pub(super) fn knop(&self) -> Option<&'static str> {
        match self {
            Self::Advies(_) => None,
            Self::Keuze { .. } => Some("Zet op laag"),
            _ => Some("Los op"),
        }
    }

    pub(super) fn tekst(&self) -> String {
        match self {
            Self::Hernoem(naar) => format!("Hernoem de laag naar {naar}"),
            Self::Lijntype(naam) => format!("Geef de laag lijntype {naam}"),
            Self::Lijndikte(dikte) => format!("Geef de laag lijndikte {dikte:.2}"),
            Self::VolgensLaag(wat) => format!("Zet de {wat} op Volgens laag"),
            Self::Verplaats(naar) => format!("Zet op laag {naar}"),
            Self::Teksthoogte(mm, _) => format!("Maak de tekst {mm:.1} mm hoog op papier"),
            Self::Symbool(naam) => format!("Vervang door {naam}"),
            Self::Stijlnaam(_, naar) => format!("Hernoem de stijl naar {naar}"),
            Self::Verdeel(basis) => format!("Zet op laag {}", basis.naam),
            Self::Kies => "Het object dat op de tab Tekenen gekozen is".to_string(),
            Self::Keuze { opties, inhoud, .. } => {
                let namen: Vec<_> = opties.iter().map(|(_, naam)| naam.as_str()).collect();
                format!("{} [{inhoud}]", namen.join(" | "))
            }
            Self::Advies(tekst) => (*tekst).to_string(),
        }
    }
}

/// Het element waar dit soort object op hoort. Bij tekst hangt het van de hoogte af.
fn element_voor(wat: &str) -> Option<&'static str> {
    Some(match wat {
        "lijnwerk" => "G",
        "symbool of blok" => "S",
        "arcering" => "A",
        "vlakvulling" => "V",
        "maatvoering" => "M",
        _ => return None,
    })
}

/// Een goede naam voor een laag met een foute naam. Alleen vaste reparaties, en
/// alleen als de uitkomst volgens de NLCS is opgebouwd. `element` is wat erop staat.
fn herstel_naam(laag: &str, discipline: Option<&str>, element: Option<&str>) -> Option<String> {
    let mut delen: Vec<String> = laag.split('-').map(|d| d.trim().to_string()).collect();
    let status = delen.first()?.to_uppercase();
    let letter = status.get(..1)?.to_string();
    delen[0] = match status.get(1..)?.parse::<u8>() {
        Ok(nummer @ 1..=99) => format!("{letter}{nummer:02}"),
        _ => status,
    };
    let tweede = delen.get(1)?.to_uppercase();
    let bekend = |codes: &[String], code: &str| codes.iter().any(|c| c == code);
    if bekend(discipline_codes(), &tweede) {
        delen[1] = tweede;
    } else if bekend(hoofdgroep_codes(), &tweede) {
        // De discipline is vergeten: N-GR-GROENVAK-G.
        delen[1] = tweede;
        delen.insert(1, discipline?.to_string());
    }
    if let Some(groep) = delen.get_mut(2) {
        *groep = groep.to_uppercase();
    }
    if delen.get(2).is_some_and(|groep| groep == "AL") {
        delen[0] = "X".to_string();
        delen[1] = "XX".to_string();
    }
    for deel in delen.iter_mut().skip(3) {
        while deel.contains("__") {
            *deel = deel.replace("__", "_");
        }
        *deel = deel.trim_matches('_').to_string();
    }
    delen.retain(|deel| !deel.is_empty());
    let mut kansen = vec![delen.join("-")];
    let (laatste, rest) = delen.split_last()?;
    let is_element = |deel: &str| {
        let hoogte = HOOGTES.iter().any(|(code, _)| *code == deel);
        hoogte
            || matches!(
                deel,
                "G" | "S" | "A" | "V" | "M" | "GD" | "SD" | "AD" | "GN"
            )
    };
    let voorlaatste = rest.last().filter(|deel| is_element(deel));
    if let Some(voorlaatste) = voorlaatste {
        // Er staat nog iets achter het element: een schaal die daar niet mag, of
        // een deel van de naam.
        if laatste.chars().all(|c| c.is_ascii_digit()) {
            kansen.push(rest.join("-"));
        } else {
            let object = rest[..rest.len() - 1].join("-");
            kansen.push(format!("{object}_{laatste}-{voorlaatste}"));
        }
    } else if laatste
        .strip_suffix('D')
        .is_some_and(|hoogte| hoogte.starts_with('T') && is_element(hoogte))
    {
        // Tekst heeft geen doorsnede: T25D.
        kansen.push(kansen[0].trim_end_matches('D').to_string());
    } else if let Some(element) = element.filter(|_| !is_element(laatste) && delen.len() > 3) {
        // Zonder element, of met een element dat niet bestaat.
        if delen.len() > 4 && laatste.len() <= 4 {
            kansen.push(format!("{}-{element}", rest.join("-")));
        }
        kansen.push(format!("{}-{element}", delen.join("-")));
    }
    kansen
        .into_iter()
        .find(|naam| naam != laag && beoordeel_naam(naam).is_ok())
}

/// Dezelfde laag met een ander element, in aanzicht of in doorsnede.
fn met_element(naam: &Naam, element: &str) -> Option<String> {
    let plek = naam.laagnaam.rfind(&format!("-{}", naam.element))?;
    let doorsnede = naam.element.ends_with('D') && matches!(element, "G" | "S" | "A");
    let letter = if doorsnede { "D" } else { "" };
    let nieuw = format!("{}-{element}{letter}", &naam.laagnaam[..plek]);
    beoordeel_naam(&nieuw).is_ok().then_some(nieuw)
}

/// Wat er over de hele tekening bekend moet zijn om een voorstel te doen.
struct Tekening<'a> {
    doc: &'a acadrust::CadDocument,
    eigen: &'a GlobalOverrideStore,
    gebruik: Gebruik,
    /// De schaal, als alle stijlen in de tekening dezelfde noemen.
    schaal: Option<f64>,
    symbolen: Vec<SymbolEntry>,
}

impl Tekening<'_> {
    fn objecten<'b>(&'b self, bevinding: &'b Bevinding) -> impl Iterator<Item = &'b EntityType> {
        let handles = bevinding.handles.iter();
        handles.filter_map(|handle| self.doc.get_entity(*handle))
    }

    /// De hoogtecode van een tekst, zoals T25: uit de stijl, of uit de hoogte.
    fn tekstcode(&self, entiteit: &EntityType) -> Option<&'static str> {
        let (stijl, hoogte) = match entiteit {
            EntityType::Text(t) => (&t.style, t.height),
            EntityType::MText(t) => (&t.style, t.height),
            _ => return None,
        };
        let gelezen = tekststijl(stijl).ok().flatten();
        if let Some(stijl) = gelezen {
            return Some(stijl.hoogte.0);
        }
        let papier = hoogte / self.schaal?;
        let past = HOOGTES.iter().find(|(_, mm)| (mm - papier).abs() <= 0.05);
        past.map(|(code, _)| *code)
    }

    /// Het ene element waar alles in `bevinding` op past.
    fn element(&self, bevinding: &Bevinding) -> Option<&'static str> {
        let mut uit = None;
        for entiteit in self.objecten(bevinding) {
            let element = match soort_object(entiteit)? {
                "tekst" => self.tekstcode(entiteit)?,
                wat => element_voor(wat)?,
            };
            if *uit.get_or_insert(element) != element {
                return None;
            }
        }
        uit
    }

    /// Het element voor dit object op deze laag.
    fn element_op(&self, entiteit: &EntityType, basis: &Basis) -> String {
        let naam = beoordeel_naam(&format!("{}-G", basis.naam)).ok();
        let element = match soort_object(entiteit) {
            Some("tekst") => return self.tekstcode(entiteit).unwrap_or("T25").to_string(),
            // Een blok mag ook op -G, voor een object zonder symbolen.
            Some("symbool of blok") => {
                let object = naam.and_then(|naam| naam.object);
                let kan = object.is_none_or(|obj| obj.elementen.iter().any(|e| e == "S"));
                if kan {
                    "S"
                } else {
                    "G"
                }
            }
            Some(wat) => element_voor(wat).unwrap_or("G"),
            None => "G",
        };
        let letter = match element {
            "G" | "S" | "A" if basis.doorsnede => "D",
            _ => "",
        };
        format!("{element}{letter}")
    }

    fn omschrijf(&self, basis: &Basis, objecten: &[&EntityType]) -> String {
        let elementen: BTreeSet<_> = objecten.iter().map(|e| self.element_op(e, basis)).collect();
        let elementen: Vec<_> = elementen.into_iter().collect();
        match elementen.as_slice() {
            [een] => format!("{}-{een}", basis.naam),
            _ => format!("{} (-{})", basis.naam, elementen.join(", -")),
        }
    }

    /// Het voorstel met de andere mogelijkheden erbij.
    fn keuze(&self, bevinding: &Bevinding, zeker: Option<Voorstel>) -> Voorstel {
        let objecten = objecten_van(self.doc, bevinding);
        let mut opties: Vec<(Voorstel, String)> = Vec::new();
        let mut schatting = zeker.is_none();
        if let Some(voorstel) = zeker {
            let naam = match &voorstel {
                Voorstel::Hernoem(naam) | Voorstel::Verplaats(naam) => naam.clone(),
                ander => ander.tekst(),
            };
            opties.push((voorstel, naam));
        }
        let mut bases = Vec::new();
        match beoordeel_naam(&bevinding.laag) {
            // De naam is goed, alleen het element niet.
            Ok(naam) if opties.is_empty() && bevinding.punt == Punt::Element => {
                if let Some(plek) = naam.laagnaam.rfind(&format!("-{}", naam.element)) {
                    bases.push(Basis {
                        naam: naam.laagnaam[..plek].to_string(),
                        doorsnede: naam.element.ends_with('D'),
                    });
                    schatting = objecten
                        .iter()
                        .any(|e| soort_object(e) == Some("tekst") && self.tekstcode(e).is_none());
                }
            }
            _ => {}
        }
        let kan = |basis: &Basis| {
            let naar = |e: &&EntityType| format!("{}-{}", basis.naam, self.element_op(e, basis));
            objecten.iter().all(|e| beoordeel_naam(&naar(e)).is_ok())
        };
        bases.retain(kan);
        let mut onbekend = false;
        if bases.is_empty() && opties.is_empty() {
            let gevonden = schat(&bevinding.laag, &objecten, &self.gebruik);
            (bases, onbekend) = (gevonden.bases, gevonden.onbekend);
            bases.retain(kan);
            schatting = true;
        }
        for basis in bases {
            let naam = self.omschrijf(&basis, &objecten);
            if !opties.iter().any(|(_, al)| *al == naam) {
                opties.push((Voorstel::Verdeel(basis), naam));
            }
        }
        opties.push((Voorstel::Kies, "Object van de tab Tekenen".to_string()));
        Voorstel::Keuze {
            schatting: schatting || opties.len() == 1,
            opties,
            onbekend,
            gekozen: 0,
            inhoud: inhoud(&objecten),
        }
    }

    /// Een blok dat beter op -S staat. Mag blijven staan, dus nooit vanzelf.
    fn naar_s(&self, bevinding: &Bevinding) -> Option<Voorstel> {
        let naam = beoordeel_naam(&bevinding.laag).ok()?;
        let naar = met_element(&naam, "S")?;
        let mut keuze = self.keuze(bevinding, Some(Voorstel::Verplaats(naar)));
        if let Voorstel::Keuze { schatting, .. } = &mut keuze {
            *schatting = true;
        }
        Some(keuze)
    }

    /// De laag met de schaal die de stijl noemt. Of de laag of de stijl verkeerd is,
    /// weet alleen de gebruiker; dus nooit vanzelf.
    fn andere_schaal(&self, bevinding: &Bevinding) -> Option<Voorstel> {
        let kaal = zonder_schaal(&bevinding.laag);
        // Annotatief: dezelfde laag zonder schaal is altijd goed.
        if bevinding.soort == Soort::Fout {
            let naar = Voorstel::Verplaats(kaal.to_string());
            return Some(self.keuze(bevinding, Some(naar)));
        }
        let (maat, stijl) = match self.objecten(bevinding).next()? {
            EntityType::Dimension(d) => (true, &d.base().style_name),
            EntityType::Text(t) => (false, &t.style),
            EntityType::MText(t) => (false, &t.style),
            _ => return None,
        };
        let naar = format!("{kaal}-{}", noemer_van(maat, stijl)?);
        let mut keuze = self.keuze(bevinding, Some(Voorstel::Verplaats(naar)));
        if let Voorstel::Keuze { schatting, .. } = &mut keuze {
            *schatting = true;
        }
        Some(keuze)
    }

    fn laageigenschap(&self, bevinding: &Bevinding) -> Option<Voorstel> {
        let naam = beoordeel_naam(&bevinding.laag).ok()?;
        let hoort = hoort(&naam, &bevinding.laag, self.eigen);
        let (dikte, lijntype) = match &hoort {
            Some(h) => (Some(h.nlcs.lijndikte), Some(h.eigen.lijntype.clone())),
            None => vaste_waarden(&naam.element, &naam.laag.status),
        };
        if bevinding.punt == Punt::Lijntype {
            return Some(Voorstel::Lijntype(match lijntype?.trim() {
                "" => "Continuous".to_string(),
                naam => naam.to_string(),
            }));
        }
        let nlcs = dikte?;
        // De eigen dikte van de gebruiker of het bedrijf, als die mag.
        let eigen = hoort.map(|h| h.eigen.lijndikte).filter(|eigen| {
            let waarde = LineWeight::from_value((eigen * 100.0).round() as i16);
            dikte_oordeel(nlcs, &naam.element, waarde).is_none_or(|(s, _)| s != Soort::Fout)
        });
        Some(Voorstel::Lijndikte(eigen.unwrap_or(nlcs)))
    }

    fn teksthoogte(&self, bevinding: &Bevinding) -> Option<Voorstel> {
        let naam = beoordeel_naam(&bevinding.laag).ok()?;
        let eerste = self.objecten(bevinding).next()?;
        let stijl = match eerste {
            EntityType::Text(t) => &t.style,
            EntityType::MText(t) => &t.style,
            _ => return None,
        };
        let stijl = tekststijl(stijl).ok().flatten();
        if let Some(stijl) = stijl.as_ref().filter(|s| s.hoogte.0 != naam.element) {
            // De stijl is voor een andere hoogte: dan hoort hij op die laag.
            return met_element(&naam, stijl.hoogte.0).map(Voorstel::Verplaats);
        }
        let mm = HOOGTES.iter().find(|(code, _)| *code == naam.element)?.1;
        let factor = stijl.and_then(|stijl| stijl.factor).or(self.schaal)?;
        Some(Voorstel::Teksthoogte(mm, Some(factor)))
    }

    fn symbool(&self, bevinding: &Bevinding) -> Option<Voorstel> {
        let naam = beoordeel_naam(&bevinding.laag).ok()?;
        let Some(EntityType::Insert(blok)) = self.objecten(bevinding).next() else {
            return None;
        };
        let symbool = naam_van_blok(&blok.block_name).to_uppercase();
        let ander = symbool_voor_status(&symbool, &naam.laag.status, &self.symbolen)
            .filter(|entry| bevinding.tekst.contains("voor status") && entry.path.is_file());
        if let Some(ander) = ander {
            return (!ander.name.eq_ignore_ascii_case(&symbool))
                .then(|| Voorstel::Symbool(ander.name.clone()));
        }
        let (_, groep) = bevinding.tekst.split_once("op een laag van hoofdgroep ")?;
        let groep = groep.get(..2)?;
        let stam = symboolstam(zonder_nieuw(&symbool)).to_string();
        // Alleen als de NLCS het symbool bij precies een object noemt.
        let [object] = objecten_bij_symbool(groep, &stam)[..] else {
            return None;
        };
        // Status (met substatus) en discipline blijven.
        let begin: Vec<_> = naam.laagnaam.splitn(3, '-').take(2).collect();
        let nieuw = format!("{}-{groep}-{object}-{}", begin.join("-"), naam.element);
        beoordeel_naam(&nieuw)
            .is_ok_and(|naam| naam.object.is_some())
            .then_some(Voorstel::Verplaats(nieuw))
    }

    fn bij(&self, bevinding: &Bevinding) -> Voorstel {
        let laag = bevinding.laag.as_str();
        let zeker = match bevinding.punt {
            Punt::Laagnaam | Punt::Algemeen => {
                let element = self.element(bevinding);
                herstel_naam(laag, self.gebruik.discipline.as_deref(), element)
                    .map(Voorstel::Hernoem)
            }
            Punt::Lijntype | Punt::Lijndikte => self.laageigenschap(bevinding),
            Punt::VolgensLaag => ["kleur", "lijntype", "lijndikte"]
                .into_iter()
                .find(|wat| bevinding.tekst.contains(&format!("eigen {wat}")))
                .map(Voorstel::VolgensLaag),
            Punt::Element => beoordeel_naam(laag)
                .ok()
                .zip(self.element(bevinding))
                .and_then(|(naam, element)| met_element(&naam, element))
                .map(Voorstel::Verplaats),
            Punt::Teksthoogte => self.teksthoogte(bevinding),
            Punt::Symbool => self.symbool(bevinding),
            Punt::Stijlnaam => {
                let cursief = laag.len().checked_sub("_ITALIC".len()).and_then(|plek| {
                    laag.get(plek..)?
                        .eq_ignore_ascii_case("_ITALIC")
                        .then(|| &laag[..plek])
                });
                cursief
                    .map(|basis| format!("{basis}_CURSIEF"))
                    .and_then(|naam| {
                        match bevinding.tekst.starts_with("maatstijl") {
                            true => maatstijl(&naam).map(|_| TableStyleKind::Dim),
                            false => tekststijl(&naam).ok().map(|_| TableStyleKind::Text),
                        }
                        .map(|soort| Voorstel::Stijlnaam(soort, naam))
                    })
            }
            Punt::Kleur | Punt::Lettertype | Punt::Schaal => None,
        };
        let verkeerde_laag = match bevinding.punt {
            Punt::Laagnaam | Punt::Algemeen | Punt::Element => true,
            Punt::Symbool => bevinding.tekst.contains("op een laag van hoofdgroep"),
            _ => false,
        };
        if verkeerde_laag {
            return self.keuze(bevinding, zeker);
        }
        zeker.unwrap_or(match bevinding.punt {
            Punt::Symbool => Voorstel::Advies(
                "Vervang het door een symbool of arcering van de NLCS op de tab Tekenen",
            ),
            Punt::Teksthoogte => Voorstel::Advies("Kies op de tab Tekenen de juiste teksthoogte"),
            Punt::Stijlnaam => Voorstel::Advies(
                "Kies op de tab Tekenen een stijl en neem die over met Eigenschappen overnemen",
            ),
            _ => Voorstel::Advies("Hiervoor is geen voorstel te geven"),
        })
    }
}

/// De schaal, als alle stijlen in de tekening dezelfde noemen.
fn schaal_van(doc: &acadrust::CadDocument) -> Option<f64> {
    let mut schalen = Vec::new();
    for entiteit in doc.entities() {
        let factor = match entiteit {
            EntityType::Text(t) => tekststijl(&t.style).ok().flatten().and_then(|s| s.factor),
            EntityType::MText(t) => tekststijl(&t.style).ok().flatten().and_then(|s| s.factor),
            EntityType::Dimension(d) => maatstijl(&d.base().style_name).and_then(|s| s.factor),
            _ => None,
        };
        schalen.extend(factor);
    }
    schalen.sort_by(f64::total_cmp);
    schalen.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    match schalen[..] {
        [schaal] => Some(schaal),
        _ => None,
    }
}

/// Bij elke bevinding een voorstel; `None` bij wat zo mag blijven.
pub(super) fn voorstellen(
    doc: &acadrust::CadDocument,
    eigen: &GlobalOverrideStore,
    bevindingen: &[Bevinding],
) -> Vec<Option<Voorstel>> {
    let naar_s = |b: &Bevinding| b.soort == Soort::Afwijking && b.tekst.contains(BETER_OP_S);
    if !bevindingen
        .iter()
        .any(|b| b.soort == Soort::Fout || naar_s(b) || b.punt == Punt::Schaal)
    {
        return vec![None; bevindingen.len()];
    }
    let tekening = Tekening {
        doc,
        eigen,
        gebruik: Gebruik::van(doc),
        schaal: schaal_van(doc),
        symbolen: alle_symbolen(),
    };
    bevindingen
        .iter()
        .map(|b| match b.soort {
            _ if b.punt == Punt::Schaal => tekening.andere_schaal(b),
            Soort::Fout => Some(tekening.bij(b)),
            Soort::Afwijking if naar_s(b) => tekening.naar_s(b),
            Soort::Afwijking => None,
        })
        .collect()
}

impl NlcsOpentoolPlugin {
    /// Voert de voorstellen uit als een stap voor Ongedaan maken. Geeft terug
    /// hoeveel er gelukt zijn, en wat er misging.
    pub(super) fn voer_voorstellen_uit(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        werk: Vec<(Bevinding, Voorstel)>,
    ) -> (usize, Vec<String>) {
        let (mut gelukt, mut fouten) = (0, Vec::new());
        host.begin_undo_group("NLCS-controle: fouten oplossen");
        for (bevinding, voorstel) in werk {
            match Self::voer_uit(state, host, &bevinding, voorstel) {
                Ok(()) => gelukt += 1,
                Err(reden) => fouten.push(format!("{}: {reden}", bevinding.laag)),
            }
        }
        host.end_undo_group();
        (gelukt, fouten)
    }

    fn voer_uit(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        bevinding: &Bevinding,
        voorstel: Voorstel,
    ) -> Result<(), String> {
        let (laag, handles) = (bevinding.laag.as_str(), bevinding.handles.as_slice());
        let voorstel = voorstel.actief().clone();
        let wijzig = |host: &mut dyn HostApi, config| {
            host.table_operation(TableOperation::LayerModify { config })
                .map(|_| ())
        };
        match voorstel {
            Voorstel::Hernoem(naar) if host.document().layers.contains(&naar) => {
                Self::verplaats(host, handles, |e| {
                    let gemeen = e.common_mut();
                    gemeen.layer.clone_from(&naar);
                    gemeen.layer_handle = None;
                })?;
                Self::ruim_laag_op(host, laag);
                Ok(())
            }
            Voorstel::Hernoem(naar) => host
                .table_operation(TableOperation::LayerRename {
                    from: laag.to_string(),
                    to: naar,
                })
                .map(|_| ()),
            Voorstel::Lijntype(naam) => {
                if !naam.eq_ignore_ascii_case("Continuous")
                    && !Self::ensure_linetype_loaded(host, &naam)?
                {
                    return Err(format!("lijntype {naam} is niet gevonden"));
                }
                wijzig(
                    host,
                    LayerConfig {
                        name: laag.to_string(),
                        linetype: Some(naam),
                        ..Default::default()
                    },
                )
            }
            Voorstel::Lijndikte(dikte) => wijzig(
                host,
                LayerConfig {
                    name: laag.to_string(),
                    lineweight: Some(LineWeight::from_value((dikte * 100.0).round() as i16)),
                    ..Default::default()
                },
            ),
            Voorstel::VolgensLaag(wat) => Self::verplaats(host, handles, |e| {
                let gemeen = e.common_mut();
                match wat {
                    "kleur" => {
                        gemeen.color = Color::ByLayer;
                        gemeen.color_name = None;
                    }
                    "lijntype" => {
                        gemeen.linetype = String::new();
                        gemeen.linetype_handle = None;
                    }
                    _ => gemeen.line_weight = LineWeight::ByLayer,
                }
            }),
            Voorstel::Verplaats(naar) => {
                Self::laag_naast(state, host, laag, &naar)?;
                Self::verplaats(host, handles, |e| Self::zet_op_laag(e, &naar))
            }
            Voorstel::Teksthoogte(mm, factor) => {
                let hoogte = mm * factor.ok_or("de schaal is niet bekend")?;
                Self::verplaats(host, handles, |e| match e {
                    EntityType::Text(t) => t.height = hoogte,
                    EntityType::MText(t) => t.height = hoogte,
                    _ => {}
                })
            }
            Voorstel::Symbool(naam) => Self::vervang_symbool(state, host, handles, &naam),
            Voorstel::Stijlnaam(kind, naar) => host
                .table_operation(TableOperation::StyleRename {
                    kind,
                    from: laag.to_string(),
                    to: naar,
                })
                .map(|_| ()),
            Voorstel::Kies => {
                let eerder = state.wizard.clone();
                if let Some(obj) = Self::aangeklikt_object(state) {
                    Self::select_object_for_restore(state, obj);
                }
                let laag = Self::compose_layer(state);
                state.wizard = eerder;
                let naar = laag
                    .map_err(|_| "kies eerst een object op de tab Tekenen".to_string())?
                    .layer_name;
                let element = beoordeel_naam(&naar)?.element;
                let plek = naar.rfind(&format!("-{element}")).unwrap_or(naar.len());
                let basis = Basis {
                    naam: naar[..plek].to_string(),
                    doorsnede: element.ends_with('D'),
                };
                Self::verdeel(state, host, bevinding, &basis)
            }
            Voorstel::Verdeel(basis) => Self::verdeel(state, host, bevinding, &basis),
            Voorstel::Keuze { .. } => Err("er is niets gekozen".to_string()),
            Voorstel::Advies(tekst) => Err(tekst.to_string()),
        }
    }

    /// Zet elk object op `basis` met het element dat erbij past.
    fn verdeel(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        bevinding: &Bevinding,
        basis: &Basis,
    ) -> Result<(), String> {
        let mut per_laag: BTreeMap<String, Vec<Handle>> = BTreeMap::new();
        {
            let doc = host.document();
            let tekening = Tekening {
                doc,
                eigen: &GlobalOverrideStore::default(),
                gebruik: Gebruik::default(),
                schaal: schaal_van(doc),
                symbolen: Vec::new(),
            };
            for entiteit in objecten_van(doc, bevinding) {
                let element = tekening.element_op(entiteit, basis);
                let naar = format!("{}-{element}", basis.naam);
                let handle = entiteit.common().handle;
                per_laag.entry(naar).or_default().push(handle);
            }
        }
        for (naar, handles) in per_laag {
            Self::laag_naast(state, host, &bevinding.laag, &naar)?;
            Self::verplaats(host, &handles, |e| Self::zet_op_laag(e, &naar))?;
        }
        if matches!(bevinding.punt, Punt::Laagnaam) {
            Self::ruim_laag_op(host, &bevinding.laag);
        }
        Ok(())
    }

    /// Zit er nog iets op, bijvoorbeeld in een blok, dan blijft hij.
    fn ruim_laag_op(host: &mut dyn HostApi, laag: &str) {
        let _ = host.table_operation(TableOperation::LayerDelete {
            name: laag.to_string(),
            erase_objects: false,
        });
    }

    /// Past de objecten aan. Een fout als er een niet lukt; de rest is dan wel gedaan.
    fn verplaats(
        host: &mut dyn HostApi,
        handles: &[Handle],
        pas: impl Fn(&mut EntityType),
    ) -> Result<(), String> {
        let mut alle: Vec<_> = host
            .entities_batch(handles)?
            .into_iter()
            .flatten()
            .collect();
        alle.iter_mut().for_each(pas);
        let uitkomst = Self::werk_bij(host, alle);
        match uitkomst.iter().filter(|ok| !**ok).count() {
            0 => Ok(()),
            vast => Err(format!(
                "{} niet te wijzigen; is de laag vergrendeld?",
                controle::objecten(vast)
            )),
        }
    }

    /// Maakt laag `naar` als hij er niet is. Kent de NLCS het object niet, dan
    /// met de kleur van de oude laag en de vaste dikte van het element.
    fn laag_naast(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        van: &str,
        naar: &str,
    ) -> Result<(), String> {
        if host.document().layers.contains(naar) {
            return Ok(());
        }
        let naam = beoordeel_naam(naar)?;
        let eigen = GlobalOverrideStore::default();
        if hoort(&naam, naar, &eigen).is_some() && Self::zorg_voor_laag(state, host, naar).is_ok() {
            return Ok(());
        }
        let oud = host.document().layers.get(van).cloned();
        let (dikte, lijntype) = vaste_waarden(&naam.element, &naam.laag.status);
        let lijntype = match lijntype {
            Some(lijntype) if Self::ensure_linetype_loaded(host, &lijntype)? => Some(lijntype),
            _ => None,
        };
        let gemaakt = host.add_layer(LayerConfig {
            name: naar.to_string(),
            color: oud.as_ref().map(|laag| laag.color),
            linetype: lijntype,
            lineweight: match dikte {
                Some(dikte) => Some(LineWeight::from_value((dikte * 100.0).round() as i16)),
                None => oud.map(|laag| laag.line_weight),
            },
            ..Default::default()
        });
        gemaakt
            .map(|_| ())
            .ok_or_else(|| format!("de laag {naar} kon niet gemaakt worden"))
    }

    fn vervang_symbool(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        handles: &[Handle],
        naam: &str,
    ) -> Result<(), String> {
        let entries = alle_symbolen();
        let plan = entries
            .iter()
            .find(|entry| entry.name.eq_ignore_ascii_case(naam))
            .and_then(|entry| Some((entry, Self::prepare_direct_symbol(&entry.path, 1.0)?)));
        let (entry, plan) = plan.ok_or_else(|| format!("symbool {naam} is niet te lezen"))?;
        if plan.dynamisch {
            state.wizard.self_started_command = Some("-INSERT".to_string());
        }
        let blok = Self::blok_van_plan(host, entry, plan.base, plan.entities, plan.dynamisch)
            .ok_or_else(|| format!("symbool {naam} kon niet in de tekening komen"))?;
        let oude = host.entities_batch(handles)?.into_iter().flatten();
        let vervangen = oude
            .filter_map(|entiteit| match entiteit {
                EntityType::Insert(oud) => Some((
                    oud.common.handle,
                    Self::vervangend_blok(&oud, blok.clone(), plan.attributes.clone()),
                )),
                _ => None,
            })
            .collect();
        match Self::wissel_objecten(host, Vec::new(), vervangen) {
            (_, 0) => Ok(()),
            (_, n) => Err(format!("{} niet vervangen", controle::objecten(n))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foute_laagnamen_krijgen_een_goede_naam() {
        for (fout, element, goed) in [
            (
                "N1-WE-RI-HWA_HULPSTUK-S",
                None,
                Some("N01-WE-RI-HWA_HULPSTUK-S"),
            ),
            ("n-we-vh-GOOT-G", None, Some("N-WE-VH-GOOT-G")),
            ("N-GR-GROENVAK-G", None, Some("N-WE-GR-GROENVAK-G")),
            ("N-GR-GROENVAK-T", Some("T25"), Some("N-WE-GR-GROENVAK-T25")),
            ("N-WE-VH-GOOT", Some("G"), Some("N-WE-VH-GOOT-G")),
            ("N-WE-VH-GOOT", None, None),
            (
                "N-WE-VH-KANTOPSLUITING__GOOT-G",
                None,
                Some("N-WE-VH-KANTOPSLUITING_GOOT-G"),
            ),
            ("N-WE-AL-NOORDPIJL-S", None, Some("X-XX-AL-NOORDPIJL-S")),
            ("N-WE-AM-G", Some("A"), None),
            ("N-WE-AL-M-200", None, Some("X-XX-AL-M-200")),
            ("X-XX-AL-T25D", Some("T25"), Some("X-XX-AL-T25")),
            (
                "N-WE-VH-GOOT-A-parkeren",
                Some("G"),
                Some("N-WE-VH-GOOT_parkeren-A"),
            ),
            ("GBKN VERHARDING", Some("G"), None),
            ("0_XR_Lufo", Some("G"), None),
        ] {
            let naam = herstel_naam(fout, Some("WE"), element);
            assert_eq!(naam.as_deref(), goed, "{fout}");
        }
    }

    /// Een tekst voor 1:500 op een laag voor 1:200: de laag met de goede schaal,
    /// maar nooit vanzelf.
    #[test]
    fn andere_schaal_krijgt_de_goede_laag() {
        andere_schaal("NLCS-ISO-M500-T25", "N-WE-VH-T25-500", false);
        // Een annotatieve tekst mag nooit op een laag met schaal; dat kan vanzelf.
        andere_schaal("NLCS-ISO-ANNOTATIEF-T25", "N-WE-VH-T25", true);
    }

    fn andere_schaal(stijl: &str, goed: &str, zeker: bool) {
        let mut doc = acadrust::CadDocument::new();
        let mut tekst = acadrust::entities::Text::new();
        tekst.style = stijl.to_string();
        tekst.height = 1.25;
        tekst.common.layer = "N-WE-VH-T25-200".to_string();
        let laag = acadrust::tables::Layer::new("N-WE-VH-T25-200");
        doc.layers.add(laag).unwrap();
        doc.add_entity(EntityType::Text(tekst)).unwrap();
        let eigen = GlobalOverrideStore::default();
        let (bevindingen, ..) = controle::controleer(&doc, &eigen);
        let i = bevindingen
            .iter()
            .position(|b| b.punt == Punt::Schaal)
            .unwrap();
        let voorstel = voorstellen(&doc, &eigen, &bevindingen)[i].clone().unwrap();
        assert!(matches!(voorstel.actief(), Voorstel::Verplaats(naar) if naar == goed));
        assert_eq!(voorstel.zeker(), zeker);
    }

    #[test]
    fn ander_element_houdt_de_doorsnede() {
        for (laag, element, goed) in [
            ("N-WE-VH-GOOT-S", "G", "N-WE-VH-GOOT-G"),
            ("N-WE-VH-GOOT-SD", "G", "N-WE-VH-GOOT-GD"),
            ("N-WE-VH-GOOT-G", "T25", "N-WE-VH-GOOT-T25"),
            ("N-WE-VH-GOOT-A-200", "V", "N-WE-VH-GOOT-V"),
        ] {
            let naam = beoordeel_naam(laag).ok().unwrap();
            assert_eq!(met_element(&naam, element).as_deref(), Some(goed), "{laag}");
        }
    }
}
