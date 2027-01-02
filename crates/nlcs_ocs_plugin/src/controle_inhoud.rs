//! Het tweede deel van de NLCS-controle: past wat er getekend is bij het element
//! in de laagnaam, en kloppen symbolen, arceringen, teksthoogtes, stijlnamen en
//! lettertypes (requirementssoftware 5.2, §2.4).

use super::annotatief::{is_annotatief, omschrijving, stijl_is_annotatief};
use super::controle::{objecten, Bevinding, Naam, Punt, Soort};
use super::*;
use std::collections::BTreeMap;

/// De teksthoogtes in de tabel ZZ van de NLCS (5.0.2 en 5.2), in mm op papier.
pub(super) const HOOGTES: [(&str, f64); 6] = [
    ("T18", 1.8),
    ("T25", 2.5),
    ("T30", 3.0),
    ("T35", 3.5),
    ("T50", 5.0),
    ("T70", 7.0),
];

/// Een stijlnaam uit elkaar gehaald (Formele Beschrijving §4.5.12 en §4.6.7).
pub(super) struct Stijlnaam {
    /// Tekeneenheden per mm op papier; `None` bij een annotatieve stijl en
    /// zonder schaal in de naam.
    pub(super) factor: Option<f64>,
    /// `200` bij een stijl voor 1:200.
    pub(super) noemer: Option<String>,
    pub(super) hoogte: (&'static str, f64),
    rest: String,
}

/// Het deel vanaf de eenheid: `M200-T25_CURSIEF-PIJL_X_L2_H1`. De norm schrijft
/// in zijn voorbeelden zelf ook `M100_T35`.
fn stijlnaam(deel: &str) -> Option<Stijlnaam> {
    let plek = deel.find(['-', '_'])?;
    let (schaal, hoogte) = (&deel[..plek], &deel[plek + 1..]);
    let getal = |tekst: &str| tekst.parse::<f64>().ok().filter(|n| *n > 0.0);
    let factor = if schaal == "ANNOTATIEF" {
        None
    } else if let Some(noemer) = schaal.strip_prefix("MM") {
        Some(getal(noemer)?)
    } else {
        Some(getal(schaal.strip_prefix('M')?)? * 0.001)
    };
    let (hoogte, rest) = teksthoogte(hoogte)?;
    let noemer = factor.map(|_| schaal.trim_start_matches('M').to_string());
    Some(Stijlnaam {
        factor,
        noemer,
        hoogte,
        rest,
    })
}

/// `T25_CURSIEF-PIJL`: de hoogte en wat erna komt, zonder `_CURSIEF`.
fn teksthoogte(deel: &str) -> Option<((&'static str, f64), String)> {
    let optie = *HOOGTES.iter().find(|(code, _)| deel.starts_with(code))?;
    let rest = &deel[optie.0.len()..];
    let rest = rest.strip_prefix("_CURSIEF").unwrap_or(rest);
    Some((optie, rest.to_string()))
}

/// `Ok(None)` voor `NLCS-ISO` zonder schaal en hoogte.
pub(super) fn tekststijl(naam: &str) -> Result<Option<Stijlnaam>, ()> {
    let naam = naam.to_uppercase();
    let rest = ["NLCS-ISO", "NLCS-RVV"]
        .iter()
        .find_map(|begin| naam.strip_prefix(begin))
        .ok_or(())?;
    if matches!(rest, "" | "_CURSIEF") {
        return Ok(None);
    }
    // De schaal staat in §4.6.7 tussen rechte haken en mag dus ontbreken.
    let zonder_schaal = |deel| {
        let (hoogte, rest) = teksthoogte(deel)?;
        Some(Stijlnaam {
            factor: None,
            noemer: None,
            hoogte,
            rest,
        })
    };
    let stijl = rest
        .strip_prefix('-')
        .and_then(|deel| stijlnaam(deel).or_else(|| zonder_schaal(deel)))
        .ok_or(())?;
    match stijl.rest.is_empty() {
        true => Ok(Some(stijl)),
        false => Err(()),
    }
}

pub(super) fn maatstijl(naam: &str) -> Option<Stijlnaam> {
    let naam = naam.to_uppercase();
    let stijl = naam.strip_prefix("NLCS-").and_then(stijlnaam)?;
    let rest = stijl.rest.strip_prefix('-')?;
    // Het patroon in §4.5.12 heeft streepjes, de voorbeelden underscores, en
    // `NLCS-M500_T25-OPENBOL_X_L2_H1` gebruikt ze door elkaar.
    let mut delen = rest.split(['-', '_']);
    let symbool = matches!(delen.next(), Some("PIJL" | "SCHRAP" | "BOL" | "OPENBOL"));
    let goed = symbool
        && delen.all(|deel| {
            let decimalen = deel.strip_prefix(['L', 'H']);
            matches!(deel, "A" | "X") || decimalen.is_some_and(|n| n.parse::<u8>().is_ok())
        });
    goed.then_some(stijl)
}

/// De objecten waar de NLCS dit symbool in deze hoofdgroep bij noemt.
pub(super) fn objecten_bij_symbool(hoofdgroep: &str, stam: &str) -> Vec<&'static str> {
    let Some(objecten) = official_symbol_map().get(hoofdgroep) else {
        return Vec::new();
    };
    let mut uit: Vec<_> = objecten
        .iter()
        .filter(|(_, symbolen)| {
            symbolen
                .iter()
                .any(|naam| symboolstam(naam).eq_ignore_ascii_case(stam))
        })
        .map(|(object, _)| object.as_str())
        .collect();
    uit.sort_unstable();
    uit
}

/// Hetzelfde object, of een algemenere of fijnere vorm ervan (harmonicamodel).
fn zelfde_tak(a: &str, b: &str) -> bool {
    let onder = |fijn: &str, grof: &str| {
        fijn.strip_prefix(grof)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('_'))
    };
    onder(a, b) || onder(b, a)
}

/// Een tekst in een stijl die geen schaal noemt.
struct TekstZonderSchaal {
    laag: String,
    code: &'static str,
    mm: f64,
    hoogte: f64,
    op_papier: bool,
    annotatief: bool,
    handle: Handle,
}

/// Hieraan is te zien dat een blok naar de laag met -S kan.
pub(super) const BETER_OP_S: &str = "beter op -S";

