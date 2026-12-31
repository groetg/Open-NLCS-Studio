//! Dwarsprofiel uit de situatie: leest wat een doorsnedelijn kruist en tekent
//! het profiel op schaal 1:50. De regels staan in gewone taal in
//! docs/dwarsdoorsnede.md.

use super::*;
use acadrust::entities::{
    AttachmentPoint, Circle, Dimension, DimensionLinear, Hatch, HatchPattern, LwVertex, MText,
};
use acadrust::types::{Transparency, Vector2};
use legenda::{band, kleur_uit, stenen, tegel_uit, verschuif};
use ocs_plugin_api::host::Document;
use tekening::{nlcs_patroon, randen, tekstbreedte, Tekening};

pub(super) const CMD_DWARSPROFIEL: &str = "NLCS_DWARSPROFIEL";
/// Een weg met banden en het pakket eronder.
pub(super) const ICOON_DWARSPROFIEL: &str = r##"<path d="M3.5 9H6V11L12 9.6L18 11V9H20.5"/><path stroke="#fefefe" stroke-width="1.2" d="M6 14L12 12.6L18 14M4.5 18H19.5"/>"##;

const TITEL_SYMBOOL: &str = "SAL-VERWIJZING_ONDERSCHRIFT_DOORSNEDE-SO";
const NOEMER: &str = "50";
const STEEN_DIKTE: f64 = 0.08;
/// Als de legenda geen dikte noemt.
const TEGEL_DIKTE: f64 = 0.05;
/// Zo ver onder de bovenkant begint de schuine kant.
const ZICHT: f64 = 0.10;
/// Bovenkant (schuine kant) van de 130/150: 2 cm smaller dan de voet.
const BAND_SCHUIN: f64 = 0.02;
const STRAATLAAG: f64 = 0.05;
const FUNDERING: f64 = 0.25;
/// Zandbed: gemiddeld minstens dit, en nergens dunner dan het minimum.
const ZANDBED: f64 = 0.50;
const ZANDBED_MIN: f64 = 0.45;
/// Stelspecie: dikte onder de band, en hoe hoog ze achter de band oploopt.
const SPECIE: f64 = 0.05;
const SPECIE_ACHTER: f64 = 0.09;
/// De arcering van de specie fijner, anders vallen er maar een paar punten in.
const SPECIE_FIJN: f64 = 0.5;
const LETTER: f64 = 0.125;
/// Hoever balk en N.A.P.-lijn links en rechts voorbij de weg doorlopen.
const RAND_LINKS: f64 = 0.60;
const RAND_RECHTS: f64 = 1.70;
/// Rioolsleuf: zand onder de buis, zand naast de buis, en het talud (2:1).
const SLEUF_ONDER: f64 = 0.10;
const SLEUF_NAAST: f64 = 0.20;
const SLEUF_TALUD: f64 = 2.0;
/// Nutstrace: hoogte en diepte van de bovenkant onder het maaiveld.
const NUTS_HOOG: f64 = 0.80;
const NUTS_DIEP: f64 = 0.20;
/// Zand onder een trottoir.
const ZAND_TROTTOIR: f64 = 0.30;
/// Een bob-maat verder dan dit van een put hoort er niet bij.
const BOB_VER: f64 = 5.0;
/// Een band is nooit breder dan dit; een strook wel.
const BAND_MAX: f64 = 0.30;
/// De balk ligt minstens zo hoog boven de N.A.P.-lijn.
const BALK_MINIMAAL: f64 = 1.70;
/// Tekenschaal 1:50; NLCS-arceringen op papiermaat (-SOD) gaan daarmee mee.
const SCHAAL_FACTOR: f64 = 0.05;

// Lagen volgens NLCS 5.2. Een eigen object voor de straatlaag bestaat niet.
const LAAG_STRAATLAAG: &str = "N-WE-GW-GROND_ZAND";
const LAAG_FUNDERING: &str = "N-WE-VH-FUNDERING_GRANULAAT_MENG";
const LAAG_ZANDBED: &str = "N-WE-GW-GROND_ZAND_CUNETZAND";
const LAAG_SPECIE: &str = "N-WE-VH-FUNDERING_STELSPECIE";
const LAAG_BETON: &str = "N-WE-VH-BEDRIJFSVLOERPLAAT_BETON-V";
const LAAG_SLEUF: &str = "N-WE-GW-SLEUF";
// De NLCS kent geen VWA; vuilwater heet daar DWA.
const LAAG_RIOOL: &str = "N-WE-RI-DWA";
/// Niet op ZZ: die mag niet als hoofdgroep (Formele Beschrijving §5.1.3f).
const LAAG_AANPIJLING: &str = "N-WE-VH-AANPIJLING";
const LAAG_AANPIJLING_RIOOL: &str = "N-WE-RI-AANPIJLING";

#[derive(Debug, Clone, Copy, PartialEq)]
enum Soort {
    As,
    KantVerharding,
    AchterkantBand,
}

/// Een lijn uit de situatie die de doorsnedelijn kruist.
#[derive(Debug)]
struct Punt {
    /// Afstand langs de doorsnedelijn, vanaf het begin (links).
    s: f64,
    soort: Soort,
    hoogte: Option<f64>,
    laag: String,
}

fn soort_van_laag(laag: &str) -> Option<Soort> {
    if laag.ends_with("AM-AS-G") {
        Some(Soort::As)
    } else if laag.ends_with("KANTOPSLUITING_VOORKANTBAND-G") {
        Some(Soort::KantVerharding)
    } else if (laag.contains("KANTOPSLUITING_TROTTOIRBAND")
        || laag.contains("KANTOPSLUITING_OPSLUITBAND"))
        && laag.ends_with("-G")
    {
        Some(Soort::AchterkantBand)
    } else {
        None
    }
}

/// Snijpunt van lijnstuk a-b met p-q, als afstand vanaf a.
fn snijpunt(a: Vector2, b: Vector2, p: Vector2, q: Vector2) -> Option<f64> {
    let (r, w) = ((b.x - a.x, b.y - a.y), (q.x - p.x, q.y - p.y));
    let noemer = r.0 * w.1 - r.1 * w.0;
    if noemer.abs() < 1e-12 {
        return None;
    }
    let d = (p.x - a.x, p.y - a.y);
    let t = (d.0 * w.1 - d.1 * w.0) / noemer;
    let u = (d.0 * r.1 - d.1 * r.0) / noemer;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then(|| t * r.0.hypot(r.1))
}

pub(crate) fn binnen(punten: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut in_vlak = false;
    for i in 0..punten.len() {
        let (a, b) = (punten[i], punten[(i + 1) % punten.len()]);
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
            in_vlak = !in_vlak;
        }
    }
    in_vlak
}

/// Verkanting in procenten, afgerond op een half procent.
fn verkanting(van: f64, naar: f64, breedte: f64) -> f64 {
    ((naar - van).abs() / breedte * 200.0).round() / 2.0
}

/// Hele meter boven N.A.P. voor de N.A.P.-lijn: altijd een halve tot
/// anderhalve meter boven het hoogste punt van de weg.
fn nap_niveau(hoogste: f64) -> f64 {
    (hoogste + 0.5).ceil()
}

/// Hoever een laag buiten de band uitsteekt: de laag stopt waar zijn onderkant
/// de lijn onder 45 graden kruist, die onder aan de buitenkant van de band begint.
///
/// `diepte`: onderkant laag onder de onderkant band, ter plaatse van de
/// voorkant band; `helling`: hoeveel de laag per meter naar buiten zakt;
/// `band`: breedte van de band.
fn uitsteek(diepte: f64, helling: f64, band: f64) -> f64 {
    (diepte + helling * band) / (1.0 - helling)
}

/// Gemiddelde dikte van een laag met een vlakke onderkant; `boven` loopt van
/// links naar rechts.
fn gemiddelde_dikte(boven: &[(f64, f64)], onder: f64) -> f64 {
    let opp: f64 = boven
        .windows(2)
        .map(|w| (w[1].0 - w[0].0) * ((w[0].1 + w[1].1) / 2.0 - onder))
        .sum();
    opp / (boven[boven.len() - 1].0 - boven[0].0)
}

/// Breekt alinea's af op woorden, zoals een tekstvak van deze breedte dat doet.
fn breek_af(alineas: &[String], breedte: f64) -> Vec<String> {
    let mut regels = Vec::new();
    for alinea in alineas {
        let mut regel = String::new();
        for woord in alinea.split(' ') {
            let langer = if regel.is_empty() {
                woord.to_string()
            } else {
                format!("{regel} {woord}")
            };
            if !regel.is_empty() && tekstbreedte(&langer, LETTER) > breedte {
                regels.push(std::mem::replace(&mut regel, woord.to_string()));
            } else {
                regel = langer;
            }
        }
        regels.push(regel);
    }
    regels
}

fn of_onbekend(kleur: Option<String>) -> String {
    kleur.unwrap_or_else(|| "kleur:\u{a0}###".into())
}

/// De eerste regel van een verharding, en de dikte in meters.
fn verharding(patroon: &str, legenda: &[String]) -> Option<(String, f64)> {
    let steen = stenen(patroon)?;
    if !steen.starts_with("btt") {
        let kleur = of_onbekend(kleur_uit(legenda, &steen));
        return Some((format!("{steen}, {kleur}"), STEEN_DIKTE));
    }
    let (dikte, kleur) =
        tegel_uit(legenda, &steen).unwrap_or(((TEGEL_DIKTE * 1000.0) as u32, None));
    Some((
        format!("{steen}x{dikte}, {}", of_onbekend(kleur)),
        f64::from(dikte) / 1000.0,
    ))
}

/// Riool ter plaatse van de doorsnede. De bob is de binnenonderkant van de buis.
#[derive(Debug, PartialEq)]
struct Riool {
    uit_as: f64,
    /// Buitenmaat.
    diameter: f64,
    wand: f64,
    bob: f64,
}

