//! BGT downloaden: kies een gebied op de kaart, haal de topografie op bij PDOK
//! en zet die als bestaande ondergrond op NLCS-lagen, met NLCS-symbolen.
//!
//! De host tekent de kaart, maar haalt zelf niets op (API v95): de kaartbeelden,
//! het zoeken en de BGT lopen hier op achtergrondtaken met curl. Die werken het
//! open venster bij met `PluginRequest::UpdatePanel`, gericht aan de titel.

use super::*;
use acadrust::entities::{BoundaryEdge, BoundaryPath, Hatch, PolylineEdge};
use acadrust::types::Vector2;
use bron::{Bron, Keuzes};
use herkomst::Bronobject;
use nlcs_core::bgt as kern;
use nlcs_core::kolk::Wegranden;
use ocs_plugin_api::dialog::{
    DialogActionResponse, DialogEvent, LonLat, MapTile, MapTileId, MapUpdate, MapView,
};
use ocs_plugin_api::host::{DrawOrderPlacement, PluginRequestSender};
use ocs_plugin_api::ipc::protocol::PluginRequest;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Condvar;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(super) const CMD_BGT: &str = "NLCS_BGT_DOWNLOADEN";
/// Een kaart met een pijl naar beneden.
pub(super) const ICOON_BGT: &str = r##"<path d="M20 11V5.5L14.7 3.5L9.3 5.5L4 3.5V17.5L9.3 19.5L12 18.5M9.3 5.5V19.5M14.7 3.5V11"/><path stroke="#5fbf5f" d="M17.5 13.5V20.5M14.6 17.8L17.5 20.7L20.4 17.8"/>"##;

const KAART: &str = "bgt_kaart";
const RECHTHOEK: &str = "bgt_rechthoek";
const VENSTER: &str = "bgt_venster";
pub(super) const LOCATIES: &str = "https://api.pdok.nl/bzk/locatieserver/search/v3_1";
const AANVULLINGEN: &str = "bgt_aanvullingen";
const AANVUL_LIJST: &str = "bgt_aanvul_lijst";
const MAX_AANVULLINGEN: usize = 8;
/// Pas zoeken als de gebruiker even niet typt.
const TYPPAUZE: Duration = Duration::from_millis(200);
const API: &str = "https://api.pdok.nl/lv/bgt/ogc/v1/collections";
const RD: &str = "http://www.opengis.net/def/crs/EPSG/0/28992";
/// Een eigen grens; PDOK heeft er geen. De BGT van 4 km² stad kost ongeveer
/// 2 minuten en 2 GB geheugen.
const MAX_OPPERVLAK: f64 = 4_000_000.0;
/// Hierboven waarschuwt het venster dat het lang kan duren.
const GROOT_OPPERVLAK: f64 = 1_000_000.0;
const UITLEG: &str = "bgt_uitleg";
/// Maten van de regel onder de kaart: twee regels tekst met een kader.
const UITLEG_BREEDTE: f32 = 780.0;
const UITLEG_HOOGTE: f32 = 48.0;
const UITLEG_LETTER: f32 = 15.0;
const EERSTE_MAAT: f64 = 250.0;
/// Pas vanaf dit zoomniveau is het gebied goed te zien.
const ZOOM_GEBIED: u8 = 14;
const TEGELTAKEN: usize = 6;
const BGT_TAKEN: usize = 6;

/// De regel onder de kaart. Een Sketch, want een `Label` is altijd grijs en
/// valt niet op als er iets mis is.
#[derive(Debug, PartialEq)]
enum Uitleg {
    Gewoon(String),
    /// Het kan wel, maar de gebruiker moet iets weten.
    LetOp(String),
    Fout(String),
}

impl Uitleg {
    /// Zet er tekst voor, met behoud van de soort.
    fn na(self, voor: &str) -> Self {
        match self {
            Self::Gewoon(tekst) => Self::Gewoon(format!("{voor} {tekst}")),
            Self::LetOp(tekst) => Self::LetOp(format!("{voor} {tekst}")),
            Self::Fout(tekst) => Self::Fout(format!("{voor} {tekst}")),
        }
    }

    fn teken(&self) -> Vec<SketchItem> {
        let (tekst, color, links) = match self {
            Self::Gewoon(tekst) => (tekst, None, 0.0),
            Self::LetOp(tekst) => (tekst, Some([0xe0, 0x8a, 0x1e]), 12.0),
            Self::Fout(tekst) => (tekst, Some([0xe5, 0x53, 0x3d]), 12.0),
        };
        let past = |regel: &str| {
            let breedte: f32 = regel.chars().map(teken_breedte).sum();
            breedte * UITLEG_LETTER <= UITLEG_BREEDTE - 2.0 * links
        };
        let mut regels = vec![String::new()];
        for woord in tekst.split_whitespace() {
            let regel = regels.last_mut().unwrap();
            let langer = format!("{regel} {woord}");
            if regel.is_empty() || past(&langer) {
                *regel = langer.trim_start().to_string();
            } else {
                regels.push(woord.to_string());
            }
        }
        let stap = (UITLEG_HOOGTE - 8.0) / regels.len().max(2) as f32;
        let boven = (UITLEG_HOOGTE - stap * regels.len() as f32) / 2.0;
        let size = UITLEG_LETTER.min(stap * 0.8);
        let mut items: Vec<SketchItem> = regels
            .into_iter()
            .enumerate()
            .map(|(i, text)| SketchItem::Text {
                at: [links, boven + i as f32 * stap],
                text,
                size,
                color,
            })
            .collect();
        if color.is_some() {
            // Een dubbel kader valt op in een licht en een donker thema.
            items.extend([1.0, 2.0].map(|rand| {
                let (rechts, onder) = (UITLEG_BREEDTE - rand, UITLEG_HOOGTE - rand);
                SketchItem::Polyline {
                    points: vec![[rand, rand], [rechts, rand], [rechts, onder], [rand, onder]],
                    closed: true,
                    color,
                }
            }));
        }
        items
    }

    fn waarde(&self) -> (String, DialogValue) {
        (UITLEG.to_string(), DialogValue::Sketch(self.teken()))
    }
}

/// Een rechthoek in RD, in meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Gebied {
    pub min: [f64; 2],
    pub max: [f64; 2],
}

impl Gebied {
    pub(super) fn rond([x, y]: [f64; 2], breedte: f64, hoogte: f64) -> Self {
        let min = [(x - breedte / 2.0).round(), (y - hoogte / 2.0).round()];
        Self {
            min,
            max: [min[0] + breedte.round(), min[1] + hoogte.round()],
        }
    }

    /// De rechthoek om punten uit de tekening, naar buiten afgerond op hele
    /// meters; `None` als ze op één punt of lijn liggen.
    fn om(punten: impl IntoIterator<Item = [f64; 2]>, per_meter: f64) -> Option<Self> {
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        for punt in punten {
            for i in 0..2 {
                // Op centimeters: een hoek op een hele meter blijft daar.
                let waarde = (punt[i] / per_meter * 100.0).round() / 100.0;
                min[i] = min[i].min(waarde.floor());
                max[i] = max[i].max(waarde.ceil());
            }
        }
        let gebied = Self { min, max };
        gebied.maat().iter().all(|m| *m >= 1.0).then_some(gebied)
    }

    pub(super) fn maat(&self) -> [f64; 2] {
        [self.max[0] - self.min[0], self.max[1] - self.min[1]]
    }

    /// Brengt het gebied in beeld. Niet de hele tekening: een gracht of weg kan
    /// kilometers buiten het gebied doorlopen.
    pub(super) fn zoomopdracht(&self, per_meter: f64) -> String {
        let marge = self.maat().map(|m| m * 0.15);
        let [x0, y0] = [0, 1].map(|i| (self.min[i] - marge[i]) * per_meter);
        let [x1, y1] = [0, 1].map(|i| (self.max[i] + marge[i]) * per_meter);
        super::zoomvenster([x0, y0, x1, y1])
    }

    pub(super) fn midden(&self) -> [f64; 2] {
        [0, 1].map(|i| (self.min[i] + self.max[i]) / 2.0)
    }

