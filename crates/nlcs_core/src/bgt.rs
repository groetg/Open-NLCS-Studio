//! Van de BGT (Basisregistratie Grootschalige Topografie) naar NLCS: op welk
//! NLCS-object een BGT-object komt, met welke kleur of welk symbool.
//!
//! De soorten en de kleuren zijn die van de standaardvisualisatie van PDOK
//! (`api.pdok.nl/lv/bgt/ogc/v1/styles/bgt_standaardvisualisatie`, gelezen op
//! 2026-12-28).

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

/// Een vlak of lijn: de hoofdgroep en het object voor de laag, en bij een vlak de
/// kleur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vlak {
    pub hoofdgroep: &'static str,
    pub object: &'static str,
    pub kleur: Option<[u8; 3]>,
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
const KRUIN: Vlak = Vlak {
    hoofdgroep: "GW",
    object: "TALUD_KRUIN",
    kleur: None,
};
pub const STRAATNAAM: &str = "WEG_STRAATNAAM";
pub const HUISNUMMER: &str = "BEBOUWING_HUISNUMMER";
/// Het gewone symbool `SGR-BOOM-SO` is een cirkel; dit is een echte boom.
pub const BOOM: Punt = Punt {
    hoofdgroep: "GR",
    object: "BOOM",
    symbool: "SGR-BOOM_14",
};

