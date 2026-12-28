//! Van de BGT (Basisregistratie Grootschalige Topografie) naar NLCS: op welk
//! NLCS-object een BGT-object komt, met welke kleur of welk symbool.
//!
//! De lagen en symbolen volgen de mapping van de NLCS (`bgt_mapping.rs`). De
//! vulkleuren zijn die van de standaardvisualisatie van PDOK
//! (`api.pdok.nl/lv/bgt/ogc/v1/styles/bgt_standaardvisualisatie`, gelezen op
//! 2026-12-28).

use crate::bgt_mapping::{Regel, MAPPING};
use std::sync::OnceLock;

/// Wat er uit de BGT wordt opgehaald. Wijken, buurten en dergelijke niet: dat
/// zijn bestuurlijke gebieden, geen topografie.
pub const COLLECTIES: [&str; 43] = [
    "bak",
    "begroeidterreindeel",
    "begroeidterreindeel_kruinlijn",
    "bord",
    "gebouwinstallatie",
    "installatie",
    "kast",
    "kunstwerkdeel_lijn",
    "kunstwerkdeel_punt",
    "kunstwerkdeel_vlak",
    "mast",
    "onbegroeidterreindeel",
    "onbegroeidterreindeel_kruinlijn",
    "ondersteunendwaterdeel",
    "ondersteunendwegdeel",
    "ondersteunendwegdeel_kruinlijn",
    "ongeclassificeerdobject",
    "openbareruimtelabel",
    "overbruggingsdeel",
    "overigbouwwerk",
    "overigescheiding",
    "paal",
    "pand",
    "pand_nummeraanduiding",
    "put",
    "scheiding_lijn",
    "scheiding_vlak",
    "sensor_lijn",
    "sensor_punt",
    "spoor",
    "straatmeubilair",
    "tunneldeel",
    "vegetatieobject_lijn",
    "vegetatieobject_punt",
    "vegetatieobject_vlak",
    "waterdeel",
    "waterinrichtingselement_lijn",
    "waterinrichtingselement_punt",
    "wegdeel",
    "wegdeel_kruinlijn",
    "weginrichtingselement_lijn",
    "weginrichtingselement_punt",
    "weginrichtingselement_vlak",
];

/// De hoofdgroep en het object voor de laag van een vlak of lijn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plek {
    pub hoofdgroep: &'static str,
    pub object: &'static str,
}

/// Een punt: de hoofdgroep en het object voor de laag, en het symbool (de
/// bestandsnaam zonder statusletter).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Punt {
    pub hoofdgroep: &'static str,
    pub object: &'static str,
    pub symbool: &'static str,
}

/// De kleur van alle randen in de standaardvisualisatie.
pub const RANDKLEUR: [u8; 3] = [0x53, 0x53, 0x53];
/// De bovenkant van een talud in de BGT.
const KRUIN: Plek = Plek {
    hoofdgroep: "GW",
    object: "TALUD_KRUIN",
};
/// Wat niet in de mapping staat, zoals een ongeclassificeerd object.
const OVERIG: Plek = Plek {
    hoofdgroep: "OG",
    object: "TOPOGRAFIE",
};
/// Afgeleid uit de BGT, zie `kantopsluiting`.
pub const VOORKANTBAND: Plek = Plek {
    hoofdgroep: "VH",
    object: "KANTOPSLUITING_VOORKANTBAND",
};
pub const STRAATNAAM: &str = "WEG_STRAATNAAM";
pub const HUISNUMMER: &str = "BEBOUWING_HUISNUMMER";
pub const BOOM: Punt = Punt {
    hoofdgroep: "GR",
    object: "BOOM",
    symbool: "SGR-BOOM-SO",
};

/// De regel uit de mapping die het meest precies past. Bij wegen en terreinen is
/// `soort` het fysiek voorkomen.
fn regel(collectie: &str, soort: &str, plus: &str) -> Option<&'static Regel> {
    let basis = ["_punt", "_lijn", "_vlak"]
        .iter()
        .find_map(|eind| collectie.strip_suffix(eind))
        .unwrap_or(collectie);
    let gelijk = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase();
    [(soort, plus), ("", plus), (soort, ""), ("", "")]
        .iter()
        .find_map(|(soort, plus)| {
            MAPPING
                .iter()
                .find(|[c, s, p, ..]| *c == basis && gelijk(s, soort) && gelijk(p, plus))
        })
}

