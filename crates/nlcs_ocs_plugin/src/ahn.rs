//! Hoogtes uit het Actueel Hoogtebestand Nederland: op een vast raster, of op de
//! plekken waar de gebruiker klikt. AHN4 komt van PDOK. PDOK heeft de andere
//! versies niet; die staan als open data (CC BY 4.0) bij Ellipsis Drive. Beide
//! geven hetzelfde raster van een halve meter: op vijf plekken vergeleken.

use super::*;
use acadrust::entities::attribute_definition::{HorizontalAlignment, VerticalAlignment};
use acadrust::entities::AttributeDefinition;
use bgt::{Gebied, Lagen};
use bron::{Bron, Vraag};
use herkomst::Bronobject;
use tiff::decoder::{Decoder, DecodingResult, Limits};

const PDOK: &str = "https://service.pdok.nl/rws/ahn/wcs/v1_0?service=WCS&version=2.0.1\
     &request=GetCoverage&coverageId=dtm_05m&format=image/tiff";
const ELLIPSIS: &str = "https://api.ellipsis-drive.com/v3/ogc/wcs";
/// Een pixel is een halve meter.
const PER_METER: f64 = 2.0;
const MAX_PUNTEN: usize = 10_000;
const HOOGTEPUNT: &str = "HOOGTEPUNT";
const SYMBOOL: &str = "SOG-HOOGTEPUNT-SO";
/// Het symbool heeft zelf geen attribuut. Een eigen naam, want wie het symbool los
/// plaatst krijgt het blok zoals de NLCS het levert.
/// De soort in het kenmerk; een zelf aangeklikt punt heeft een andere.
pub(super) const RASTERPUNT: &str = "hoogtepunt";
pub(super) const BLOK: &str = "SOG-HOOGTEPUNT-SO_HOOGTE";
const ATTRIBUUT: &str = "HOOGTE";