/// Wat voor soort object dit is; `None` als er geen regel voor is.
pub(super) fn soort_object(entiteit: &EntityType) -> Option<&'static str> {
    use EntityType as E;
    Some(match entiteit {
        E::Text(_) | E::MText(_) => "tekst",
        E::Dimension(_) => "maatvoering",
        E::Hatch(hatch) if hatch.is_solid => "vlakvulling",
        E::Hatch(_) => "arcering",
        E::Solid(_) => "vlakvulling",
        E::Insert(_) => "symbool of blok",
        E::Line(_)
        | E::LwPolyline(_)
        | E::Polyline(_)
        | E::Polyline2D(_)
        | E::Polyline3D(_)
        | E::Arc(_)
        | E::Circle(_)
        | E::Ellipse(_)
        | E::Spline(_) => "lijnwerk",
        _ => return None,
    })
}

/// Wat er op een laag met dit element niet hoort.
pub(super) fn hoort_niet(entiteit: &EntityType, element: &str) -> Option<&'static str> {
    let wat = soort_object(entiteit)?;
    // Een blok kan van alles zijn, en bij tekst hoort soms een lijn.
    let mag: &[&str] = match element.chars().next()? {
        'G' => &["lijnwerk", "symbool of blok"],
        'S' => &["symbool of blok"],
        'A' => &["arcering", "lijnwerk", "symbool of blok"],
        'V' => &["vlakvulling"],
        'T' => &["tekst", "lijnwerk", "symbool of blok"],
        'M' => &["maatvoering", "lijnwerk", "symbool of blok"],
        _ => return None,
    };
    (!mag.contains(&wat)).then_some(wat)
}

/// De schaal die de stijl noemt: `500` bij `NLCS-M500-T25-PIJL`.
pub(super) fn noemer_van(maat: bool, stijl: &str) -> Option<String> {
    match maat {
        true => maatstijl(stijl)?.noemer,
        false => tekststijl(stijl).ok()??.noemer,
    }
}

/// Of de schaal achter de laagnaam een andere is dan die van de stijl. Noemt een
/// van de twee geen schaal, dan is er niets te vergelijken.
fn schaal_wijkt_af(naam: &Naam, maat: bool, stijl: &str) -> Option<String> {
    let laag = naam.laag.schaal.as_deref()?;
    let wat = if maat { "maatstijl" } else { "tekststijl" };
    let noemer = noemer_van(maat, stijl)?;
    (noemer != laag).then(|| format!("{wat} voor 1:{noemer} op een laag voor 1:{laag}"))
}

/// Of de teksthoogte in een maatstijl klopt met zijn naam. Een stijl zonder vaste
/// schaal, of met een tekststijl die zelf een hoogte heeft, is niet te zeggen.
fn maathoogte_fout(doc: &acadrust::CadDocument, stijl: &str, naam: &Stijlnaam) -> Option<String> {
    let factor = naam.factor?;
    let maat = doc.dim_styles.get(stijl)?;
    let vaste_hoogte = doc
        .text_styles
        .get(&maat.dimtxsty)
        .is_some_and(|tekst| tekst.height > 0.0);
    if maat.annotative || maat.dimscale <= 0.0 || vaste_hoogte {
        return None;
    }
    let papier = maat.dimtxt * maat.dimscale / factor;
    let hoort = naam.hoogte.1;
    ((papier - hoort).abs() > 0.02)
        .then(|| format!("teksthoogte van de maten {papier:.2} mm op papier, hoort {hoort:.1}"))
}

/// `SVH-NAAM` en `AVH-NAAM`: de hoofdgroep achter de letter.
fn hoofdgroep_in(naam: &str, letter: char) -> Option<&str> {
    let (begin, rest) = naam.strip_prefix(letter)?.split_once('-')?;
    (!rest.is_empty() && hoofdgroep_codes().iter().any(|code| code == begin)).then_some(begin)
}

/// De bibliotheek op deze computer, voor een hele controle een keer gelezen.
pub(super) struct Inhoud {
    symbolen: Vec<SymbolEntry>,
    arceringen: HashSet<String>,
    /// Lettertypes en stijlen gelden voor de hele tekening.
    stijlen: BTreeMap<(bool, String), Vec<Handle>>,
    teksten: Vec<TekstZonderSchaal>,
    papier: HashSet<Handle>,
    /// De namen van onderleggers (xrefs), in hoofdletters.
    onderleggers: HashSet<String>,
    /// Annotatieve objecten op een laag met een schaal achter de naam.
    annotatief: HashSet<Handle>,
    /// Blokken als `*U12`, waarvan het symbool niet te zien is.
    pub(super) naamloos: usize,
}

impl Inhoud {
    pub(super) fn nieuw(doc: &acadrust::CadDocument) -> Self {
        let papier = doc
            .block_records
            .iter()
            .filter(|blok| !blok.is_model_space() && (blok.is_layout() || blok.is_paper_space()))
            .map(|blok| blok.handle)
            .collect();
        let onderleggers = doc
            .block_records
            .iter()
            .filter(|blok| blok.flags.is_xref || blok.flags.is_xref_overlay)
            .map(|blok| blok.name.to_uppercase())
            .collect();
        let arceringen = snapshot()
            .arceringen
            .iter()
            .map(|arcering| arcering.arcering.to_uppercase())
            .collect();
        let annotatief = doc
            .entities()
            .filter(|e| splits_schaal(&e.common().layer).is_some() && is_annotatief(doc, e))
            .map(|e| e.common().handle)
            .collect();
        Self {
            symbolen: alle_symbolen(),
            arceringen,
            stijlen: BTreeMap::new(),
            teksten: Vec::new(),
            papier,
            onderleggers,
            annotatief,
            naamloos: 0,
        }
    }

