//! Schat bij een laag met een foute naam op welk NLCS-object hij hoort: uit de
//! woorden in de laagnaam en uit de symbolen en arceringen die erop staan. Het
//! blijft een schatting: de gebruiker kiest, en niets hiervan gaat vanzelf.

use super::controle::{beoordeel_naam, Bevinding};
use super::controle_inhoud::{objecten_bij_symbool, soort_object};
use super::*;
use std::collections::{BTreeMap, BTreeSet};

/// Hoeveel objecten er hoogstens in de keuzelijst komen.
const MAX_KEUZES: usize = 4;
/// Zoveel moet een object ten minste lijken.
const DREMPEL: f64 = 0.42;

/// Woorden die niets over het object zeggen.
const ZEGT_NIETS: &[&str] = &[
    "alg",
    "algemeen",
    "arc",
    "arcering",
    "buro",
    "symb",
    "symbool",
    "lijn",
    "laag",
    "layer",
    "default",
    "blocks",
    "block",
    "blok",
    "nieuw",
    "bestaand",
    "best",
    "gebied",
    "thema",
    "circel",
    "cirkel",
    "ref",
    "xref",
    "tekst",
    "text",
    "dimension",
    "maatvoering",
    "maat",
    "van",
    "met",
    "voor",
    "niet",
    "zichtbaar",
    "zichtbare",
    "zijde",
    "onderzijde",
    "bovenzijde",
    "wit",
    "zwart",
    "rood",
    "grijs",
    "lengte",
    "hulp",
    "riolering",
    "bocht",
    "nutsbedrijven",
    "geen",
    "opp",
    "ontwerp",
    "voormalig",
    "extra",
    "witlaag",
];

/// Gewone woorden met de naam die de NLCS ervoor heeft.
const HEET: &[(&str, &str)] = &[
    ("straatmeubilair", "meubilair"),
    ("huisaansluiting", "uitlegger"),
    ("rwa", "hwa"),
    ("vwa", "dwa"),
    ("vuilwater", "dwa"),
    ("regenwater", "hwa"),
    ("hartlijn", "as"),
    ("hartlijnen", "as"),
    ("asweg", "as"),
    ("bgt", "topografie"),
    ("kantverharding", "verharding"),
    ("hoogtes", "hoogte"),
    ("gebouw", "bebouwing"),
    ("gebouwen", "bebouwing"),
];

/// Woorden die de hoofdgroep verraden.
const GROEP: &[(&str, &str)] = &[
    ("straatmeubilair", "IE"),
    ("riool", "RI"),
    ("riolering", "RI"),
    ("drainage", "RI"),
    ("huisaansluiting", "RI"),
    ("straat", "VH"),
    ("verharding", "VH"),
    ("rijbaan", "VH"),
    ("trottoir", "VH"),
    ("parkeerstrook", "VH"),
    ("groen", "GR"),
    ("nutsbedrijven", "KL"),
    ("kabels", "KL"),
    ("waterleiding", "KL"),
    ("water", "OG"),
    ("markering", "VW"),
    ("gbkn", "OG"),
    ("bgt", "OG"),
    ("kader", "AL"),
];

/// Waar een woord over gaat, met het algemeenste object dat de NLCS daarvoor
/// heeft: voor lijnen, en voor vlakken. Het begin van het woord telt; een begin
/// van hoogstens drie letters is het hele woord. Het eerste dat past gaat voor.
/// Alleen RI kent een echt object OVERIG.
struct Onderwerp {
    woorden: &'static [&'static str],
    groep: &'static str,
    lijn: &'static str,
    vlak: &'static str,
}

const fn onderwerp(
    woorden: &'static [&'static str],
    groep: &'static str,
    lijn: &'static str,
    vlak: &'static str,
) -> Onderwerp {
    Onderwerp {
        woorden,
        groep,
        lijn,
        vlak,
    }
}