pub(super) struct Versie {
    pub label: &'static str,
    naam: &'static str,
    /// Kaart en laag bij Ellipsis Drive; leeg voor PDOK.
    adres: Option<[&'static str; 2]>,
    /// AHN1 staat in centimeters.
    per_meter: f32,
}

const fn versie(
    label: &'static str,
    naam: &'static str,
    adres: Option<[&'static str; 2]>,
    per_meter: f32,
) -> Versie {
    Versie {
        label,
        naam,
        adres,
        per_meter,
    }
}

/// De eerste is de nieuwste die er voor het gebied is.
pub(super) const VERSIES: [Versie; 7] = [
    versie("Meest recente", "", None, 1.0),
    versie(
        "AHN6 (deel van Nederland)",
        "AHN6",
        Some([
            "231a4c66-9de9-4f41-91af-e4e991df9160",
            "05df775a-ae39-4bb0-a52e-d3044c993d1e",
        ]),
        1.0,
    ),
    versie(
        "AHN5 (deel van Nederland)",
        "AHN5",
        Some([
            "51e11c02-1065-463d-a0b0-263d80293b16",
            "41eaf86f-fa84-48f7-a949-355044ed0e4e",
        ]),
        1.0,
    ),
    versie("AHN4 (2020-2022)", "AHN4", None, 1.0),
    versie(
        "AHN3 (2014-2019)",
        "AHN3",
        Some([
            "69f81443-c000-4479-b08f-2078e3570394",
            "393408cf-842d-4181-af87-94f6123bdff0",
        ]),
        1.0,
    ),
    versie(
        "AHN2 (2007-2012)",
        "AHN2",
        Some([
            "e96b10b9-e964-414c-958c-57a9dbe24e62",
            "f380e0a0-4446-4d79-b2d1-3d4df40cbc93",
        ]),
        1.0,
    ),
    versie(
        "AHN1 (1997-2004)",
        "AHN1",
        Some([
            "552c92e8-8422-46eb-bb55-1eb39e18eee9",
            "a19ef596-c48b-479e-87f5-b808cf6fb4d3",
        ]),
        100.0,
    ),
];
const AHN6: usize = 1;
const AHN5: usize = 2;
const AHN4: usize = 3;

pub(super) const AFSTANDEN: [usize; 6] = [1, 2, 5, 10, 25, 50];
pub(super) const EERSTE_AFSTAND: usize = 2;

/// Het object voor de laag: HOOGTEPUNT_AHN6. Zo staat elke meting op een eigen laag
/// en zijn twee jaren te vergelijken. De NLCS staat zo'n eigen niveau toe (§3.4.1).
fn object(versie: &str) -> String {
    format!("{HOOGTEPUNT}_{versie}")
}

/// Het NLCS-object boven `object`, waar de laag zijn eigenschappen van krijgt.
pub(super) fn ouder(object: &str) -> Option<&'static str> {
    let versie = object.strip_prefix(HOOGTEPUNT)?.strip_prefix('_')?;
    VERSIES
        .iter()
        .any(|v| !v.naam.is_empty() && v.naam == versie)
        .then_some(HOOGTEPUNT)
}

/// De maaiveldhoogtes in een gebied, van linksboven naar rechtsonder. `NAN` waar
/// geen maaiveld gemeten is, zoals onder gebouwen en op water.
pub(super) struct Hoogtes {
    gebied: Gebied,
    breed: usize,
    waarden: Vec<f32>,
    naam: &'static str,
}

impl Hoogtes {
    fn lees(gebied: Gebied, tif: &[u8], versie: &Versie) -> Result<Self, String> {
        let fout = |e: tiff::TiffError| format!("onleesbaar hoogtebestand: {e}");
        let mut lezer = Decoder::new(std::io::Cursor::new(tif))
            .map_err(fout)?
            .with_limits(Limits::unlimited());
        let (breed, hoog) = lezer.dimensions().map_err(fout)?;
        let DecodingResult::F32(alles) = lezer.read_image().map_err(fout)? else {
            return Err("onverwacht hoogtebestand".to_string());
        };
        let punten = breed as usize * hoog as usize;
        let [b, h] = gebied.maat().map(|m| (m * PER_METER).round() as usize);
        if (breed as usize, hoog as usize) != (b, h) || alles.len() < punten {
            return Err("het hoogtebestand heeft een andere maat dan gevraagd".to_string());
        }
        // Ellipsis Drive zet achter elke hoogte of hij geldig is.
        let per_punt = alles.len() / punten;
        let waarden = alles
            .chunks_exact(per_punt)
            .map(|punt| {
                let hoogte = punt[0] / versie.per_meter;
                let geldig = punt.get(1).is_none_or(|g| *g > 0.0);
                // Nederland ligt tussen -7 en 323 meter; daarbuiten is het leeg.
                if geldig && (-50.0..=400.0).contains(&hoogte) {
                    hoogte
                } else {
                    f32::NAN
                }
            })
            .collect();
        Ok(Self {
            gebied,
            breed: b,
            waarden,
            naam: versie.naam,
        })
    }

    fn haal(gebied: Gebied, versie: &Versie) -> Result<Self, String> {
        let ([x0, y0], [x1, y1]) = (gebied.min, gebied.max);
        let adres = match versie.adres {
            None => format!("{PDOK}&subset=x({x0},{x1})&subset=y({y0},{y1})"),
            Some([kaart, laag]) => {
                let [b, h] = gebied.maat().map(|m| m * PER_METER);
                format!(
                    "{ELLIPSIS}/{kaart}?service=WCS&version=1.0.0&request=GetCoverage\
                     &coverage={laag}&crs=EPSG:28992&bbox={x0},{y0},{x1},{y1}\
                     &width={b}&height={h}&format=GeoTIFF"
                )
            }
        };
        Self::lees(gebied, &bgt::haal(&adres)?, versie)
    }

    fn aantal(&self) -> usize {
        self.waarden.iter().filter(|h| !h.is_nan()).count()
    }