/// De laag voor een vlak of lijn, volgens de mapping van de NLCS.
pub fn plek(collectie: &str, soort: &str, plus: &str) -> Plek {
    if collectie.ends_with("_kruinlijn") {
        return KRUIN;
    }
    regel(collectie, soort, plus).map_or(OVERIG, |&[_, _, _, hoofdgroep, object, _]| Plek {
        hoofdgroep,
        object,
    })
}

/// De vulkleur van PDOK. Die volgt bij wegen de functie, anders dan de NLCS-laag.
/// `soort` is het type, de functie of het fysiek voorkomen; `plus` is de nadere
/// aanduiding (IMGeo).
pub fn vulkleur(collectie: &str, soort: &str, plus: &str) -> Option<[u8; 3]> {
    const WIT: u32 = 0xffffff;
    const ROOD: u32 = 0xcc0000;
    const GROEN: u32 = 0xc9eb70;
    const DONKERGROEN: u32 = 0x8ca800;
    const ROZE: u32 = 0xff9999;
    let kleur = match (collectie, soort) {
        ("wegdeel", "rijbaan autosnelweg") => Some(0x996089),
        ("wegdeel", "rijbaan autoweg") => Some(0xe60000),
        ("wegdeel", "rijbaan regionale weg") => Some(0xffaa00),
        ("wegdeel", "voetpad" | "voetgangersgebied" | "voetpad op trap") => Some(ROZE),
        ("wegdeel", "OV-baan") => Some(0xcccccc),
        ("wegdeel", "spoorbaan" | "overweg") => Some(0xc0c0c0),
        ("wegdeel", _) => Some(WIT),
        ("ondersteunendwegdeel", _) => Some(ROZE),

        ("begroeidterreindeel", "bouwland") => Some(0xffffcc),
        ("begroeidterreindeel", "heide") => Some(0xfcb3fb),
        (
            "begroeidterreindeel",
            "gemengd bos" | "loofbos" | "naaldbos" | "groenvoorziening" | "houtwal" | "struiken"
            | "boomteelt" | "fruitteelt",
        ) => Some(DONKERGROEN),
        ("begroeidterreindeel" | "vegetatieobject_vlak", _) => Some(GROEN),
        ("onbegroeidterreindeel", "zand") => Some(0xffff99),
        ("onbegroeidterreindeel", "onverhard") => Some(0xf3f5f6),
        ("onbegroeidterreindeel", _) => Some(WIT),

        ("waterdeel", "greppel, droge sloot") => Some(GROEN),
        ("waterdeel", "watervlakte") => Some(0xbee8ff),
        ("waterdeel", "zee") => Some(0x99ccff),
        ("waterdeel", _) | ("ondersteunendwaterdeel", "slik") => Some(0x73e9ff),
        ("ondersteunendwaterdeel", _) => Some(GROEN),

        ("overigbouwwerk", "bassin" | "bezinkbak") => Some(0xbee8ff),
        ("overigbouwwerk", "windturbine") => Some(0x990000),
        ("overigbouwwerk", _) if plus == "bunker" => Some(0),
        ("pand" | "gebouwinstallatie" | "overigbouwwerk", _) => Some(ROOD),

        ("scheiding_vlak", "hek" | "draadraster" | "faunaraster") => None,
        ("kunstwerkdeel_vlak", "perron") => Some(ROZE),
        ("kunstwerkdeel_vlak", "steiger" | "strekdam") => Some(0),
        ("scheiding_vlak" | "kunstwerkdeel_vlak" | "overbruggingsdeel" | "tunneldeel", _) => {
            Some(ROOD)
        }
        _ => None,
    };
    // Nog niet ingedeeld door de bronhouder; PDOK toont dat lichtgrijs.
    let kleur = if soort == "transitie" {
        kleur.and(Some(0xf2f2f2))
    } else {
        kleur
    };
    kleur.map(|k| [(k >> 16) as u8, (k >> 8) as u8, k as u8])
}