const ONDERWERPEN: &[Onderwerp] = &[
    onderwerp(
        &[
            "nuts",
            "kabel",
            "klic",
            "k&l",
            "waterleiding",
            "gasleiding",
            "drinkwater",
            "telecom",
            "glasvezel",
        ],
        "KL",
        "STROOK",
        "STROOK",
    ),
    onderwerp(
        &[
            "riool",
            "riolering",
            "standleiding",
            "standpijp",
            "huisaansluiting",
            "leiding",
            "buis",
            "buizen",
            "afvoer",
            "put",
            "putten",
            "kolk",
            "pvc",
            "pp",
        ],
        "RI",
        "OVERIG",
        "OVERIG",
    ),
    onderwerp(
        &["band", "banden", "opsluit"],
        "VH",
        "KANTOPSLUITING",
        "KANTOPSLUITING",
    ),
    onderwerp(
        &["beton"],
        "VH",
        "GESLOTENVERHARDING_BETON",
        "GESLOTENVERHARDING_BETON",
    ),
    onderwerp(
        &["stelspecie", "mortel", "fundering"],
        "VH",
        "FUNDERING",
        "FUNDERING",
    ),
    onderwerp(
        &[
            "bebouw",
            "beb",
            "gebouw",
            "woning",
            "rijwoning",
            "appartement",
            "balkon",
            "daklijn",
            "dak",
            "gevel",
            "schuur",
            "garage",
            "pand",
        ],
        "OG",
        "BEBOUWING",
        "BEBOUWING",
    ),
    onderwerp(
        &[
            "verhard",
            "verh",
            "rijbaan",
            "parkeer",
            "parkeren",
            "trottoir",
            "voetpad",
            "fietspad",
            "pad",
            "stoep",
            "straat",
            "bestrating",
            "klinker",
            "tegel",
            "inrit",
            "oprit",
            "kant",
            "ontsluiting",
        ],
        "VH",
        "KANTVERHARDING",
        "OPENVERHARDING",
    ),
    onderwerp(&["gras"], "GR", "GRAS", "GRAS"),
    onderwerp(&["bomen", "boom"], "GR", "BOOM", "BOOM"),
    onderwerp(
        &["groen", "beplant", "plant"],
        "GR",
        "GROENVOORZIENING",
        "BEPLANTING",
    ),
    onderwerp(
        &["water", "sloot", "vijver", "wadi"],
        "OG",
        "WATER",
        "WATER",
    ),
    onderwerp(
        &["kadast", "perceel", "percelen"],
        "KG",
        "KADASTRAAL",
        "KADASTRAAL",
    ),
    onderwerp(
        &["verlichting", "lantaarn", "licht"],
        "OV",
        "LICHTMAST",
        "LICHTMAST",
    ),
    onderwerp(&["grond", "ontgrav", "zand"], "GW", "GROND", "GROND"),
    onderwerp(
        &["uitg", "uitgeefbaar", "terrein"],
        "OG",
        "TERREIN",
        "TERREIN",
    ),
    onderwerp(
        &[
            "basiskaart",
            "topo",
            "ondergrond",
            "luchtfoto",
            "lufo",
            "bgt",
            "gbkn",
        ],
        "OG",
        "TOPOGRAFIE",
        "TOPOGRAFIE",
    ),
    onderwerp(&["detail"], "ZZ", "DETAIL1", "DETAIL1"),
    onderwerp(&["titelblok", "stempel"], "AL", "TEKENBLAD", "TEKENBLAD"),
    onderwerp(
        &[
            "tabel",
            "tekst",
            "text",
            "dimension",
            "maatvoering",
            "noordpijl",
            "logo",
        ],
        "AL",
        "AANKLEDING",
        "AANKLEDING",
    ),
];

/// Het algemeenste object van een hoofdgroep, als verder niets bekend is.
/// Waar de NLCS er geen heeft is het een hulplijn in die hoofdgroep.
const ALGEMEEN: &[(&str, &str)] = &[
    ("AL", "AANKLEDING"),
    ("GR", "GROENVOORZIENING"),
    ("GW", "GROND"),
    ("IE", "MEUBILAIR"),
    ("KG", "GRENS"),
    ("KL", "STROOK"),
    ("KW", "KUNSTWERK"),
    ("MO", "LOCATIE"),
    ("OG", "TOPOGRAFIE"),
    ("RI", "OVERIG"),
    ("SB", "SPOOR"),
    ("VH", "OPENVERHARDING"),
    ("VW", "MARKERING"),
];