    /// De hoogte op een punt: het gemiddelde van de vier pixels eromheen, voor
    /// zover daar gemeten is.
    fn op(&self, [x, y]: [f64; 2]) -> Option<f64> {
        let kolom = ((x - self.gebied.min[0]) * PER_METER).round() as i64;
        let rij = ((self.gebied.max[1] - y) * PER_METER).round() as i64;
        let hoog = (self.waarden.len() / self.breed) as i64;
        let (mut som, mut n) = (0.0, 0);
        for (r, k) in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
            let (r, k) = (rij + r, kolom + k);
            if (0..hoog).contains(&r) && (0..self.breed as i64).contains(&k) {
                let hoogte = self.waarden[r as usize * self.breed + k as usize];
                if !hoogte.is_nan() {
                    som += f64::from(hoogte);
                    n += 1;
                }
            }
        }
        (n > 0).then(|| som / f64::from(n))
    }
}

/// Op hele veelvouden van de afstand, zodat twee downloads op elkaar aansluiten.
fn rasterpunten(gebied: &Gebied, afstand: f64) -> Vec<[f64; 2]> {
    let reeks = |i: usize| {
        let eerste = (gebied.min[i] / afstand).ceil() as i64;
        let laatste = (gebied.max[i] / afstand).floor() as i64;
        (eerste..=laatste).map(move |n| n as f64 * afstand)
    };
    reeks(1)
        .flat_map(|y| reeks(0).map(move |x| [x, y]))
        .collect()
}

/// Waarom deze keuze niet kan. De meeste CAD-programma's worden traag van
/// tienduizenden teksten.
pub(super) fn bezwaar(gebied: &Gebied, keuzes: bron::Keuzes) -> Option<String> {
    let afstand = AFSTANDEN[keuzes[1].min(AFSTANDEN.len() - 1)] as f64;
    let [b, h] = gebied.maat().map(|m| (m / afstand).floor() + 1.0);
    (keuzes[2] == 0 && b * h > MAX_PUNTEN as f64).then(|| {
        format!(
            "Dat zijn {:.0} hoogtepunten; meer dan {MAX_PUNTEN} kan niet. Kies een grotere \
             afstand of een kleiner gebied.",
            b * h
        )
    })
}

pub(super) struct AhnOpdracht {
    hoogtes: Hoogtes,
    /// `None`: de gebruiker klikt de punten zelf aan.
    afstand: Option<f64>,
    schaal_index: usize,
}

impl AhnOpdracht {
    pub(super) fn rastergebied(&self) -> Option<&Gebied> {
        self.afstand.map(|_| &self.hoogtes.gebied)
    }

    pub(super) fn versie(&self) -> &'static str {
        self.hoogtes.naam
    }
}

pub(super) fn haal(vraag: &Vraag) -> Result<Aangewezen, String> {
    let [versie, afstand, wijze] = vraag.keuzes;
    let gebied = vraag.gebied;
    let hoogtes = if versie == 0 {
        nieuwste(gebied).map_err(|e| vraag.mislukt(&e))?
    } else {
        let versie = &VERSIES[versie.min(VERSIES.len() - 1)];
        Hoogtes::haal(gebied, versie).map_err(|e| vraag.mislukt(&e))?
    };
    if hoogtes.aantal() == 0 {
        return Err(format!(
            "Voor dit gebied zijn er geen hoogtes in {}. Kies een andere versie of een ander \
             gebied.",
            hoogtes.naam
        ));
    }
    Ok(Aangewezen::Ahn(Box::new(AhnOpdracht {
        hoogtes,
        afstand: (wijze == 0).then(|| AFSTANDEN[afstand.min(AFSTANDEN.len() - 1)] as f64),
        schaal_index: vraag.schaal_index,
    })))
}

/// AHN6 en AHN5 zijn er nog niet overal. Een versie die maar een deel van het
/// gebied dekt, geldt niet: dan zouden er zonder reden hoogtes ontbreken.
fn nieuwste(gebied: Gebied) -> Result<Hoogtes, String> {
    let mut binnen = bron::tegelijk(&[AHN4, AHN5, AHN6], |i| {
        Ok(Hoogtes::haal(gebied, &VERSIES[i]))
    })?;
    kies_nieuwste(&mut binnen)
}