    fn symbool_fout(&self, blok: &str, naam: &Naam) -> Option<(Soort, String)> {
        // Een dynamisch of naamloos blok zegt niet welk symbool het is.
        if blok.starts_with('*') {
            return None;
        }
        let symbool = naam_van_blok(blok).to_uppercase();
        let status = naam.laag.status.as_str();
        if let Some(van) =
            symbol_status_prefix(&symbool).filter(|p| p.trim_end_matches('-') != status)
        {
            let van = van.trim_end_matches('-');
            return Some((
                Soort::Fout,
                format!("symbool {symbool} is voor status {van}, de laag heeft {status}"),
            ));
        }
        let kaal = zonder_nieuw(&symbool);
        // Het gewone symbool is dat van Nieuw. Het hoort alleen niet op een andere
        // status als daar een eigen versie voor is (§5.2.3b).
        if let Some(prefix) = prefix_for_status(status).filter(|_| kaal != symbool) {
            let versie = format!("{prefix}{kaal}");
            if self
                .symbolen
                .iter()
                .any(|entry| entry.name.eq_ignore_ascii_case(&versie))
            {
                return Some((
                    Soort::Fout,
                    format!("symbool {symbool} is voor status N; gebruik hier {versie}"),
                ));
            }
        }
        let stam = symboolstam(kaal);
        let entry = self
            .symbolen
            .iter()
            .find(|entry| symboolstam(&entry.name).eq_ignore_ascii_case(stam));
        let Some(groep) = hoofdgroep_in(stam, 'S') else {
            return Some((
                Soort::Fout,
                format!(
                    "symbool {symbool} heeft geen NLCS-naam, zoals S{}-NAAM",
                    naam.laag.hoofdgroep
                ),
            ));
        };
        if entry.is_some_and(|entry| entry.eigen) {
            return Some((Soort::Afwijking, format!("eigen symbool {symbool}")));
        }
        if entry.is_none() && !self.symbolen.is_empty() {
            return Some((
                Soort::Afwijking,
                format!("symbool {symbool} staat niet in de NLCS-bibliotheek"),
            ));
        }
        let past = groep == naam.laag.hoofdgroep
            || naam.object.is_some_and(|obj| {
                symbol_candidates_for_object(obj, &self.symbolen)
                    .iter()
                    .any(|entry| symboolstam(&entry.name).eq_ignore_ascii_case(stam))
            });
        if !past {
            return Some((
                Soort::Fout,
                format!("symbool {symbool} hoort op een laag van hoofdgroep {groep}"),
            ));
        }
        self.ander_object(stam, naam)
            .map(|tekst| (Soort::Afwijking, format!("symbool {symbool} {tekst}")))
    }

    /// Een symbool hoort op de laag van zijn eigen object (§5.2.3g). Zegt alleen
    /// iets als de NLCS het symbool in deze hoofdgroep bij een object noemt.
    fn ander_object(&self, stam: &str, naam: &Naam) -> Option<String> {
        let object = naam.object?;
        let bij = objecten_bij_symbool(&naam.laag.hoofdgroep, stam);
        let eerste = bij.first()?;
        let goed = bij.iter().any(|o| zelfde_tak(o, &naam.laag.object))
            || symbol_candidates_for_object(object, &self.symbolen)
                .iter()
                .any(|entry| symboolstam(&entry.name).eq_ignore_ascii_case(stam));
        (!goed).then(|| match bij.len() {
            1 => format!("hoort bij het object {eerste}"),
            n => format!("hoort bij een ander object, zoals {eerste} ({n} mogelijk)"),
        })
    }

    /// Een blok op een laag voor lijnwerk, tekst, maten of arceringen. Niet elk
    /// blok is een symbool: een onderlegger niet, en zonder een naam van de NLCS
    /// telt het alleen als het object ook symbolen kan hebben.
    fn symbool_op_andere_laag(&self, blok: &Insert, naam: &Naam) -> Option<(Soort, String)> {
        let element = &naam.element;
        let symbool = naam_van_blok(&blok.block_name).to_uppercase();
        let wat = if hoofdgroep_in(symboolstam(zonder_nieuw(&symbool)), 'S').is_some() {
            "symbool"
        } else {
            let kan = |obj: &nlcs_core::object::NlcsObject| obj.elementen.iter().any(|e| e == "S");
            if self.onderleggers.contains(&blok.block_name.to_uppercase())
                || talud::is_talud(blok)
                // Zonder object, zoals N-WE-AM-M, is er geen laag met -S.
                || naam.laag.object.is_empty()
                || !naam.object.is_none_or(kan)
            {
                return None;
            }
            "blok"
        };
        Some((
            Soort::Afwijking,
            format!("{wat} {symbool} op een laag met -{element}, {BETER_OP_S}"),
        ))
    }

    /// Een symbool met een NLCS-naam dat niet in de bibliotheek van deze versie
    /// staat. Zonder geïnstalleerde bibliotheek is er niets te zeggen.
    fn symbool_onbekend(&self, blok: &str) -> Option<(Soort, String)> {
        let symbool = naam_van_blok(blok).to_uppercase();
        let stam = symboolstam(zonder_nieuw(&symbool));
        hoofdgroep_in(stam, 'S')?;
        let bekend = self
            .symbolen
            .iter()
            .any(|entry| symboolstam(&entry.name).eq_ignore_ascii_case(stam));
        (!bekend && !self.symbolen.is_empty()).then(|| {
            (
                Soort::Afwijking,
                format!("symbool {symbool} staat niet in de NLCS-bibliotheek"),
            )
        })
    }

    /// De teksten waarvan de stijl geen schaal noemt. De schaal komt van de andere
    /// stijlen in de tekening. Past de hoogte bij een daarvan, dan is het goed; is
    /// er precies een schaal en past hij niet, dan is het fout. Anders is het niet
    /// te zeggen; het tweede getal is hoeveel dat er zijn.
    pub(super) fn teksten_zonder_schaal(&mut self) -> (Vec<Bevinding>, usize) {
        let mut schalen: Vec<f64> = self
            .stijlen
            .keys()
            .filter_map(|(maat, naam)| match maat {
                true => maatstijl(naam)?.factor,
                false => tekststijl(naam).ok()??.factor,
            })
            .collect();
        schalen.sort_by(f64::total_cmp);
        schalen.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        let mut fout: BTreeMap<(String, String), Vec<Handle>> = BTreeMap::new();
        let mut onbekend = 0;
        for t in std::mem::take(&mut self.teksten) {
            let past = |factor: &f64| (t.hoogte / factor - t.mm).abs() <= 0.02;
            // Een layout is in mm of in meters, dat is niet aan de tekst te zien.
            let goed = match t.op_papier {
                true => [1.0, 0.001].iter().any(past),
                false => schalen.iter().any(past),
            };
            if goed {
                continue;
            }
            match schalen.as_slice() {
                [factor] if !t.op_papier && !t.annotatief => {
                    let tekst = format!(
                        "teksthoogte {:.2} mm op papier bij de schaal van deze tekening, hoort {:.1} bij {}",
                        t.hoogte / factor,
                        t.mm,
                        t.code
                    );
                    fout.entry((t.laag, tekst)).or_default().push(t.handle);
                }
                _ => onbekend += 1,
            }
        }
        let fouten = fout
            .into_iter()
            .map(|((laag, tekst), handles)| Bevinding {
                laag,
                soort: Soort::Fout,
                punt: Punt::Teksthoogte,
                tekst: format!("{tekst} ({})", objecten(handles.len())),
                handles,
            })
            .collect();
        (fouten, onbekend)
    }