/// Zoveel punten krijgt het algemene object van een onderwerp.
const ONDERWERP_PUNTEN: f64 = 0.55;
/// Hoogstens, als een object alleen een deel van een woord deelt: verharding
/// zegt nog niet HALFVERHARDING.
const DEELS: f64 = 0.5;

/// De onderwerpen in deze woorden, het duidelijkste eerst.
fn onderwerpen(laag: &str, woorden: &[String]) -> Vec<&'static Onderwerp> {
    let laag = laag.to_lowercase();
    let past = |begin: &str| match begin {
        "k&l" => laag.contains(begin),
        kort if kort.len() <= 3 => woorden.iter().any(|w| w == kort),
        begin => woorden.iter().any(|w| w.starts_with(begin)),
    };
    ONDERWERPEN
        .iter()
        .filter(|o| o.woorden.iter().any(|begin| past(begin)))
        .collect()
}

/// Waar de namen van de blokken en de teksten over gaan, als dat voor minstens
/// de helft van de objecten hetzelfde is.
fn onderwerp_van_inhoud(objecten: &[&EntityType]) -> Option<&'static Onderwerp> {
    let mut stemmen = vec![0usize; ONDERWERPEN.len()];
    for entiteit in objecten {
        let naam = match entiteit {
            EntityType::Insert(blok) => naam_van_blok(&blok.block_name).to_string(),
            EntityType::Text(t) => t.value.clone(),
            EntityType::MText(t) => zonder_opmaak(&t.value),
            _ => continue,
        };
        if let Some(eerste) = onderwerpen(&naam, &woorden(&naam)).first() {
            let plek = ONDERWERPEN.iter().position(|o| std::ptr::eq(o, *eerste))?;
            stemmen[plek] += 1;
        }
    }
    let (plek, aantal) = stemmen.iter().enumerate().max_by_key(|(_, n)| **n)?;
    (*aantal > 0 && aantal * 2 >= objecten.len()).then(|| &ONDERWERPEN[plek])
}

/// Wat `schat` vindt.
#[derive(Debug, Default)]
pub(super) struct Schatting {
    pub(super) bases: Vec<Basis>,
    /// Niets wijst op een onderwerp: het zijn alleen algemene objecten.
    pub(super) onbekend: bool,
}

/// Een laagnaam zonder element, en of het een doorsnede is.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Basis {
    pub(super) naam: String,
    pub(super) doorsnede: bool,
}

/// Wat de rest van de tekening zegt over wat hier gebruikelijk is.
#[derive(Default)]
pub(super) struct Gebruik {
    /// Hoeveel objecten er per hoofdgroep en discipline op goede lagen staan.
    groepen: BTreeMap<(String, String), usize>,
    pub(super) discipline: Option<String>,
}

impl Gebruik {
    pub(super) fn van(doc: &acadrust::CadDocument) -> Self {
        let mut uit = Self::default();
        let mut disciplines: BTreeMap<String, usize> = BTreeMap::new();
        for entiteit in doc.entities() {
            let Ok(laag) = LayerName::parse(&entiteit.common().layer) else {
                continue;
            };
            if !discipline_codes().contains(&laag.discipline)
                || !hoofdgroep_codes().contains(&laag.hoofdgroep)
            {
                continue;
            }
            if !matches!(laag.discipline.as_str(), "XX" | "OI") {
                *disciplines.entry(laag.discipline.clone()).or_default() += 1;
            }
            let plek = (laag.hoofdgroep, laag.discipline);
            *uit.groepen.entry(plek).or_default() += 1;
        }
        let meeste = disciplines.into_iter().max_by_key(|(_, aantal)| *aantal);
        uit.discipline = meeste.map(|(discipline, _)| discipline);
        uit
    }