/// Bob op de plek van de doorsnede: rechte lijn tussen de putten aan weerszijden.
fn bob_bij_doorsnede(bob: [f64; 2], afstand: [f64; 2]) -> f64 {
    bob[0] + (bob[1] - bob[0]) * afstand[0] / (afstand[0] + afstand[1])
}

impl Riool {
    /// Leest de buis die de doorsnedelijn kruist. Diameter en materiaal staan in
    /// de laagnaam; de bob-maat die het dichtst bij een eind van de buis staat,
    /// hoort bij de put daar.
    fn lees(doc: &Document, a: Vector2, b: Vector2, as_s: f64) -> Result<Option<Self>, String> {
        let kruist = doc.model_space_entities().find_map(|e| {
            let EntityType::LwPolyline(l) = e else {
                return None;
            };
            let (_, rest) = l.common.layer.split_once("TRANSPORTLEIDING_")?;
            let (i, s) = l
                .vertices
                .windows(2)
                .enumerate()
                .find_map(|(i, v)| Some((i, snijpunt(a, b, v[0].location, v[1].location)?)))?;
            Some((l, rest.split('-').next()?.to_string(), i, s))
        });
        let Some((l, buis, i, s)) = kruist else {
            return Ok(None);
        };
        let (materiaal, mm) = buis
            .split_once('_')
            .ok_or("de laag van het riool noemt geen diameter.")?;
        let mm: f64 = mm
            .parse()
            .map_err(|_| format!("onbekende rioolbuis: {buis}."))?;
        if materiaal != "PVC" {
            return Err(format!(
                "het riool is van {materiaal}; alleen PVC kan nog getekend worden."
            ));
        }
        let afstand = |p: Vector2, q: Vector2| (p.x - q.x).hypot(p.y - q.y);
        let f = s / afstand(a, b);
        let kruising = Vector2::new(a.x + (b.x - a.x) * f, a.y + (b.y - a.y) * f);
        let langs = |punten: &[LwVertex]| -> f64 {
            punten
                .windows(2)
                .map(|v| afstand(v[0].location, v[1].location))
                .sum()
        };
        let voor = langs(&l.vertices[..=i]) + afstand(l.vertices[i].location, kruising);
        let na = afstand(kruising, l.vertices[i + 1].location) + langs(&l.vertices[i + 1..]);
        let bob = |put: Vector2| {
            let maten = doc.model_space_entities().filter_map(|e| match e {
                EntityType::Insert(i) if i.block_name.contains("SRI-BOB") => {
                    let hoogte = i
                        .attributes
                        .first()?
                        .get_value()
                        .replace(',', ".")
                        .parse::<f64>()
                        .ok()?;
                    Some((
                        afstand(put, Vector2::new(i.insert_point.x, i.insert_point.y)),
                        hoogte,
                    ))
                }
                _ => None,
            });
            let dichtste = maten
                .min_by(|p, q| p.0.total_cmp(&q.0))
                .filter(|m| m.0 < BOB_VER);
            dichtste
                .map(|m| m.1)
                .ok_or("bij een put van het riool staat geen bob-maat.")
        };
        let bobs = [
            bob(l.vertices[0].location)?,
            bob(l.vertices[l.vertices.len() - 1].location)?,
        ];
        let diameter = mm / 1000.0;
        // Wanddikte van PVC: SDR 34.
        Ok(Some(Riool {
            uit_as: s - as_s,
            diameter,
            wand: diameter / 34.0,
            bob: bob_bij_doorsnede(bobs, [voor, na]),
        }))
    }
    fn onderkant(&self) -> f64 {
        self.bob - self.wand
    }
}

/// Strook voor kabels en leidingen die de doorsnedelijn kruist: laag zonder
/// element, en van waar tot waar. De breedte is die van de brede polylijn.
fn lees_nuts(doc: &Document, a: Vector2, b: Vector2) -> Option<(String, f64, f64)> {
    doc.model_space_entities().find_map(|e| {
        let EntityType::LwPolyline(l) = e else {
            return None;
        };
        let laag = l
            .common
            .layer
            .strip_suffix("-G")
            .filter(|l| l.ends_with("KL-STROOK"))?;
        let s = l
            .vertices
            .windows(2)
            .find_map(|v| snijpunt(a, b, v[0].location, v[1].location))?;
        let breed = if l.constant_width > 0.0 {
            l.constant_width
        } else {
            l.vertices[0].start_width
        };
        Some((laag.to_string(), s - breed / 2.0, s + breed / 2.0))
    })
}

/// Doorsnede van de rioolsleuf tot hoogte `boven`: linksonder, rechtsonder,
/// rechtsboven, linksboven. `x` is het hart, `onder` de onderkant van de buis.
fn sleuf(x: f64, onder: f64, diameter: f64, boven: f64) -> [(f64, f64); 4] {
    let bodem = onder - SLEUF_ONDER;
    let b = diameter / 2.0 + SLEUF_NAAST;
    let t = b + (boven - bodem) / SLEUF_TALUD;
    [
        (x - b, bodem),
        (x + b, bodem),
        (x + t, boven),
        (x - t, boven),
    ]
}

fn nap_tekst(niveau: f64) -> String {
    if niveau == 0.0 {
        "N.A.P.".into()
    } else {
        format!("N.A.P. {niveau:+.2} m")
    }
}

/// Een opsluitband ligt gelijk met de verharding ernaast. Staat er bij de band of
/// bij zijn voorkant geen hoogtemaat, dan geldt die van de ander.
fn opsluitband_gelijk(punten: &mut [Punt]) {
    for i in 0..punten.len() {
        if !punten[i].laag.contains("OPSLUITBAND") {
            continue;
        }
        let ver = |j: usize| (punten[j].s - punten[i].s).abs();
        let naast = [i.wrapping_sub(1), i + 1]
            .into_iter()
            .filter(|j| *j < punten.len())
            .min_by(|p, q| ver(*p).total_cmp(&ver(*q)));
        let Some(j) = naast.filter(|j| ver(*j) < BAND_MAX) else {
            continue;
        };
        let samen = [punten[i].hoogte, punten[j].hoogte];
        punten[i].hoogte = samen[0].or(samen[1]);
        punten[j].hoogte = samen[1].or(samen[0]);
    }
}

/// Het midden van een tekst. Het beginpunt ligt bij een staande tekst aan de
/// rechterkant, en dus soms dichter bij een andere lijn.
fn tekstmidden(t: &acadrust::entities::Text) -> (f64, f64) {
    if let Some(p) = t.alignment_point.filter(|p| p.x != 0.0 || p.y != 0.0) {
        return (p.x, p.y);
    }
    let (u, v) = (tekstbreedte(&t.value, t.height) / 2.0, t.height / 2.0);
    let (sin, cos) = t.rotation.sin_cos();
    (
        t.insertion_point.x + u * cos - v * sin,
        t.insertion_point.y + u * sin + v * cos,
    )
}

fn lees_punten(doc: &Document, a: Vector2, b: Vector2) -> Vec<Punt> {
    let lengte = (b.x - a.x).hypot(b.y - a.y);
    let richting = ((b.x - a.x) / lengte, (b.y - a.y) / lengte);

    let mut punten: Vec<Punt> = Vec::new();
    for e in doc.model_space_entities() {
        let EntityType::LwPolyline(l) = e else {
            continue;
        };
        let Some(soort) = soort_van_laag(&l.common.layer) else {
            continue;
        };
        for v in l.vertices.windows(2) {
            if let Some(s) = snijpunt(a, b, v[0].location, v[1].location) {
                punten.push(Punt {
                    s,
                    soort,
                    hoogte: None,
                    laag: l.common.layer.clone(),
                });
            }
        }
    }
    punten.sort_by(|p, q| p.s.total_cmp(&q.s));

    // Elke hoogtemaat hoort bij de dichtstbijzijnde lijn; heeft een lijn er
    // meer, dan telt de maat die het dichtst bij de doorsnede staat.
    let mut beste = vec![f64::INFINITY; punten.len()];
    for e in doc.model_space_entities() {
        let EntityType::Text(t) = e else { continue };
        if !t.common.layer.contains("HOOGTELABEL-T") {
            continue;
        }
        let Ok(hoogte) = t.value.trim().replace(',', ".").parse::<f64>() else {
            continue;
        };
        let midden = tekstmidden(t);
        let d = (midden.0 - a.x, midden.1 - a.y);
        let s = d.0 * richting.0 + d.1 * richting.1;
        let dwars = (d.0 * richting.1 - d.1 * richting.0).abs();
        // Maten naast de lijn horen er niet bij, zoals die in een al getekende doorsnede.
        if !(0.0..=lengte).contains(&s) {
            continue;
        }
        let Some(i) = (0..punten.len())
            .min_by(|&i, &j| (punten[i].s - s).abs().total_cmp(&(punten[j].s - s).abs()))
        else {
            continue;
        };
        if dwars < beste[i] {
            beste[i] = dwars;
            punten[i].hoogte = Some(hoogte);
        }
    }
    punten
}

/// De arcering die in de situatie op dit punt ligt, met laag en patroon. Alleen
/// het patroon zegt welke steen het is; een vulling, op -V of op -A, dus niet.
/// Die komt er alleen uit als er verder niets ligt, voor een duidelijke melding.
fn verharding_op(doc: &Document, x: f64, y: f64) -> Option<&Hatch> {
    let mut vulling = None;
    for e in doc.model_space_entities() {
        let EntityType::Hatch(h) = e else {
            continue;
        };
        if !h.common.layer.ends_with("-A") && !(h.is_solid && h.common.layer.ends_with("-V")) {
            continue;
        }
        // Een gat telt weer als buiten.
        let om_het_punt = randen(h).iter().filter(|rand| binnen(rand, x, y)).count();
        if om_het_punt % 2 == 1 {
            if !h.is_solid {
                return Some(h);
            }
            vulling = vulling.or(Some(h.as_ref()));
        }
    }
    vulling
}