    /// Linksonder, rechtsonder, rechtsboven, linksboven.
    fn hoeken(&self) -> Vec<LonLat> {
        let ([x0, y0], [x1, y1]) = (self.min, self.max);
        [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
            .map(kern::van_rd)
            .to_vec()
    }

    /// De rechthoek na het slepen van een zijde. De kaart staat een klein beetje
    /// gedraaid ten opzichte van RD, dus het gemiddelde van twee hoeken.
    fn uit_hoeken(hoeken: &[LonLat]) -> Option<Self> {
        let [lo, ro, rb, lb] = <[LonLat; 4]>::try_from(hoeken).ok()?.map(kern::naar_rd);
        let midden = |a: f64, b: f64| ((a + b) / 2.0).round();
        let gebied = Self {
            min: [midden(lo[0], lb[0]), midden(lo[1], ro[1])],
            max: [midden(ro[0], rb[0]), midden(lb[1], rb[1])],
        };
        gebied.maat().iter().all(|m| *m >= 1.0).then_some(gebied)
    }

    /// Waarom dit gebied niet kan.
    fn bezwaar(&self) -> Option<String> {
        let [breedte, hoogte] = self.maat();
        if !kern::in_nederland(self.midden()) {
            Some("Dit gebied ligt niet in Nederland.".to_string())
        } else if breedte * hoogte > MAX_OPPERVLAK {
            // Naar boven afgerond: net te groot is niet "1,00 km²".
            let km2 = (breedte * hoogte / 10_000.0).ceil() / 100.0;
            Some(format!(
                "Gebied te groot: {breedte:.0} x {hoogte:.0} meter is {} km². Het mag hooguit \
                 {:.0} km² zijn. Sleep aan de zijden om het kleiner te maken.",
                format!("{km2:.2}").replace('.', ","),
                MAX_OPPERVLAK / 1_000_000.0
            ))
        } else {
            None
        }
    }

    fn uitleg(&self) -> Uitleg {
        let [breedte, hoogte] = self.maat();
        match self.bezwaar() {
            Some(bezwaar) => Uitleg::Fout(bezwaar),
            None if breedte * hoogte > GROOT_OPPERVLAK => Uitleg::LetOp(format!(
                "Groot gebied: {breedte:.0} x {hoogte:.0} meter. Het downloaden kan enkele \
                 minuten duren."
            )),
            None => Uitleg::Gewoon(format!("Gebied: {breedte:.0} x {hoogte:.0} meter.")),
        }
    }

    fn kaartbeeld(&self) -> MapUpdate {
        let [breedte, hoogte] = self.maat();
        // Het gebied vult ongeveer een derde van het venster.
        let zoom = (156_543.0 * 0.61 * 260.0 / breedte.max(hoogte)).log2();
        MapUpdate {
            tiles: Vec::new(),
            view: Some(MapView {
                center: kern::van_rd(self.midden()),
                zoom: zoom.clamp(8.0, 18.0),
            }),
            area: Some(self.hoeken()),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Vorm {
    /// Per vlak de buitenrand en daarna de gaten.
    Vlakken(Vec<Vec<Vec<[f64; 2]>>>),
    Lijnen(Vec<Vec<[f64; 2]>>),
    Punten(Vec<[f64; 2]>),
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Topografie {
    collectie: &'static str,
    /// Het nummer van het object in de BGT; blijft gelijk als het object wijzigt.
    nummer: String,
    soort: String,
    plus: String,
    /// Bij wegen en terreinen: de verharding of begroeiing, en die nader
    /// aangeduid. De NLCS-laag hangt daarvan af.
    materiaal: Option<(String, String)>,
    hoogteligging: i64,
    /// In graden, linksom.
    hoek: f64,
    tekst: String,
    /// De dag waarop de bronhouder het object voor het laatst wijzigde, als
    /// jjjj-mm-dd; leeg als de BGT het niet zegt.
    gewijzigd: String,
    vorm: Vorm,
}

/// Hoe actueel de BGT in dit gebied is. Een oude datum kan ook betekenen dat er
/// buiten niets veranderd is; daarom staat de laatste wijziging voorop.
fn actualiteit(objecten: &[Topografie]) -> Option<String> {
    let datum = |iso: &str| {
        let delen: Vec<&str> = iso.split('-').rev().collect();
        delen.join("-")
    };
    let mut dagen: Vec<&str> = objecten
        .iter()
        .map(|o| o.gewijzigd.as_str())
        .filter(|dag| !dag.is_empty())
        .collect();
    dagen.sort_unstable();
    let laatste = datum(dagen.last()?);
    let wegen = objecten
        .iter()
        .filter(|o| matches!(o.collectie, "wegdeel" | "ondersteunendwegdeel"))
        .map(|o| o.gewijzigd.as_str())
        .max()
        .filter(|dag| !dag.is_empty())
        .map_or(String::new(), |dag| {
            format!(", bij de wegen op {}", datum(dag))
        });
    let helft = &dagen[(dagen.len() - 1) / 2][..4];
    Some(format!(
        "laatst bijgewerkt in dit gebied op {laatste}{wegen}. De helft van de objecten is na \
         {helft} niet meer gewijzigd"
    ))
}

pub(super) fn lees_vorm(geometrie: &Value) -> Option<Vorm> {
    fn punt(waarde: &Value) -> Option<[f64; 2]> {
        Some([waarde.get(0)?.as_f64()?, waarde.get(1)?.as_f64()?])
    }
    fn lijst<T>(waarde: &Value, lees: impl Fn(&Value) -> Option<T>) -> Option<Vec<T>> {
        waarde.as_array()?.iter().map(lees).collect()
    }
    let lijn = |waarde: &Value| lijst(waarde, punt);
    let vlak = |waarde: &Value| lijst(waarde, lijn);
    let punten = geometrie.get("coordinates")?;
    Some(match geometrie.get("type")?.as_str()? {
        "Polygon" => Vorm::Vlakken(vec![vlak(punten)?]),
        "MultiPolygon" => Vorm::Vlakken(lijst(punten, vlak)?),
        "LineString" => Vorm::Lijnen(vec![lijn(punten)?]),
        "MultiLineString" => Vorm::Lijnen(vlak(punten)?),
        "Point" => Vorm::Punten(vec![punt(punten)?]),
        "MultiPoint" => Vorm::Punten(lijn(punten)?),
        _ => return None,
    })
}

fn lees_topografie(collectie: &'static str, feature: &Value) -> Option<Topografie> {
    let velden = feature.get("properties")?;
    let eerste = |namen: &[&str]| {
        namen
            .iter()
            .find_map(|naam| velden.get(naam)?.as_str())
            .unwrap_or_default()
            .to_string()
    };
    Some(Topografie {
        collectie,
        nummer: eerste(&["lokaal_id"]),
        soort: eerste(&[
            "functie",
            "type",
            "type_overbruggingsdeel",
            "fysiek_voorkomen",
        ]),
        plus: eerste(&[
            "plus_type",
            "hoort_bij_typeoverbrugging",
            "plus_functie",
            "plus_fysiek_voorkomen",
        ]),
        materiaal: velden.get("fysiek_voorkomen").map(|_| {
            (
                eerste(&["fysiek_voorkomen"]),
                eerste(&["plus_fysiek_voorkomen"]),
            )
        }),
        hoogteligging: velden
            .get("relatieve_hoogteligging")
            .and_then(Value::as_i64)
            .unwrap_or(0),
        hoek: velden.get("hoek").and_then(Value::as_f64).unwrap_or(0.0),
        tekst: eerste(&["openbareruimtenaam", "tekst"]),
        gewijzigd: eerste(&["tijdstip_registratie"])
            .get(..10)
            .unwrap_or_default()
            .to_string(),
        vorm: lees_vorm(feature.get("geometry")?)?,
    })
}

/// Haalt een adres op. Ook Windows heeft curl, sinds 2018.
pub(super) fn haal(url: &str) -> Result<Vec<u8>, String> {
    let mut curl = std::process::Command::new("curl");
    curl.args([
        "-fsSL",
        "--retry",
        "2",
        "--connect-timeout",
        "15",
        "--max-time",
        "120",
    ])
    .arg(url)
    .stdin(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        curl.creation_flags(CREATE_NO_WINDOW);
    }
    let uit = curl
        .output()
        .map_err(|e| format!("curl kon niet starten: {e}"))?;
    if uit.status.success() {
        Ok(uit.stdout)
    } else {
        let reden = String::from_utf8_lossy(&uit.stderr);
        Err(reden.lines().last().unwrap_or("geen antwoord").to_string())
    }
}

pub(super) fn haal_json(url: &str) -> Result<Value, String> {
    serde_json::from_slice(&haal(url)?).map_err(|e| format!("onleesbaar antwoord: {e}"))
}

fn in_adres(tekst: &str) -> String {
    tekst
        .bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Dit moment in UTC, zoals PDOK het vraagt. Zonder tijdstip stuurt PDOK ook de
/// objecten die er niet meer zijn.
fn tijdstip(sinds_1970: u64) -> String {
    let (dagen, rest) = ((sinds_1970 / 86_400) as i64, sinds_1970 % 86_400);
    // Van dagnummer naar datum, met jaren die in maart beginnen.
    let z = dagen + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dag = doy - (153 * mp + 2) / 5 + 1;
    let maand = if mp < 10 { mp + 3 } else { mp - 9 };
    let jaar = yoe + era * 400 + i64::from(maand <= 2);
    format!(
        "{jaar:04}-{maand:02}-{dag:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

pub(super) fn eerste_adres(api: &str, collectie: &str, gebied: &Gebied) -> String {
    let ([x0, y0], [x1, y1]) = (gebied.min, gebied.max);
    format!(
        "{api}/{collectie}/items?f=json&limit=1000&crs={RD}&bbox-crs={RD}\
         &bbox={x0},{y0},{x1},{y1}"
    )
}

/// Het tijdstip van nu, voor de objecten die nu gelden.
pub(super) fn nu() -> String {
    tijdstip(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duur| duur.as_secs()),
    )
}

/// De wegranden in een gebied, om kolken langs te leggen.
pub(super) fn haal_wegranden(gebied: &Gebied, stop: &AtomicBool) -> Result<Wegranden, String> {
    Ok(wegranden(&haal_collectie("wegdeel", gebied, &nu(), stop)?))
}

fn wegranden(objecten: &[Topografie]) -> Wegranden {
    let wegen = objecten
        .iter()
        .filter(|o| o.collectie == "wegdeel" && o.hoogteligging == 0);
    Wegranden::nieuw(wegen.flat_map(|weg| {
        let vlakken = match &weg.vorm {
            Vorm::Vlakken(vlakken) => vlakken.as_slice(),
            _ => &[],
        };
        vlakken
            .iter()
            .map(|ringen| (weg.soort.as_str(), ringen.as_slice()))
    }))
}

fn haal_collectie(
    collectie: &'static str,
    gebied: &Gebied,
    nu: &str,
    stop: &AtomicBool,
) -> Result<Vec<Topografie>, String> {
    let adres = format!("{}&datetime={nu}", eerste_adres(API, collectie, gebied));
    Ok(haal_bladzijden(adres, stop)?
        .iter()
        .filter_map(|f| lees_topografie(collectie, f))
        .collect())
}

/// Alle objecten van een collectie; PDOK geeft er hooguit 1000 per keer.
pub(super) fn haal_bladzijden(adres: String, stop: &AtomicBool) -> Result<Vec<Value>, String> {
    let mut uit = Vec::new();
    let mut volgende = Some(adres);
    while let Some(adres) = volgende.take() {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let mut bladzijde = haal_json(&adres)?;
        let Some(Value::Array(features)) = bladzijde.get_mut("features").map(Value::take) else {
            return Err("onverwacht antwoord".to_string());
        };
        uit.extend(features);
        volgende = bladzijde
            .get("links")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|link| link.get("rel").and_then(Value::as_str) == Some("next"))
            .and_then(|link| link.get("href")?.as_str())
            .map(str::to_string);
    }
    Ok(uit)
}

/// De kaartbeelden die nog opgehaald moeten worden.
#[derive(Default)]
struct Wachtrij {
    wil: Vec<MapTileId>,
    /// Wat de host al heeft of krijgt; bij een andere achtergrond moet dat over.
    gehad: Vec<MapTileId>,
    luchtfoto: bool,
}

/// Wat het venster en zijn achtergrondtaken delen.
/// De plaatsen, straten en adressen die bij een half getypte vraag passen.
fn aanvullingen(vraag: &str) -> Result<Vec<(String, String)>, String> {
    let antwoord = haal_json(&format!("{LOCATIES}/suggest?rows=12&q={}", in_adres(vraag)))?;
    Ok(lees_aanvullingen(&antwoord))
}

fn lees_aanvullingen(antwoord: &Value) -> Vec<(String, String)> {
    let mut lijst: Vec<(String, String)> = Vec::new();
    let docs = antwoord.pointer("/response/docs").and_then(Value::as_array);
    for doc in docs.into_iter().flatten() {
        let tekst = |veld: &str| doc.get(veld)?.as_str().map(str::to_string);
        let (Some(naam), Some(id)) = (tekst("weergavenaam"), tekst("id")) else {
            continue;
        };
        // PDOK noemt een adres met meer ingangen soms dubbel.
        if lijst.iter().all(|(al, _)| *al != naam) {
            lijst.push((naam, id));
        }
    }
    lijst.truncate(MAX_AANVULLINGEN);
    lijst
}

/// De naam en de plek in RD. Zonder `id` geldt de beste aanvulling: de gewone
/// zoekdienst kent geen halve woorden ("Brink Dev" geeft daar Almelo).
fn vind_plek(vraag: &str, id: Option<String>) -> Result<Option<(String, [f64; 2])>, String> {
    let id = match id {
        Some(id) => Some(id),
        None => aanvullingen(vraag)?.into_iter().next().map(|(_, id)| id),
    };
    let zoek = match id {
        Some(id) => format!("lookup?id={}", in_adres(&id)),
        None => format!("free?rows=1&q={}", in_adres(vraag)),
    };
    let antwoord = haal_json(&format!("{LOCATIES}/{zoek}&fl=weergavenaam,centroide_rd"))?;
    Ok(lees_plek(&antwoord))
}

fn lees_plek(antwoord: &Value) -> Option<(String, [f64; 2])> {
    let doc = antwoord.pointer("/response/docs/0")?;
    let mut delen = doc
        .get("centroide_rd")?
        .as_str()?
        .trim_start_matches("POINT(")
        .trim_end_matches(')')
        .split_whitespace()
        .map(str::parse::<f64>);
    let plek = [delen.next()?.ok()?, delen.next()?.ok()?];
    Some((doc.get("weergavenaam")?.as_str()?.to_string(), plek))
}

struct Gedeeld {
    bron: Bron,
    /// Wat de gebruiker vooraf moet weten.
    let_op: Option<&'static str>,
    sender: Option<Box<dyn PluginRequestSender>>,
    stop: AtomicBool,
    gebied: Mutex<Option<Gebied>>,
    wachtrij: Mutex<Wachtrij>,
    werk: Condvar,
    aanvulling: Mutex<Aanvulling>,
}

/// De plaatsen en adressen onder het zoekveld.
#[derive(Default)]
struct Aanvulling {
    /// Telt mee met elke toets; een antwoord op een oudere vraag vervalt.
    nummer: u64,
    /// Naam en kenmerk bij PDOK, in de volgorde van de lijst.
    lijst: Vec<(String, String)>,
}

impl Gedeeld {
    fn toon(&self, values: HashMap<String, DialogValue>) {
        if self.stop.load(Ordering::Relaxed) {
            return;
        }
        if let Some(sender) = &self.sender {
            let _ = sender.request(PluginRequest::UpdatePanel {
                panel_id: self.bron.titel().to_string(),
                values,
            });
        }
    }

    fn haal_kaartbeelden(&self) {
        loop {
            let (tegel, luchtfoto) = {
                let mut rij = self.wachtrij.lock().unwrap();
                loop {
                    if self.stop.load(Ordering::Relaxed) {
                        return;
                    }
                    if !rij.wil.is_empty() {
                        break;
                    }
                    rij = self
                        .werk
                        .wait_timeout(rij, Duration::from_millis(500))
                        .unwrap()
                        .0;
                }
                let tegel = rij.wil.remove(0);
                rij.gehad.push(tegel);
                (tegel, rij.luchtfoto)
            };
            let MapTileId { zoom, x, y } = tegel;
            let adres = if luchtfoto {
                format!(
                    "https://service.pdok.nl/hwh/luchtfotorgb/wmts/v1_0/Actueel_orthoHR/\
                     EPSG:3857/{zoom}/{x}/{y}.jpeg"
                )
            } else {
                format!(
                    "https://service.pdok.nl/brt/achtergrondkaart/wmts/v2_0/standaard/\
                     EPSG:3857/{zoom}/{x}/{y}.png"
                )
            };
            // Buiten Nederland is er niets; een leeg beeld zegt dat.
            let picture = haal(&adres).unwrap_or_default();
            if self.wachtrij.lock().unwrap().luchtfoto != luchtfoto {
                continue;
            }
            self.toon(HashMap::from([(
                KAART.to_string(),
                DialogValue::Map(MapUpdate {
                    tiles: vec![MapTile { id: tegel, picture }],
                    ..Default::default()
                }),
            )]));
        }
    }

    fn vraag_kaartbeelden(&self, wil: Vec<MapTileId>) {
        let mut rij = self.wachtrij.lock().unwrap();
        rij.wil = wil
            .into_iter()
            .filter(|tegel| !rij.gehad.contains(tegel))
            .collect();
        self.werk.notify_all();
    }

    /// De host bewaart de beelden per plek, dus alles wat hij heeft moet opnieuw;
    /// het nieuwste eerst.
    fn wissel_achtergrond(&self, luchtfoto: bool) {
        let mut rij = self.wachtrij.lock().unwrap();
        if rij.luchtfoto == luchtfoto {
            return;
        }
        rij.luchtfoto = luchtfoto;
        let mut wil = std::mem::take(&mut rij.gehad);
        wil.reverse();
        let nog = std::mem::take(&mut rij.wil);
        wil.splice(0..0, nog);
        rij.wil = wil;
        self.werk.notify_all();
    }

    /// Zoekt bij elke toets, en toont de lijst als er intussen niets is getypt.
    fn vul_aan(self: &Arc<Self>, vraag: &str) {
        let vraag = vraag.trim().to_string();
        let nummer = self.sluit_aanvulling();
        if vraag.chars().count() < 2 {
            return;
        }
        let gedeeld = Arc::clone(self);
        std::thread::spawn(move || {
            let actueel = || gedeeld.aanvulling.lock().unwrap().nummer == nummer;
            std::thread::sleep(TYPPAUZE);
            if !actueel() {
                return;
            }
            // Zonder antwoord blijft de knop Zoeken over; die meldt wat er mis is.
            let lijst = aanvullingen(&vraag).unwrap_or_default();
            let namen: Vec<String> = lijst.iter().map(|(naam, _)| naam.clone()).collect();
            {
                let mut aanvulling = gedeeld.aanvulling.lock().unwrap();
                if aanvulling.nummer != nummer {
                    return;
                }
                aanvulling.lijst = lijst;
            }
            gedeeld.toon(HashMap::from([
                (
                    AANVULLINGEN.to_string(),
                    DialogValue::Bool(!namen.is_empty()),
                ),
                (
                    AANVUL_LIJST.to_string(),
                    DialogValue::ChoiceOptions {
                        options: namen,
                        selected_index: 0,
                    },
                ),
            ]));
        });
    }

    /// Een antwoord dat nog onderweg is, opent de lijst niet meer.
    fn sluit_aanvulling(&self) -> u64 {
        let mut aanvulling = self.aanvulling.lock().unwrap();
        aanvulling.nummer += 1;
        aanvulling.lijst.clear();
        aanvulling.nummer
    }

    /// `id` is het kenmerk van een gekozen aanvulling.
    fn zoek_plaats(&self, vraag: &str, id: Option<String>) {
        let (naam, plek) = match vind_plek(vraag, id) {
            Ok(Some(gevonden)) => gevonden,
            Ok(None) => return self.meld_fout(format!("'{vraag}' is niet gevonden.")),
            Err(e) => return self.meld_fout(format!("Zoeken bij PDOK is niet gelukt: {e}.")),
        };
        let gebied = self.zet_midden(plek);
        self.toon(HashMap::from([
            (KAART.to_string(), DialogValue::Map(gebied.kaartbeeld())),
            gebied.uitleg().na(&format!("{naam}.")).waarde(),
        ]));
    }

    fn meld_fout(&self, tekst: String) {
        self.toon(HashMap::from([Uitleg::Fout(tekst).waarde()]));
    }

    /// Verplaatst het gebied, met de maat die het had.
    fn zet_midden(&self, midden: [f64; 2]) -> Gebied {
        let mut gebied = self.gebied.lock().unwrap();
        let [breedte, hoogte] = gebied.map_or([EERSTE_MAAT; 2], |g| g.maat());
        *gebied.insert(Gebied::rond(midden, breedte, hoogte))
    }
}

/// Voert een download uit terwijl `BgtWacht` het actieve commando is, en geeft de
/// uitkomst door aan de plugin.
pub(super) fn rond_af(
    sender: &dyn PluginRequestSender,
    stop: &AtomicBool,
    keuze: &Mutex<Option<Aangewezen>>,
    haal: impl FnOnce() -> Result<Aangewezen, String>,
) {
    // Eerst moet `BgtWacht` het actieve commando zijn.
    std::thread::sleep(Duration::from_millis(300));
    let uitkomst = haal();
    let mut keuze = keuze.lock().unwrap();
    if stop.load(Ordering::Relaxed) {
        return;
    }
    *keuze = Some(uitkomst.unwrap_or_else(Aangewezen::DownloadMislukt));
    drop(keuze);
    // Een achtergrondtaak mag niet tekenen. Het wachtende commando beëindigen
    // geeft een `CommandStateChanged`, en daar pakt de plugin de uitkomst op.
    let _ = sender.request(PluginRequest::ExecuteCommand("ESC".to_string()));
}

/// Een download die loopt terwijl `BgtWacht` het actieve commando is.
struct Taak {
    sender: Box<dyn PluginRequestSender>,
    stop: Arc<AtomicBool>,
    gebied: Gebied,
    bron: Bron,
    keuzes: Keuzes,
    schaal_index: usize,
    letter: f64,
    map: PathBuf,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl Taak {
    fn draai(self) {
        rond_af(self.sender.as_ref(), &self.stop, &self.keuze, || {
            if self.bron == Bron::Bgt {
                return self.haal();
            }
            let vraag = bron::Vraag {
                bron: self.bron,
                gebied: self.gebied,
                keuzes: self.keuzes,
                schaal_index: self.schaal_index,
                letter: self.letter,
                map: self.map.clone(),
                stop: &self.stop,
            };
            vraag.haal()
        });
    }

    fn haal(&self) -> Result<Aangewezen, String> {
        let nu = nu();
        let te_doen = Mutex::new(kern::COLLECTIES.to_vec());
        let binnen: Mutex<(usize, Vec<Topografie>)> = Mutex::default();
        let fout: Mutex<Option<String>> = Mutex::default();
        std::thread::scope(|taken| {
            for _ in 0..BGT_TAKEN {
                taken.spawn(|| loop {
                    let Some(collectie) = te_doen.lock().unwrap().pop() else {
                        return;
                    };
                    match haal_collectie(collectie, &self.gebied, &nu, &self.stop) {
                        Ok(nieuw) => {
                            let klaar = {
                                let mut binnen = binnen.lock().unwrap();
                                binnen.0 += 1;
                                binnen.1.extend(nieuw);
                                binnen.0
                            };
                            if klaar.is_multiple_of(5) && !self.stop.load(Ordering::Relaxed) {
                                let tekst = format!(
                                    "BGT: bezig met downloaden, {klaar} van de {} soorten opgehaald.",
                                    kern::COLLECTIES.len()
                                );
                                let _ = self.sender.request(PluginRequest::UpdatePanel {
                                    panel_id: wachttitel(self.bron),
                                    values: HashMap::from([(
                                        VOORTGANG.to_string(),
                                        DialogValue::Text(tekst),
                                    )]),
                                });
                            }
                        }
                        Err(e) => {
                            te_doen.lock().unwrap().clear();
                            fout.lock().unwrap().get_or_insert(e);
                        }
                    }
                });
            }
        });
        let objecten = binnen.into_inner().unwrap().1;
        match fout.into_inner().unwrap() {
            Some(e) => Err(format!(
                "Het downloaden bij PDOK is niet gelukt: {e}. Controleer de internetverbinding \
                 en probeer het nog eens."
            )),
            None if objecten.is_empty() => Err("In dit gebied staat niets in de BGT.".to_string()),
            None => Ok(Aangewezen::Bgt(Box::new(BgtOpdracht {
                gebied: self.gebied,
                objecten,
                vlakken: self.keuzes[0] == 1,
                schaal_index: self.schaal_index,
            }))),
        }
    }
}

fn wachttitel(bron: Bron) -> String {
    format!("{} wordt gedownload", bron.naam())
}

/// De regel in het wachtvenster die tijdens het downloaden verandert.
const VOORTGANG: &str = "wacht_voortgang";

/// Houdt de tekening vast tot de download klaar is, met een venster erbij. Stoppen,
/// Esc of een ander commando stopt de download.
pub(super) struct BgtWacht {
    pub bron: Bron,
    pub stop: Arc<AtomicBool>,
}

impl Drop for BgtWacht {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl InteractiveCommand for BgtWacht {
    fn prompt(&self) -> String {
        format!(
            "NLCS {}: bezig met downloaden, een ogenblik. Esc stopt",
            self.bron.naam()
        )
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        Some(
            DialogDef::new(wachttitel(self.bron))
                // De host toont de eerste knop altijd, en Enter drukt hem niet in.
                .submit_label("Stoppen")
                .cancel_label("")
                .width(420.0)
                .with_control(DialogControl::Label {
                    id: VOORTGANG.to_string(),
                    text: format!(
                        "{}: bezig met downloaden, een ogenblik geduld.",
                        self.bron.naam()
                    ),
                    align_h: None,
                })
                .with_control(DialogControl::InfoText {
                    text: "Dit venster sluit vanzelf als het klaar is.".to_string(),
                    align_h: None,
                }),
        )
    }

    fn on_dialog_response(&mut self, _antwoord: DialogResponse) -> CommandStep {
        CommandStep::Cancel
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// Uit `Taak`: wat er is opgehaald en hoe het in de tekening komt.
pub(super) struct BgtOpdracht {
    pub gebied: Gebied,
    objecten: Vec<Topografie>,
    vlakken: bool,
    schaal_index: usize,
}

/// Hoe de gebruiker het gebied in de tekening aanwijst.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum InTekening {
    /// Een rechthoek die er al staat.
    Rechthoek,
    /// Twee hoeken.
    Venster,
}

/// Uit de tekening: een gekozen rechthoek of twee hoeken.
pub(super) enum Aanwijzing {
    Object(Handle),
    Hoeken([[f64; 3]; 2]),
}

/// Trekt een venster tussen twee hoeken.
struct VensterKiezer {
    eerste: Option<[f64; 3]>,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for VensterKiezer {
    fn prompt(&self) -> String {
        match self.eerste {
            None => "NLCS: klik de eerste hoek van het gebied. Esc gaat terug naar de kaart",
            Some(_) => "NLCS: klik de andere hoek",
        }
        .to_string()
    }

    fn on_cursor_move(&mut self, [x, y, z]: [f64; 3]) -> Vec<PreviewWire> {
        let Some([x0, y0, _]) = self.eerste else {
            return Vec::new();
        };
        let rand = [[x0, y0, z], [x, y0, z], [x, y, z], [x0, y, z], [x0, y0, z]];
        vec![PreviewWire::new(rand.to_vec())]
    }

    fn on_point(&mut self, punt: [f64; 3]) -> CommandStep {
        let Some(eerste) = self.eerste else {
            self.eerste = Some(punt);
            return CommandStep::NeedPoint;
        };
        *self.keuze.lock().unwrap() = Some(Aangewezen::BgtPlek(Aanwijzing::Hoeken([eerste, punt])));
        CommandStep::Done
    }
}

struct BgtDialoog {
    gedeeld: Arc<Gedeeld>,
    /// Het venster sluit om een gebied in de tekening aan te wijzen.
    in_tekening: Option<InTekening>,
    /// Waarom het aangewezen gebied niet kan.
    melding: Option<String>,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl Drop for BgtDialoog {
    fn drop(&mut self) {
        self.gedeeld.stop.store(true, Ordering::Relaxed);
        self.gedeeld.werk.notify_all();
    }
}

impl BgtDialoog {
    fn kaartvenster(&self) -> DialogDef {
        let gebied = *self.gedeeld.gebied.lock().unwrap();
        let (view, area) = match gebied.map(|g| g.kaartbeeld()) {
            Some(MapUpdate {
                view: Some(view),
                area: Some(area),
                ..
            }) => (view, area),
            _ => (
                MapView {
                    center: [5.3, 52.15],
                    zoom: 7.0,
                },
                Vec::new(),
            ),
        };
        let uitleg = match (&self.melding, gebied) {
            (Some(melding), _) => Uitleg::Fout(melding.clone()),
            (None, Some(gebied)) => self.uitleg_nu(&gebied, &HashMap::new()),
            (None, None) => Uitleg::Gewoon(
                "Zoek een plaats of klik op de kaart om een gebied te kiezen.".to_string(),
            ),
        };
        let knop = |id: &str, tekst: &str| DialogControl::Button {
            id: id.to_string(),
            label: tekst.to_string(),
            action: None,
            align_h: None,
            width: None,
        };
        let venster = DialogDef::new(self.gedeeld.bron.titel())
            .submit_label("Downloaden")
            .cancel_label("Annuleren")
            .width(820.0)
            .validate_on_submit(true)
            .submits("bgt_zoek")
            .with_control(DialogControl::Row {
                controls: vec![
                    DialogControl::Text {
                        id: "bgt_zoek".to_string(),
                        label: "Plaats of adres".to_string(),
                        default: String::new(),
                    },
                    DialogControl::Button {
                        id: "bgt_zoeken".to_string(),
                        label: "Zoeken".to_string(),
                        action: None,
                        align_h: None,
                        width: Some(90.0),
                    },
                    DialogControl::RadioGroup {
                        id: "bgt_achtergrond".to_string(),
                        label: String::new(),
                        options: vec!["Kaart".to_string(), "Luchtfoto".to_string()],
                        default_index: usize::from(self.gedeeld.bron == Bron::Foto),
                        horizontal: true,
                    },
                ],
                align_h: None,
                align_v: None,
            })
            .with_control(DialogControl::Popup {
                id: AANVULLINGEN.to_string(),
                width: Some(543.0),
                controls: vec![
                    DialogControl::Label {
                        id: "bgt_zoekhulp".to_string(),
                        text: "Typ een plaats, straat, postcode of adres.".to_string(),
                        align_h: None,
                    },
                    DialogControl::ListBox {
                        id: AANVUL_LIJST.to_string(),
                        label: String::new(),
                        options: Vec::new(),
                        default_selected: Vec::new(),
                        multi_select: false,
                        height: Some(200.0),
                    },
                ],
            })
            .with_control(DialogControl::Row {
                controls: vec![
                    DialogControl::Label {
                        id: "bgt_in_tekening".to_string(),
                        text: "Of kies het gebied in de tekening:".to_string(),
                        align_h: None,
                    },
                    knop(RECHTHOEK, "Rechthoek selecteren"),
                    knop(VENSTER, "Venster aanwijzen"),
                ],
                align_h: None,
                align_v: Some(VerticalAlign::Middle),
            })
            .with_control(DialogControl::Map {
                id: KAART.to_string(),
                height: 440.0,
                view,
                area,
                credit: "Kadaster, PDOK, Beeldmateriaal Nederland".to_string(),
            })
            .with_control(DialogControl::Sketch {
                id: UITLEG.to_string(),
                width: UITLEG_BREEDTE,
                height: UITLEG_HOOGTE,
                items: uitleg.teken(),
            })
            .with_control(DialogControl::InfoText {
                text: "Klik om het gebied te verplaatsen en sleep aan de zijden om het groter of \
                       kleiner te maken."
                    .to_string(),
                align_h: None,
            });
        let velden = self.gedeeld.bron.velden();
        velden.into_iter().fold(venster, DialogDef::with_control)
    }

    fn fout(tekst: impl Into<String>) -> DialogActionResponse {
        DialogActionResponse::UpdateValues(HashMap::from([Uitleg::Fout(tekst.into()).waarde()]))
    }

    fn zoek(&self, velden: &HashMap<String, DialogValue>) -> DialogActionResponse {
        let vraag = match velden.get("bgt_zoek") {
            Some(DialogValue::Text(vraag)) => vraag.trim().to_string(),
            _ => String::new(),
        };
        if vraag.is_empty() {
            return Self::fout("Vul eerst een plaats of adres in.");
        }
        self.zoek_op(vraag, None)
    }

    fn zoek_op(&self, vraag: String, id: Option<String>) -> DialogActionResponse {
        self.gedeeld.sluit_aanvulling();
        let gedeeld = Arc::clone(&self.gedeeld);
        let veld = vraag.clone();
        std::thread::spawn(move || gedeeld.zoek_plaats(&vraag, id));
        DialogActionResponse::UpdateValues(HashMap::from([
            (AANVULLINGEN.to_string(), DialogValue::Bool(false)),
            ("bgt_zoek".to_string(), DialogValue::Text(veld)),
            Uitleg::Gewoon("Bezig met zoeken.".to_string()).waarde(),
        ]))
    }

    /// Bij het AHN en de luchtfoto hangt het af van de keuzes onder de kaart of een gebied kan.
    fn bezwaar_nu(&self, velden: &HashMap<String, DialogValue>) -> Option<String> {
        let bron = self.gedeeld.bron;
        let gebied =
            (*self.gedeeld.gebied.lock().unwrap()).filter(|gebied| gebied.bezwaar().is_none())?;
        bron.bezwaar(&gebied, bron.lees(velden))
    }

    /// De regel onder de kaart bij het gebied en de keuzes van dit moment.
    fn uitleg_nu(&self, gebied: &Gebied, velden: &HashMap<String, DialogValue>) -> Uitleg {
        if let Some(bezwaar) = self.bezwaar_nu(velden) {
            return Uitleg::Fout(bezwaar);
        }
        let bron = self.gedeeld.bron;
        let uitleg = match (gebied.uitleg(), bron) {
            (Uitleg::Gewoon(tekst), Bron::Foto) => {
                let wanneer = luchtfoto::wanneer(gebied, bron.lees(velden));
                Uitleg::Gewoon(format!("{tekst} {wanneer}"))
            }
            (uitleg, _) => uitleg,
        };
        match (uitleg, self.gedeeld.let_op) {
            (Uitleg::Gewoon(tekst) | Uitleg::LetOp(tekst), Some(let_op)) => {
                Uitleg::LetOp(format!("{tekst} {let_op}"))
            }
            (uitleg, _) => uitleg,
        }
    }

    fn bevestig(&self) -> DialogActionResponse {
        if self.in_tekening.is_some() {
            return DialogActionResponse::Submit;
        }
        let Some(gebied) = *self.gedeeld.gebied.lock().unwrap() else {
            return Self::fout("Kies eerst een gebied: klik op de kaart.");
        };
        // De reden staat er vaak al; de tekst ervoor laat zien dat de klik aankwam.
        gebied
            .bezwaar()
            .map_or(DialogActionResponse::Submit, |bezwaar| {
                Self::fout(format!("Downloaden kan niet. {bezwaar}"))
            })
    }
}

impl InteractiveCommand for BgtDialoog {
    fn prompt(&self) -> String {
        format!("NLCS: kies een gebied. {}", self.gedeeld.bron.titel())
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        Some(self.kaartvenster())
    }

    fn on_dialog_action(&mut self, event: DialogEvent) -> DialogActionResponse {
        match (
            event.control_id.as_str(),
            event.action.as_str(),
            event.value,
        ) {
            ("accept", "submit", _) => {
                let te_veel = self.bezwaar_nu(&event.current_values);
                return te_veel.map_or_else(
                    || self.bevestig(),
                    |bezwaar| Self::fout(format!("Downloaden kan niet. {bezwaar}")),
                );
            }
            (RECHTHOEK, ..) => {
                self.in_tekening = Some(InTekening::Rechthoek);
                return DialogActionResponse::Submit;
            }
            (VENSTER, ..) => {
                self.in_tekening = Some(InTekening::Venster);
                return DialogActionResponse::Submit;
            }
            ("bgt_zoeken", ..) | ("bgt_zoek", "submit", _) => {
                return self.zoek(&event.current_values)
            }
            ("bgt_zoek", "change", Some(DialogValue::Text(vraag))) => {
                self.gedeeld.vul_aan(&vraag);
                if vraag.trim().chars().count() < 2 {
                    return DialogActionResponse::UpdateValues(HashMap::from([(
                        AANVULLINGEN.to_string(),
                        DialogValue::Bool(false),
                    )]));
                }
            }
            (AANVUL_LIJST, "change", Some(DialogValue::Choice { index, .. })) => {
                // `zoek_op` pakt hetzelfde slot, dus hier weer los.
                let gekozen = {
                    let aanvulling = self.gedeeld.aanvulling.lock().unwrap();
                    aanvulling.lijst.get(index).cloned()
                };
                if let Some((naam, id)) = gekozen {
                    return self.zoek_op(naam, Some(id));
                }
            }
            (id, ..) if bron::KEUZE_IDS.contains(&id) => {
                let gebied = *self.gedeeld.gebied.lock().unwrap();
                if let Some(gebied) = gebied {
                    let uitleg = self.uitleg_nu(&gebied, &event.current_values);
                    return DialogActionResponse::UpdateValues(HashMap::from([uitleg.waarde()]));
                }
            }
            ("bgt_achtergrond", _, Some(DialogValue::Choice { index, .. })) => {
                self.gedeeld.wissel_achtergrond(index == 1);
            }
            (KAART, "tiles", Some(DialogValue::MapTiles(wil))) => {
                self.gedeeld.vraag_kaartbeelden(wil);
            }
            (KAART, "click", Some(DialogValue::MapPoints(punten))) => {
                let Some(punt) = punten.first().map(|p| kern::naar_rd(*p)) else {
                    return DialogActionResponse::None;
                };
                if !kern::in_nederland(punt) {
                    return Self::fout("Kies een plek in Nederland.");
                }
                let gebied = self.gedeeld.zet_midden(punt);
                let ver_weg = {
                    let rij = self.gedeeld.wachtrij.lock().unwrap();
                    let laatste = rij.wil.last().or(rij.gehad.last());
                    laatste.is_some_and(|tegel| tegel.zoom < ZOOM_GEBIED)
                };
                let mut beeld = gebied.kaartbeeld();
                if !ver_weg {
                    beeld.view = None;
                }
                return DialogActionResponse::UpdateValues(HashMap::from([
                    (KAART.to_string(), DialogValue::Map(beeld)),
                    self.uitleg_nu(&gebied, &event.current_values).waarde(),
                ]));
            }
            (KAART, actie, Some(DialogValue::MapPoints(hoeken))) => {
                let Some(gebied) = Gebied::uit_hoeken(&hoeken) else {
                    return DialogActionResponse::None;
                };
                *self.gedeeld.gebied.lock().unwrap() = Some(gebied);
                let mut values =
                    HashMap::from([self.uitleg_nu(&gebied, &event.current_values).waarde()]);
                if actie == "resized" {
                    let mut beeld = gebied.kaartbeeld();
                    beeld.view = None;
                    values.insert(KAART.to_string(), DialogValue::Map(beeld));
                }
                return DialogActionResponse::UpdateValues(values);
            }
            _ => {}
        }
        DialogActionResponse::None
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(velden) = antwoord else {
            return CommandStep::Cancel;
        };
        let gebied = *self.gedeeld.gebied.lock().unwrap();
        let keuzes = self.gedeeld.bron.lees(&velden);
        if let Some(hoe) = self.in_tekening {
            *self.keuze.lock().unwrap() = Some(Aangewezen::BgtInTekening(hoe, gebied, keuzes));
            return CommandStep::Done;
        }
        let Some(gebied) = gebied else {
            return CommandStep::Cancel;
        };
        *self.keuze.lock().unwrap() = Some(Aangewezen::BgtGebied(gebied, keuzes));
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// De lagen voor één download: elke laag wordt één keer gemaakt.
pub(super) struct Lagen {
    status: String,
    substatus: Option<u8>,
    discipline: String,
    gemaakt: HashMap<String, Option<String>>,
}

impl Lagen {
    pub(super) fn nieuw(state: &PluginState) -> Self {
        Self {
            status: "B".to_string(),
            substatus: None,
            discipline: discipline_codes()
                .get(state.wizard.discipline_index)
                .cloned()
                .unwrap_or_else(|| "WE".to_string()),
            gemaakt: HashMap::new(),
        }
    }

    /// Lagen met de status en vakdiscipline van een bestaande laag.
    pub(super) fn zoals(laag: &LayerName) -> Self {
        Self {
            status: laag.status.clone(),
            substatus: laag.substatus,
            discipline: laag.discipline.clone(),
            gemaakt: HashMap::new(),
        }
    }

    /// De naam van de laag; `None` als hij niet te maken is.
    pub(super) fn laag(
        &mut self,
        state: &mut PluginState,
        host: &mut dyn HostApi,
        (hoofdgroep, object): (&str, &str),
        element: &str,
        vulkleur: Option<[u8; 3]>,
    ) -> Option<String> {
        let laag = LayerName::build(
            &self.status,
            self.substatus,
            &self.discipline,
            hoofdgroep,
            &versie::objectnaam(hoofdgroep, object),
            Some(element),
            None,
        );
        let naam = laag.to_layer_string();
        if let Some(laag) = self.gemaakt.get(&naam) {
            return laag.clone();
        }
        let gemaakt = status::spec_voor(&laag, &self.status).and_then(|spec| {
            let vulling = vulkleur.map(|[r, g, b]| (Some(Vulkleur::Rgb(r, g, b)), false));
            if !NlcsOpentoolPlugin::maak_laag_van(state, host, spec, vulling, false) {
                return None;
            }
            Some(naam.clone())
        });
        self.gemaakt.insert(naam, gemaakt.clone());
        gemaakt
    }
}

/// De gesloten rand van een vlak, zonder het herhaalde eindpunt.
pub(super) fn rand(ring: &[[f64; 2]], factor: f64) -> Vec<Vector2> {
    let mut punten: Vec<Vector2> = ring
        .iter()
        .map(|[x, y]| Vector2::new(x * factor, y * factor))
        .collect();
    if punten.len() > 1 && punten.first() == punten.last() {
        punten.pop();
    }
    punten
}

fn vulling(ringen: &[Vec<[f64; 2]>], factor: f64, laag: &str) -> Hatch {
    let mut hatch = Hatch::solid();
    hatch.common.layer = laag.to_string();
    hatch.common.color = Color::ByLayer;
    for (index, ring) in ringen.iter().enumerate() {
        let mut pad = if index == 0 {
            BoundaryPath::external()
        } else {
            BoundaryPath::new()
        };
        pad.add_edge(BoundaryEdge::Polyline(PolylineEdge::new(
            rand(ring, factor),
            true,
        )));
        pad.flags.set_polyline(true);
        hatch.add_path(pad);
    }
    hatch
}

/// Een tekening rond nul ligt ook binnen de ruime grenzen van RD.
fn op_rd(punt: [f64; 2]) -> bool {
    kern::in_nederland(punt) && punt[0] > 10_000.0
}

impl NlcsOpentoolPlugin {
    pub(super) fn start_download(state: &mut PluginState, host: &mut dyn HostApi, bron: Bron) {
        state.wizard.bron = bron;
        Self::open_bgt(state, host, None);
    }

    /// Het venster is dicht; laat het gebied in de tekening aanwijzen. Daarna, of
    /// na Esc, gaat het weer open.
    pub(super) fn wijs_bgt_aan(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        hoe: InTekening,
        gebied: Option<Gebied>,
        keuzes: Keuzes,
    ) {
        state.wizard.bron.onthoud(keuzes);
        state.wizard.bgt_gebied = gebied.or(state.wizard.bgt_gebied);
        state.wizard.bgt_wacht = true;
        let _ = host.set_selection(&[]);
        let keuze = Arc::clone(&state.wizard.aangewezen);
        host.start_interactive(match hoe {
            InTekening::Rechthoek => Box::new(SelectieKiezer {
                vraag: "NLCS: klik een getekende rechthoek. Esc gaat terug naar de kaart"
                    .to_string(),
                klaar: Box::new(|h| Aangewezen::BgtPlek(Aanwijzing::Object(h[0]))),
                direct: true,
                gekozen: Vec::new(),
                keuze,
            }),
            InTekening::Venster => Box::new(VensterKiezer {
                eerste: None,
                keuze,
            }),
        });
    }

    pub(super) fn neem_gebied_over(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        aanwijzing: &Aanwijzing,
    ) {
        let per_meter = if Self::insert_units(state, host) == 4 {
            1000.0
        } else {
            1.0
        };
        let melding = match Self::gebied_uit(host, aanwijzing, per_meter) {
            Ok(gebied) => {
                state.wizard.bgt_gebied = Some(gebied);
                None
            }
            Err(melding) => Some(melding.to_string()),
        };
        let _ = host.set_selection(&[]);
        Self::open_bgt(state, host, melding);
    }

    fn gebied_uit(
        host: &dyn HostApi,
        aanwijzing: &Aanwijzing,
        per_meter: f64,
    ) -> Result<Gebied, &'static str> {
        let punten: Vec<[f64; 2]> = match aanwijzing {
            Aanwijzing::Hoeken(hoeken) => hoeken.iter().map(|[x, y, _]| [*x, *y]).collect(),
            Aanwijzing::Object(handle) => host
                .document()
                .get_entity(*handle)
                .and_then(|entity| talud::als_lijn(entity, 5.0 * per_meter).ok())
                .filter(|lijn| lijn.gesloten)
                .map(|lijn| lijn.punten.iter().map(|[x, y, _]| [*x, *y]).collect())
                .ok_or("Dit is geen rechthoek. Kies een gesloten polylijn.")?,
        };
        let gebied = Gebied::om(punten, per_meter).ok_or("Dit gebied is te klein.")?;
        if op_rd(gebied.midden()) {
            Ok(gebied)
        } else {
            Err("Deze plek ligt niet in Nederland. Staat de tekening op RD-coördinaten?")
        }
    }

    fn open_bgt(state: &mut PluginState, host: &mut dyn HostApi, melding: Option<String>) {
        state.wizard.stijl_wacht = None;
        state.wizard.bgt_wacht = false;
        *state.wizard.aangewezen.lock().unwrap() = None;
        let Some(sender) = host.plugin_request_sender() else {
            return Self::error(
                state,
                host,
                "NLCS: deze versie van Open CAD Studio kan geen kaart tonen.",
            );
        };
        let gebied = state.wizard.bgt_gebied.or_else(|| Self::gebied_van(host));
        let bron = state.wizard.bron;
        let gedeeld = Arc::new(Gedeeld {
            bron,
            let_op: (bron == Bron::Foto && !luchtfoto::map_voor(host).1)
                .then_some("Sla de tekening liever eerst op: dan komt de foto in een map ernaast."),
            sender: Some(sender),
            stop: AtomicBool::new(false),
            gebied: Mutex::new(gebied),
            wachtrij: Mutex::new(Wachtrij {
                luchtfoto: bron == Bron::Foto,
                ..Default::default()
            }),
            werk: Condvar::new(),
            aanvulling: Mutex::default(),
        });
        for _ in 0..TEGELTAKEN {
            let gedeeld = Arc::clone(&gedeeld);
            std::thread::spawn(move || gedeeld.haal_kaartbeelden());
        }
        host.start_interactive(Box::new(BgtDialoog {
            gedeeld,
            in_tekening: None,
            melding,
            keuze: Arc::clone(&state.wizard.aangewezen),
        }));
    }

    /// Staat er al iets in de tekening op RD-coördinaten, begin dan daar.
    fn gebied_van(host: &dyn HostApi) -> Option<Gebied> {
        let factor = if Self::current_drawing_units(host) == Some(4) {
            0.001
        } else {
            1.0
        };
        let kop = &host.document().header;
        let (min, max) = (kop.model_space_extents_min, kop.model_space_extents_max);
        if min.x > max.x || min.y > max.y {
            return None;
        }
        let midden = [
            (min.x + max.x) / 2.0 * factor,
            (min.y + max.y) / 2.0 * factor,
        ];
        op_rd(midden).then(|| Gebied::rond(midden, EERSTE_MAAT, EERSTE_MAAT))
    }

    /// Het gebied is gekozen: meteen ophalen, en daarna tekenen (`teken_bgt`).
    pub(super) fn download_bgt(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        gebied: Gebied,
        keuzes: Keuzes,
    ) {
        let bron = state.wizard.bron;
        bron.onthoud(keuzes);
        // Mislukt het, dan begint het venster weer bij dit gebied.
        state.wizard.bgt_gebied = Some(gebied);
        let Some(sender) = host.plugin_request_sender() else {
            return Self::error(state, host, "NLCS: downloaden kan hier niet.");
        };
        let stop = Arc::new(AtomicBool::new(false));
        let schaal_index = Self::ondergrond_schaal(state);
        let taak = Taak {
            sender,
            stop: Arc::clone(&stop),
            gebied,
            bron,
            keuzes,
            letter: tekst_stijl_voor(6, schaal_index, 0, false)
                .map_or(0.36, |stijl| stijl.height_units()),
            schaal_index,
            map: luchtfoto::map_voor(host).0,
            keuze: Arc::clone(&state.wizard.aangewezen),
        };
        host.start_interactive(Box::new(BgtWacht { bron, stop }));
        std::thread::spawn(move || taak.draai());
    }

    pub(super) fn teken_bgt(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opdracht: BgtOpdracht,
    ) {
        let BgtOpdracht {
            gebied,
            mut objecten,
            vlakken,
            schaal_index,
        } = opdracht;
        let stijl = stijl::Stijl::laad();
        // Wat onder een brug of in een tunnel ligt, komt onderop.
        objecten.sort_by_key(|o| o.hoogteligging);

        host.begin_undo_group("NLCS BGT downloaden");
        let units = Self::insert_units(state, host);
        let per_meter = if units == 4 { 1000.0 } else { 1.0 };
        let mut lagen = Lagen::nieuw(state);
        let symbolen = alle_symbolen();
        let mut blokken: HashMap<&'static str, _> = HashMap::new();
        let (mut vullingen, mut lijnen, mut inserts, mut teksten) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut zonder_symbool = 0;
        // Een symbool dat er wel hoort te zijn, maar niet te laden was.
        let mut mist_symbool = false;
        let mut app_van = None;
        let mut zonder_laag = 0;
        let straatlaag = stijl.namen.straat_hoogte.clone();
        let randen = wegranden(&objecten);
        let download = herkomst::Download::nu(Bron::Bgt, "", &gebied);
        for object in &objecten {
            let mut bronobject = Bronobject::nieuw(object.collectie, &object.nummer, &[]);
            let Topografie {
                collectie,
                soort,
                plus,
                materiaal,
                ..
            } = object;
            let vulkleur = kern::vulkleur(collectie, soort, plus);
            let plek = match materiaal {
                Some((soort, plus)) => kern::plek(collectie, soort, plus),
                None => kern::plek(collectie, soort, plus),
            };
            let plek = (plek.hoofdgroep, plek.object);
            match &object.vorm {
                Vorm::Vlakken(delen) => {
                    // De lijn volgt het materiaal, het vlak de functie. Zo heeft elke
                    // laag één kleur en staat alles op ByLayer.
                    let vlak = kern::vlakplek(collectie, soort, plus);
                    let vulkleur = vulkleur
                        .and_then(|_| kern::vlakkleur(vlak.hoofdgroep, vlak.object))
                        .filter(|_| vlakken);
                    if let Some(rgb) = vulkleur {
                        let vlak = (vlak.hoofdgroep, vlak.object);
                        if let Some(laag) = lagen.laag(state, host, vlak, "V", Some(rgb)) {
                            for ringen in delen {
                                let mut hatch = vulling(ringen, per_meter, &laag);
                                download.merk(&mut hatch.common, &bronobject);
                                vullingen.push(EntityType::Hatch(Box::new(hatch)));
                            }
                        }
                    }
                    let Some(laag) = lagen.laag(state, host, plek, "G", None) else {
                        zonder_laag += 1;
                        continue;
                    };
                    let voorkomen = materiaal.as_ref().map_or("", |(soort, _)| soort);
                    let herkomst = kantopsluiting::herkomst(
                        [collectie, soort, plus, voorkomen],
                        object.hoogteligging,
                    );
                    for ring in delen.iter().flatten() {
                        let mut lijn = LwPolyline::from_points(rand(ring, per_meter));
                        lijn.close();
                        lijn.common.layer = laag.clone();
                        lijn.common.extended_data.add_record(herkomst.clone());
                        download.merk(&mut lijn.common, &bronobject);
                        app_van = Some((lijnen.len(), herkomst.clone()));
                        lijnen.push(EntityType::LwPolyline(lijn));
                    }
                }
                Vorm::Lijnen(delen) => {
                    let Some(laag) = lagen.laag(state, host, plek, "G", None) else {
                        zonder_laag += 1;
                        continue;
                    };
                    for deel in delen {
                        let punten = deel
                            .iter()
                            .map(|[x, y]| Vector2::new(x * per_meter, y * per_meter))
                            .collect();
                        let mut lijn = LwPolyline::from_points(punten);
                        lijn.common.layer = laag.clone();
                        download.merk(&mut lijn.common, &bronobject);
                        lijnen.push(EntityType::LwPolyline(lijn));
                    }
                }
                Vorm::Punten(punten) => {
                    let naam = match *collectie {
                        "openbareruimtelabel" => Some((kern::STRAATNAAM, straatlaag.as_str())),
                        "pand_nummeraanduiding" => Some((kern::HUISNUMMER, "T18")),
                        _ => None,
                    };
                    let op_plek =
                        |[x, y]: [f64; 2]| Vector3::new(x * per_meter, y * per_meter, 0.0);
                    if let Some((nlcs, element)) = naam {
                        let Some(laag) = lagen.laag(state, host, ("OG", nlcs), element, None)
                        else {
                            zonder_laag += 1;
                            continue;
                        };
                        // De BGT draait linksom, net als de tekening.
                        let hoek = object.hoek.to_radians();
                        for punt in punten {
                            let mut tekst =
                                ondergrond::tekst(&object.tekst, op_plek(*punt), hoek, &laag);
                            bronobject.plek = vec![*punt];
                            download.merk(&mut tekst.common, &bronobject);
                            teksten.push(tekst);
                        }
                        continue;
                    }
                    let blok = kern::punt(collectie, soort, plus).and_then(|punt| {
                        let (blok, factor, _) = blokken
                            .entry(punt.symbool)
                            .or_insert_with(|| {
                                Self::ondergrondblok(
                                    host,
                                    punt.symbool,
                                    &symbolen,
                                    units,
                                    schaal_index,
                                )
                            })
                            .clone()?;
                        let plek = (punt.hoofdgroep, punt.object);
                        Some((blok, factor, lagen.laag(state, host, plek, "S", None)?))
                    });
                    let Some((blok, factor, laag)) = blok else {
                        zonder_symbool += 1;
                        mist_symbool |= kern::punt(collectie, soort, plus).is_some();
                        continue;
                    };
                    for punt in punten {
                        let mut insert =
                            Insert::new(blok.clone(), op_plek(*punt)).with_uniform_scale(factor);
                        insert.common.layer = laag.clone();
                        if kern::is_kolk(collectie, plus) {
                            insert.rotation = randen.richting(*punt).unwrap_or(0.0);
                        }
                        download.merk(&mut insert.common, &bronobject);
                        inserts.push(EntityType::Insert(insert));
                    }
                }
            }
        }

        let gevraagd = vullingen.len() + lijnen.len() + inserts.len() + teksten.len();
        dubbel::leg_plek_vast(&mut vullingen, per_meter);
        let achtergrond: Vec<Handle> = host
            .add_entities(vullingen)
            .into_iter()
            .filter(|handle| !handle.is_null())
            .collect();
        lijnen.append(&mut inserts);
        lijnen.extend(teksten.into_iter().map(EntityType::Text));
        dubbel::leg_plek_vast(&mut lijnen, per_meter);
        let rest = host.add_entities(lijnen);
        // `add_entities` meldt de applicatie van de XDATA niet aan in de tekening,
        // `write_record` wel. Eén keer is genoeg.
        if let Some((index, herkomst)) = app_van {
            if let Some(handle) = rest.get(index).filter(|h| !h.is_null()) {
                host.write_record(*handle, herkomst);
            }
        }
        let gelukt = achtergrond.len() + rest.iter().filter(|h| !h.is_null()).count();
        let naar_achter = if achtergrond.is_empty() {
            Ok(())
        } else {
            host.set_draw_order(&achtergrond, DrawOrderPlacement::Back)
                .and_then(|()| luchtfoto::naar_achter(host))
        };
        if let Err(e) = naar_achter {
            Self::error(
                state,
                host,
                &format!("NLCS BGT: de vlakken konden niet naar achteren: {e}."),
            );
        }
        Self::pas_opmaak_toe(
            state,
            host,
            &stijl,
            &stijl,
            vlakken.then_some(true),
            schaal_index,
        );
        let volledig = gelukt == gevraagd && zonder_laag == 0 && !mist_symbool;
        if Self::sluit_import(state, host, volledig).is_none() {
            return;
        }
        host.execute_command(&gebied.zoomopdracht(per_meter));

        Self::info(
            state,
            host,
            &format!(
                "NLCS BGT: {} objecten in de tekening gezet als bestaande ondergrond. Bron: \
                 BGT, Kadaster via PDOK.",
                objecten.len() - zonder_laag - zonder_symbool
            ),
        );
        if let Some(actueel) = actualiteit(&objecten) {
            Self::info(state, host, &format!("NLCS BGT: {actueel}."));
        }
        if zonder_symbool > 0 {
            Self::info(
                state,
                host,
                &format!(
                    "NLCS BGT: {zonder_symbool} punten zijn overgeslagen, omdat er geen \
                     NLCS-symbool voor is."
                ),
            );
        }
        if zonder_laag > 0 || gelukt < gevraagd {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS BGT: {} onderdelen konden niet worden getekend.",
                    zonder_laag + gevraagd - gelukt
                ),
            );
        }
    }

    /// Het blok voor een symbool, in de versie voor Bestaand als die er is, met de
    /// schaal die elk ander symbool ook krijgt.
    pub(super) fn ondergrondblok(
        host: &mut dyn HostApi,
        symbool: &str,
        symbolen: &[SymbolEntry],
        units: i16,
        schaal_index: usize,
    ) -> Option<(String, f64, Vec<AttributeEntity>)> {
        let (entry, factor, plan) = Self::ondergrondplan(symbool, symbolen, units, schaal_index)?;
        let blok = Self::zorg_voor_blok_in_groep(host, entry, plan.base, plan.entities)?;
        Some((blok, factor, plan.attributes))
    }

    /// Het symbool voor Bestaand en zijn schaal, nog zonder blok in de tekening.
    pub(super) fn ondergrondplan<'a>(
        symbool: &str,
        symbolen: &'a [SymbolEntry],
        units: i16,
        schaal_index: usize,
    ) -> Option<(&'a SymbolEntry, f64, DirectSymbolPlan)> {
        let entry = symbool_voor_status(versie::symboolnaam(symbool), "B", symbolen)?;
        let plan = Self::prepare_direct_symbol(&entry.path, 1.0)?;
        let bestand = acadrust::DwgReader::from_file(&entry.path)
            .ok()
            .and_then(|mut lezer| lezer.read().ok())
            .map_or(0, |doc| doc.header.insertion_units);
        let (factor, _) = Self::schaalfactor_bij(schaal_index, &entry.name, units, bestand);
        Some((entry, factor, plan))
    }
}

/// Een weg en een boom, op schaal 1:200.
#[cfg(test)]
pub(super) fn proefopdracht(vlakken: bool) -> BgtOpdracht {
    let deel = |collectie, soort: &str, vorm| Topografie {
        collectie,
        nummer: format!("G0001.{soort}"),
        soort: soort.to_string(),
        plus: String::new(),
        materiaal: None,
        hoogteligging: 0,
        hoek: 0.0,
        tekst: String::new(),
        gewijzigd: String::new(),
        vorm,
    };
    let [x, y] = [121_000.0, 487_000.0];
    let ring = vec![[x, y], [x + 20.0, y], [x + 20.0, y + 5.0], [x, y]];
    let schaal_index = SCHAAL_UI
        .iter()
        .position(|(_, noemer)| *noemer == Some("200"))
        .unwrap();
    BgtOpdracht {
        gebied: Gebied::rond([x, y], 100.0, 100.0),
        objecten: vec![
            deel("wegdeel", "voetpad", Vorm::Vlakken(vec![vec![ring]])),
            deel("vegetatieobject_punt", "boom", Vorm::Punten(vec![[x, y]])),
        ],
        vlakken,
        schaal_index,
    }
}

/// Bomen met een nummer, in een gebied van 100 bij 100 meter rond (121000, 487000).
#[cfg(test)]
pub(super) fn proefbomen(bomen: &[(&str, [f64; 2])]) -> BgtOpdracht {
    let mut opdracht = proefopdracht(false);
    let boom = opdracht.objecten.pop().unwrap();
    opdracht.objecten = bomen
        .iter()
        .map(|(nummer, punt)| Topografie {
            nummer: nummer.to_string(),
            vorm: Vorm::Punten(vec![*punt]),
            ..boom.clone()
        })
        .collect();
    opdracht
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wachtvenster_stopt_alleen_met_de_knop() {
        let stop = Arc::new(AtomicBool::new(false));
        let mut wacht = BgtWacht {
            bron: Bron::Ahn,
            stop: Arc::clone(&stop),
        };
        let venster = wacht.modal_dialog().unwrap();
        assert_eq!(venster.title, "AHN wordt gedownload");
        assert!(matches!(wacht.on_enter(), CommandStep::NeedPoint));
        let antwoord = wacht.on_dialog_response(DialogResponse::Cancelled);
        assert!(matches!(antwoord, CommandStep::Cancel));
        drop(wacht);
        assert!(stop.load(Ordering::Relaxed));
    }

    #[test]
    fn actualiteit_uit_de_registratie() {
        let object = |collectie: &'static str, dag: &str| {
            let feature = serde_json::json!({
                "properties": {"tijdstip_registratie": format!("{dag}T07:25:02Z")},
                "geometry": {"type": "Point", "coordinates": [1.0, 2.0]},
            });
            lees_topografie(collectie, &feature).unwrap()
        };
        let objecten = [
            object("wegdeel", "2021-01-21"),
            object("pand", "2026-12-22"),
            object("wegdeel", "2026-08-06"),
            object("put", "2016-05-05"),
        ];
        assert_eq!(
            actualiteit(&objecten).unwrap(),
            "laatst bijgewerkt in dit gebied op 22-12-2026, bij de wegen op 06-08-2026. De helft \
             van de objecten is na 2021 niet meer gewijzigd"
        );
        assert_eq!(actualiteit(&[]), None);
    }

    #[test]
    fn tijdstip_in_utc() {
        assert_eq!(tijdstip(0), "1970-01-01T00:00:00Z");
        assert_eq!(tijdstip(951_782_399), "2000-02-28T23:59:59Z");
        assert_eq!(tijdstip(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(tijdstip(1_798_459_200), "2026-12-28T12:00:00Z");
    }

    /// In een tekening in millimeters, en naar buiten afgerond.
    #[test]
    fn gebied_om_punten_uit_de_tekening() {
        let punten = [
            [121_000_000.0, 487_000_400.0],
            [120_900_000.0, 487_050_000.0],
        ];
        let gebied = Gebied::om(punten, 1000.0).unwrap();
        assert_eq!(gebied.min, [120_900.0, 487_000.0]);
        assert_eq!(gebied.max, [121_000.0, 487_050.0]);
        assert_eq!(Gebied::om([punten[0]], 1000.0), None);
        assert_eq!(Gebied::om([], 1.0), None);
        assert!(op_rd(gebied.midden()) && !op_rd([200.0, 300_000.0]));
    }

    /// De hoeken gaan via de kaart en komen op dezelfde meters terug.
    #[test]
    fn gebied_blijft_gelijk_op_de_kaart() {
        for midden in [[121_125.0, 487_125.0], [176_260.0, 317_742.0]] {
            let gebied = Gebied::rond(midden, 250.0, 400.0);
            assert_eq!(gebied.maat(), [250.0, 400.0]);
            let zoom = Gebied::rond([200.0, 200.0], 100.0, 100.0).zoomopdracht(1000.0);
            assert_eq!(zoom, "ZOOM W *135000,135000 *265000,265000");
            let terug = Gebied::uit_hoeken(&gebied.hoeken()).unwrap();
            for i in 0..2 {
                assert!((terug.min[i] - gebied.min[i]).abs() <= 1.0, "{terug:?}");
                assert!((terug.max[i] - gebied.max[i]).abs() <= 1.0, "{terug:?}");
            }
            assert_eq!(gebied.bezwaar(), None);
        }
        let groot = Gebied::rond([121_000.0, 487_000.0], 2_001.0, 2_000.0);
        assert!(groot.bezwaar().unwrap().contains("te groot"));
        assert!(groot.bezwaar().unwrap().contains("4,01 km²"));
        let uitleg = |zijde| Gebied::rond([121_000.0, 487_000.0], zijde, zijde).uitleg();
        assert!(matches!(uitleg(1_000.0), Uitleg::Gewoon(_)));
        assert!(matches!(uitleg(1_001.0), Uitleg::LetOp(_)));
        assert!(matches!(uitleg(2_000.0), Uitleg::LetOp(_)));
        // Een fout heeft een kader, en past met de aanloop van Downloaden op twee regels.
        let regels = |uitleg: Uitleg| {
            let items = uitleg.teken();
            let tekst = |item: &&SketchItem| matches!(item, SketchItem::Text { .. });
            let n = items.iter().filter(tekst).count();
            (n, items.len() - n)
        };
        assert_eq!(regels(groot.uitleg().na("Downloaden kan niet.")), (2, 2));
        assert_eq!(
            regels(Uitleg::Gewoon("Gebied: 1 x 1 meter.".into())),
            (1, 0)
        );
        assert!(Gebied::uit_hoeken(&[[5.0, 52.0]; 4]).is_none());
    }

    #[test]
    fn leest_een_antwoord_van_pdok() {
        let feature: Value = serde_json::from_str(
            r#"{"type":"Feature","properties":{"functie":null,"type":"niet-bgt",
                "plus_type":"lichtmast","relatieve_hoogteligging":-1,"hoek":12.5},
                "geometry":{"type":"Point","coordinates":[121000.5,487000.25]}}"#,
        )
        .unwrap();
        let mast = lees_topografie("paal", &feature).unwrap();
        assert_eq!(
            (mast.soort.as_str(), mast.plus.as_str()),
            ("niet-bgt", "lichtmast")
        );
        assert_eq!((mast.hoogteligging, mast.hoek), (-1, 12.5));
        assert_eq!(mast.vorm, Vorm::Punten(vec![[121_000.5, 487_000.25]]));

        let vlak: Value = serde_json::from_str(
            r#"{"type":"MultiPolygon","coordinates":
                [[[[0,0],[4,0],[4,4],[0,0]],[[1,1],[2,1],[2,2],[1,1]]]]}"#,
        )
        .unwrap();
        let Some(Vorm::Vlakken(delen)) = lees_vorm(&vlak) else {
            panic!()
        };
        let hatch = vulling(&delen[0], 1000.0, "L");
        assert_eq!(hatch.paths.len(), 2);
        assert!(hatch.is_solid && hatch.paths.iter().all(|pad| pad.is_polyline()));
    }

    #[test]
    fn leest_aanvullingen_en_plek() {
        let antwoord = serde_json::json!({"response": {"docs": [
            {"type": "adres", "weergavenaam": "Brink 3, 7411BR Deventer", "id": "adr-1"},
            {"type": "adres", "weergavenaam": "Brink 3, 7411BR Deventer", "id": "adr-2"},
            {"type": "weg", "weergavenaam": "Brink, Deventer", "id": "weg-1"},
        ]}});
        let namen = lees_aanvullingen(&antwoord);
        assert_eq!(namen.len(), 2);
        assert_eq!(namen[0].1, "adr-1");
        assert_eq!(namen[1].0, "Brink, Deventer");
        assert_eq!(lees_plek(&antwoord), None);
        let plek = serde_json::json!({"response": {"docs": [
            {"weergavenaam": "Brink, Deventer", "centroide_rd": "POINT(207790.936 474067.702)"},
        ]}});
        let goed = ("Brink, Deventer".to_string(), [207_790.936, 474_067.702]);
        assert_eq!(lees_plek(&plek), Some(goed));
    }

    #[test]
    fn zoekvraag_past_in_een_adres() {
        assert_eq!(
            in_adres("'t Zand 1, Één"),
            "%27t%20Zand%201%2C%20%C3%89%C3%A9n"
        );
    }
}