    fn discipline_bij(&self, groep: &str) -> String {
        let bij = self.groepen.iter().filter(|((g, _), _)| g == groep);
        let meeste = bij.max_by_key(|(_, aantal)| **aantal);
        let gevonden = meeste.map(|((_, discipline), _)| discipline.clone());
        gevonden
            .or_else(|| self.discipline.clone())
            .unwrap_or_else(|| "WE".to_string())
    }

    fn kent(&self, groep: &str) -> bool {
        self.groepen.keys().any(|(g, _)| g == groep)
    }

    /// De hoofdgroep voor een object dat overal mag, zoals een aanpijling.
    fn hoofdgroep(&self) -> &str {
        let eigen = self.groepen.iter().filter(|((groep, discipline), _)| {
            !matches!(groep.as_str(), "OG" | "KL" | "AL") && discipline != "XX"
        });
        let meeste = eigen.max_by_key(|(_, aantal)| **aantal);
        meeste.map_or("VH", |((groep, _), _)| groep.as_str())
    }
}

fn woorden(naam: &str) -> Vec<String> {
    let delen = naam.split(|c: char| !c.is_alphanumeric());
    delen
        .map(str::to_lowercase)
        .filter(|deel| !deel.is_empty())
        .collect()
}

/// Hoe goed twee woorden op elkaar lijken, van 0 tot 1.
fn lijkt(a: &str, b: &str) -> f64 {
    if a == b {
        return 1.0;
    }
    let (kort, lang) = if a.len() < b.len() { (a, b) } else { (b, a) };
    if kort.len() >= 5 && lang.contains(kort) {
        return 0.5 + 0.4 * kort.len() as f64 / lang.len() as f64;
    }
    let gelijk = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
    // parkeren en parkeerplaats, hoogtes en hoogte.
    if gelijk >= 5 {
        0.4 + 0.3 * gelijk as f64 / lang.chars().count() as f64
    } else {
        0.0
    }
}

/// De status in een laagnaam, als die er staat.
fn status_in(laag: &str, woorden: &[String]) -> Option<&'static str> {
    let letter = laag.split_once('-').map(|(begin, _)| begin);
    let bekend = STATUS_UI.iter().map(|(_, code)| *code);
    if let Some(code) = bekend.into_iter().find(|code| letter == Some(*code)) {
        return Some(code);
    }
    let heeft = |zoek: &[&str]| woorden.iter().any(|w| zoek.contains(&w.as_str()));
    if heeft(&["voormalig", "voormalige", "vervallen", "sloop"]) {
        Some("V")
    } else if heeft(&["nw", "nieuw", "ontwerp"]) {
        Some("N")
    } else if heeft(&["bestaand", "best", "gbkn", "bgt"]) {
        Some("B")
    } else {
        None
    }
}

/// Wat de symbolen en arceringen op de laag zeggen: hoofdgroep en object, met het
/// deel van die objecten dat eronder valt.
fn uit_inhoud(objecten: &[&EntityType]) -> BTreeMap<(String, String), f64> {
    let mut stemmen: BTreeMap<(String, String), f64> = BTreeMap::new();
    let mut namen: BTreeMap<String, usize> = BTreeMap::new();
    for entiteit in objecten {
        let naam = match entiteit {
            EntityType::Insert(blok) => naam_van_blok(&blok.block_name).to_uppercase(),
            EntityType::Hatch(arcering) => arcering.pattern.name.to_uppercase(),
            _ => continue,
        };
        *namen.entry(naam).or_default() += 1;
    }
    let totaal: usize = namen.values().sum();
    for (naam, aantal) in namen {
        let deel = aantal as f64 / totaal as f64;
        let stam = naam.strip_suffix("-SO").unwrap_or(&naam);
        let Some((groep, _)) = stam.get(1..).and_then(|rest| rest.split_once('-')) else {
            continue;
        };
        let passend: Vec<String> = if naam.starts_with('S') {
            let stam = symboolstam(zonder_nieuw(&naam)).to_string();
            let objecten = objecten_bij_symbool(groep, &stam);
            objecten.into_iter().map(str::to_string).collect()
        } else {
            let objecten = object_tree()
                .iter()
                .filter(|obj| !obj.aobject.is_empty() && stam.starts_with(&obj.aobject));
            objecten.map(|obj| obj.omschrijving.clone()).collect()
        };
        // Staat een symbool bij veel objecten, dan zegt het weinig.
        for object in &passend {
            let gewicht = deel / (passend.len() as f64).sqrt();
            *stemmen
                .entry((groep.to_string(), object.clone()))
                .or_default() += gewicht;
        }
    }
    stemmen
}