/// Omschrijving met aanwijslijn: een staande lijn vanaf `punt` omhoog, de tekst
/// als een tekstvak ernaast, en een streep onder de eerste regel. Het tekstvak
/// loopt hooguit tot `tot_x`; langere regels breken daarop af.
struct Aanwijzing {
    alineas: Vec<String>,
    punt: (f64, f64),
    tot_x: f64,
}

impl Aanwijzing {
    fn kant(&self) -> f64 {
        (self.tot_x - self.punt.0).signum()
    }
    fn begin(&self) -> f64 {
        self.punt.0 + self.kant() * 0.07
    }
    fn vak(&self) -> f64 {
        // Net iets ruimer dan de langste regel, anders breekt die zelf af.
        let langste = self
            .alineas
            .iter()
            .map(|r| tekstbreedte(r, LETTER))
            .fold(0.0, f64::max)
            + 0.05;
        langste.min((self.tot_x - self.begin()).abs())
    }
    fn regels(&self) -> Vec<String> {
        breek_af(&self.alineas, self.vak())
    }
}

/// Hoogtes boven de N.A.P.-lijn: bovenkant van de omschrijvingen van smalle
/// onderdelen (banden, goten), van die van vlakken, en de onderkant van de balk.
/// De vlakken staan altijd boven de smalle onderdelen, zodat teksten elkaar niet
/// raken; de balk schuift omhoog als dat nodig is.
///
/// Voor meer profielen in een tekening: geef het grootste aantal regels van
/// allemaal, dan worden ze even hoog.
fn tekst_hoogtes(regels_smal: usize, regels_vlak: usize) -> (f64, f64, f64) {
    let hoog = |n: usize| {
        if n == 0 {
            0.0
        } else {
            LETTER * (1.0 + (n - 1) as f64 * 5.0 / 3.0) + 0.12
        }
    };
    let smal = 0.25 + hoog(regels_smal) - 0.12;
    let vlak = smal + hoog(regels_vlak);
    let balk = ((vlak + 0.20) * 10.0).ceil() / 10.0;
    (smal, vlak, balk.max(BALK_MINIMAAL))
}

/// Wat er van de host nodig is om te tekenen.
struct Middelen {
    maatstijl: String,
    /// Per hoogte van de trottoirband (mm) het blok van de doorsnede.
    bandblokken: HashMap<u32, String>,
    /// Het onderschrift, met zijn invoegpunt op 0,0.
    titel: Option<Insert>,
}

impl Tekening {
    fn aanwijzing(&mut self, a: &Aanwijzing, boven: f64) {
        let (kant, begin, regels) = (a.kant(), a.begin(), a.regels());
        let x = a.punt.0;
        // De streep is zo breed als de langste van de eerste twee regels.
        let breed = regels
            .iter()
            .take(2)
            .map(|r| tekstbreedte(r, LETTER))
            .fold(0.0, f64::max);
        let streep = boven - 1.33 * LETTER;
        let lijn = format!("{LAAG_AANPIJLING}-GD");
        self.lijn(&lijn, &[a.punt, (x, boven + 0.07)]);
        self.lijn(
            &lijn,
            &[(x - kant * 0.14, streep), (begin + kant * breed, streep)],
        );
        let t = MText {
            value: a.alineas.join("\\P").replace('\u{a0}', "\\~"),
            insertion_point: Vector3::new(begin, boven, 0.0),
            height: LETTER,
            rectangle_width: a.vak(),
            style: self.tekststijl.clone(),
            attachment_point: if kant < 0.0 {
                AttachmentPoint::TopRight
            } else {
                AttachmentPoint::TopLeft
            },
            ..MText::default()
        };
        self.voeg_toe(
            EntityType::MText(Box::new(t)),
            &format!("{LAAG_AANPIJLING}-T25"),
        );
    }
    /// `tekst_x`: plek van de tekst als die niet tussen de pijlen past.
    fn maat(&mut self, stijl: &str, x1: f64, x2: f64, y: f64, lijn_y: f64, tekst_x: Option<f64>) {
        let mut d = DimensionLinear::new(Vector3::new(x1, y, 0.0), Vector3::new(x2, y, 0.0));
        d.definition_point = Vector3::new(x2, lijn_y, 0.0);
        d.base.definition_point = d.definition_point;
        d.base.text_middle_point =
            Vector3::new(tekst_x.unwrap_or((x1 + x2) / 2.0), lijn_y + 0.11, 0.0);
        d.base.text_user_positioned = true;
        d.base.style_name = stijl.to_string();
        self.voeg_toe(
            EntityType::Dimension(Box::new(Dimension::Linear(d))),
            "X-XX-AL-REFERENTIE-M",
        );
    }
}

/// De omtrek van het zand onder een trottoir. De opbouw van de rijbaan gaat voor
/// en loopt door; het zand van het trottoir stopt daartegen.
///
/// `weg` is de buitenkant van die opbouw, van boven naar beneden: twee punten van
/// de specie, de bovenhoek en de onderhoek van de fundering, en de bovenhoek van
/// het zandbed. `boven` is de onderkant van de straatlaag, `band` de buitenste
/// onderhoek van de opsluitband. `None`: de band past niet boven de fundering.
fn trottoirzand(
    weg: [(f64, f64); 5],
    boven: [(f64, f64); 2],
    band: (f64, f64),
    bodem: f64,
) -> Option<Vec<(f64, f64)>> {
    let [_, specie, _, f, z] = weg;
    let (xv, xa) = (boven[1].0, band.0);
    let richting = (z.0 - boven[0].0).signum();
    let voorbij = |a: f64, b: f64| (a - b) * richting > 0.0;
    let mut zand = vec![boven[0]];
    if voorbij(xa, z.0) {
        zand.extend(weg);
        zand.extend([(z.0, bodem), (xa, bodem)]);
    } else {
        // Smal trottoir: het zand ligt helemaal op de opbouw van de rijbaan.
        let op = if voorbij(xa, f.0) {
            zand.extend(&weg[..4]);
            f.1 + (z.1 - f.1) * (xa - f.0) / (z.0 - f.0)
        } else {
            zand.extend(&weg[..2]);
            specie.1
        };
        zand.push((xa, op));
        // Boven de fundering zelf moet de hele band passen.
        let hoogste = if voorbij(f.0, xv) { specie.1 } else { op };
        if !voorbij(xv, specie.0) || band.1 < hoogste {
            return None;
        }
    }
    zand.extend([band, (xv, band.1), boven[1]]);
    Some(zand)
}