/// `binnen` van oud naar nieuw.
fn kies_nieuwste(binnen: &mut Vec<Result<Hoogtes, String>>) -> Result<Hoogtes, String> {
    let meeste = binnen.iter().flatten().map(Hoogtes::aantal).max();
    let genoeg = |h: &Hoogtes| h.aantal() * 10 >= meeste.unwrap_or(0) * 9;
    let index = binnen
        .iter()
        .rposition(|h| h.as_ref().is_ok_and(genoeg))
        .unwrap_or(0);
    binnen.swap_remove(index)
}

/// Hoe een hoogtepunt in de tekening komt: één blok, met de hoogte als attribuut.
#[derive(Clone)]
struct Stempel {
    blok: String,
    factor: f64,
    laag: String,
    /// Op de plek en met de maat die hij in het blok heeft.
    attribuut: AttributeEntity,
    per_meter: f64,
    download: herkomst::Download,
    soort: &'static str,
}

impl Stempel {
    /// Het punt staat op de echte hoogte.
    fn zet(&self, punt: [f64; 2], hoogte: f64) -> EntityType {
        let [x, y] = punt;
        let [x, y, z] = [x, y, hoogte].map(|w| w * self.per_meter);
        let plek = Vector3::new(x, y, z);
        let mut insert = Insert::new(self.blok.clone(), plek).with_uniform_scale(self.factor);
        insert.common.layer = self.laag.clone();
        let mut tekst = self.attribuut.clone();
        tekst.set_value(bron::met_komma(hoogte));
        let schaal = Vector3::new(self.factor, self.factor, self.factor);
        tekst.apply_insert_transform(plek, schaal, 0.0);
        insert.attributes = vec![tekst];
        let punt = Bronobject::nieuw(self.soort, "", &[punt]);
        self.download.merk(&mut insert.common, &punt);
        let mut entiteit = EntityType::Insert(insert);
        dubbel::leg_plek_vast(std::slice::from_mut(&mut entiteit), self.per_meter);
        entiteit
    }
}

/// Zet een hoogte op elke plek waar de gebruiker klikt, tot Enter of Esc.
struct Prikker {
    hoogtes: Hoogtes,
    stempel: Stempel,
    laatste: String,
}

impl InteractiveCommand for Prikker {
    fn prompt(&self) -> String {
        format!(
            "NLCS {}: klik waar u de hoogte wilt weten. Enter stopt{}",
            self.hoogtes.naam, self.laatste
        )
    }

    fn on_point(&mut self, [x, y, _]: [f64; 3]) -> CommandStep {
        let punt = [x, y].map(|w| w / self.stempel.per_meter);
        match self.hoogtes.op(punt) {
            Some(hoogte) => {
                self.laatste = format!(". Laatste: {} m NAP", bron::met_komma(hoogte));
                CommandStep::CommitMany(vec![self.stempel.zet(punt, hoogte)])
            }
            None => {
                self.laatste =
                    ". Hier is geen maaiveld gemeten, bijvoorbeeld door een gebouw of water"
                        .to_string();
                CommandStep::NeedPoint
            }
        }
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Done
    }
}