/// Eigen subobjecten met het NLCS-object erboven, waar ze de eigenschappen van
/// krijgen. De NLCS kent deze functies niet bij de wegen; §3.4.1 van de
/// specificatie staat zo'n extra niveau toe.
pub const EIGEN: [(&str, &str); 9] = [
    ("WEG_INRIT", "WEG"),
    ("WEG_WOONERF", "WEG"),
    ("WEG_VOETGANGERSGEBIED", "WEG"),
    ("WEG_BERM", "WEG"),
    ("WEG_VERKEERSEILAND", "WEG"),
    ("WEG_RIJWEG_AUTOSNELWEG", "WEG_RIJWEG"),
    ("WEG_RIJWEG_AUTOWEG", "WEG_RIJWEG"),
    ("WEG_RIJWEG_REGIONAAL", "WEG_RIJWEG"),
    (DREMPEL, "WEG_RIJWEG"),
];
const DREMPEL: &str = "WEG_RIJWEG_DREMPEL";

/// De functies van een wegdeel, met het object voor de laag van het vlak. Wat er
/// niet in staat, is door de bronhouder nog niet ingedeeld.
const WEGFUNCTIES: [(&str, &str); 16] = [
    ("inrit", "WEG_INRIT"),
    ("woonerf", "WEG_WOONERF"),
    ("ruiterpad", "WEG_ONVERHARD"),
    ("baan voor vliegverkeer", "WEG_VERHARD"),
    ("rijbaan autosnelweg", "WEG_RIJWEG_AUTOSNELWEG"),
    ("rijbaan autoweg", "WEG_RIJWEG_AUTOWEG"),
    ("rijbaan regionale weg", "WEG_RIJWEG_REGIONAAL"),
    ("rijbaan lokale weg", "WEG_RIJWEG"),
    ("fietspad", "WEG_RIJWIELPAD"),
    ("parkeervlak", "WEG_PARKEERPLAATS"),
    ("voetpad", "WEG_VOETPAD"),
    ("voetgangersgebied", "WEG_VOETGANGERSGEBIED"),
    ("voetpad op trap", "WEG_VOETPAD_TRAP"),
    ("OV-baan", "WEG_BUSBAAN"),
    ("spoorbaan", "WEG_SPOORBAAN"),
    ("overweg", "WEG_SPOORBAAN"),
];

/// Het object voor de laag van een gevuld vlak. Anders dan de lijn eromheen volgt
/// een vlak bij wegen en verharding de functie en niet het materiaal, zoals de
/// kleuren van PDOK. Zo heeft elke vlaklaag maar één kleur.
pub fn vlakplek(collectie: &str, soort: &str, plus: &str) -> Plek {
    let og = |object| Plek {
        hoofdgroep: "OG",
        object,
    };
    match collectie {
        "wegdeel" if plus == "verkeersdrempel" => og(DREMPEL),
        "wegdeel" => og(WEGFUNCTIES
            .iter()
            .find(|(functie, _)| *functie == soort)
            .map_or("WEG", |(_, object)| object)),
        "ondersteunendwegdeel" => og(match soort {
            "berm" => "WEG_BERM",
            "verkeerseiland" => "WEG_VERKEERSEILAND",
            _ => "WEG_WEGVAK_WEGVAKONDERDEEL",
        }),
        _ => {
            let plek = plek(collectie, soort, plus);
            match (plek.hoofdgroep, plek.object, collectie) {
                ("VH", object, _) if !object.starts_with("ONVERHARD") => og("TERREIN_ONBEGROEID"),
                ("OG", "WATER", "ondersteunendwaterdeel") => og("TERREIN_OEVER"),
                ("OG", "WATER", "waterdeel") if soort == "watervlakte" => og("WATER_MEER"),
                _ => plek,
            }
        }
    }
}

/// De vulkleur van elke vlaklaag.
fn vlakkleuren() -> &'static [(Plek, [u8; 3])] {
    static KLEUREN: OnceLock<Vec<(Plek, [u8; 3])>> = OnceLock::new();
    KLEUREN.get_or_init(|| {
        let mut uit: Vec<(Plek, [u8; 3])> = Vec::new();
        for (plek, kleur) in alle_vlakken() {
            if !uit.iter().any(|(p, _)| *p == plek) {
                uit.push((plek, kleur));
            }
        }
        uit
    })
}