/// Het profiel langs `a`-`b`, met de as op `as_x` en de N.A.P.-lijn op `nap_y`.
/// Ook: waar de gebruiker op moet letten.
fn teken(
    doc: &Document,
    [a, b]: [Vector2; 2],
    (as_x, nap_y): (f64, f64),
    tekststijl: &str,
    middelen: &Middelen,
) -> Result<(Tekening, Vec<String>), String> {
    let legenda = legenda::lees_legenda(doc, &legendastijl::huidig());
    let mut let_op = Vec::new();
    let mut punten = lees_punten(doc, a, b);
    let lengte = (b.x - a.x).hypot(b.y - a.y);
    let op_lijn = |s: f64| {
        (
            a.x + (b.x - a.x) * s / lengte,
            a.y + (b.y - a.y) * s / lengte,
        )
    };
    let as_s = punten
        .iter()
        .find(|p| p.soort == Soort::As)
        .ok_or("de lijn kruist geen as (laag ...-AM-AS-G).")?
        .s;
    opsluitband_gelijk(&mut punten);
    let punten = punten;
    if let Some(p) = punten.iter().find(|p| p.hoogte.is_none()) {
        return Err(format!(
            "bij {} op {:.2} m uit de as staat geen hoogtemaat.",
            p.laag,
            p.s - as_s
        ));
    }
    let hoogte = |p: &Punt| p.hoogte.unwrap_or_default();
    let niveau = nap_niveau(punten.iter().map(hoogte).fold(f64::NEG_INFINITY, f64::max));
    let x = |s: f64| as_x + s - as_s;
    let y = |h: f64| nap_y + h - niveau;

    let riool = Riool::lees(doc, a, b, as_s)?;
    let nuts = lees_nuts(doc, a, b);
    // Een band: voorkant en achterkant vlak naast elkaar. De rest zijn stroken.
    let is_band = |w: &[Punt]| {
        w[1].s - w[0].s < BAND_MAX
            && w[0].soort != w[1].soort
            && w.iter().all(|p| p.soort != Soort::As)
    };
    let stroken: Vec<_> = punten
        .windows(2)
        .filter(|w| !is_band(w))
        .map(|w| {
            let m = op_lijn((w[0].s + w[1].s) / 2.0);
            let v = verharding_op(doc, m.0, m.1).ok_or_else(|| {
                let [l, r] = [w[0].s - as_s, w[1].s - as_s];
                format!(
                    "tussen {l:.2} en {r:.2} m uit de as ligt geen arcering van een verharding."
                )
            })?;
            if v.is_solid {
                return Err(format!(
                    "op laag {} ligt alleen een vlakvulling. Teken er ook de arcering bij, want \
                     die zegt welke verharding het is.",
                    v.common.layer
                ));
            }
            let (tekst, dikte) = verharding(&v.pattern.name, &legenda).ok_or_else(|| {
                format!(
                    "de verharding {} kan nog niet in een profiel.",
                    v.pattern.name
                )
            })?;
            Ok((
                &w[0],
                &w[1],
                v.common.layer.clone(),
                v.pattern.clone(),
                v.pattern_scale,
                v.pattern_angle,
                tekst,
                dikte,
            ))
        })
        .collect::<Result<_, String>>()?;
    let banden: Vec<_> = punten
        .windows(2)
        .filter(|w| is_band(w))
        .map(|w| {
            if w[0].soort == Soort::AchterkantBand {
                (&w[0], &w[1], true)
            } else {
                (&w[1], &w[0], false)
            }
        })
        .collect();

    let mut t = Tekening {
        schaal: SCHAAL_FACTOR,
        tekststijl: tekststijl.to_string(),
        objecten: Vec::new(),
    };
    let (links, rechts) = (x(punten[0].s), x(punten.last().unwrap().s));
    // De rijbaan loopt van de band links tot en met de band rechts van de as.
    let i_as = punten
        .iter()
        .position(|p| p.soort == Soort::As)
        .unwrap_or_default();
    let is_achter = |p: &Punt| p.soort == Soort::AchterkantBand;
    let i_l = (0..i_as)
        .rev()
        .find(|i| is_achter(&punten[*i]))
        .ok_or("links van de as staat geen band.")?;
    let i_r = (i_as..punten.len())
        .find(|i| is_achter(&punten[*i]))
        .ok_or("rechts van de as staat geen band.")?;
    let (weg_l, weg_r) = (x(punten[i_l].s), x(punten[i_r].s));
    let buiten = |p: &Punt| p.s < punten[i_l].s || p.s > punten[i_r].s;
    let op_trottoir = |l: &Punt, r: &Punt| buiten(l) || buiten(r);
    let mut maten = HashMap::new();
    for p in punten.iter().filter(|p| is_achter(p)) {
        let object = LayerName::parse(&p.laag)
            .map(|l| l.object)
            .unwrap_or_default();
        let maat =
            band(&object).ok_or_else(|| format!("onbekende maat van de band op {}.", p.laag))?;
        maten.insert(p.laag.clone(), maat);
    }
    if stroken
        .iter()
        .any(|s| !op_trottoir(s.0, s.1) && s.7 != STEEN_DIKTE)
    {
        return Err("in de rijbaan liggen tegels; dat kan nog niet in een profiel.".to_string());
    }

    // Omschrijvingen. Dezelfde opbouw of band wordt maar een keer omschreven.
    let mm = |m: f64| (m * 1000.0).round();
    let mut gehad: Vec<String> = Vec::new();
    let mut vlakken: Vec<Aanwijzing> = Vec::new();
    for (l, r, _, _, _, _, stenen, dikte) in &stroken {
        if gehad.contains(stenen) {
            continue;
        }
        gehad.push(stenen.clone());
        // Vrij van de hoogtemaat aan de rechterkant en van de verkanting.
        let plek = r.s - 0.52;
        let h = hoogte(l) + (hoogte(r) - hoogte(l)) * (plek - l.s) / (r.s - l.s);
        let mut alineas = vec![
            stenen.clone(),
            format!("straatlaag zand, dik {}", mm(STRAATLAAG)),
        ];
        if op_trottoir(l, r) {
            alineas.push(format!("zand in zandbed, dik {}", mm(ZAND_TROTTOIR)));
        } else {
            alineas.push(format!("menggranulaat 0/31,5, dik {}", mm(FUNDERING)));
            alineas.push(format!("zand in zandbed, dik {}", mm(ZANDBED)));
        }
        let vorige = vlakken
            .last()
            .map_or(links - RAND_LINKS, |v| v.punt.0 + 0.24);
        vlakken.push(Aanwijzing {
            alineas,
            punt: (x(plek), y(h) - dikte / 2.0),
            tot_x: vorige,
        });
    }
    let mut smal: Vec<Aanwijzing> = Vec::new();
    // De as telt mee: die loopt door tot de balk.
    let mut lijnen: Vec<f64> = vlakken.iter().map(|v| v.punt.0).chain([as_x]).collect();
    lijnen.extend(
        banden
            .iter()
            .map(|(achter, voor, _)| (x(achter.s) + x(voor.s)) / 2.0),
    );
    for (achter, voor, is_links) in banden.iter().rev() {
        let band = maten[&achter.laag].kort.clone();
        if gehad.contains(&band) {
            continue;
        }
        gehad.push(band.clone());
        let hier = (x(achter.s) + x(voor.s)) / 2.0;
        // De tekst staat aan de buitenkant, tot de volgende staande lijn. Past
        // hij daar niet op twee regels, dan aan de kant met de meeste ruimte.
        let tot_l = lijnen
            .iter()
            .copied()
            .filter(|l| *l < hier - 0.01)
            .fold(links - RAND_LINKS, f64::max)
            + 0.10;
        let tot_r = lijnen
            .iter()
            .copied()
            .filter(|l| *l > hier + 0.01)
            .fold(rechts + RAND_RECHTS, f64::min)
            - 0.10;
        // De banden van de rijbaan staan op menggranulaat, in specie. Een band in
        // zand vermelden we niet apart.
        let in_wat = if op_trottoir(achter, voor) {
            ""
        } else {
            ", in\u{a0}specie"
        };
        let maak = |tot_x| Aanwijzing {
            alineas: vec![format!(
                "{band}, {}{in_wat}",
                of_onbekend(kleur_uit(&legenda, &band))
            )],
            punt: (hier, y(hoogte(achter)) - 0.05),
            tot_x,
        };
        let (eerst, anders) = if *is_links {
            (tot_l, tot_r)
        } else {
            (tot_r, tot_l)
        };
        let mut keus = maak(eerst);
        if keus.regels().len() > 2 && (anders - hier).abs() > (eerst - hier).abs() {
            keus = maak(anders);
        }
        smal.push(keus);
    }
    let meeste = |lijst: &[Aanwijzing]| lijst.iter().map(|a| a.regels().len()).max().unwrap_or(0);
    let (boven_smal, boven_vlak, balk) = tekst_hoogtes(meeste(&smal), meeste(&vlakken));
    let (balk1, balk2) = (nap_y + balk, nap_y + balk + 1.0);

    // Opbouw onder de verharding.
    let weg: Vec<(f64, f64)> = punten[i_l..=i_r]
        .iter()
        .filter(|p| p.soort != Soort::AchterkantBand)
        .map(|p| (x(p.s), y(hoogte(p))))
        .collect();
    let zak = |diepte: f64| weg.iter().map(|p| (p.0, p.1 - diepte)).collect::<Vec<_>>();
    let n = weg.len();
    // Per kant: buitenkant band, onderkant band, en hoe de weg daar wegzakt.
    let hoogte_band = |i: usize| maten[&punten[i].laag].hoogte;
    let kanten = [
        (
            weg_l,
            y(hoogte(&punten[i_l])) - hoogte_band(i_l),
            weg[0],
            weg[1],
            -1.0,
        ),
        (
            weg_r,
            y(hoogte(&punten[i_r])) - hoogte_band(i_r),
            weg[n - 1],
            weg[n - 2],
            1.0,
        ),
    ];
    // Het punt waar de onderkant van een laag aan een kant stopt.
    let hoekpunt = |kant: usize, diepte: f64| {
        let (buiten, onder_band, rand, naast, richting) = kanten[kant];
        let helling = (naast.1 - rand.1) / (naast.0 - rand.0).abs();
        let onderkant = rand.1 - diepte;
        let band = (buiten - rand.0).abs();
        let u = uitsteek(onder_band - onderkant, helling, band);
        (buiten + richting * u, onderkant - helling * (band + u))
    };
    let d_straat = STEEN_DIKTE + STRAATLAAG;
    let d_fund = d_straat + FUNDERING;

    let mut straat = zak(d_straat);
    straat.insert(0, (weg[0].0, weg[0].1 - STEEN_DIKTE));
    straat.push((weg[n - 1].0, weg[n - 1].1 - STEEN_DIKTE));

    // Fundering: tegen de onderkant van de straatlaag, en onder de banden door.
    let (fl, fr) = (hoekpunt(0, d_fund), hoekpunt(1, d_fund));
    // Onder en achter de band ligt de specie; de fundering sluit daarop aan.
    let specie = |kant: usize| {
        let (buiten, ob, rand, _, richting) = kanten[kant];
        let uit = |d: f64| buiten + richting * d;
        [
            (rand.0, ob - SPECIE),
            (uit(SPECIE + SPECIE_ACHTER), ob - SPECIE),
            (uit(SPECIE_ACHTER), ob),
        ]
    };
    let (sl, sr) = (specie(0), specie(1));
    let mut fundering = vec![(fl.0, kanten[0].1), sl[2], sl[1], sl[0]];
    fundering.extend(zak(d_straat));
    fundering.extend([sr[0], sr[1], sr[2], (fr.0, kanten[1].1), fr]);
    fundering.extend(zak(d_fund)[1..n - 1].iter().rev());
    fundering.push(fl);

    // Zandbed: de onderkant is vlak, de bovenkant ligt in het profiel van de
    // fundering. De onderkant zakt tot het zand overal minstens ZANDBED_MIN en
    // gemiddeld minstens ZANDBED dik is. Dieper is ook breder (45 graden),
    // vandaar de herhaling.
    let zandhoek = |kant: usize, onder: f64| {
        let (buiten, onder_band, rand, naast, richting) = kanten[kant];
        let helling = (naast.1 - rand.1) / (naast.0 - rand.0).abs();
        let u = onder_band - onder;
        (
            buiten + richting * u,
            rand.1 - d_fund - helling * ((buiten - rand.0).abs() + u),
        )
    };
    let zand_boven = |onder: f64| {
        let mut b = vec![zandhoek(0, onder)];
        b.extend(&zak(d_fund)[1..n - 1]);
        b.push(zandhoek(1, onder));
        b
    };
    let dunste =
        |b: &[(f64, f64)], onder: f64| b.iter().map(|p| p.1).fold(f64::INFINITY, f64::min) - onder;
    let mut onder = fl.1.min(fr.1) - ZANDBED_MIN;
    for _ in 0..100 {
        let b = zand_boven(onder);
        onder -= (ZANDBED_MIN - dunste(&b, onder))
            .max(ZANDBED - gemiddelde_dikte(&b, onder))
            .max(0.0);
    }
    let mut zandbed = zand_boven(onder);
    let (zl, zr) = (zandbed[0], zandbed[n - 1]);
    zandbed.extend([(zr.0, onder), (zl.0, onder)]);

    // Trottoir: tegels, straatlaag en zand tot aan de opbouw van de rijbaan. De
    // onderkant van het zand is vlak.
    let mut trottoirs = Vec::new();
    for (kant, i) in [(1, i_r), (0, i_l)] {
        // Van binnen (achterkant band rijbaan) naar buiten: voorkant en achterkant
        // van de opsluitband.
        let rij: Vec<&Punt> = if kant == 1 {
            punten[i..].iter().collect()
        } else {
            punten[..=i].iter().rev().collect()
        };
        let [binnen, voor, achter] = rij[..] else {
            if rij.len() > 1 {
                return Err(
                    "naast de rijbaan kan nu alleen een trottoir met een opsluitband.".to_string(),
                );
            }
            continue;
        };
        let Some(maat) = maten.get(&achter.laag) else {
            return Err("het trottoir heeft geen opsluitband aan de buitenkant.".to_string());
        };
        let ob = maat.hoogte;
        let dikte = stroken
            .iter()
            .find(|s| s.0.s == binnen.s.min(voor.s))
            .map_or(TEGEL_DIKTE, |s| s.7);
        let d = dikte + STRAATLAAG;
        let (xb, yb) = (x(binnen.s), y(hoogte(binnen)));
        let (xv, yv) = (x(voor.s), y(hoogte(voor)));
        let (xa, onder_ob) = (x(achter.s), y(hoogte(achter)) - ob);
        let bodem = (yb + yv) / 2.0 - d - ZAND_TROTTOIR;
        let (f, z, sp) = if kant == 1 {
            (fr, zr, sr)
        } else {
            (fl, zl, sl)
        };
        let op_band = kanten[kant].1;
        let weg = [(xb, op_band + SPECIE_ACHTER), sp[2], (f.0, op_band), f, z];
        let boven = [(xb, yb - d), (xv, yv - d)];
        let zand = trottoirzand(weg, boven, (xa, onder_ob), bodem).ok_or(
            "de opsluitband van het trottoir komt in de fundering van de rijbaan; dat kan nog niet.",
        )?;
        if yv < yb {
            let_op.push("het trottoir loopt af van de rijbaan af".to_string());
        }
        trottoirs.push((
            zand,
            [(xb, yb), (xv, yv)],
            (xa, onder_ob, y(hoogte(achter))),
            bodem,
            (achter.laag.clone(), dikte),
        ));
    }
    let mut diepste = trottoirs.iter().map(|t| t.3).fold(onder, f64::min);

    // Nutstrace, onder de andere arceringen door.
    // Buiten de verharding is er geen maaiveldhoogte om vanaf te meten.
    let onder_verharding = |(_, s1, s2): &(String, f64, f64)| {
        let hart = (s1 + s2) / 2.0;
        punten.windows(2).find(|w| w[0].s <= hart && hart <= w[1].s)
    };
    let strook = nuts.as_ref().and_then(|n| Some((n, onder_verharding(n)?)));
    if nuts.is_some() && strook.is_none() {
        let_op.push("het nutstrac\u{e9} ligt naast de verharding en is niet getekend".to_string());
    }
    if let Some(((laag, s1, s2), w)) = strook {
        // Een strook kent geen arcering, wel een vulkleur (252).
        let (gd, vulling, tekst) = (
            format!("{laag}-GD"),
            format!("{laag}-V"),
            format!("{laag}-T25"),
        );
        // Het maaiveld is de verharding boven het hart van de strook.
        let hart = (s1 + s2) / 2.0;
        let maaiveld =
            hoogte(&w[0]) + (hoogte(&w[1]) - hoogte(&w[0])) * (hart - w[0].s) / (w[1].s - w[0].s);
        let (x1, x2, boven) = (x(*s1), x(*s2), y(maaiveld) - NUTS_DIEP);
        let onder = boven - NUTS_HOOG;
        t.vlak(
            &vulling,
            HatchPattern::solid(),
            1.0,
            0.0,
            [x1, onder, x2, boven],
        );
        // Doorschijnend: de vulkleur is dezelfde als die van de arceringen.
        t.laatste(|c| c.transparency = Transparency::from_percent_points(50.0));
        t.lijn(
            &gd,
            &[
                (x1, onder),
                (x2, onder),
                (x2, boven),
                (x1, boven),
                (x1, onder),
            ],
        );
        let plek = onder.min(diepste) - 0.20;
        t.tekst(&tekst, "nutstrac\u{e9}", (x1 + x2) / 2.0, plek, true);
        diepste = diepste.min(plek);
    }

    // Trottoirzand en opsluitbanden.
    for (zand, [l, r], (xa, onder_ob, boven_ob), _, (band_laag, dikte)) in &trottoirs {
        let (gd, ad) = (format!("{LAAG_ZANDBED}-GD"), format!("{LAAG_ZANDBED}-AD"));
        t.vorm(
            &ad,
            nlcs_patroon("AGW-GROND_ZAND_CUNETZAND-SOD", SCHAAL_FACTOR)?,
            SCHAAL_FACTOR,
            0.0,
            &[zand],
        );
        let mut dicht = zand.clone();
        dicht.push(zand[0]);
        t.lijn(&gd, &dicht);
        t.lijn(
            "N-WE-VH-KANTVERHARDING-GD",
            &[*l, *r, (r.0, r.1 - dikte), (l.0, l.1 - dikte), *l],
        );
        let vlak = [r.0.min(*xa), *onder_ob, r.0.max(*xa), *boven_ob];
        t.vlak(LAAG_BETON, HatchPattern::solid(), 1.0, 0.0, vlak);
        let laag = &format!("{band_laag}D");
        let [x1, y1, x2, y2] = vlak;
        t.lijn(laag, &[(x1, y1), (x2, y1), (x2, y2), (x1, y2), (x1, y1)]);
    }

    for (laag, patroon, rand) in [
        (LAAG_ZANDBED, "AGW-GROND_ZAND_CUNETZAND-SOD", &zandbed),
        (LAAG_FUNDERING, "AVH-FUNDERING_GRAN-SOD", &fundering),
    ] {
        let (gd, ad) = (format!("{laag}-GD"), format!("{laag}-AD"));
        t.vorm(
            &ad,
            nlcs_patroon(patroon, SCHAAL_FACTOR)?,
            SCHAAL_FACTOR,
            0.0,
            &[rand],
        );
        let mut dicht = rand.clone();
        dicht.push(rand[0]);
        t.lijn(&gd, &dicht);
    }
    t.lijn(&format!("{LAAG_STRAATLAAG}-GD"), &straat);

    // De NLCS heeft geen eigen patroon voor specie; zandcement komt het dichtst
    // in de buurt en hoort bij dezelfde groep (AVH-FUNDERING).
    let (specie_gd, specie_ad) = (format!("{LAAG_SPECIE}-GD"), format!("{LAAG_SPECIE}-AD"));
    for (kant, sp) in [sl, sr].iter().enumerate() {
        let (buiten, ob, rand, ..) = kanten[kant];
        let begin = (rand.0, ob);
        let rand = [
            begin,
            sp[0],
            sp[1],
            (buiten, ob + SPECIE_ACHTER),
            (buiten, ob),
            begin,
        ];
        let patroon = nlcs_patroon(
            "AVH-FUNDERING_ZANDCEMENTSTA-SOD",
            SCHAAL_FACTOR * SPECIE_FIJN,
        )?;
        t.vorm(
            &specie_ad,
            patroon,
            SCHAAL_FACTOR * SPECIE_FIJN,
            0.0,
            &[&rand[..5]],
        );
        t.lijn(&specie_gd, &rand);
    }

    // Riool in een sleuf onder het zandbed.
    if let Some(riool) = &riool {
        let (hart, straal) = (as_x + riool.uit_as, riool.diameter / 2.0);
        let buis_onder = y(riool.onderkant());
        if buis_onder + riool.diameter >= onder {
            return Err(format!(
                "het riool (bob {:.2}) ligt in het zandbed van de weg; dat kan nog niet.",
                riool.bob
            ));
        }
        let rand = sleuf(hart, buis_onder, riool.diameter, onder);
        if rand[3].0 <= zl.0 || rand[2].0 >= zr.0 {
            return Err(
                "de sleuf van het riool komt naast het zandbed van de weg uit; dat kan nog niet."
                    .to_string(),
            );
        }
        diepste = diepste.min(rand[0].1);
        // Een sleuf kent geen arcering: het zand staat op de laag van het zand.
        let (gd, ad) = (format!("{LAAG_SLEUF}-GD"), format!("{LAAG_ZANDBED}-AD"));
        let midden = buis_onder + straal;
        let patroon = nlcs_patroon("AGW-GROND_ZAND_CUNETZAND-SOD", SCHAAL_FACTOR)?;
        let cirkel: Vec<_> = (0..72)
            .map(|i| (f64::from(i) * 5.0).to_radians())
            .map(|h| (hart + straal * h.cos(), midden + straal * h.sin()))
            .collect();
        t.vorm(&ad, patroon, SCHAAL_FACTOR, 0.0, &[&rand, &cirkel]);
        t.lijn(&gd, &[rand[3], rand[0], rand[1], rand[2]]);
        let laag = format!("{LAAG_RIOOL}-GD");
        let buis = Circle::from_center_radius(Vector3::new(hart, midden, 0.0), straal);
        t.voeg_toe(EntityType::Circle(buis), &laag);

        // Naam en bob op een streep ter hoogte van de binnenonderkant buis.
        let laag = format!("{LAAG_RIOOL}_BOB");
        let regels = [
            format!("VWA %%c{:.0}", riool.diameter * 1000.0),
            format!("{:.2}", riool.bob),
        ];
        let streep = y(riool.bob);
        // Aan de kant die van de as af ligt, anders loopt de as door de tekst.
        let kant = if riool.uit_as < 0.0 { -1.0 } else { 1.0 };
        let begin = if kant < 0.0 {
            rand[3].0 - 0.15
        } else {
            rand[2].0 + 0.15
        };
        let breed = regels
            .iter()
            .map(|r| tekstbreedte(r, LETTER))
            .fold(0.0, f64::max);
        t.lijn(
            &format!("{LAAG_AANPIJLING_RIOOL}-GD"),
            &[(hart, streep), (begin + kant * breed, streep)],
        );
        let t25 = MText {
            value: regels.join("\\P"),
            insertion_point: Vector3::new(begin, streep + 0.05, 0.0),
            height: LETTER,
            rectangle_width: breed + 0.05,
            style: tekststijl.to_string(),
            attachment_point: if kant < 0.0 {
                AttachmentPoint::BottomRight
            } else {
                AttachmentPoint::BottomLeft
            },
            ..MText::default()
        };
        t.voeg_toe(EntityType::MText(Box::new(t25)), &format!("{laag}-T25"));
    }

    // N.A.P.-lijn met tekst.
    t.lijn(
        "X-XX-AL-NAP-GD",
        &[(links - RAND_LINKS, nap_y), (rechts + RAND_RECHTS, nap_y)],
    );
    t.tekst(
        "X-XX-AL-VERWIJZING_DOORSNEDE-T25",
        &nap_tekst(niveau),
        links - RAND_LINKS,
        nap_y + 0.05,
        false,
    );

    // Verharding: boven- en onderkant doorlopend, zijkanten dicht.
    let mut omtrek = weg.clone();
    omtrek.extend(weg.iter().rev().map(|p| (p.0, p.1 - STEEN_DIKTE)));
    omtrek.push(weg[0]);
    t.lijn("N-WE-VH-KANTVERHARDING-GD", &omtrek);

    let maat_y = diepste - 0.60;
    // Omschrijvingen, tussen de N.A.P.-lijn en de balk.
    for (lijst, boven) in [(&smal, boven_smal), (&vlakken, boven_vlak)] {
        for a in lijst {
            t.aanwijzing(a, nap_y + boven);
        }
    }

    for (l, r, laag, patroon, schaal, hoek, ..) in stroken {
        let (x1, x2) = (x(l.s), x(r.s));
        let pct = verkanting(hoogte(l), hoogte(r), r.s - l.s);
        t.vlak(
            &format!("{laag}D"),
            patroon,
            schaal,
            hoek,
            [x1, balk1, x2, balk2],
        );
        let midden = (y(hoogte(l)) + y(hoogte(r))) / 2.0;
        t.tekst(
            "N-WE-VH-VERKANTING-T25",
            &format!("{pct}%").replace('.', ","),
            (x1 + x2) / 2.0,
            midden + 0.08,
            true,
        );
        t.maat(&middelen.maatstijl, x1, x2, diepste, maat_y, None);
    }
    for (achter, voor, is_links) in banden {
        let (xa, xv) = (x(achter.s), x(voor.s));
        let trottoirband = achter.laag.contains("TROTTOIRBAND");
        if trottoirband {
            let (boven, hoog) = (y(hoogte(achter)), maten[&achter.laag].hoogte);
            if let Some(blok) = middelen.bandblokken.get(&((hoog * 1000.0).round() as u32)) {
                let mut i = Insert::new(blok.clone(), Vector3::new(xa, boven, 0.0));
                if is_links {
                    i.set_x_scale(-1.0);
                }
                t.voeg_toe(
                    EntityType::Insert(i),
                    "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND-SD",
                );
            } else {
                // Geen symbool van deze maat: de vorm zelf.
                let top = if is_links {
                    xv - BAND_SCHUIN
                } else {
                    xv + BAND_SCHUIN
                };
                let onder = boven - hoog;
                let vorm = [
                    (xa, onder),
                    (xv, onder),
                    (xv, boven - ZICHT),
                    (top, boven),
                    (xa, boven),
                    (xa, onder),
                ];
                t.vorm(LAAG_BETON, HatchPattern::solid(), 1.0, 0.0, &[&vorm[..5]]);
                t.lijn(&format!("{}D", achter.laag), &vorm);
            }
        }
        let schuin = if is_links {
            xv - BAND_SCHUIN
        } else {
            xv + BAND_SCHUIN
        };
        t.vlak(
            LAAG_BETON,
            HatchPattern::solid(),
            1.0,
            0.0,
            [xa.min(xv), balk1, xa.max(xv), balk2],
        );
        if trottoirband {
            t.lijn(
                "X-XX-AL-PROFIELBALK-GD",
                &[(schuin, balk1), (schuin, balk2)],
            );
        }
        let naast = if is_links { xv + 0.50 } else { xv - 0.50 };
        t.maat(
            &middelen.maatstijl,
            xa.min(xv),
            xa.max(xv),
            diepste,
            maat_y - 0.40,
            Some(naast),
        );
    }

    // Hoogtematen: bij een band naar buiten toe, bij de as links ervan, en bij de
    // kant van een verharding aan de kant van de verharding.
    for (i, p) in punten.iter().enumerate() {
        if p.laag.contains("OPSLUITBAND") {
            continue;
        }
        let maat = format!("{:.2}", hoogte(p));
        let breed = tekstbreedte(&maat, LETTER);
        let naast_band = |j: usize| {
            punten
                .get(j)
                .is_some_and(|q| is_achter(q) && (q.s - p.s).abs() < BAND_MAX)
        };
        let links_uitlijnen = match p.soort {
            Soort::As => x(p.s) - 0.04 - breed,
            // Vanaf het midden van de band, vrij van de aanwijslijn.
            Soort::AchterkantBand if i == i_l => (x(p.s) + x(punten[i + 1].s)) / 2.0 - 0.04 - breed,
            Soort::AchterkantBand => (x(p.s) + x(punten[i - 1].s)) / 2.0 + 0.04,
            Soort::KantVerharding if naast_band(i + 1) => x(p.s) - 0.04 - breed,
            Soort::KantVerharding => x(p.s) + 0.04,
        };
        t.tekst(
            "X-XX-AL-HOOGTELABEL-T25",
            &maat,
            links_uitlijnen,
            y(hoogte(p)) + 0.05,
            false,
        );
    }

    // Profielbalk en as, na de vlakken zodat de lijnen zichtbaar blijven.
    t.lijn(
        "X-XX-AL-PROFIELBALK-GD",
        &[(links - RAND_LINKS, balk1), (rechts + RAND_RECHTS, balk1)],
    );
    t.lijn(
        "X-XX-AL-PROFIELBALK-GD",
        &[(links - RAND_LINKS, balk2), (rechts + RAND_RECHTS, balk2)],
    );
    for p in punten.iter().filter(|p| p.soort != Soort::As) {
        t.lijn(
            "X-XX-AL-PROFIELBALK-GD",
            &[(x(p.s), balk1), (x(p.s), balk2)],
        );
    }
    t.lijn("N-WE-AM-AS-GD", &[(as_x, diepste - 0.93), (as_x, balk2)]);

    if let Some(titel) = &middelen.titel {
        let mut i = titel.clone();
        verschuif(&mut i, links - RAND_LINKS, maat_y - 1.42);
        t.voeg_toe(EntityType::Insert(i), "X-XX-AL-VERWIJZING_DOORSNEDE-SD");
    }
    Ok((t, let_op))
}