impl NlcsOpentoolPlugin {
    /// Maakt de lagen en het blok: het NLCS-symbool met een attribuut erboven.
    fn hoogtestempel(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        units: i16,
        opdracht: &AhnOpdracht,
    ) -> Option<Stempel> {
        let schaal_index = opdracht.schaal_index;
        let hoogtes = &opdracht.hoogtes;
        let per_meter = if units == 4 { 1000.0 } else { 1.0 };
        let mut lagen = Lagen::nieuw(state);
        let object = object(hoogtes.naam);
        let laag = lagen.laag(state, host, ("OG", &object), "S", None)?;
        let tekstlaag = lagen.laag(state, host, ("OG", &object), "T18", None)?;
        let symbolen = alle_symbolen();
        let (entry, factor, plan) = Self::ondergrondplan(SYMBOOL, &symbolen, units, schaal_index)?;
        let stijl = tekst_stijl_voor(units, schaal_index, 0, false)
            .filter(|stijl| Self::ensure_nlcs_tekststijl(stijl, host).is_ok());
        let letter = stijl
            .as_ref()
            .map_or(0.36 * per_meter, |stijl| stijl.height_units())
            / factor;

        let prompt = "Hoogte in meters NAP".to_string();
        let mut definitie = AttributeDefinition::new(ATTRIBUUT.to_string(), prompt, String::new());
        let [x, y, z] = plan.base;
        definitie.insertion_point = Vector3::new(x, y + 1.5 * letter, z);
        definitie.alignment_point = definitie.insertion_point;
        definitie.horizontal_alignment = HorizontalAlignment::Center;
        definitie.vertical_alignment = VerticalAlignment::Middle;
        definitie.height = letter;
        if let Some(stijl) = stijl {
            definitie.text_style = stijl.name.clone();
        }
        definitie.common.layer = tekstlaag;
        definitie.common.color = Color::ByLayer;

        let mut attribuut = AttributeEntity::from_definition(&definitie, None);
        attribuut.attdef_handle = Handle::NULL;
        attribuut.insertion_point = Vector3::new(0.0, 1.5 * letter, 0.0);
        attribuut.alignment_point = attribuut.insertion_point;

        let naam = Self::direct_symbol_block_name(
            host.document(),
            // Per versie, want de laag van de hoogte zit in het blok.
            Path::new(&format!("{BLOK}_{}", hoogtes.naam)),
        );
        let mut onderdelen = plan.entities;
        onderdelen.push(EntityType::AttributeDefinition(definitie));
        let blok = Self::zorg_voor_blok_met_naam(host, naam, entry, plan.base, onderdelen)?;
        Some(Stempel {
            blok,
            factor,
            laag,
            attribuut,
            per_meter,
            download: herkomst::Download::nu(Bron::Ahn, hoogtes.naam, &hoogtes.gebied),
            // Een punt dat de gebruiker zelf koos, is geen deel van een raster.
            soort: if opdracht.afstand.is_some() {
                RASTERPUNT
            } else {
                "zelf aangeklikt hoogtepunt"
            },
        })
    }

    pub(super) fn teken_ahn(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opdracht: AhnOpdracht,
    ) {
        host.begin_undo_group("NLCS AHN downloaden");
        let units = Self::insert_units(state, host);
        let per_meter = if units == 4 { 1000.0 } else { 1.0 };
        let Some(stempel) = Self::hoogtestempel(state, host, units, &opdracht) else {
            host.end_undo_group();
            return Self::error(
                state,
                host,
                "NLCS AHN: de laag of het blok voor de hoogtepunten kon niet worden gemaakt.",
            );
        };
        let AhnOpdracht {
            hoogtes, afstand, ..
        } = opdracht;
        let zoom = hoogtes.gebied.zoomopdracht(per_meter);
        let Some(afstand) = afstand else {
            host.end_undo_group();
            host.execute_command(&zoom);
            host.start_interactive(Box::new(Prikker {
                hoogtes,
                stempel,
                laatste: String::new(),
            }));
            return;
        };
        let punten = rasterpunten(&hoogtes.gebied, afstand);
        let entiteiten: Vec<EntityType> = punten
            .iter()
            .filter_map(|punt| Some(stempel.zet(*punt, hoogtes.op(*punt)?)))
            .collect();
        let aantal = entiteiten.len();
        let gelukt = host
            .add_entities(entiteiten)
            .iter()
            .filter(|handle| !handle.is_null())
            .count();
        if Self::sluit_import(state, host, gelukt == aantal).is_none() {
            return;
        }
        host.execute_command(&zoom);
        let mut melding = format!(
            "NLCS AHN: {aantal} hoogtes uit {} in de tekening gezet, in meters ten opzichte van \
             NAP, op laag {}.",
            hoogtes.naam, stempel.laag
        );
        if aantal < punten.len() {
            melding = format!(
                "{melding} Op {} punten is geen maaiveld gemeten, zoals onder gebouwen en op \
                 water.",
                punten.len() - aantal
            );
        }
        Self::info(state, host, &melding);
        if gelukt < aantal {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS AHN: {} onderdelen konden niet worden getekend.",
                    aantal - gelukt
                ),
            );
        }
    }
}