/// Elke soort vlak met zijn laag en de kleur bij PDOK; de meest gewone kleur van
/// een laag eerst.
fn alle_vlakken() -> Vec<(Plek, [u8; 3])> {
    let mut soorten: Vec<(String, &str, &str)> = WEGFUNCTIES
        .iter()
        .map(|(functie, _)| ("wegdeel", *functie, ""))
        .chain([
            ("wegdeel", "transitie", ""),
            ("wegdeel", "rijbaan lokale weg", "verkeersdrempel"),
            ("ondersteunendwegdeel", "berm", ""),
            ("ondersteunendwegdeel", "verkeerseiland", ""),
        ])
        .map(|(collectie, soort, plus)| (collectie.to_string(), soort, plus))
        .collect();
    for [collectie, soort, plus, ..] in MAPPING {
        if *collectie != "wegdeel" {
            soorten.push((collectie.to_string(), soort, plus));
            soorten.push((format!("{collectie}_vlak"), soort, plus));
        }
    }
    soorten
        .iter()
        .filter_map(|(collectie, soort, plus)| {
            Some((
                vlakplek(collectie, soort, plus),
                vulkleur(collectie, soort, plus)?,
            ))
        })
        .collect()
}

/// De vulkleur van een vlaklaag; `None` als er geen vlakken op komen.
pub fn vlakkleur(hoofdgroep: &str, object: &str) -> Option<[u8; 3]> {
    vlakkleuren()
        .iter()
        .find(|(plek, _)| plek.hoofdgroep == hoofdgroep && plek.object == object)
        .map(|(_, kleur)| *kleur)
}

/// Een kolk draait mee met de rand van de weg.
pub fn is_kolk(collectie: &str, plus: &str) -> bool {
    collectie == "put" && plus == "kolk"
}

/// Het symbool voor een punt; `None` als de NLCS er geen heeft.
pub fn punt(collectie: &str, soort: &str, plus: &str) -> Option<Punt> {
    // Ook zonder nadere aanduiding: de BGT kent als vegetatiepunt alleen de boom.
    if collectie == "vegetatieobject_punt" {
        return Some(BOOM);
    }
    if is_kolk(collectie, plus) {
        return Some(KOLK);
    }
    let &[_, _, _, hoofdgroep, object, symbool] = regel(collectie, soort, plus)?;
    let gevonden = match object {
        // De mapping geeft een bank alleen een laag, maar het symbool bestaat.
        "MEUBILAIR_WEGMEUBILAIR_ZITBANK" => Punt {
            hoofdgroep,
            object,
            symbool: "SIE-MEUBILAIR_ZITBANK-SO",
        },
        _ => Punt {
            hoofdgroep,
            object,
            symbool,
        },
    };
    (!gevonden.symbool.is_empty()).then_some(gevonden)
}

/// Komt dit object uit de BGT, en hoort het dus bij de ondergrond?
pub fn is_ondergrond(hoofdgroep: &str, object: &str) -> bool {
    hoofdgroep == "OG"
        || (hoofdgroep, object) == (KOLK.hoofdgroep, KOLK.object)
        || [KRUIN, VOORKANTBAND]
            .iter()
            .any(|plek| (hoofdgroep, object) == (plek.hoofdgroep, plek.object))
        || MAPPING
            .iter()
            .any(|[_, _, _, h, o, _]| *h == hoofdgroep && *o == object)
}

/// De mapping geeft een kolk als straatmeubilair, met een letter K in een rondje.
/// Op verzoek van Guido is het de gewone kolk van de riolering, net als bij het GWSW.
const KOLK: Punt = Punt {
    hoofdgroep: "RI",
    object: "HWA_KOLK",
    symbool: "SRI-KOLK-SO",
};

/// De groepen waarin de onderdelen van de ondergrond staan.
pub const GROEPEN: [&str; 10] = [
    "Wegen en verharding",
    "Bebouwing",
    "Water",
    "Terrein",
    "Groen",
    "Hekken en muren",
    "Kunstwerken",
    "Spoor",
    "Straatmeubilair",
    "Overig",
];