/// Vrije ruimte tussen het klikpunt en het profiel, in meters.
const ONDER_KLIK: f64 = 1.0;

/// Het hoogste punt van de profielbalk, die altijd bovenaan staat.
fn bovenkant(t: &Tekening) -> f64 {
    t.objecten
        .iter()
        .filter_map(|e| match e {
            EntityType::LwPolyline(l) if l.common.layer.contains("PROFIELBALK") => Some(l),
            _ => None,
        })
        .flat_map(|l| l.vertices.iter().map(|v| v.location.y))
        .fold(f64::MIN, f64::max)
}

/// Verder van het eind van de doorsnedelijn hoort een symbool er niet bij.
const LETTER_BIJ: f64 = 5.0;

/// Begin en eind van de aangewezen lijn. Van een symbool (de letter A) telt de
/// doorsnedelijn waarvan een uiteinde er het dichtst bij ligt.
fn doorsnedelijn(e: &EntityType, lijnen: &[EntityType]) -> Option<[acadrust::types::Vector2; 2]> {
    match e {
        EntityType::LwPolyline(l) => {
            let [eerste, .., laatste] = l.vertices.as_slice() else {
                return None;
            };
            Some([eerste.location, laatste.location])
        }
        EntityType::Line(l) => {
            Some([l.start, l.end].map(|p| acadrust::types::Vector2::new(p.x, p.y)))
        }
        EntityType::Insert(i) => {
            let afstand = |ab: &[acadrust::types::Vector2; 2]| {
                ab.iter()
                    .map(|p| (p.x - i.insert_point.x).hypot(p.y - i.insert_point.y))
                    .fold(f64::INFINITY, f64::min)
            };
            lijnen
                .iter()
                .filter_map(|e| doorsnedelijn(e, &[]))
                .filter(|ab| afstand(ab) <= LETTER_BIJ)
                .min_by(|a, b| afstand(a).total_cmp(&afstand(b)))
        }
        _ => None,
    }
}

