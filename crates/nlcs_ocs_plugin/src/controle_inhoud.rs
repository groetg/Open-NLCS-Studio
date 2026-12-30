//! Het tweede deel van de NLCS-controle: past wat er getekend is bij het element
//! in de laagnaam, en kloppen symbolen, arceringen, teksthoogtes, stijlnamen en
//! lettertypes (requirementssoftware 5.2, §2.4).

use super::controle::{objecten, Bevinding, Naam, Punt, Soort};
use super::*;
use std::collections::BTreeMap;

/// De teksthoogtes in de tabel ZZ van de NLCS 5.2, in mm op papier.
const HOOGTES: [(&str, f64); 6] = [
    ("T18", 1.8),
    ("T25", 2.5),
    ("T30", 3.0),
    ("T35", 3.5),
    ("T50", 5.0),
    ("T70", 7.0),
];

/// Een stijlnaam uit elkaar gehaald (Formele Beschrijving §4.5.12 en §4.6.7).
struct Stijlnaam {
    /// Tekeneenheden per mm op papier; `None` bij een annotatieve stijl.
    factor: Option<f64>,
    hoogte: (&'static str, f64),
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
    let optie = *HOOGTES.iter().find(|(code, _)| hoogte.starts_with(code))?;
    let rest = &hoogte[optie.0.len()..];
    Some(Stijlnaam {
        factor,
        hoogte: optie,
        rest: rest.strip_prefix("_CURSIEF").unwrap_or(rest).to_string(),
    })
}

/// `Ok(None)` voor `NLCS-ISO` zonder schaal en hoogte.
fn tekststijl(naam: &str) -> Result<Option<Stijlnaam>, ()> {
    let naam = naam.to_uppercase();
    let rest = ["NLCS-ISO", "NLCS-RVV"]
        .iter()
        .find_map(|begin| naam.strip_prefix(begin))
        .ok_or(())?;
    if matches!(rest, "" | "_CURSIEF") {
        return Ok(None);
    }
    let stijl = rest.strip_prefix('-').and_then(stijlnaam).ok_or(())?;
    match stijl.rest.is_empty() {
        true => Ok(Some(stijl)),
        false => Err(()),
    }
}

fn is_maatstijl(naam: &str) -> bool {
    let naam = naam.to_uppercase();
    let Some(stijl) = naam.strip_prefix("NLCS-").and_then(stijlnaam) else {
        return false;
    };
    let mut delen = stijl.rest.split('_');
    let symbool = matches!(
        delen.next(),
        Some("-PIJL" | "-SCHRAP" | "-BOL" | "-OPENBOL")
    );
    symbool
        && delen.all(|deel| {
            let decimalen = deel.strip_prefix(['L', 'H']);
            matches!(deel, "A" | "X") || decimalen.is_some_and(|n| n.parse::<u8>().is_ok())
        })
}

/// Wat er op een laag met dit element niet hoort.
fn hoort_niet(entiteit: &EntityType, element: &str) -> Option<&'static str> {
    use EntityType as E;
    let wat = match entiteit {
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
    };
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
}

impl Inhoud {
    pub(super) fn nieuw() -> Self {
        let arceringen = std::fs::read_dir(patterns_dir())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|bestand| Some(bestand.path().file_stem()?.to_str()?.to_uppercase()))
            .collect();
        Self {
            symbolen: alle_symbolen(),
            arceringen,
            stijlen: BTreeMap::new(),
        }
    }

    fn symbool_fout(&self, blok: &str, naam: &Naam) -> Option<(Soort, String)> {
        // Een dynamisch of naamloos blok zegt niet welk symbool het is.
        if blok.starts_with('*') {
            return None;
        }
        let symbool = symboolnaam_van_blok(blok).to_uppercase();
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
        let stam = symboolstam(&symbool);
        let entry = self
            .symbolen
            .iter()
            .find(|entry| symboolstam(&entry.name).eq_ignore_ascii_case(stam));
        let Some(groep) = hoofdgroep_in(stam, 'S') else {
            return Some((
                Soort::Fout,
                format!(
                    "symbool {symbool} heeft geen NLCS-naam, zoals S{}-NAAM-SO",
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
        (!past).then(|| {
            (
                Soort::Fout,
                format!("symbool {symbool} hoort op een laag van hoofdgroep {groep}"),
            )
        })
    }

    fn arcering_fout(&self, patroon: &str, naam: &Naam) -> Option<(Soort, String)> {
        let patroon = patroon.to_uppercase();
        let stam = symboolstam(&patroon);
        let Some(groep) = hoofdgroep_in(stam, 'A') else {
            return Some((
                Soort::Fout,
                format!(
                    "arcering {patroon} is niet van de NLCS; die heet A{}-NAAM-SO",
                    naam.laag.hoofdgroep
                ),
            ));
        };
        if !self.arceringen.is_empty() && !self.arceringen.contains(&patroon) {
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
                if !maat {
                    if let Some(tekst) = Self::tekst_fout(stijl, *hoogte, &naam.element) {
                        meld(Soort::Fout, Punt::Teksthoogte, tekst);
                    }
                }
            }
            let losse_maat = naam.element == "M" && stijl.is_some();
            // Een netbeheerder levert maten in de KLIC als losse tekst en lijnen.
            let van_klic = losse_maat && naam.laag.discipline == "OI";
            let niet = hoort_niet(entiteit, &naam.element).filter(|_| !van_klic);
            if let Some(wat) = niet {
                let tekst = match losse_maat {
                    true => "losse tekst in plaats van een maat".to_string(),
                    false => format!("{wat} hoort niet op een laag met -{}", naam.element),
                };
                meld(Soort::Fout, Punt::Element, tekst);
                continue;
            }
            let fout = match entiteit {
                EntityType::Insert(blok) if naam.element.starts_with('S') => {
                    self.symbool_fout(&blok.block_name, naam)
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
            let goed = match maat {
                true => is_maatstijl(&stijl),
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
        ] {
            assert!(tekststijl(naam).is_ok(), "{naam}");
        }
        for naam in ["Standard", "NLCS-ISO-M200-T25_ITALIC", "NLCS-ISO-M200-T40"] {
            assert!(tekststijl(naam).is_err(), "{naam}");
        }
        for naam in [
            "NLCS-M100-T25-PIJL",
            "NLCS-MM20-T25_CURSIEF-BOL",
            "NLCS-ANNOTATIEF-T25-PIJL",
            "NLCS-M500_T25-OPENBOL_X_L2_H1",
        ] {
            assert!(is_maatstijl(naam), "{naam}");
        }
        for naam in ["ISO-25", "NLCS-M100-T25", "NLCS-M100-T25-STIP"] {
            assert!(!is_maatstijl(naam), "{naam}");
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
                        assert!(is_maatstijl(&stijl.name), "{}", stijl.name);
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
    }

    #[test]
    fn symbool_en_arcering_bij_de_laag() {
        let mut inhoud = Inhoud {
            symbolen: Vec::new(),
            arceringen: ["AVH-TEGEL-SO".to_string()].into(),
            stijlen: BTreeMap::new(),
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