/// De groep van een object, als index in `GROEPEN`.
pub fn groep(hoofdgroep: &str, object: &str) -> usize {
    let begint = |deel: &str| object == deel || object.starts_with(&format!("{deel}_"));
    let naam = match hoofdgroep {
        "VH" => "Wegen en verharding",
        "OG" if begint("WEG") => "Wegen en verharding",
        "OG" if begint("BEBOUWING") => "Bebouwing",
        "OG" if begint("WATER") => "Water",
        "OG" if begint("TERREIN") => "Terrein",
        "GR" => "Groen",
        "GK" => "Hekken en muren",
        "IE" if begint("CONSTRUCTIEVE AFSCHEIDING") => "Hekken en muren",
        "KW" => "Kunstwerken",
        "AM" if begint("AS_SPOOR") => "Spoor",
        "IE" | "RI" => "Straatmeubilair",
        _ => "Overig",
    };
    GROEPEN.iter().position(|g| *g == naam).unwrap_or(9)
}

/// Alle objecten waar iets uit de BGT op kan komen, op naam. De straatnamen
/// horen daar niet bij; die hebben hun eigen opmaak.
pub fn onderdelen() -> Vec<Plek> {
    let huisnummer = Plek {
        hoofdgroep: "OG",
        object: HUISNUMMER,
    };
    let kolk = Plek {
        hoofdgroep: KOLK.hoofdgroep,
        object: KOLK.object,
    };
    let mut uit: Vec<Plek> = MAPPING
        .iter()
        .map(|&[_, _, _, hoofdgroep, object, _]| Plek { hoofdgroep, object })
        .chain([KRUIN, OVERIG, huisnummer, VOORKANTBAND, kolk])
        .chain(vlakkleuren().iter().map(|(plek, _)| *plek))
        .collect();
    uit.sort_by_key(|plek| (plek.object, plek.hoofdgroep));
    uit.dedup();
    uit
}