/// Laat eerst de doorsnedelijn aanwijzen en dan de plek van het profiel.
struct ProfielCommando {
    lijn: Option<Handle>,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for ProfielCommando {
    fn prompt(&self) -> String {
        match self.lijn {
            None => {
                "NLCS dwarsprofiel: klik op de doorsnedelijn, of op de letter aan het eind ervan"
            }
            Some(_) => {
                "NLCS dwarsprofiel: klik op een lege plek; het profiel komt daar recht onder"
            }
        }
        .to_string()
    }

    fn needs_object_pick(&self) -> bool {
        self.lijn.is_none()
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        self.lijn = (!handle.is_null()).then_some(handle);
        CommandStep::NeedPoint
    }

    fn on_object_pick_ref(&mut self, pick: ocs_plugin_api::host::ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }

    fn on_point(&mut self, plek: [f64; 3]) -> CommandStep {
        let Some(lijn) = self.lijn else {
            return CommandStep::NeedPoint;
        };
        *self.keuze.lock().unwrap() = Some(Aangewezen::Dwarsprofiel(lijn, plek));
        CommandStep::Done
    }
}

impl NlcsOpentoolPlugin {
    pub(super) fn start_dwarsprofiel(state: &PluginState, host: &mut dyn HostApi) {
        *state.wizard.aangewezen.lock().unwrap() = None;
        host.start_interactive(Box::new(ProfielCommando {
            lijn: None,
            keuze: Arc::clone(&state.wizard.aangewezen),
        }));
    }