/// Voor een vlak of lijn van `collectie`. `soort` is het type, de functie of het
/// fysiek voorkomen; `plus` is de nadere aanduiding (IMGeo).
pub fn vlak(collectie: &str, soort: &str, plus: &str) -> Vlak {
    if collectie.ends_with("_kruinlijn") {
        return KRUIN;
    }
    const WIT: u32 = 0xffffff;
    const ROOD: u32 = 0xcc0000;
    const GROEN: u32 = 0xc9eb70;
    const DONKERGROEN: u32 = 0x8ca800;
    const ROZE: u32 = 0xff9999;
    let (object, kleur) = match (collectie, soort) {
        ("wegdeel", "rijbaan autosnelweg") => ("WEG_RIJWEG", Some(0x996089)),
        ("wegdeel", "rijbaan autoweg") => ("WEG_RIJWEG", Some(0xe60000)),
        ("wegdeel", "rijbaan regionale weg") => ("WEG_RIJWEG", Some(0xffaa00)),
        ("wegdeel", "voetpad" | "voetgangersgebied") => ("WEG_VOETPAD", Some(ROZE)),
        ("wegdeel", "voetpad op trap") => ("WEG_VOETPAD_TRAP", Some(ROZE)),
        ("wegdeel", "fietspad") => ("WEG_RIJWIELPAD", Some(WIT)),
        ("wegdeel", "parkeervlak") => ("WEG_PARKEERPLAATS", Some(WIT)),
        ("wegdeel", "OV-baan") => ("WEG_BUSBAAN", Some(0xcccccc)),
        ("wegdeel", "spoorbaan" | "overweg") => ("WEG_SPOORBAAN", Some(0xc0c0c0)),
        ("wegdeel", "inrit" | "baan voor vliegverkeer") => ("WEG_VERHARD", Some(WIT)),
        ("wegdeel", "ruiterpad") => ("WEG_ONVERHARD", Some(WIT)),
        ("wegdeel", _) => ("WEG_RIJWEG", Some(WIT)),
        ("ondersteunendwegdeel", _) => ("WEG", Some(ROZE)),

        ("begroeidterreindeel", "grasland agrarisch") => ("TERREIN_AGRARISCH", Some(GROEN)),
        ("begroeidterreindeel", "bouwland") => ("TERREIN_AGRARISCH", Some(0xffffcc)),
        ("begroeidterreindeel", "heide") => ("TERREIN_NATUUR", Some(0xfcb3fb)),
        ("begroeidterreindeel", "gemengd bos" | "loofbos" | "naaldbos") => {
            ("TERREIN_BEGROEID_BOS", Some(DONKERGROEN))
        }
        (
            "begroeidterreindeel",
            "groenvoorziening" | "houtwal" | "struiken" | "boomteelt" | "fruitteelt",
        ) => ("TERREIN_BEGROEID", Some(DONKERGROEN)),
        ("begroeidterreindeel" | "vegetatieobject_vlak" | "vegetatieobject_lijn", _) => {
            ("TERREIN_BEGROEID", Some(GROEN))
        }
        ("onbegroeidterreindeel", "erf") => ("TERREIN_ERF", Some(WIT)),
        ("onbegroeidterreindeel", "zand") => ("TERREIN_ONBEGROEID_ZAND", Some(0xffff99)),
        ("onbegroeidterreindeel", "onverhard") => ("TERREIN_ONVERHARD", Some(0xf3f5f6)),
        ("onbegroeidterreindeel", _) => ("TERREIN_VERHARD", Some(WIT)),

        ("waterdeel", "greppel, droge sloot") => ("WATER_GREPPEL", Some(GROEN)),
        ("waterdeel", "watervlakte") => ("WATER_MEER", Some(0xbee8ff)),
        ("waterdeel", "zee") => ("WATER_ZEE", Some(0x99ccff)),
        ("waterdeel", _) => ("WATER", Some(0x73e9ff)),
        ("ondersteunendwaterdeel", "slik") => ("WATER_SLIK", Some(0x73e9ff)),
        ("ondersteunendwaterdeel", _) => ("TERREIN_OEVER", Some(GROEN)),
        ("waterinrichtingselement_lijn", _) => ("TOPOGRAFIE", None),

        ("pand", _) => ("BEBOUWING", Some(ROOD)),
        ("gebouwinstallatie", _) => {
            let object = match plus {
                "luifel" => "BEBOUWING_LUIFEL",
                "toegangstrap" => "BEBOUWING_TRAP",
                _ => "BEBOUWING_BORDES",
            };
            (object, Some(ROOD))
        }
        ("overigbouwwerk", "bassin") => ("BEBOUWING_BASSIN", Some(0xbee8ff)),
        ("overigbouwwerk", "bezinkbak") => ("BEBOUWING_BEZINKTANK", Some(0xbee8ff)),
        ("overigbouwwerk", "lage trafo") => ("BEBOUWING_LAGE TRAFO", Some(ROOD)),
        ("overigbouwwerk", "open loods") => ("BEBOUWING_LOODS", Some(ROOD)),
        ("overigbouwwerk", "opslagtank") => ("BEBOUWING_OPSLAGTANK", Some(ROOD)),
        ("overigbouwwerk", "overkapping") => ("BEBOUWING_OVERBOUWING", Some(ROOD)),
        ("overigbouwwerk", "windturbine") => ("BEBOUWING_WINDTURBINE", Some(0x990000)),
        ("overigbouwwerk", _) if plus == "bunker" => ("BEBOUWING_BUNKER", Some(0)),
        ("overigbouwwerk", _) => ("BEBOUWING_SCHUUR", Some(ROOD)),

        ("spoor", "tram" | "sneltram") => ("WEG_TRAMBAAN", None),
        ("spoor", _) => ("SPOORBAAN", None),
        ("scheiding_lijn" | "scheiding_vlak", "hek" | "draadraster" | "faunaraster") => {
            ("TOPOGRAFIE_HEK", None)
        }
        ("scheiding_vlak", _) => ("TOPOGRAFIE", Some(ROOD)),
        ("kunstwerkdeel_vlak", "perron") => ("TOPOGRAFIE", Some(ROZE)),
        ("kunstwerkdeel_vlak", "steiger" | "strekdam") => ("TOPOGRAFIE", Some(0)),
        ("kunstwerkdeel_vlak" | "overbruggingsdeel" | "tunneldeel", _) => {
            ("TOPOGRAFIE", Some(ROOD))
        }
        _ => ("TOPOGRAFIE", None),
    };
    // Nog niet ingedeeld door de bronhouder; PDOK toont dat lichtgrijs.
    let kleur = if soort == "transitie" {
        kleur.and(Some(0xf2f2f2))
    } else {
        kleur
    };
    Vlak {
        hoofdgroep: "OG",
        object,
        kleur: kleur.map(|k| [(k >> 16) as u8, (k >> 8) as u8, k as u8]),
    }
}