/// Alle symbolen die de BGT gebruikt, op naam, met het object voor de laag.
pub fn symbolen() -> Vec<(Plek, &'static str)> {
    let mut uit: Vec<(Plek, &'static str)> = MAPPING
        .iter()
        .filter_map(|[collectie, soort, plus, ..]| punt(collectie, soort, plus))
        .chain([BOOM])
        .map(|p| {
            let plek = Plek {
                hoofdgroep: p.hoofdgroep,
                object: p.object,
            };
            (plek, p.symbool)
        })
        .collect();
    uit.sort_by_key(|(_, symbool)| *symbool);
    uit.dedup_by_key(|(_, symbool)| *symbool);
    uit
}

/// Van lengte- en breedtegraad (WGS 84) naar RD in meters. Een benadering tot op
/// ongeveer een halve meter: genoeg om een gebied aan te wijzen.
pub fn naar_rd([lengte, breedte]: [f64; 2]) -> [f64; 2] {
    let f = 0.36 * (breedte - 52.155_174_40);
    let l = 0.36 * (lengte - 5.387_206_21);
    let x = 155_000.0 + 190_094.945 * l
        - 11_832.228 * f * l
        - 114.221 * f * f * l
        - 32.391 * l.powi(3)
        - 0.705 * f
        - 2.340 * f.powi(3) * l
        - 0.608 * f * l.powi(3)
        - 0.008 * l * l
        + 0.148 * f * f * l.powi(3);
    let y = 463_000.0 + 309_056.544 * f + 3_638.893 * l * l + 73.077 * f * f - 157.984 * f * l * l
        + 59.788 * f.powi(3)
        + 0.433 * l
        - 6.439 * f * f * l * l
        - 0.032 * f * l
        + 0.092 * l.powi(4)
        - 0.054 * f * l.powi(4);
    [x, y]
}

/// Van RD naar lengte- en breedtegraad; zie `naar_rd`.
pub fn van_rd([x, y]: [f64; 2]) -> [f64; 2] {
    let p = (x - 155_000.0) / 1e5;
    let q = (y - 463_000.0) / 1e5;
    let breedte = 3_235.653_89 * q
        - 32.582_97 * p * p
        - 0.247_50 * q * q
        - 0.849_78 * p * p * q
        - 0.065_50 * q.powi(3)
        - 0.017_09 * p * p * q * q
        - 0.007_38 * p
        + 0.005_30 * p.powi(4)
        - 0.000_39 * p * p * q.powi(3)
        + 0.000_33 * p.powi(4) * q
        - 0.000_12 * p * q;
    let lengte = 5_260.529_16 * p + 105.946_84 * p * q + 2.456_56 * p * q * q
        - 0.818_85 * p.powi(3)
        + 0.055_94 * p * q.powi(3)
        - 0.056_07 * p.powi(3) * q
        + 0.011_99 * q
        - 0.002_56 * p.powi(3) * q * q
        + 0.001_28 * p * q.powi(4)
        + 0.000_22 * q * q
        - 0.000_22 * p * p
        + 0.000_26 * p.powi(5);
    [
        5.387_206_21 + lengte / 3600.0,
        52.155_174_40 + breedte / 3600.0,
    ]
}

/// Ligt dit punt in het gebied waar RD geldt?
pub fn in_nederland([x, y]: [f64; 2]) -> bool {
    (-7_000.0..300_000.0).contains(&x) && (289_000.0..629_000.0).contains(&y)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plekken met beide coördinaten uit de locatieserver van PDOK.
    #[test]
    fn rd_klopt_met_pdok() {
        for (ll, rd) in [
            ([6.568_430_8, 53.219_967_81], [233_897.626, 582_130.715]),
            ([5.689_073_02, 50.849_123], [176_260.341, 317_742.314]),
        ] {
            let nu = naar_rd(ll);
            let terug = van_rd(rd);
            for i in 0..2 {
                assert!((nu[i] - rd[i]).abs() < 0.6, "{nu:?} {rd:?}");
                assert!((terug[i] - ll[i]).abs() < 1e-5, "{terug:?} {ll:?}");
            }
        }
    }

    #[test]
    fn elk_onderdeel_heeft_een_groep_en_staat_er_een_keer() {
        let onderdelen = onderdelen();
        for (i, naam) in GROEPEN.iter().enumerate() {
            let gebruikt = onderdelen
                .iter()
                .any(|p| groep(p.hoofdgroep, p.object) == i);
            assert!(gebruikt, "{naam}");
        }
        let uniek: std::collections::HashSet<_> = onderdelen
            .iter()
            .map(|p| (p.hoofdgroep, p.object))
            .collect();
        assert_eq!(uniek.len(), onderdelen.len());
        assert!(symbolen().contains(&(
            Plek {
                hoofdgroep: "GR",
                object: "BOOM"
            },
            "SGR-BOOM-SO"
        )));
    }

    /// Elke vlaklaag heeft één kleur, want een vlak staat op ByLayer. Alleen een
    /// vegetatievlak zonder soort wijkt daardoor af van PDOK: dat krijgt het groen
    /// van de groenvoorziening.
    #[test]
    fn elke_vlaklaag_heeft_een_kleur() {
        let mut dubbel = Vec::new();
        for (plek, kleur) in alle_vlakken() {
            let laag = vlakkleur(plek.hoofdgroep, plek.object).unwrap();
            if laag != kleur {
                dubbel.push((plek.object, kleur, laag));
            }
        }
        dubbel.retain(|(object, ..)| *object != "GROENVOORZIENING");
        assert!(dubbel.is_empty(), "{dubbel:x?}");
    }

    #[test]
    fn soorten_komen_op_hun_nlcs_object() {
        let naar = |c: &str, s: &str, p: &str| {
            let plek = plek(c, s, p);
            format!("{}-{}", plek.hoofdgroep, plek.object)
        };
        for (c, s, p, goed) in [
            (
                "wegdeel",
                "open verharding",
                "tegels",
                "VH-OPENVERHARDING_TEGEL",
            ),
            (
                "wegdeel",
                "gesloten verharding",
                "",
                "VH-GESLOTENVERHARDING",
            ),
            ("wegdeel", "transitie", "", "OG-WEG"),
            (
                "begroeidterreindeel",
                "groenvoorziening",
                "heesters",
                "GR-BEPLANTING_CULTUUR_HEESTERS",
            ),
            (
                "begroeidterreindeel",
                "groenvoorziening",
                "gras- en kruidachtigen",
                "GR-GRAS_KRUIDENRIJK",
            ),
            ("waterdeel", "waterloop", "sloot", "OG-WATER_SLOOT"),
            ("overbruggingsdeel", "dek", "brug", "KW-KUNSTWERK_DEK"),
            (
                "scheiding_lijn",
                "hek",
                "",
                "IE-CONSTRUCTIEVE AFSCHEIDING_HEKWERK",
            ),
            ("pand", "", "", "OG-BEBOUWING"),
            ("wegdeel_kruinlijn", "", "", "GW-TALUD_KRUIN"),
            ("ongeclassificeerdobject", "", "", "OG-TOPOGRAFIE"),
        ] {
            assert_eq!(naar(c, s, p), goed);
        }
        assert_eq!(
            vulkleur("wegdeel", "rijbaan lokale weg", ""),
            Some([255; 3])
        );
        assert_eq!(vulkleur("pand", "", ""), Some([0xcc, 0, 0]));
        assert_eq!(vulkleur("wegdeel", "transitie", ""), Some([0xf2; 3]));
        for plus in ["boom", ""] {
            assert_eq!(punt("vegetatieobject_punt", "niet-bgt", plus), Some(BOOM));
        }
        assert_eq!(punt("put", "niet-bgt", "kolk"), Some(KOLK));
        assert!(is_ondergrond("RI", "HWA_KOLK"));
        let put = punt("put", "niet-bgt", "brandkraan / -put").unwrap();
        assert_eq!(put.symbool, "SIE-MEUBILAIR_PUT_BRANDKRAAN-SO");
        // Een onbekende paal krijgt het gewone paalsymbool.
        let paal = punt("paal", "niet-bgt", "iets nieuws").unwrap();
        assert_eq!(paal.symbool, "SIE-MEUBILAIR_PAAL-SO");
        assert_eq!(punt("straatmeubilair", "niet-bgt", "iets nieuws"), None);
        assert!(is_ondergrond("GR", "BOOM") && !is_ondergrond("VH", "BOOM"));
    }

    /// Alle objecten en symbolen moeten echt bestaan in de NLCS-publicatie.
    #[test]
    fn objecten_en_symbolen_bestaan_in_de_nlcs() {
        let wortel = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/nlcs");
        let tabel = std::fs::read_to_string(format!("{wortel}/tabellen/all-objects-5-2.csv"))
            .expect("de NLCS-tabel");
        let bestaat = |h: &str, o: &str| tabel.contains(&format!("*_**_{h}_{o},"));
        for [_, _, _, hoofdgroep, object, _] in MAPPING {
            assert!(bestaat(hoofdgroep, object), "{hoofdgroep} {object}");
        }
        assert!(bestaat(KRUIN.hoofdgroep, KRUIN.object));
        assert!(bestaat(KOLK.hoofdgroep, KOLK.object));
        assert!(bestaat(OVERIG.hoofdgroep, OVERIG.object));
        assert!(bestaat("OG", STRAATNAAM) && bestaat("OG", HUISNUMMER));
        for (plek, _) in vlakkleuren() {
            // Komt een eigen object ooit in de NLCS, dan hoort het uit `EIGEN`.
            let eigen = EIGEN.iter().find(|(eigen, _)| *eigen == plek.object);
            assert_eq!(eigen.is_none(), bestaat(plek.hoofdgroep, plek.object));
            assert!(eigen.is_none_or(|(_, ouder)| bestaat("OG", ouder)));
        }

        fn dwgs(map: &std::path::Path, uit: &mut Vec<String>) {
            for item in std::fs::read_dir(map).unwrap().flatten() {
                let pad = item.path();
                if pad.is_dir() {
                    dwgs(&pad, uit);
                } else if pad.extension().is_some_and(|e| e == "dwg") {
                    uit.push(pad.file_stem().unwrap().to_string_lossy().into_owned());
                }
            }
        }
        let mut namen = Vec::new();
        dwgs(std::path::Path::new(wortel), &mut namen);
        let eigen = [BOOM.symbool, KOLK.symbool, "SIE-MEUBILAIR_ZITBANK-SO"];
        let uit_mapping = MAPPING.iter().map(|regel| regel[5]);
        for symbool in uit_mapping.chain(eigen).filter(|s| !s.is_empty()) {
            assert!(namen.iter().any(|n| n == symbool), "{symbool}");
        }
    }
}