    pub(super) fn maak_dwarsprofiel(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        lijn: Handle,
        plek: [f64; 3],
    ) {
        host.begin_undo_group("NLCS dwarsprofiel");
        let uitkomst = Self::probeer_dwarsprofiel(state, host, lijn, plek);
        host.end_undo_group();
        match uitkomst {
            Ok(let_op) => {
                let mut melding = "NLCS dwarsprofiel: getekend op schaal 1:50.".to_string();
                for punt in let_op {
                    melding.push_str(&format!(" Let op: {punt}."));
                }
                Self::info(
                    state,
                    host,
                    &format!("{melding} Dit is experimenteel: controleer de uitkomst."),
                );
            }
            Err(fout) => Self::error(state, host, &format!("NLCS dwarsprofiel: {fout}")),
        }
    }

    fn probeer_dwarsprofiel(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        lijn: Handle,
        plek: [f64; 3],
    ) -> Result<Vec<String>, String> {
        let units = Self::insert_units(state, host);
        if units == 4 {
            return Err("dit werkt nu alleen in een tekening in meters.".to_string());
        }
        let gekozen = host.entities_batch(&[lijn])?.into_iter().next().flatten();
        let lijnen: Vec<EntityType> = host
            .document()
            .entities()
            .filter(|e| matches!(e, EntityType::LwPolyline(_) | EntityType::Line(_)))
            .filter(|e| e.common().layer.contains("VERWIJZING_DOORSNEDE"))
            .cloned()
            .collect();
        let ab = gekozen
            .as_ref()
            .and_then(|e| doorsnedelijn(e, &lijnen))
            .ok_or("klik op de doorsnedelijn, of op de letter aan het eind ervan.")?;

        let schaal_index = SCHAAL_UI
            .iter()
            .position(|(_, n)| *n == Some(NOEMER))
            .unwrap_or(1);
        let hoogte = TEKST_HOOGTE_OPTIES
            .iter()
            .position(|o| o.code == "T25")
            .unwrap_or(0);
        let tekststijl = tekst_stijl_voor(units, schaal_index, hoogte, false)
            .ok_or("de tekststijl voor 1:50 ontbreekt.")?;
        let maatstijl = maatvoering_stijlen(units, schaal_index, false, false, 2, 2)
            .into_iter()
            .next()
            .ok_or("de maatstijl voor 1:50 ontbreekt.")?;

        // Eerst rekenen, dan pas iets in de tekening zetten.
        let mut middelen = Middelen {
            maatstijl: maatstijl.name.clone(),
            bandblokken: HashMap::new(),
            titel: None,
        };
        let (proef, _) = teken(
            host.document(),
            ab,
            (plek[0], 0.0),
            &tekststijl.name,
            &middelen,
        )?;
        // Onder het klikpunt en niet erop: een klik te veel pakte anders de
        // N.A.P.-lijn op en verschoof die.
        let nap_y = plek[1] - ONDER_KLIK - bovenkant(&proef);

        Self::tekststijl_erbij(host, &tekststijl)?;
        Self::maatstijl_erbij(host, &maatstijl)?;
        let symbolen = alle_symbolen();
        for p in lees_punten(host.document(), ab[0], ab[1]) {
            let object = LayerName::parse(&p.laag)
                .map(|l| l.object)
                .unwrap_or_default();
            let Some(maat) = object
                .contains("TROTTOIRBAND")
                .then(|| band(&object))
                .flatten()
            else {
                continue;
            };
            let naam = maat
                .kort
                .trim_start_matches("tb ")
                .replace('/', " ")
                .replace('x', "X");
            let naam = format!("SVH-KANTOPSLUITING_TROTTOIRBAND_{naam}-D");
            if let Some((blok, _)) = Self::symboolblok(host, &symbolen, &naam) {
                middelen
                    .bandblokken
                    .insert((maat.hoogte * 1000.0).round() as u32, blok);
            }
        }
        middelen.titel = Self::onderschrift(host, &symbolen, ab[0]);
        let (tekening, let_op) = teken(
            host.document(),
            ab,
            (plek[0], nap_y),
            &tekststijl.name,
            &middelen,
        )?;
        Self::plaats_tekening(state, host, tekening)?;
        Ok(let_op)
    }

    /// Het blok van een NLCS-symbool, met zijn attributen.
    fn symboolblok(
        host: &mut dyn HostApi,
        symbolen: &[SymbolEntry],
        naam: &str,
    ) -> Option<(String, Vec<AttributeEntity>)> {
        let entry = symbolen
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case(naam))?;
        let plan = Self::prepare_direct_symbol(&entry.path, 1.0)?;
        Some((
            Self::zorg_voor_blok_in_groep(host, entry, plan.base, plan.entities)?,
            plan.attributes,
        ))
    }

    /// Het onderschrift met de letter die bij het begin van de lijn staat. Het
    /// bladnummer komt van een onderschrift dat er al is.
    fn onderschrift(
        host: &mut dyn HostApi,
        symbolen: &[SymbolEntry],
        begin: Vector2,
    ) -> Option<Insert> {
        let (letter, blad) = {
            let verwijzingen = || {
                host.document()
                    .model_space_entities()
                    .filter_map(|e| match e {
                        EntityType::Insert(i)
                            if i.common.layer.contains("VERWIJZING_DOORSNEDE") =>
                        {
                            Some(i)
                        }
                        _ => None,
                    })
            };
            let afstand =
                |i: &Insert| (i.insert_point.x - begin.x).hypot(i.insert_point.y - begin.y);
            let letter = verwijzingen()
                .filter(|i| i.attributes.len() == 1 && afstand(i) < 5.0)
                .min_by(|p, q| afstand(p).total_cmp(&afstand(q)))
                .map(|i| i.attributes[0].get_value().to_string());
            let blad = verwijzingen()
                .flat_map(|i| &i.attributes)
                .find(|a| a.tag == "BLADNUMMER")
                .map(|a| a.get_value().to_string());
            (letter, blad)
        };
        let (blok, attributen) = Self::symboolblok(host, symbolen, TITEL_SYMBOOL)?;
        let mut insert = Insert::new(blok, Vector3::ZERO).with_uniform_scale(SCHAAL_FACTOR);
        for mut a in attributen {
            let waarde = match a.tag.as_str() {
                "DOORSNEDE" => letter.clone(),
                "SCHAAL" => Some(NOEMER.to_string()),
                "BLADNUMMER" => blad.clone(),
                _ => None,
            };
            a.set_value(waarde.unwrap_or_default());
            a.insertion_point = a.insertion_point * SCHAAL_FACTOR;
            a.alignment_point = a.alignment_point * SCHAAL_FACTOR;
            a.height *= SCHAAL_FACTOR;
            insert.attributes.push(a);
        }
        Some(insert)
    }