/// De objecten waar deze laag het meest op lijkt, de beste eerst. Is er geen, dan
/// een zo algemeen mogelijk object over hetzelfde onderwerp.
pub(super) fn schat(laag: &str, objecten: &[&EntityType], gebruik: &Gebruik) -> Schatting {
    let alle = woorden(laag);
    let status = status_in(laag, &alle);
    let groep = alle.iter().find_map(|woord| {
        let past = GROEP.iter().find(|(begin, _)| woord.starts_with(begin));
        let code = hoofdgroep_codes()
            .iter()
            .find(|code| laag.split('-').any(|deel| deel == code.as_str()));
        past.map(|(_, groep)| *groep).or(code.map(String::as_str))
    });
    let zoek: Vec<&str> = alle
        .iter()
        .map(|woord| {
            let naam = HEET.iter().find(|(gewoon, _)| gewoon == woord);
            naam.map_or(woord.as_str(), |(_, nlcs)| *nlcs)
        })
        .filter(|woord| woord.len() >= 2 && !ZEGT_NIETS.contains(woord))
        .filter(|woord| !woord.starts_with(|c: char| c.is_ascii_digit()))
        .filter(|woord| {
            let code = woord.to_uppercase();
            woord.len() > 2 || *woord == "as" && !discipline_codes().contains(&code)
        })
        .collect();
    let gewicht: f64 = zoek.iter().map(|woord| woord.len() as f64).sum();
    let stemmen = uit_inhoud(objecten);
    let arcering = objecten
        .iter()
        .any(|e| matches!(soort_object(e), Some("arcering" | "vlakvulling")));
    let lijnen = objecten.iter().any(|e| soort_object(e) == Some("lijnwerk"));
    let mut themas = onderwerpen(laag, &alle);
    if themas.is_empty() {
        themas.extend(onderwerp_van_inhoud(objecten));
    }
    let bij_thema = |o: &Onderwerp| match arcering && !lijnen {
        true => o.vlak,
        false => o.lijn,
    };

    // Een object dat overal mag, zoals een aanpijling, krijgt een hoofdgroep.
    let in_groep = |eigen: &'static str| match eigen {
        "ZZ" => groep
            .filter(|g| *g != "AL")
            .unwrap_or(gebruik.hoofdgroep())
            .to_string(),
        eigen => eigen.to_string(),
    };
    let mut kansen: Vec<(f64, usize, String, String)> = Vec::new();
    for object in object_tree()
        .iter()
        .filter(|obj| !obj.omschrijving.starts_with('('))
    {
        // Een bewerking, zoals OPHOOGTEBRENGEN, alleen als de laagnaam die noemt.
        let bewerking = object.omschrijving.split_once('-').map(|(_, naam)| naam);
        let genoemd = |naam: &str| woorden(naam).iter().any(|w| zoek.contains(&w.as_str()));
        if bewerking.is_some_and(|naam| !genoemd(naam)) {
            continue;
        }
        let delen = woorden(&object.omschrijving);
        let beste = |woord: &str| {
            delen
                .iter()
                .map(|deel| lijkt(woord, deel))
                .fold(0.0, f64::max)
        };
        let geraakt: f64 = zoek
            .iter()
            .map(|woord| woord.len() as f64 * beste(woord))
            .sum();
        let bij_naam = if gewicht > 0.0 {
            geraakt / gewicht
        } else {
            0.0
        };
        let gedekt = delen
            .iter()
            .map(|deel| {
                zoek.iter()
                    .map(|woord| lijkt(woord, deel))
                    .fold(0.0, f64::max)
            })
            .sum::<f64>()
            / delen.len().max(1) as f64;
        let plek = (object.hoofdgroep.clone(), object.omschrijving.clone());
        let inhoud = stemmen.get(&plek).copied().unwrap_or(0.0);
        if bij_naam == 0.0 && inhoud == 0.0 {
            continue;
        }
        // "leiding" in "standleiding" zegt nog niets over CHEMIE_LEIDING.
        let precies = zoek
            .iter()
            .any(|woord| delen.iter().any(|deel| deel == woord));
        let raak = zoek.iter().filter(|woord| beste(woord) > 0.0).count();
        let mut punten = 0.65 * bij_naam + 0.2 * gedekt + 0.7 * inhoud;
        if !precies && raak < 2 && inhoud == 0.0 {
            punten = punten.min(DEELS);
        }
        match groep {
            Some(groep) if groep == object.hoofdgroep => punten += 0.15,
            Some(_) => punten -= 0.15,
            None if !gebruik.kent(&object.hoofdgroep) && object.hoofdgroep != "ZZ" => {
                punten -= 0.15;
            }
            None => {}
        }
        let begin = delen.first().map_or(0.0, |deel| {
            zoek.iter()
                .map(|woord| lijkt(woord, deel))
                .fold(0.0, f64::max)
        });
        if groep.is_none() && !precies && begin == 0.0 && inhoud == 0.0 {
            punten -= 0.25;
        }
        if arcering && object.elementen.iter().any(|element| element == "A") {
            punten += 0.05;
        }
        // Het algemene object van het onderwerp gaat voor op zijn buren.
        let thema = themas.iter().position(|o| {
            o.groep == object.hoofdgroep && bij_thema(o) == object.omschrijving.as_str()
        });
        if thema == Some(0) {
            punten = (punten + 0.15).max(ONDERWERP_PUNTEN);
        }
        if punten >= DREMPEL {
            let groep = in_groep(&object.hoofdgroep);
            kansen.push((punten, delen.len(), groep, object.omschrijving.clone()));
        }
    }
    // Een onderwerp dat in geen objectnaam voorkomt, zoals balkon.
    for (i, o) in themas.iter().take(2).enumerate() {
        let (object, plek) = (bij_thema(o), in_groep(o.groep));
        let bestaat = |obj: &&nlcs_core::object::NlcsObject| {
            obj.hoofdgroep == o.groep && obj.omschrijving == object
        };
        let al = kansen.iter().any(|k| k.2 == plek && k.3 == object);
        if !al && object_tree().iter().any(|obj| bestaat(&obj)) {
            let punten = ONDERWERP_PUNTEN - 0.05 * i as f64;
            kansen.push((punten, 1, plek, object.to_string()));
        }
    }
    let onbekend = kansen.is_empty();
    // Bij gelijke punten het algemeenste object, en dan in de hoofdgroep die het
    // meest voorkomt (5.0.2 heeft HULPLIJN in elke hoofdgroep).
    let gewoon = |kans: &(f64, usize, String, String)| kans.2 == gebruik.hoofdgroep();
    kansen.sort_by(|a, b| {
        b.0.total_cmp(&a.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| gewoon(b).cmp(&gewoon(a)))
            .then_with(|| a.3.cmp(&b.3))
    });
    let beste = kansen.first().map_or(0.0, |kans| kans.0);
    kansen.retain(|kans| kans.0 >= beste - 0.2);

    let doorsnede = alle.iter().any(|woord| woord == "doorsnede");
    let mut uit: Vec<Basis> = Vec::new();
    let mut voeg_toe = |status: &str, groep: &str, object: &str| {
        let (status, discipline) = match groep {
            "AL" => ("X", "XX".to_string()),
            _ => (status, gebruik.discipline_bij(groep)),
        };
        let begin = format!("{status}-{discipline}-{groep}");
        let naam = match object {
            "" => begin,
            object => format!("{begin}-{object}"),
        };
        let basis = Basis { naam, doorsnede };
        if !uit.contains(&basis) && beoordeel_naam(&format!("{}-T25", basis.naam)).is_ok() {
            uit.push(basis);
        }
    };
    let gekozen = status.unwrap_or("N");
    for (i, (_, _, groep, object)) in kansen.iter().take(MAX_KEUZES).enumerate() {
        // Zegt de laagnaam niet of het nieuw of bestaand is, dan kan het allebei.
        // Ondergrond is meestal bestaand.
        let (eerst, anders) = match (status, groep.as_str()) {
            // Wat vervalt staat er nu soms nog.
            (Some("V"), _) => ("V", "B"),
            (Some(status), _) => (status, status),
            (None, "OG") => ("B", "N"),
            _ => ("N", "B"),
        };
        voeg_toe(eerst, groep, object);
        if i == 0 {
            voeg_toe(anders, groep, object);
        }
    }
    // Alleen tekst of maten: die hoeven geen object te hebben.
    let los = |e: &&EntityType| matches!(soort_object(e), Some("tekst" | "maatvoering"));
    if !objecten.is_empty() && objecten.iter().all(los) {
        voeg_toe(gekozen, groep.unwrap_or(gebruik.hoofdgroep()), "");
    }
    if onbekend {
        let eigen = groep.map(|groep| {
            let object = ALGEMEEN.iter().find(|(g, _)| *g == groep);
            (groep, object.map_or("HULPLIJN", |(_, object)| *object))
        });
        let hulplijn = (lijnen || objecten.is_empty())
            .then(|| (groep.unwrap_or(gebruik.hoofdgroep()), "HULPLIJN"));
        let keuzes = eigen.into_iter().chain([("AL", "AANKLEDING")]);
        for (groep, object) in keuzes.chain(hulplijn) {
            voeg_toe(gekozen, groep, object);
        }
    }
    Schatting {
        bases: uit,
        onbekend,
    }
}