/// Collectie, nadere aanduiding (leeg: al het andere), hoofdgroep, object, symbool.
type Regel = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

#[rustfmt::skip]
const PUNTEN: &[Regel] = &[
    ("vegetatieobject_punt", "", "GR", "BOOM", "SGR-BOOM_14"),
    ("paal", "lichtmast", "OV", "LICHTMAST", "SOV-LICHTMAST-SO"),
    ("paal", "telpaal", "IE", "MEUBILAIR_WEGMEUBILAIR_PAAL", "SIE-MEUBILAIR_PAAL_TEL-SO"),
    ("paal", "portaal", "IE", "MEUBILAIR_WEGMEUBILAIR_PAAL", "SIE-MEUBILAIR_PAAL_PORTAAL-SO"),
    ("paal", "verkeersregelinstallatiepaal", "IE", "MEUBILAIR_WEGMEUBILAIR_PAAL", "SIE-MEUBILAIR_PAAL_VRI-SO"),
    ("paal", "verkeersbordpaal", "IE", "MEUBILAIR_WEGMEUBILAIR_PAAL", "SIE-MEUBILAIR_PAAL_VERKEERSBORD-SO"),
    ("paal", "poller", "IE", "MEUBILAIR_WEGMEUBILAIR_PAAL", "SIE-MEUBILAIR_PAAL_POLLER-SO"),
    ("paal", "haltepaal", "IE", "MEUBILAIR_WEGMEUBILAIR_HALTEPAAL", "SIE-MEUBILAIR_PAAL_HALTEPAAL-SO"),
    ("paal", "vlaggenmast", "IE", "MEUBILAIR_WEGMEUBILAIR_VLAGGENMAST", "SIE-MEUBILAIR_PAAL_VLAGGENMAST-SO"),
    ("paal", "afsluitpaal", "IE", "MEUBILAIR_WEGMEUBILAIR_PAAL", "SIE-MEUBILAIR_PAAL_AFSLUITPAAL-SO"),
    ("paal", "praatpaal", "IE", "MEUBILAIR_WEGMEUBILAIR_PRAATPAAL", "SIE-MEUBILAIR_PAAL_PRAATPAAL-SO"),
    ("paal", "hectometerpaal", "IE", "MEUBILAIR_WEGMEUBILAIR_PAAL", "SIE-MEUBILAIR_PAAL_HECTOMETER-SO"),
    ("paal", "dijkpaal", "IE", "MEUBILAIR_DIJKPAAL", "SIE-MEUBILAIR_PAAL_DIJKPAAL-SO"),
    ("paal", "drukknoppaal", "IE", "MEUBILAIR_WEGMEUBILAIR_PAAL", "SIE-MEUBILAIR_PAAL_DRUKKNOPPAAL-SO"),
    ("paal", "grensmarkering", "IE", "MEUBILAIR_WEGMEUBILAIR_PAAL", "SIE-MEUBILAIR_PAAL_GRENSMARKERING-SO"),
    ("paal", "sirene", "IE", "SIRENE", "SIE-MEUBILAIR_PAAL_SIRENE-SO"),
    ("paal", "", "IE", "MEUBILAIR_WEGMEUBILAIR_PAAL", "SIE-MEUBILAIR_PAAL-SO"),
    ("kast", "CAI-kast", "IE", "MEUBILAIR_KAST", "SIE-MEUBILAIR_KAST_CAI-SO"),
    ("kast", "elektrakast", "IE", "MEUBILAIR_KAST", "SIE-MEUBILAIR_KAST_ELEKTRA-SO"),
    ("kast", "gaskast", "IE", "MEUBILAIR_KAST", "SIE-MEUBILAIR_KAST_GAS-SO"),
    ("kast", "telecom kast", "IE", "MEUBILAIR_KAST", "SIE-MEUBILAIR_KAST_TELECOM-SO"),
    ("kast", "rioolkast", "IE", "MEUBILAIR_KAST", "SIE-MEUBILAIR_KAST_RIOOL-SO"),
    ("kast", "openbare verlichtingkast", "IE", "MEUBILAIR_KAST", "SIE-MEUBILAIR_KAST_OV-SO"),
    ("kast", "verkeersregelinstallatiekast", "IE", "MEUBILAIR_KAST", "SIE-MEUBILAIR_KAST_VRI-SO"),
    ("kast", "telkast", "IE", "MEUBILAIR_KAST", "SIE-MEUBILAIR_KAST_TEL-SO"),
    ("kast", "GMS kast", "IE", "MEUBILAIR_KAST", "SIE-MEUBILAIR_KAST_GMS-SO"),
    ("kast", "", "IE", "MEUBILAIR_KAST", "SIE-MEUBILAIR_KAST-SO"),
    ("mast", "bovenleidingmast", "IE", "MEUBILAIR_MAST", "SIE-MEUBILAIR_MAST_BOVENLEIDING-SO"),
    ("mast", "laagspanningsmast", "IE", "MEUBILAIR_MAST", "SIE-MEUBILAIR_MAST_LAAGSPANNING-SO"),
    ("mast", "straalzender", "IE", "MEUBILAIR_MAST", "SIE-MEUBILAIR_MAST_STRAALZENDER-SO"),
    ("mast", "zendmast", "IE", "MEUBILAIR_MAST", "SIE-MEUBILAIR_MAST_ZEND-SO"),
    ("mast", "radarmast", "IE", "MEUBILAIR_MAST", "SIE-MEUBILAIR_MAST_RADAR-SO"),
    ("mast", "", "IE", "MEUBILAIR_MAST", "SIE-MEUBILAIR_MAST-SO"),
    ("put", "benzine- / olieput", "IE", "MEUBILAIR_PUT", "SIE-MEUBILAIR_PUT_BRANDSTOFPUT-SO"),
    ("put", "brandkraan / -put", "IE", "MEUBILAIR_PUT", "SIE-MEUBILAIR_PUT_BRANDKRAAN-SO"),
    ("put", "drainageput", "IE", "MEUBILAIR_PUT", "SIE-MEUBILAIR_PUT_DRAINAGEPUT-SO"),
    ("put", "gasput", "IE", "MEUBILAIR_PUT", "SIE-MEUBILAIR_PUT_GASPUT-SO"),
    ("put", "inspectie- / rioolput", "IE", "MEUBILAIR_PUT", "SIE-MEUBILAIR_PUT_RIOOLPUT-SO"),
    ("put", "kolk", "IE", "MEUBILAIR_PUT", "SIE-MEUBILAIR_PUT_KOLK-SO"),
    ("put", "waterleidingput", "IE", "MEUBILAIR_PUT", "SIE-MEUBILAIR_PUT_WATERLEIDINGPUT-SO"),
    ("put", "", "IE", "MEUBILAIR_PUT", "SIE-MEUBILAIR_PUT-SO"),
    ("bak", "afval apart plaats", "IE", "AFVAL APART PLAATS", "SIE-AFVAL APART PLAATS-SO"),
    ("bak", "afvalbak", "IE", "MEUBILAIR_WEGMEUBILAIR_AFVALBAK", "SIE-WEG_AFVALBAK-SO"),
    ("bak", "bloembak", "IE", "MEUBILAIR_BAK_BLOEMBAK", "SIE-MEUBILAIR_BAK_BLOEMBAK-SO"),
    ("bak", "drinkbak", "IE", "MEUBILAIR_BAK_DRINKBAK", "SIE-MEUBILAIR_BAK_DRINKBAK-SO"),
    ("bak", "container", "IE", "MEUBILAIR_WEGMEUBILAIR_CONTAINER", "SIE-WEG_CONTAINER_ALGEMEEN-SO"),
    ("bak", "", "IE", "MEUBILAIR_BAK", "SIE-MEUBILAIR_BAK-SO"),
    ("bord", "informatiebord", "IE", "BORD", "SIE-MEUBILAIR_BORD_INFORMATIE-SO"),
    ("bord", "plaatsnaambord", "IE", "BORD", "SIE-MEUBILAIR_BORD_PLAATSNAAM-SO"),
    ("bord", "straatnaambord", "IE", "BORD", "SIE-MEUBILAIR_BORD_STRAATNAAM-SO"),
    ("bord", "verkeersbord", "IE", "BORD", "SIE-MEUBILAIR_BORD_VERKEER-SO"),
    ("bord", "wegwijzer", "IE", "BORD", "SIE-MEUBILAIR_BORD_WEGWIJZER-SO"),
    ("bord", "dynamische snelheidsindicator", "IE", "BORD", "SIE-MEUBILAIR_BORD_DSI-SO"),
    ("bord", "reclamebord", "IE", "BORD", "SIE-MEUBILAIR_BORD_RECLAME-SO"),
    ("bord", "scheepvaartbord", "IE", "BORD", "SIE-MEUBILAIR_BORD_SCHEEPVAARTVERKEER-SO"),
    ("bord", "waarschuwingshek", "IE", "BORD", "SIE-MEUBILAIR_BORD_WAARSCHUWINGSHEK-SO"),
    ("bord", "", "IE", "BORD", "SIE-MEUBILAIR_BORD-SO"),
    ("sensor_punt", "camera", "IE", "MEUBILAIR_SENSOR", "SIE-MEUBILAIR_SENSOR_CAMERA-SO"),
    ("sensor_punt", "flitser", "IE", "MEUBILAIR_SENSOR", "SIE-MEUBILAIR_SENSOR_FLITSER-SO"),
    ("sensor_punt", "", "IE", "MEUBILAIR_SENSOR", "SIE-MEUBILAIR_SENSOR-SO"),
    ("straatmeubilair", "abri", "IE", "MEUBILAIR_WEGMEUBILAIR_ABRI", "SIE-WEG_ABRI-SO"),
    ("straatmeubilair", "bank", "IE", "MEUBILAIR_WEGMEUBILAIR_ZITBANK", "SIE-MEUBILAIR_ZITBANK-SO"),
    ("straatmeubilair", "betaalautomaat", "IE", "MEUBILAIR_WEGMEUBILAIR_PARKEERAUTOMAAT", "SIE-WEG_PARKEERAUTOMAAT-SO"),
    ("straatmeubilair", "bolder", "IE", "MEUBILAIR_WATERWEGMEUBILAIR_BOLDER", "SIE-WATER_BOLDER-SO"),
    ("straatmeubilair", "brievenbus", "IE", "MEUBILAIR_WEGMEUBILAIR_BRIEVENBUS", "SIE-WEG_BRIEVENBUS-SO"),
    ("straatmeubilair", "fietsenrek", "IE", "MEUBILAIR_FIETSENREK", "SIE-MEUBILAIR_FIETSENREK-SO"),
    ("straatmeubilair", "fietsenkluis", "IE", "MEUBILAIR_FIETSKLUIS", "SIE-MEUBILAIR_FIETSKLUIS-SO"),
    ("straatmeubilair", "fontein", "IE", "MEUBILAIR_FONTEIN", "SIE-FONTEIN-SO"),
    ("straatmeubilair", "herdenkingsmonument", "IE", "HERDENKINGSMONUMENT", "SIE-HERDENKINGSMONUMENT-SO"),
    ("straatmeubilair", "kunstobject", "IE", "KUNSTOBJECT", "SIE-KUNSTOBJECT-SO"),
    ("straatmeubilair", "lichtpunt", "IE", "MEUBILAIR_WEGMEUBILAIR_LICHTMAST", "SIE-MEUBILAIR_LICHTPUNT-SO"),
    ("straatmeubilair", "openbaar toilet", "IE", "MEUBILAIR_OPENBAARTOILET", "SIE-OPENBAARTOILET-SO"),
    ("straatmeubilair", "reclamezuil", "IE", "MEUBILAIR_WEGMEUBILAIR_RECLAMEZUIL", "SIE-WEG_RECLAMEZUIL-SO"),
    ("straatmeubilair", "slagboom", "IE", "MEUBILAIR_WEGMEUBILAIR_SLAGBOOM", "SIE-WEG_SLAGBOOM-SO"),
    ("straatmeubilair", "speelvoorziening", "IE", "MEUBILAIR_WEGMEUBILAIR_SPEELTOESTEL", "SIE-WEG_SPEELTOESTEL-SO"),
    ("straatmeubilair", "telefooncel", "IE", "MEUBILAIR_TELEFOONCEL", "SIE-WEG_TELEFOONCEL-SO"),
];