    /// Maakt een maatstijl en zet daarna de vorige stijl van de gebruiker terug.
    fn maatstijl_erbij(host: &mut dyn HostApi, stijl: &MaatvoeringStijl) -> Result<(), String> {
        let vorige = host.document().header.current_dimstyle_name.clone();
        Self::ensure_nlcs_maatvoering_stijl(stijl, host)?;
        if vorige.is_empty() || vorige == stijl.name {
            return Ok(());
        }
        Self::wis_maatafwijkingen(&stijl.name, host);
        let terug = TableOperation::StyleSetCurrent {
            kind: TableStyleKind::Dim,
            name: vorige.clone(),
        };
        if host.table_operation(terug).is_ok() {
            let _ = host.run_command(CommandRequest::RunQuiet {
                line: format!("CDIMSTY {vorige}"),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verkanting_rondt_af_op_half_procent() {
        assert_eq!(verkanting(-1.00, -1.06, 2.5), 2.5);
        assert_eq!(verkanting(0.0, 0.03, 3.0), 1.0);
    }

    #[test]
    fn lagen_stoppen_op_de_lijn_onder_45_graden() {
        // Vlakke weg: precies zo ver als de laag onder de band zit.
        assert_eq!(uitsteek(0.23, 0.0, 0.15), 0.23);
        // Met verkanting ligt het eindpunt ook op die lijn.
        let u = uitsteek(0.23, 0.024, 0.15);
        assert!((u - (0.23 + 0.024 * (0.15 + u))).abs() < 1e-12);
    }

    #[test]
    fn opbouw_van_de_rijbaan_gaat_voor_het_trottoir() {
        let weg = [
            (0.0, -0.16),
            (0.09, -0.25),
            (0.3, -0.25),
            (0.3, -0.5),
            (0.9, -0.52),
        ];
        let zand = |breed: f64, ob: f64| {
            trottoirzand(weg, [(0.0, -0.1), (breed - 0.1, -0.1)], (breed, ob), -0.4)
        };
        // Breed: langs de hele opbouw, en daarnaast tot de eigen bodem.
        let breed = zand(1.9, -0.2).unwrap();
        assert_eq!(&breed[1..6], &weg);
        assert_eq!(breed[7], (1.9, -0.4));
        // Smal: het zand stopt op het zandbed van de rijbaan.
        let smal = zand(0.6, -0.2).unwrap();
        assert!(
            (smal[5].1 - -0.51).abs() < 1e-9 && smal[5].0 == 0.6,
            "{smal:?}"
        );
        assert!(smal.iter().all(|p| p.0 <= 0.6));
        // Heel smal: op de fundering, zolang de band daar boven past.
        assert_eq!(zand(0.25, -0.2).unwrap()[3], (0.25, -0.25));
        assert!(zand(0.25, -0.3).is_none());
        // Links van de weg is alles gespiegeld.
        let spiegel = |p: (f64, f64)| (-p.0, p.1);
        let links = trottoirzand(
            weg.map(spiegel),
            [(0.0, -0.1), (-0.5, -0.1)],
            (-0.6, -0.2),
            -0.4,
        );
        assert_eq!(
            links.unwrap(),
            smal.into_iter().map(spiegel).collect::<Vec<_>>()
        );
    }

    #[test]
    fn doorsnedelijn_via_de_lijn_of_de_letter() {
        let punt = acadrust::types::Vector2::new;
        let lijn = |a, b| EntityType::LwPolyline(LwPolyline::from_points(vec![a, b]));
        let ab = lijn(punt(0.0, 0.0), punt(10.0, 0.0));
        let lijnen = [lijn(punt(0.0, 30.0), punt(10.0, 30.0)), ab.clone()];
        let verwacht = Some([punt(0.0, 0.0), punt(10.0, 0.0)]);
        assert_eq!(doorsnedelijn(&ab, &lijnen), verwacht);
        let letter = |x, y| EntityType::Insert(Insert::new("A", Vector3::new(x, y, 0.0)));
        assert_eq!(doorsnedelijn(&letter(10.5, 0.5), &lijnen), verwacht);
        assert_eq!(doorsnedelijn(&letter(5.0, 15.0), &lijnen), None);
        assert_eq!(
            doorsnedelijn(&EntityType::Text(Default::default()), &lijnen),
            None
        );
    }

    #[test]
    fn midden_van_een_staande_tekst_ligt_links_van_het_beginpunt() {
        let t = acadrust::entities::Text {
            value: "-1.00".into(),
            insertion_point: Vector3::new(10.0, 5.0, 0.0),
            height: 0.5,
            rotation: std::f64::consts::FRAC_PI_2,
            ..Default::default()
        };
        let (x, y) = tekstmidden(&t);
        assert!((x - 9.75).abs() < 1e-9 && y > 5.5 && y < 6.2, "{x} {y}");
    }

    #[test]
    fn opsluitband_en_voorkant_delen_hun_hoogte() {
        let punt = |s, laag: &str, hoogte| Punt {
            s,
            soort: Soort::AchterkantBand,
            hoogte,
            laag: laag.into(),
        };
        let ob = "N-WE-VH-KANTOPSLUITING_OPSLUITBAND_100X200-G";
        let tb = "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-G";
        let voor = "N-WE-VH-KANTOPSLUITING_VOORKANTBAND-G";
        for (h_voor, h_ob) in [(Some(1.0), None), (None, Some(1.0))] {
            let mut p = [
                punt(0.0, tb, None),
                punt(0.6, voor, h_voor),
                punt(0.7, ob, h_ob),
            ];
            opsluitband_gelijk(&mut p);
            assert_eq!(p.map(|p| p.hoogte), [None, Some(1.0), Some(1.0)]);
        }
    }

    #[test]
    fn zandbed_dikte_is_gemiddeld_over_de_breedte() {
        assert_eq!(
            gemiddelde_dikte(&[(0.0, 1.0), (2.0, 2.0), (4.0, 1.0)], 0.0),
            1.5
        );
    }

    #[test]
    fn een_vulling_verbergt_de_arcering_niet() {
        use acadrust::entities::{BoundaryEdge, BoundaryPath, PolylineEdge};
        let vlak = |laag: &str, solid: bool| {
            let mut h = match solid {
                true => Hatch::solid(),
                false => Hatch::with_pattern(HatchPattern::new("AVH-BSS_KEIFORMAAT_KEPER")),
            };
            h.common.layer = laag.into();
            let hoeken = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
            let punten = hoeken.map(|(x, y)| Vector2::new(x, y)).to_vec();
            let mut pad = BoundaryPath::external();
            pad.add_edge(BoundaryEdge::Polyline(PolylineEdge::new(punten, true)));
            h.add_path(pad);
            EntityType::Hatch(Box::new(h))
        };
        let (a, v) = (
            "N-WE-VH-OPENVERHARDING_BETONSTRAATSTEEN-A",
            "N-WE-VH-OPENVERHARDING_BETONSTRAATSTEEN-V",
        );
        let mut doc = Document::new();
        doc.add_entity(vlak(v, true)).unwrap();
        assert!(verharding_op(&doc, 2.0, 2.0).unwrap().is_solid);
        doc.add_entity(vlak(a, true)).unwrap();
        doc.add_entity(vlak(a, false)).unwrap();
        assert!(!verharding_op(&doc, 2.0, 2.0).unwrap().is_solid);
        assert!(verharding_op(&doc, 5.0, 2.0).is_none());
    }

    #[test]
    fn verharding_met_kleur_en_dikte_uit_de_legenda() {
        let legenda =
            ["bss, kf, kv, kleur: rood", "btt 300x300x60, kleur: grijs"].map(String::from);
        let tegel = "AVH-TEGEL_300X300_HALFST";
        assert_eq!(
            verharding("AVH-BSS_KEIFORMAAT_KEPER", &legenda).unwrap(),
            ("bss, kf, kv, rood".into(), 0.08)
        );
        assert_eq!(
            verharding(tegel, &legenda).unwrap(),
            ("btt 300x300x60, grijs".into(), 0.06)
        );
        assert_eq!(
            verharding(tegel, &[]).unwrap(),
            ("btt 300x300x50, kleur:\u{a0}###".into(), 0.05)
        );
        assert!(verharding("SOLID", &legenda).is_none());
    }

    #[test]
    fn tekst_breekt_af_op_de_breedte_van_het_vak() {
        let tekst = ["tb 130/150x250, in specie".to_string(), "zand".to_string()];
        assert_eq!(breek_af(&tekst, 5.0), tekst);
        assert_eq!(
            breek_af(&tekst, 1.25),
            ["tb 130/150x250,", "in specie", "zand"]
        );
        // Een woord dat niet past, blijft heel.
        assert_eq!(breek_af(&tekst[1..], 0.1), ["zand"]);
    }

    #[test]
    fn vlakken_staan_boven_banden_en_de_balk_wijkt() {
        let (smal, vlak, balk) = tekst_hoogtes(2, 4);
        // De onderste regel van een vlak begint boven de bovenste van een band.
        assert!(vlak - LETTER * 6.0 > smal);
        assert_eq!(balk, BALK_MINIMAAL);
        let (_, vlak, balk) = tekst_hoogtes(3, 6);
        assert!(balk > BALK_MINIMAAL && balk > vlak + 0.07);
    }

    #[test]
    fn bob_wordt_geinterpoleerd_tussen_de_putten() {
        // Voorbeeld van Guido: 15 m en 45 m van de doorsnede.
        assert!((bob_bij_doorsnede([-2.50, -2.85], [15.0, 45.0]) + 2.5875).abs() < 1e-9);
        assert_eq!(bob_bij_doorsnede([-2.0, -3.0], [0.0, 10.0]), -2.0);
    }

    #[test]
    fn sleuf_heeft_zand_onder_en_naast_de_buis_en_talud_2_op_1() {
        let [lo, ro, rb, _] = sleuf(0.0, -2.0, 0.25, -1.1);
        assert!((lo.1 + 2.1).abs() < 1e-9 && (ro.0 - 0.325).abs() < 1e-9);
        assert!(((rb.1 - ro.1) / (rb.0 - ro.0) - 2.0).abs() < 1e-9);
    }

    /// Elke laag met een arcering hoort bij een object dat die in de NLCS heeft.
    #[test]
    fn alleen_objecten_met_een_arcering_in_de_nlcs() {
        let heeft = |laag: &str| {
            let laag = LayerName::parse(&format!("{laag}-AD")).unwrap();
            let spec = status::spec_voor(&laag, "N").unwrap();
            spec.obj.elementen.iter().any(|e| e == "A")
        };
        for laag in [LAAG_ZANDBED, LAAG_FUNDERING, LAAG_SPECIE] {
            assert!(heeft(laag), "{laag}");
        }
        assert!(!heeft(LAAG_SLEUF));
    }

    #[test]
    fn nap_lijn_ligt_altijd_vlak_boven_de_weg() {
        assert_eq!(nap_tekst(nap_niveau(-0.96)), "N.A.P.");
        assert_eq!(nap_tekst(nap_niveau(12.30)), "N.A.P. +13.00 m");
        assert_eq!(nap_tekst(nap_niveau(-3.2)), "N.A.P. -2.00 m");
    }
}