/// Wat er op de laag staat, zodat te zien is waar het om gaat.
pub(super) fn inhoud(objecten: &[&EntityType]) -> String {
    let mut soorten: BTreeMap<&str, (usize, BTreeSet<String>)> = BTreeMap::new();
    for entiteit in objecten {
        let (soort, voorbeeld) = match entiteit {
            EntityType::Text(t) => ("tekst", Some(t.value.clone())),
            EntityType::MText(t) => ("tekst", Some(zonder_opmaak(&t.value))),
            EntityType::Insert(blok) => ("blok", Some(naam_van_blok(&blok.block_name).to_string())),
            EntityType::Hatch(h) if !h.is_solid => ("arcering", Some(h.pattern.name.clone())),
            _ => (soort_object(entiteit).unwrap_or("overig"), None),
        };
        let (aantal, voorbeelden) = soorten.entry(soort).or_default();
        *aantal += 1;
        let voorbeeld = voorbeeld.map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "));
        if let Some(v) = voorbeeld.filter(|v| !v.is_empty() && voorbeelden.len() < 3) {
            let kort: String = v.chars().take(24).collect();
            voorbeelden.insert(if kort == v { v } else { format!("{kort}…") });
        }
    }
    let mut regels: Vec<_> = soorten.into_iter().collect();
    regels.sort_by_key(|(_, (aantal, _))| std::cmp::Reverse(*aantal));
    let regels = regels.into_iter().map(|(soort, (aantal, voorbeelden))| {
        let begin = format!("{aantal}x {soort}");
        match voorbeelden.is_empty() {
            true => begin,
            false => format!(
                "{begin} ({})",
                voorbeelden.into_iter().collect::<Vec<_>>().join(", ")
            ),
        }
    });
    regels.collect::<Vec<_>>().join(", ")
}