/// Het symbool voor een punt; `None` als de NLCS er geen heeft.
pub fn punt(collectie: &str, soort: &str, plus: &str) -> Option<Punt> {
    PUNTEN
        .iter()
        .find(|(c, naam, ..)| {
            *c == collectie && (naam.is_empty() || *naam == plus || *naam == soort)
        })
        .map(|&(_, _, hoofdgroep, object, symbool)| Punt {
            hoofdgroep,
            object,
            symbool,
        })
}

/// Komt dit object uit de BGT, en hoort het dus bij de ondergrond?
pub fn is_ondergrond(hoofdgroep: &str, object: &str) -> bool {
    hoofdgroep == "OG"
        || (hoofdgroep, object) == (KRUIN.hoofdgroep, KRUIN.object)
        || PUNTEN
            .iter()
            .any(|(_, _, h, o, _)| *h == hoofdgroep && *o == object)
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
    fn soorten_komen_op_hun_nlcs_object() {
        let weg = vlak("wegdeel", "rijbaan lokale weg", "verkeersdrempel");
        assert_eq!((weg.object, weg.kleur), ("WEG_RIJWEG", Some([255; 3])));
        assert_eq!(vlak("pand", "", "").kleur, Some([0xcc, 0, 0]));
        assert_eq!(vlak("wegdeel", "transitie", "").kleur, Some([0xf2; 3]));
        assert_eq!(vlak("wegdeel_kruinlijn", "", ""), KRUIN);
        assert_eq!(vlak("spoor", "tram", "").object, "WEG_TRAMBAAN");
        assert_eq!(punt("vegetatieobject_punt", "niet-bgt", "boom"), Some(BOOM));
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
        for (_, _, hoofdgroep, object, _) in PUNTEN {
            assert!(bestaat(hoofdgroep, object), "{hoofdgroep} {object}");
        }
        let bron = include_str!("bgt.rs");
        let vlakken = &bron[bron.find("pub fn vlak(").unwrap()..bron.find("type Regel").unwrap()];
        for deel in vlakken.split("(\"").skip(1) {
            let naam = deel.split('"').next().unwrap();
            if naam
                .chars()
                .all(|c| c.is_ascii_uppercase() || c == '_' || c == ' ')
            {
                assert!(bestaat("OG", naam), "OG {naam}");
            }
        }
        assert!(bestaat(KRUIN.hoofdgroep, KRUIN.object));
        assert!(bestaat("OG", STRAATNAAM) && bestaat("OG", HUISNUMMER));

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
        for (.., symbool) in PUNTEN {
            assert!(namen.iter().any(|n| n == symbool), "{symbool}");
        }
    }
}