    fn arcering_fout(&self, patroon: &str, naam: &Naam) -> Option<(Soort, String)> {
        let patroon = patroon.to_uppercase();
        let kaal = zonder_nieuw(&patroon);
        let stam = symboolstam(kaal);
        let Some(groep) = hoofdgroep_in(stam, 'A') else {
            return Some((
                Soort::Fout,
                format!(
                    "arcering {patroon} is niet van de NLCS; die heet A{}-NAAM-SO",
                    naam.laag.hoofdgroep
                ),
            ));
        };
        let bekend = [patroon.as_str(), kaal]
            .iter()
            .any(|naam| self.arceringen.contains(*naam));
        if !self.arceringen.is_empty() && !bekend {
            return Some((
                Soort::Afwijking,
                format!("arcering {patroon} staat niet in de NLCS-bibliotheek"),
            ));
        }
        let past = groep == naam.laag.hoofdgroep
            || naam.object.is_some_and(|obj| {
                let bij = obj.aobject.trim().to_uppercase();
                !bij.is_empty() && stam.starts_with(&bij)
            });
        (!past).then(|| {
            (
                Soort::Fout,
                format!("arcering {patroon} hoort op een laag van hoofdgroep {groep}"),
            )
        })
    }

    /// De teksthoogte, uit de stijl en uit het element van de laag.
    fn tekst_fout(stijl: &str, hoogte: f64, element: &str) -> Option<String> {
        let stijl = tekststijl(stijl).ok()??;
        let (code, mm) = *HOOGTES.iter().find(|(code, _)| *code == element)?;
        if stijl.hoogte.0 != code {
            return Some(format!(
                "tekststijl voor {} op een laag voor {code}",
                stijl.hoogte.0
            ));
        }
        let factor = stijl.factor?;
        let papier = hoogte / factor;
        ((papier - mm).abs() > 0.02)
            .then(|| format!("teksthoogte {papier:.2} mm op papier, hoort {mm:.1}"))
    }

    /// Alles op een laag met een goede naam.
    pub(super) fn laag(&mut self, naam: &Naam, entiteiten: &[&EntityType]) -> Vec<Bevinding> {
        let mut gevonden: BTreeMap<(Soort, Punt, String), Vec<Handle>> = BTreeMap::new();
        for entiteit in entiteiten {
            let handle = entiteit.common().handle;
            let mut meld = |soort, punt, tekst: String| {
                gevonden
                    .entry((soort, punt, tekst))
                    .or_default()
                    .push(handle);
            };
            // Een annotatief object schaalt mee, dus een vaste schaal in de laagnaam klopt
            // nooit.
            let schaal = naam.laag.schaal.as_deref();
            if let Some(schaal) = schaal.filter(|_| self.annotatief.contains(&handle)) {
                let wat = omschrijving(entiteit);
                let tekst = format!("{wat} op een laag met schaal 1:{schaal}");
                meld(Soort::Fout, Punt::Schaal, tekst);
            }
            let stijl = match entiteit {
                EntityType::Text(t) => Some((false, t.style.clone(), t.height)),
                EntityType::MText(t) => Some((false, t.style.clone(), t.height)),
                EntityType::Dimension(d) => Some((true, d.base().style_name.clone(), 0.0)),
                _ => None,
            };
            if let Some((maat, stijl, hoogte)) = &stijl {
                self.stijlen
                    .entry((*maat, stijl.clone()))
                    .or_default()
                    .push(handle);
                if let Some(tekst) = schaal_wijkt_af(naam, *maat, stijl) {
                    meld(Soort::Afwijking, Punt::Schaal, tekst);
                }
                if !maat {
                    let fout = Self::tekst_fout(stijl, *hoogte, &naam.element);
                    let gelezen = tekststijl(stijl).ok().flatten();
                    let geen_schaal = gelezen.is_none_or(|stijl| stijl.factor.is_none());
                    let code = HOOGTES.iter().find(|(code, _)| *code == naam.element);
                    if let Some(tekst) = fout {
                        meld(Soort::Fout, Punt::Teksthoogte, tekst);
                    } else if let Some((code, mm)) = code.filter(|_| geen_schaal) {
                        self.teksten.push(TekstZonderSchaal {
                            laag: naam.laagnaam.clone(),
                            code,
                            mm: *mm,
                            hoogte: *hoogte,
                            op_papier: self.papier.contains(&entiteit.common().owner_handle),
                            annotatief: stijl_is_annotatief(stijl),
                            handle,
                        });
                    }
                }
            }
            let losse_maat = naam.element == "M" && stijl.is_some();
            // Een netbeheerder levert maten in de KLIC als losse tekst en lijnen.
            let van_klic = losse_maat && naam.laag.discipline == "OI";
            let niet = hoort_niet(entiteit, &naam.element).filter(|_| !van_klic);
            if let Some(wat) = niet {
                let (soort, tekst) = match (losse_maat, wat) {
                    (true, _) => (
                        Soort::Fout,
                        "losse tekst in plaats van een maat".to_string(),
                    ),
                    // Geen verbod in de norm; hoe -V hoort te werken staat open
                    // in nl-digigo/NLCS#977.
                    (false, "vlakvulling") if naam.element.starts_with('A') => (
                        Soort::Afwijking,
                        format!("vlakvulling op een laag met -{}, beter op -V", naam.element),
                    ),
                    _ => (
                        Soort::Fout,
                        format!("{wat} hoort niet op een laag met -{}", naam.element),
                    ),
                };
                meld(soort, Punt::Element, tekst);
                continue;
            }
            let fout = match entiteit {
                EntityType::Insert(blok) if blok.block_name.starts_with('*') => {
                    self.naamloos += 1;
                    None
                }
                EntityType::Insert(blok) if naam.element.starts_with('S') => {
                    self.symbool_fout(&blok.block_name, naam)
                }
                EntityType::Insert(blok) => {
                    if let Some((soort, tekst)) = self.symbool_onbekend(&blok.block_name) {
                        meld(soort, Punt::Symbool, tekst);
                    }
                    self.symbool_op_andere_laag(blok, naam)
                }
                EntityType::Hatch(hatch) if naam.element.starts_with('A') => {
                    self.arcering_fout(&hatch.pattern.name, naam)
                }
                _ => None,
            };
            if let Some((soort, tekst)) = fout {
                meld(soort, Punt::Symbool, tekst);
            }
        }
        let laag = naam.laagnaam.as_str();
        gevonden
            .into_iter()
            .map(|((soort, punt, tekst), handles)| Bevinding {
                laag: laag.to_string(),
                soort,
                punt,
                tekst: format!("{} ({})", tekst, objecten(handles.len())),
                handles,
            })
            .collect()
    }