/// De objecten van een bevinding.
pub(super) fn objecten_van<'a>(
    doc: &'a acadrust::CadDocument,
    bevinding: &Bevinding,
) -> Vec<&'a EntityType> {
    let handles = bevinding.handles.iter();
    handles.filter_map(|h| doc.get_entity(*h)).collect()
}

/// De tekst van een MTEXT zonder codes zoals `{\fArial;` en `\P`.
fn zonder_opmaak(tekst: &str) -> String {
    let mut uit = String::new();
    let mut letters = tekst.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '{' | '}' => {}
            '\\' => match letters.next() {
                Some('P' | '~') => uit.push(' '),
                Some(vast @ ('\\' | '{' | '}')) => uit.push(vast),
                // Aan en uit, zonder waarde erachter.
                Some('L' | 'l' | 'O' | 'o' | 'K' | 'k') | None => {}
                Some(_) => {
                    letters.by_ref().find(|l| *l == ';');
                }
            },
            letter => uit.push(letter),
        }
    }
    uit
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eerste(laag: &str) -> Option<String> {
        let gebruik = Gebruik::default();
        let schatting = schat(laag, &[], &gebruik);
        schatting.bases.first().map(|b| b.naam.clone())
    }

    #[test]
    fn woorden_wijzen_een_object_aan() {
        assert_eq!(
            eerste("alg kader").as_deref(),
            Some("X-XX-AL-TEKENBLAD_KADER")
        );
        assert_eq!(
            eerste("ARC-NW-stelspecie").as_deref(),
            Some("N-WE-VH-FUNDERING_STELSPECIE")
        );
        assert_eq!(eerste("alg x-ref gbkn").as_deref(), Some("B-WE-OG-GBKN"));
        let meubilair = eerste("THEMA STRAATMEUBILAIR");
        assert_eq!(meubilair.as_deref(), Some("N-WE-IE-MEUBILAIR"));
    }

    #[test]
    fn anders_een_algemeen_object_over_hetzelfde() {
        for (laag, naam) in [
            ("Standleiding", "N-WE-RI-OVERIG"),
            ("Nutsbedrijven", "N-WE-KL-STROOK"),
            ("K&L gebied", "N-WE-KL-STROOK"),
            ("beb-balkon", "B-WE-OG-BEBOUWING"),
            ("voormalig gebouw", "V-WE-OG-BEBOUWING"),
            ("Ontwerp - Groen - extensief grasland", "N-WE-GR-GRAS"),
            ("Ontwerp - Verharding - rijbaan", "N-WE-VH-KANTVERHARDING"),
            ("Basiskaart", "B-WE-OG-TOPOGRAFIE"),
            ("voormalig water", "V-WE-OG-WATER"),
        ] {
            assert_eq!(eerste(laag).as_deref(), Some(naam), "{laag}");
            assert!(!schat(laag, &[], &Gebruik::default()).onbekend, "{laag}");
        }
        // Zegt niets: het algemeenste wat er is, en dat staat erbij.
        for laag in ["Default", "HVN01", "Geen"] {
            assert_eq!(eerste(laag).as_deref(), Some("X-XX-AL-AANKLEDING"));
            assert!(schat(laag, &[], &Gebruik::default()).onbekend);
        }
    }

    #[test]
    fn een_symbool_wijst_het_object_aan() {
        let mut blok = acadrust::entities::Insert::new("SRI-PUT_INSPECTIEPUT-SO", Vector3::ZERO);
        blok.common.layer = "Blocks".to_string();
        let blok = EntityType::Insert(blok);
        let gevonden = schat("Blocks", &[&blok], &Gebruik::default()).bases;
        assert!(
            gevonden.iter().all(|b| b.naam.contains("-RI-")),
            "{gevonden:?}"
        );
        assert_eq!(inhoud(&[&blok]), "1x blok (SRI-PUT_INSPECTIEPUT-SO)");
    }

    #[test]
    fn een_titelblok_op_laag_0_hoort_bij_het_tekenblad() {
        let blok = acadrust::entities::Insert::new("SAL-TITELBLOK-GI_02-SO", Vector3::ZERO);
        let gevonden = schat("0", &[&EntityType::Insert(blok)], &Gebruik::default());
        assert_eq!(gevonden.bases[0].naam, "X-XX-AL-TEKENBLAD");
        assert!(!gevonden.onbekend);
    }

    #[test]
    fn opmaak_valt_weg() {
        assert_eq!(zonder_opmaak(r"{\fArial|b0;PVC\P\H2.5;250}"), "PVC 250");
    }
}