/// Een vlak dat naar het oosten 1 cm per meter stijgt, met rechtsboven water.
#[cfg(test)]
pub(super) fn proefhoogtes(afstand: Option<f64>) -> AhnOpdracht {
    let gebied = Gebied::rond([121_010.0, 487_010.0], 20.0, 20.0);
    let waarden = (0..1600)
        .map(|i| {
            let (rij, kolom) = (i / 40, i % 40);
            if rij < 19 && kolom > 21 {
                f32::NAN
            } else {
                1.0 + (kolom as f32 + 0.5) / 200.0
            }
        })
        .collect();
    AhnOpdracht {
        hoogtes: Hoogtes {
            gebied,
            breed: 40,
            waarden,
            naam: "AHN4",
        },
        afstand,
        schaal_index: SCHAAL_UI
            .iter()
            .position(|(_, n)| *n == Some("200"))
            .unwrap(),
    }
}

/// Een raster uit een andere versie, op dezelfde plekken.
#[cfg(test)]
pub(super) fn proefversie(naam: &'static str) -> AhnOpdracht {
    let mut opdracht = proefhoogtes(Some(5.0));
    opdracht.hoogtes.naam = naam;
    opdracht
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elke_versie_heeft_een_eigen_laag() {
        for versie in VERSIES.iter().filter(|v| !v.naam.is_empty()) {
            assert_eq!(ouder(&object(versie.naam)), Some(HOOGTEPUNT));
        }
        assert_eq!(ouder("HOOGTEPUNT"), None);
        assert_eq!(ouder("HOOGTEPUNT_"), None);
        assert_eq!(ouder("HOOGTEPUNT_AHN9"), None);
    }

    #[test]
    fn hoogte_op_een_punt() {
        let h = proefhoogtes(None).hoogtes;
        let op = |x, y| h.op([121_000.0 + x, 487_000.0 + y]);
        assert!((op(5.0, 5.0).unwrap() - 1.05).abs() < 1e-6);
        assert!((op(0.0, 0.0).unwrap() - 1.0025).abs() < 1e-6);
        assert_eq!(op(15.0, 15.0), None);
        assert_eq!(op(-5.0, 5.0), None);
        assert_eq!(bron::met_komma(-0.001), "0,00");
    }

    #[test]
    fn raster_ligt_op_hele_veelvouden() {
        let punten = rasterpunten(&Gebied::rond([121_003.0, 487_003.0], 10.0, 10.0), 5.0);
        assert_eq!(punten[0], [121_000.0, 487_000.0]);
        assert_eq!(punten.len(), 4);
        let groot = Gebied::rond([121_000.0, 487_000.0], 1000.0, 1000.0);
        assert!(bezwaar(&groot, [0, 2, 0]).unwrap().contains("40401"));
        assert!(bezwaar(&groot, [0, 3, 0]).unwrap().contains("10201"));
        assert_eq!(bezwaar(&groot, [0, 4, 0]), None);
        assert_eq!(bezwaar(&groot, [0, 0, 1]), None);
    }

    /// Een nieuwe versie die het gebied maar half dekt, telt niet.
    #[test]
    fn nieuwste_versie_die_er_overal_is() {
        let versie = |naam, geldig: usize| {
            let mut h = proefhoogtes(None).hoogtes;
            h.naam = naam;
            h.waarden = (0..1600)
                .map(|i| if i < geldig { 1.0 } else { f32::NAN })
                .collect();
            Ok(h)
        };
        let kies = |mut lijst: Vec<_>| kies_nieuwste(&mut lijst).map(|h: Hoogtes| h.naam);
        let geen = || Err("weg".to_string());
        assert_eq!(
            kies(vec![versie("4", 1000), versie("5", 0), versie("6", 950)]),
            Ok("6")
        );
        assert_eq!(
            kies(vec![versie("4", 1000), versie("5", 990), versie("6", 500)]),
            Ok("5")
        );
        assert_eq!(kies(vec![versie("4", 1000), geen(), geen()]), Ok("4"));
        assert!(kies(vec![geen(), geen(), geen()]).is_err());
    }
}