    /// De stijlen die gebruikt zijn, met hun lettertype.
    pub(super) fn stijlen(self, doc: &acadrust::CadDocument) -> Vec<Bevinding> {
        let mut uit = Vec::new();
        for ((maat, stijl), handles) in self.stijlen {
            if let Some(tekst) = maatstijl(&stijl)
                .filter(|_| maat)
                .and_then(|naam| maathoogte_fout(doc, &stijl, &naam))
            {
                uit.push(Bevinding {
                    laag: stijl.clone(),
                    soort: Soort::Fout,
                    punt: Punt::Teksthoogte,
                    tekst: format!("{tekst} ({})", objecten(handles.len())),
                    handles: handles.clone(),
                });
            }
            let goed = match maat {
                true => maatstijl(&stijl).is_some(),
                false => tekststijl(&stijl).is_ok(),
            };
            let (wat, voorbeeld) = match maat {
                true => ("maatstijl", "NLCS-M200-T25-PIJL"),
                false => ("tekststijl", "NLCS-ISO-M200-T25"),
            };
            if !goed {
                let italic = stijl.to_uppercase().ends_with("_ITALIC");
                uit.push(Bevinding {
                    laag: stijl.clone(),
                    soort: Soort::Fout,
                    punt: Punt::Stijlnaam,
                    tekst: match italic {
                        true => format!("{wat}: cursief heet in de NLCS _CURSIEF"),
                        false => format!("{wat} zonder NLCS-naam, zoals {voorbeeld}"),
                    },
                    handles: handles.clone(),
                });
            }
            let Some(lettertype) = doc.text_styles.get(&stijl).filter(|_| !maat).map(|stijl| {
                match stijl.true_type_font.trim() {
                    "" => stijl.font_file.clone(),
                    naam => naam.to_string(),
                }
            }) else {
                continue;
            };
            let bekend = ["NLCS", "RVV", "ANWB", "ARIAL"];
            let groot = lettertype.to_uppercase();
            if !groot.is_empty() && !bekend.iter().any(|naam| groot.contains(naam)) {
                uit.push(Bevinding {
                    laag: stijl,
                    soort: Soort::Afwijking,
                    punt: Punt::Lettertype,
                    tekst: format!("lettertype {lettertype} is niet van de NLCS"),
                    handles,
                });
            }
        }
        uit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acadrust::entities::Text;

    #[test]
    fn stijlnamen_uit_de_norm() {
        for naam in [
            "NLCS-ISO",
            "NLCS-ISO-M100_T35",
            "NLCS-ISO-MM20-T18_CURSIEF",
            "NLCS-ISO-ANNOTATIEF-T25",
            "NLCS-RVV-M200-T25",
            "NLCS-ISO-T25",
            "NLCS-ISO-T18_CURSIEF",
            "NLCS-RVV-T25",
        ] {
            assert!(tekststijl(naam).is_ok(), "{naam}");
        }
        for naam in [
            "Standard",
            "NLCS",
            "NLCS-ISO-T40",
            "NLCS-ISO-M200-T25_ITALIC",
            "NLCS-ISO-M200-T40",
        ] {
            assert!(tekststijl(naam).is_err(), "{naam}");
        }
        for naam in [
            "NLCS-M100-T25-PIJL",
            "NLCS-MM20-T25_CURSIEF-BOL",
            "NLCS-ANNOTATIEF-T25-PIJL",
            "NLCS-M500_T25-OPENBOL_X_L2_H1",
            "NLCS-M200-T18-PIJL_X_L2_H1",
            "NLCS-M200-T18-PIJL-X-L2-H1",
            "NLCS-M200-T18-PIJL-X_L2_H1",
        ] {
            assert!(maatstijl(naam).is_some(), "{naam}");
        }
        for naam in [
            "ISO-25",
            "NLCS-M100-T25",
            "NLCS-M100-T25-STIP",
            "NLCS-M100-T25-PIJL-",
            "NLCS-T25-PIJL",
        ] {
            assert!(!maatstijl(naam).is_some(), "{naam}");
        }
    }

    /// De namen die de plugin zelf maakt.
    #[test]
    fn eigen_stijlnamen_zijn_goed() {
        for units in [4, 6] {
            for schaal in 0..SCHAAL_UI.len() {
                for cursief in [false, true] {
                    for hoogte in 0..TEKST_HOOGTE_OPTIES.len() {
                        let stijl = tekst_stijl_voor(units, schaal, hoogte, cursief).unwrap();
                        let deel = tekststijl(&stijl.name).ok().flatten().unwrap();
                        if let Some(factor) = deel.factor {
                            let hoort = factor * deel.hoogte.1;
                            assert!((stijl.height_units() - hoort).abs() < 1e-9);
                        }
                    }
                    for stijl in maatvoering_stijlen(units, schaal, cursief, false, 2, 2) {
                        assert!(maatstijl(&stijl.name).is_some(), "{}", stijl.name);
                    }
                }
            }
        }
    }

    #[test]
    fn teksthoogte_volgt_stijl_en_laag() {
        let fout = Inhoud::tekst_fout;
        assert_eq!(fout("NLCS-ISO-M200-T25", 0.5, "T25"), None);
        assert_eq!(
            fout("NLCS-ISO-M200-T25", 1.0, "T25").unwrap(),
            "teksthoogte 5.00 mm op papier, hoort 2.5"
        );
        assert_eq!(
            fout("NLCS-ISO-M200-T25", 0.5, "T18").unwrap(),
            "tekststijl voor T25 op een laag voor T18"
        );
        // Zonder schaal is alleen de code te vergelijken.
        assert_eq!(fout("NLCS-ISO-T25", 0.5, "T25"), None);
        assert!(fout("NLCS-ISO-T25", 0.5, "T18").is_some());
    }

    #[test]
    fn symbool_met_n_ervoor() {
        let symbool = |naam: &str| SymbolEntry {
            name: naam.to_string(),
            path: Default::default(),
            object: None,
            eigen: false,
            bedrijf: false,
        };
        let inhoud = Inhoud {
            symbolen: [
                "SVW-MARKERING_PIJL_RD_2.5",
                "V-SVW-MARKERING_PIJL_RD_2.5",
                "SRI-KOLK_TROTTOIR-SO",
            ]
            .map(symbool)
            .into(),
            arceringen: ["AVH-ASFALT-D".to_string()].into(),
            ..Inhoud::nieuw(&acadrust::CadDocument::new())
        };
        let naam = |laag| controle::beoordeel_naam(laag).ok().unwrap();
        let fout = |blok, laag| inhoud.symbool_fout(blok, &naam(laag));
        let pijl = "N-SVW-MARKERING_PIJL_RD_2.5";
        assert_eq!(fout(pijl, "N-WE-VW-MARKERING_PIJL-S"), None);
        let kolk = "N-WE-RI-HWA_KOLK-TROTTOIR-S";
        assert_eq!(fout("N-SRI-KOLK_TROTTOIR-SO", kolk), None);
        // Bij Bestaand is er geen eigen versie, bij Vervallen wel.
        assert_eq!(fout(pijl, "B-WE-VW-MARKERING_PIJL-S"), None);
        let (soort, tekst) = fout(pijl, "V-WE-VW-MARKERING_PIJL-S").unwrap();
        assert_eq!(soort, Soort::Fout);
        assert!(tekst.contains("V-SVW-MARKERING_PIJL_RD_2.5"), "{tekst}");
        let langs = "N-WE-VW-MARKERING_LANGS-S";
        let (soort, _) = fout("N-SVW-MARKERING_LANGS_STREEP_13_010", langs).unwrap();
        assert_eq!(soort, Soort::Afwijking);
        for blok in ["HAAIENTAND 30X30", "NLCS_LOGO"] {
            let (soort, tekst) = fout(blok, langs).unwrap();
            assert_eq!(soort, Soort::Fout);
            assert!(tekst.ends_with("zoals SVW-NAAM"), "{tekst}");
        }

        let asfalt = naam("N-WE-VH-GESLOTENVERHARDING_ASFALT-A");
        assert_eq!(inhoud.arcering_fout("N-AVH-ASFALT-D", &asfalt), None);
        let eigen = inhoud.arcering_fout("N-AVH-ZELFBEDACHT", &asfalt).unwrap();
        assert_eq!(eigen.0, Soort::Afwijking);
    }

    #[test]
    fn symbool_bij_zijn_eigen_object() {
        let inhoud = Inhoud::nieuw(&acadrust::CadDocument::new());
        let fout = |blok, laag| {
            let naam = controle::beoordeel_naam(laag).ok().unwrap();
            inhoud.ander_object(blok, &naam)
        };
        let fiets = "SVW-MARKERING_SYMBOOL_FIETS_1.35";
        // Zelf, algemener en een ander object van dezelfde hoofdgroep.
        assert_eq!(fout(fiets, "N-WE-VW-MARKERING_SYMBOOL-S"), None);
        assert_eq!(fout(fiets, "N-WE-VW-MARKERING-S"), None);
        assert!(fout(fiets, "N-WE-VW-VERKEERSTEKEN_BORD-S").is_some());
        // Zonder koppeling in de NLCS zeggen we niets.
        assert_eq!(
            fout("SVW-ZELFBEDACHT", "N-WE-VW-VERKEERSTEKEN_BORD-S"),
            None
        );

        // Een object dat in de NLCS alleen lijnwerk kent.
        let laag = controle::beoordeel_naam("X-XX-AL-TEKENBLAD_KADER-G");
        let laag = laag.ok().unwrap();
        let op = |blok: &str| {
            inhoud
                .symbool_op_andere_laag(&Insert::new(blok, Vector3::ZERO), &laag)
                .map(|(soort, _)| soort)
        };
        assert_eq!(op("N-SVW-MARKERING_PIJL_RD_2.5"), Some(Soort::Afwijking));
        assert_eq!(op("KADER_A1"), None);
    }

    /// Elk symbool dat BGT, GWSW en KLIC plaatsen bestaat in elke versie, op een
    /// laag die bestaat en die de controle goed vindt.
    #[test]
    fn symbolen_van_de_tools_kloppen_in_elke_versie() {
        use nlcs_core::riool::{self, Stelsel};
        let mut paren: Vec<(&str, Vec<String>, &str)> = nlcs_core::bgt::symbolen()
            .into_iter()
            .map(|(plek, symbool)| (plek.hoofdgroep, vec![plek.object.to_string()], symbool))
            .collect();
        for soort in [
            "Kolk",
            "Straatkolk",
            "Trottoirkolk",
            "Uitlaatconstructie",
            "Gemaal",
            "Pompput",
            "BlindePut",
            "Kruisingsput",
            "Stuwput",
            "Valput",
            "ExterneOverstortput",
            "Inspectieput",
        ] {
            for stelsel in [Stelsel::Gwa, Stelsel::Dwa, Stelsel::Hwa, Stelsel::Itr] {
                let (objecten, symbool) = riool::punt(soort, stelsel);
                paren.push(("RI", objecten, symbool));
            }
        }
        let klic = include_str!("../../nlcs_core/src/klic.rs");
        let klic = klic.split("#[cfg(test)]").next().unwrap();
        let klic: Vec<&str> = klic
            .split('"')
            .filter(|deel| deel.ends_with("-SO") && deel.starts_with('S'))
            .collect();
        assert!(klic.len() > 15);
        let mut fout = Vec::new();
        for v in 0..versie::VERSIES.len() {
            versie::met_versie(v, || {
                let inhoud = Inhoud::nieuw(&acadrust::CadDocument::new());
                let bestaat = |symbool: &str| {
                    symbool_voor_status(versie::symboolnaam(symbool), "B", &inhoud.symbolen)
                };
                for symbool in &klic {
                    if bestaat(symbool).is_none() {
                        fout.push(format!("{v} klic {symbool}"));
                    }
                }
                for plek in nlcs_core::bgt::onderdelen() {
                    let naam = versie::objectnaam(plek.hoofdgroep, plek.object);
                    // Onze eigen lagen staan in geen enkele versie.
                    let eigen = nlcs_core::bgt::EIGEN.iter().any(|(o, _)| *o == plek.object);
                    if !eigen && nlcs_boom().op_naam(plek.hoofdgroep, &naam).is_none() {
                        fout.push(format!("{v} bgt {plek:?}"));
                    }
                }
                for (groep, objecten, symbool) in &paren {
                    let Some(entry) = bestaat(symbool) else {
                        fout.push(format!("{v} {symbool}"));
                        continue;
                    };
                    let Some(object) = objecten
                        .iter()
                        .map(|o| versie::objectnaam(groep, o))
                        .find(|o| nlcs_boom().op_naam(groep, o).is_some())
                    else {
                        fout.push(format!("{v} geen object {groep} {objecten:?}"));
                        continue;
                    };
                    let laag = format!("B-WE-{groep}-{object}-S");
                    let naam = controle::beoordeel_naam(&laag).ok().unwrap();
                    if let Some((_, tekst)) = inhoud.symbool_fout(&entry.name, &naam) {
                        fout.push(format!("{v} {laag}: {tekst}"));
                    }
                }
            });
        }
        fout.sort();
        fout.dedup();
        // De mapping van de BGT zelf zet een boomspiegel op de laag van een
        // boomkrans; dat is een toegestane afwijking.
        fout.retain(|tekst| !tekst.contains("SVH-BOOMKRANSBAND_1200X1200"));
        // NLCS 5.0.2 heeft hier geen symbool voor. De BGT-tool meldt dat.
        assert_eq!(fout, ["0 SIE-MEUBILAIR_GELEIDECONSTRUCTIE-SO"]);
        // De stijl herkent de lagen van de BGT terug.
        versie::met_versie(0, || {
            for (oud, nieuw) in [
                (
                    "TERREINAFSCHEIDING_KUNSTMATIG_MUUR",
                    "CONSTRUCTIEVE AFSCHEIDING_MUUR",
                ),
                ("FIETSENKLUIS", "MEUBILAIR_FIETSKLUIS"),
                ("MEUBILAIR", "MEUBILAIR"),
            ] {
                let laag = ondergrond::ondergrondlaag(&format!("B-WE-IE-{oud}-G"));
                assert_eq!(laag.unwrap().object, nieuw);
            }
        });
    }

    /// Deze noordpijl staat in 5.0.2 niet in de tabel (en in 5.2 ook niet).
    #[test]
    fn onbekend_symbool_op_een_laag_zonder_s() {
        let meldingen = |blok: &str| -> Vec<String> {
            versie::met_versie(0, || {
                let naam = controle::beoordeel_naam("X-XX-AL-ORIENTATIE-G")
                    .ok()
                    .unwrap();
                let blok = EntityType::Insert(Insert::new(blok, Vector3::ZERO));
                Inhoud::nieuw(&acadrust::CadDocument::new())
                    .laag(&naam, &[&blok])
                    .into_iter()
                    .map(|b| {
                        assert_eq!((b.soort, b.punt), (Soort::Afwijking, Punt::Symbool));
                        b.tekst
                    })
                    .collect()
            })
        };
        let uit = meldingen("SAL-ORIENTATIE_NOORDPIJL_HOORN-SO");
        assert_eq!(uit.len(), 2, "{uit:?}");
        assert!(uit.iter().any(|t| t.contains("beter op -S")));
        assert!(uit
            .iter()
            .any(|t| t.contains("staat niet in de NLCS-bibliotheek")));
        // Wel in 5.0.2: alleen de laag.
        assert_eq!(meldingen("V-SRI-AFSCHEIDER_IBA-SO").len(), 1);
        let gewoon = meldingen("PIJL_NOORD");
        assert!(
            gewoon[0].starts_with("blok PIJL_NOORD op een laag met -G"),
            "{gewoon:?}"
        );
    }

    #[test]
    fn niet_elk_blok_hoort_op_s() {
        let mut doc = acadrust::CadDocument::new();
        let mut xref = acadrust::tables::BlockRecord::new("x-situatie");
        xref.flags.is_xref = true;
        doc.block_records.add(xref).unwrap();
        let aantal = |laag: &str, blok: &str| {
            let naam = controle::beoordeel_naam(laag).ok().unwrap();
            let blok = EntityType::Insert(Insert::new(blok, Vector3::ZERO));
            Inhoud::nieuw(&doc).laag(&naam, &[&blok]).len()
        };
        assert_eq!(aantal("N-WE-RI-HWA_RIOOLPUT-G", "putje"), 1);
        assert_eq!(aantal("N-WE-RI-HWA_RIOOLPUT-G", "X-Situatie"), 0);
        assert_eq!(aantal("N-WE-RI-HWA_RIOOLPUT-G", "*U12"), 0);
        assert_eq!(aantal("N-WE-AM-M", "A$C68F088EE"), 0);
        // Een tekenkader heeft in de NLCS geen symbolen.
        assert_eq!(aantal("X-XX-AL-TEKENBLAD_KADER-G", "KADER_A1"), 0);
    }

    #[test]
    fn teksthoogte_zonder_schaal_in_de_stijl() {
        let tekst = |stijl: &str, hoogte: f64| {
            let mut t = Text::new();
            t.style = stijl.to_string();
            t.height = hoogte;
            EntityType::Text(t)
        };
        let naam = controle::beoordeel_naam("N-WE-VH-T25").ok().unwrap();
        let uitkomst = |teksten: &[EntityType]| {
            let mut inhoud = Inhoud::nieuw(&acadrust::CadDocument::new());
            inhoud.laag(&naam, &teksten.iter().collect::<Vec<_>>());
            let (fouten, onbekend) = inhoud.teksten_zonder_schaal();
            (fouten.len(), onbekend)
        };
        let (goed, fout) = (tekst("NLCS-ISO", 0.5), tekst("NLCS-ISO-T25", 0.7));
        let schaal = |stijl: &str, factor: f64| tekst(stijl, 2.5 * factor);
        let m200 = schaal("NLCS-ISO-M200-T25", 0.2);
        let m500 = schaal("NLCS-ISO-M500-T25", 0.5);
        // Geen schaal bekend, een schaal, en twee schalen.
        assert_eq!(uitkomst(&[goed.clone(), fout.clone()]), (0, 2));
        assert_eq!(
            uitkomst(&[goed.clone(), fout.clone(), m200.clone()]),
            (1, 0)
        );
        assert_eq!(uitkomst(&[goed, fout, m200, m500]), (0, 1));
    }

    #[test]
    fn schaal_van_de_laag_en_van_de_stijl() {
        let doc = acadrust::CadDocument::new();
        let afwijking = |laag: &str, stijl: &str| {
            let naam = controle::beoordeel_naam(laag).ok().unwrap();
            let mut maat = acadrust::entities::DimensionLinear::default();
            maat.base.style_name = stijl.to_string();
            let maat = EntityType::Dimension(Box::new(acadrust::entities::Dimension::Linear(maat)));
            let gevonden = Inhoud::nieuw(&doc).laag(&naam, &[&maat]);
            assert!(gevonden.iter().all(|b| b.soort == Soort::Afwijking));
            gevonden.into_iter().map(|b| b.tekst).next()
        };
        let m500 = "NLCS-M500-T25-PIJL";
        assert_eq!(
            afwijking("N-WE-VH-M-200", m500).as_deref(),
            Some("maatstijl voor 1:500 op een laag voor 1:200 (1 object)")
        );
        assert!(afwijking("N-WE-VH-GOOT-M-200", "NLCS-MM500-T25-PIJL").is_some());
        for (laag, stijl) in [
            ("N-WE-VH-M-500", m500),
            ("N-WE-VH-M", m500),
            ("N-WE-VH-M", "NLCS-ANNOTATIEF-T25-PIJL"),
            ("N-WE-VH-M-200", "Standard"),
        ] {
            assert_eq!(afwijking(laag, stijl), None, "{laag} {stijl}");
        }
        assert_eq!(
            noemer_van(false, "NLCS-ISO-M1000-T25").as_deref(),
            Some("1000")
        );
    }

    #[test]
    fn teksthoogte_van_een_maatstijl() {
        let naam = "NLCS-M200-T25-PIJL";
        let fout = |hoogte: f64, schaal: f64| {
            let mut stijl = acadrust::tables::DimStyle::new(naam);
            stijl.dimtxt = hoogte;
            stijl.dimscale = schaal;
            let mut doc = acadrust::CadDocument::new();
            doc.dim_styles.add(stijl).unwrap();
            maathoogte_fout(&doc, naam, &maatstijl(naam).unwrap())
        };
        assert_eq!(fout(0.5, 1.0), None);
        assert_eq!(fout(2.5, 0.2), None);
        assert_eq!(fout(2.5, 0.0), None);
        assert!(fout(0.36, 1.0).unwrap().contains("1.80 mm"));
    }

    #[test]
    fn vlakvulling_op_een_andere_laag() {
        let mut inhoud = Inhoud {
            symbolen: Vec::new(),
            arceringen: HashSet::new(),
            ..Inhoud::nieuw(&acadrust::CadDocument::new())
        };
        let vlak = EntityType::Hatch(Box::new(acadrust::entities::Hatch::solid()));
        for (element, soort) in [
            ("A", Some(Soort::Afwijking)),
            ("G", Some(Soort::Fout)),
            ("S", Some(Soort::Fout)),
            ("V", None),
        ] {
            let naam = format!("N-WE-VH-OPENVERHARDING_TEGEL-{element}");
            let naam = controle::beoordeel_naam(&naam).ok().unwrap();
            let uit = inhoud.laag(&naam, &[&vlak]);
            assert_eq!(uit.first().map(|b| b.soort), soort, "-{element}");
        }
    }

    #[test]
    fn symbool_en_arcering_bij_de_laag() {
        let mut inhoud = Inhoud {
            symbolen: Vec::new(),
            arceringen: ["AVH-TEGEL-SO".to_string()].into(),
            ..Inhoud::nieuw(&acadrust::CadDocument::new())
        };
        let naam = |laag| controle::beoordeel_naam(laag).ok().unwrap();
        let put = naam("N-WE-RI-DWA_PUT-S");
        assert_eq!(inhoud.symbool_fout("NLCS_SYM_SRI-PUT-SO (2)", &put), None);
        assert_eq!(inhoud.symbool_fout("*U12", &put), None);
        let fout = |blok| inhoud.symbool_fout(blok, &put).unwrap();
        assert_eq!(fout("PUT").0, Soort::Fout);
        assert!(fout("V-SRI-PUT-SO").1.contains("status V"));
        assert!(fout("SVH-KOLK-SO").1.contains("hoofdgroep VH"));
        let tegel = naam("N-WE-VH-OPENVERHARDING_TEGEL-A");
        assert_eq!(inhoud.arcering_fout("AVH-TEGEL-SO", &tegel), None);
        let fout = |patroon| inhoud.arcering_fout(patroon, &tegel).unwrap().0;
        assert_eq!(fout("ANSI31"), Soort::Fout);
        assert_eq!(fout("AVH-ZELFBEDACHT-SO"), Soort::Afwijking);

        // Een maat die uit elkaar is gehaald, behalve in een KLIC-melding.
        let tekst = EntityType::Text(Text::new());
        let maat = |inhoud: &mut Inhoud, laag| inhoud.laag(&naam(laag), &[&tekst]);
        assert_eq!(maat(&mut inhoud, "N-WE-VH-M")[0].soort, Soort::Fout);
        assert_eq!(maat(&mut inhoud, "B-OI-KL-GAS_LD-M"), []);

        let cirkel = EntityType::Circle(Circle::default());
        let uit = inhoud.laag(&put, &[&cirkel]);
        assert_eq!(uit[0].punt, Punt::Element);
        assert_eq!(
            uit[0].tekst,
            "lijnwerk hoort niet op een laag met -S (1 object)"
        );
    }
}
