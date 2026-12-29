//! De luchtfoto van PDOK (Beeldmateriaal Nederland) onder de tekening, op
//! RD-coördinaten. Een CAD-tekening verwijst naar een foto en bewaart hem niet
//! zelf, dus het bestand komt in een map bij de tekening.
//!
//! PDOK geeft beelden tot 2500 pixels. Die gaan samen in één bestand: losse beelden
//! krijgen in de tekening elk een kader, en dan lopen er strepen door de foto.

use super::*;
use acadrust::entities::RasterImage;
use bgt::{Gebied, Lagen};
use bron::{Keuzes, Vraag};
use image::codecs::jpeg::JpegEncoder;
use image::{GenericImage, ImageFormat, RgbImage};
use ocs_plugin_api::host::DrawOrderPlacement;
use std::sync::atomic::Ordering;

const WMS: &str = "https://service.pdok.nl/hwh/luchtfotorgb/wms/v1_0?service=WMS&version=1.3.0\
     &request=GetMap&styles=&crs=EPSG:28992&format=image/jpeg";
/// PDOK weigert een groter beeld ("image size too large").
const MAX_ZIJDE: u32 = 2500;
/// Een pixel kost 4 bytes geheugen; dit is 256 MB, en precies 4 km² van 25 cm.
const MAX_PIXELS: f64 = 64_000_000.0;
/// Een JPG kan 65.535 pixels lang zijn; andere CAD-programma's stoppen eerder.
const MAX_LENGTE: f64 = 32_000.0;
const KWALITEIT: u8 = 90;
const TAKEN: usize = 4;
/// De NLCS heeft geen object voor een luchtfoto; dit is de kaart als ondergrond.
const LAAG: (&str, &str) = ("OG", "TOPOKAART");
const VOORVOEGSEL: &str = "luchtfoto_";
const MAP: &str = "luchtfoto";

/// Wat er te kiezen is, en de laag bij PDOK. Foto's van 8 cm zijn er vanaf 2021.
pub(super) const JAREN: [(&str, &str); 12] = [
    ("Meest recente", "Actueel_orthoHR"),
    ("2026", "2026_orthoHR"),
    ("2025", "2025_orthoHR"),
    ("2024", "2024_orthoHR"),
    ("2023", "2023_orthoHR"),
    ("2022", "2022_orthoHR"),
    ("2021", "2021_orthoHR"),
    ("2020 (alleen 25 cm)", "2020_ortho25"),
    ("2019 (alleen 25 cm)", "2019_ortho25"),
    ("2018 (alleen 25 cm)", "2018_ortho25"),
    ("2017 (alleen 25 cm)", "2017_ortho25"),
    ("2016 (alleen 25 cm)", "2016_ortho25"),
];

/// De maat van een pixel in centimeters.
fn pixelmaat([jaar, scherpte, _]: Keuzes) -> usize {
    let alleen_grof = JAREN[jaar.min(JAREN.len() - 1)].1.ends_with("25");
    if scherpte == 1 || alleen_grof {
        25
    } else {
        8
    }
}

/// Waarom deze keuze niet kan.
pub(super) fn bezwaar(gebied: &Gebied, keuzes: Keuzes) -> Option<String> {
    let cm = pixelmaat(keuzes);
    let per_pixel = cm as f64 / 100.0;
    let [b, h] = gebied.maat().map(|m| m / per_pixel);
    let grens = if b * h > MAX_PIXELS {
        let zijde = (MAX_PIXELS.sqrt() * per_pixel).floor();
        format!("{zijde:.0} x {zijde:.0} meter kan wel")
    } else if b.max(h) > MAX_LENGTE {
        format!("een zijde mag {:.0} meter zijn", MAX_LENGTE * per_pixel)
    } else {
        return None;
    };
    let grover = if cm == 25 { "" } else { "25 cm of " };
    Some(format!(
        "Dit gebied is te groot voor een foto met pixels van {cm} cm; {grens}. Kies {grover}een \
         kleiner gebied."
    ))
}

/// Eén foto: de hoek linksonder in centimeters en de maat in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Foto {
    x: i64,
    y: i64,
    breed: u32,
    hoog: u32,
    /// De maat van een pixel in centimeters.
    cm: usize,
}

impl Foto {
    fn van(gebied: &Gebied, cm: usize) -> Self {
        let [x, y] = gebied.min.map(|w| (w * 100.0).floor() as i64);
        let [breed, hoog] = gebied
            .maat()
            .map(|maat| (maat * 100.0 / cm as f64).ceil().max(1.0) as u32);
        Self {
            x,
            y,
            breed,
            hoog,
            cm,
        }
    }

    /// De beelden waaruit de foto bestaat, elk met zijn plek in de foto
    /// (linksboven, in pixels).
    fn stukken(&self) -> Vec<((u32, u32), Foto)> {
        let delen = |pixels: u32| {
            (0..pixels)
                .step_by(MAX_ZIJDE as usize)
                .map(move |van| (van, MAX_ZIJDE.min(pixels - van)))
        };
        delen(self.hoog)
            .flat_map(|rij| delen(self.breed).map(move |kolom| (kolom, rij)))
            .map(|((links, breed), (boven, hoog))| {
                let cm = self.cm as i64;
                let stuk = Foto {
                    x: self.x + i64::from(links) * cm,
                    y: self.y + i64::from(self.hoog - boven - hoog) * cm,
                    breed,
                    hoog,
                    cm: self.cm,
                };
                ((links, boven), stuk)
            })
            .collect()
    }

    fn adres(&self, laag: &str) -> String {
        let meter = |w: i64| format!("{}.{:02}", w / 100, w % 100);
        let cm = self.cm as i64;
        format!(
            "{WMS}&layers={laag}&width={}&height={}&bbox={},{},{},{}",
            self.breed,
            self.hoog,
            meter(self.x),
            meter(self.y),
            meter(self.x + i64::from(self.breed) * cm),
            meter(self.y + i64::from(self.hoog) * cm),
        )
    }

    /// Een stuk van de foto; `None` als er voor deze plek geen foto is.
    fn haal(&self, laag: &str) -> Result<Option<RgbImage>, String> {
        let beeld = bgt::haal(&self.adres(laag))?;
        if self.is_leeg(&beeld) {
            return Ok(None);
        }
        // Een weigering van PDOK is tekst, en dan is dit geen JPG.
        let beeld = image::load_from_memory_with_format(&beeld, ImageFormat::Jpeg)
            .map_err(|e| format!("PDOK stuurde geen leesbare foto: {e}"))?;
        Ok(Some(beeld.into_rgb8()))
    }

    /// PDOK zegt niet van welk jaar de actuele foto is. Hetzelfde stukje van dat
    /// jaar geeft precies hetzelfde beeld, dus dat is te vergelijken.
    fn jaar_van_actueel(&self, nu: &str) -> Option<String> {
        let proef = Foto {
            breed: self.breed.min(250),
            hoog: self.hoog.min(250),
            ..*self
        };
        let nu: usize = nu.parse().ok()?;
        let lagen = [nu, nu - 1, nu - 2].map(|jaar| format!("{jaar}_orthoHR"));
        let [a, b, c] = &lagen;
        // Een jaar dat er nog niet is, geeft een foutmelding als tekst.
        let beelden = bron::tegelijk(&[JAREN[0].1, a, b, c], |laag| {
            Ok(bgt::haal(&proef.adres(laag)).unwrap_or_default())
        })
        .ok()?;
        let (actueel, jaren) = beelden.split_first()?;
        if !actueel.starts_with(&[0xff, 0xd8]) || proef.is_leeg(actueel) {
            return None;
        }
        let index = jaren.iter().position(|beeld| beeld == actueel)?;
        Some(lagen[index][..4].to_string())
    }

    /// Buiten de foto's stuurt PDOK een effen wit beeld; dat is 0,006 byte per pixel.
    fn is_leeg(&self, jpg: &[u8]) -> bool {
        jpg.starts_with(&[0xff, 0xd8])
            && jpg.len() * 1000 < 1_000_000 + self.breed as usize * self.hoog as usize * 7
    }

    /// De plek en de maat horen in de naam: een tweede download van een ander
    /// gebied mag een foto die al in een tekening staat niet vervangen.
    fn naam(&self, opname: &str) -> String {
        format!(
            "{VOORVOEGSEL}{opname}_{}cm_{}_{}_{}x{}.jpg",
            self.cm, self.x, self.y, self.breed, self.hoog
        )
    }

    fn entiteit(&self, pad: &Path, per_meter: f64, laag: &str) -> EntityType {
        let pixel = self.cm as f64 / 100.0 * per_meter;
        let hoek = Vector3::new(
            self.x as f64 / 100.0 * per_meter,
            self.y as f64 / 100.0 * per_meter,
            0.0,
        );
        let mut foto = RasterImage::new(
            &pad.to_string_lossy(),
            hoek,
            f64::from(self.breed),
            f64::from(self.hoog),
        );
        foto.u_vector = Vector3::new(pixel, 0.0, 0.0);
        foto.v_vector = Vector3::new(0.0, pixel, 0.0);
        foto.common.layer = laag.to_string();
        foto.common.color = Color::ByLayer;
        EntityType::RasterImage(foto)
    }
}

/// Schrijft eerst onder een andere naam: er staat nooit een half bestand.
fn bewaar(beeld: &RgbImage, pad: &Path) -> Result<(), String> {
    let half = pad.with_extension("deel");
    let bestand = std::fs::File::create(&half).map_err(|e| e.to_string())?;
    let mut uit = std::io::BufWriter::new(bestand);
    JpegEncoder::new_with_quality(&mut uit, KWALITEIT)
        .encode_image(beeld)
        .map_err(|e| e.to_string())?;
    std::io::Write::flush(&mut uit).map_err(|e| e.to_string())?;
    drop(uit);
    std::fs::rename(&half, pad).map_err(|e| e.to_string())
}

/// Waar de foto komt. Een nieuwe tekening heeft nog geen map; dan gaat hij naar
/// de map van de plugin.
pub(super) fn map_voor(host: &dyn HostApi) -> (PathBuf, bool) {
    host.document_path(host.tab_id())
        .and_then(|pad| pad.parent().map(Path::to_path_buf))
        .filter(|map| map.is_absolute())
        .map_or_else(
            || (settings_dir().join(MAP), false),
            |map| (map.join(MAP), true),
        )
}

pub(super) struct FotoOpdracht {
    gebied: Gebied,
    foto: Foto,
    pad: PathBuf,
    jaar: String,
}

/// Haalt de foto op en bewaart hem, op een achtergrondtaak.
pub(super) fn haal(vraag: &Vraag) -> Result<Aangewezen, String> {
    let (_, laag) = JAREN[vraag.keuzes[0].min(JAREN.len() - 1)];
    let foto = Foto::van(&vraag.gebied, pixelmaat(vraag.keuzes));
    let nu = bgt::nu();
    let (opname, jaar) = if vraag.keuzes[0] > 0 {
        (laag[..4].to_string(), laag[..4].to_string())
    } else if let Some(jaar) = foto.jaar_van_actueel(&nu[..4]) {
        (jaar.clone(), format!("{jaar}, de meest recente"))
    } else {
        // De datum houdt de bestanden van verschillende jaren uit elkaar.
        (
            format!("actueel-{}", &nu[..10]),
            "de meest recente".to_string(),
        )
    };
    let map = &vraag.map;
    let schrijffout = |e: String| {
        format!(
            "De luchtfoto kan niet worden bewaard in {}: {e}. Mag u in die map schrijven?",
            map.display()
        )
    };
    // Eerst de map: is die er niet, dan hoeft er ook niets te worden opgehaald.
    std::fs::create_dir_all(map).map_err(|e| schrijffout(e.to_string()))?;
    let pad = map.join(foto.naam(&opname));
    if !pad.is_file() {
        let wit = image::Rgb([255; 3]);
        let mut beeld = RgbImage::from_pixel(foto.breed, foto.hoog, wit);
        let mut leeg = true;
        for groep in foto.stukken().chunks(TAKEN) {
            if vraag.stop.load(Ordering::Relaxed) {
                return Err("Gestopt.".to_string());
            }
            let gehaald = bron::tegelijk(groep, |(plek, stuk)| Ok((plek, stuk.haal(laag)?)))
                .map_err(|e| vraag.mislukt(&e))?;
            for ((links, boven), stuk) in gehaald {
                if let Some(stuk) = stuk {
                    beeld
                        .copy_from(&stuk, links, boven)
                        .map_err(|e| vraag.mislukt(&e.to_string()))?;
                    leeg = false;
                }
            }
        }
        if leeg {
            return Err("Voor dit gebied is er geen luchtfoto. Kies een ander jaar.".to_string());
        }
        bewaar(&beeld, &pad).map_err(schrijffout)?;
    }
    Ok(Aangewezen::Foto(Box::new(FotoOpdracht {
        gebied: vraag.gebied,
        foto,
        pad,
        jaar,
    })))
}

/// Legt alle luchtfoto's onder de rest, ook onder vlakken die net naar achteren
/// zijn gegaan.
pub(super) fn naar_achter(host: &mut dyn HostApi) -> Result<(), String> {
    let fotos: Vec<Handle> = host
        .document()
        .entities()
        .filter_map(|entiteit| match entiteit {
            EntityType::RasterImage(foto) => {
                let naam = foto.file_path.rsplit(['/', '\\']).next()?;
                naam.starts_with(VOORVOEGSEL).then_some(foto.common.handle)
            }
            _ => None,
        })
        .collect();
    if fotos.is_empty() {
        return Ok(());
    }
    host.set_draw_order(&fotos, DrawOrderPlacement::Back)
}

impl NlcsOpentoolPlugin {
    pub(super) fn teken_foto(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opdracht: FotoOpdracht,
    ) {
        let FotoOpdracht {
            gebied,
            foto,
            pad,
            jaar,
        } = opdracht;
        host.begin_undo_group("NLCS Luchtfoto downloaden");
        let per_meter = if Self::insert_units(state, host) == 4 {
            1000.0
        } else {
            1.0
        };
        let Some(laag) = Lagen::nieuw(state).laag(state, host, LAAG, "G", None) else {
            host.end_undo_group();
            return Self::error(
                state,
                host,
                "NLCS Luchtfoto: de laag kon niet worden gemaakt.",
            );
        };
        let handles = host.add_entities(vec![foto.entiteit(&pad, per_meter, &laag)]);
        if let Err(e) = naar_achter(host) {
            Self::error(
                state,
                host,
                &format!("NLCS Luchtfoto: de foto kon niet naar achteren: {e}."),
            );
        }
        host.end_undo_group();
        host.execute_command(&gebied.zoomopdracht(per_meter));
        if handles.iter().all(|handle| handle.is_null()) {
            return Self::error(
                state,
                host,
                "NLCS Luchtfoto: de foto kon niet worden geplaatst.",
            );
        }
        Self::info(
            state,
            host,
            &format!(
                "NLCS Luchtfoto: de foto ({jaar}, {} cm) staat op laag {laag}. Het bestand is {}; \
                 stuur dat mee met de tekening. Bron: Beeldmateriaal Nederland via PDOK, CC BY \
                 4.0.",
                foto.cm,
                pad.display()
            ),
        );
    }
}

#[cfg(test)]
pub(super) fn proeffoto() -> FotoOpdracht {
    let gebied = Gebied::rond([121_000.0, 487_000.0], 300.0, 100.0);
    let foto = Foto::van(&gebied, 8);
    FotoOpdracht {
        gebied,
        foto,
        pad: Path::new("/werk/luchtfoto").join(foto.naam("2025")),
        jaar: "2025".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stukken_sluiten_aan() {
        let foto = Foto::van(&Gebied::rond([121_000.0, 487_000.0], 300.0, 240.0), 8);
        assert_eq!((foto.breed, foto.hoog), (3750, 3000));
        assert_eq!(
            foto.naam("2025"),
            "luchtfoto_2025_8cm_12085000_48688000_3750x3000.jpg"
        );
        let stukken = foto.stukken();
        assert_eq!(stukken.len(), 4);
        // Linksboven in de foto is het noordwesten: x laag, y hoog.
        assert_eq!(stukken[0].0, (0, 0));
        assert_eq!(stukken[0].1.y, foto.y + 500 * 8);
        assert_eq!(stukken[3].0, (2500, 2500));
        assert!(stukken[3]
            .1
            .adres("Actueel_orthoHR")
            .ends_with("&width=1250&height=500&bbox=121050.00,486880.00,121150.00,486920.00"));
    }

    #[test]
    fn grens_hangt_af_van_de_scherpte() {
        let gebied = |b, h| Gebied::rond([121_000.0, 487_000.0], b, h);
        assert_eq!(bezwaar(&gebied(640.0, 640.0), [0, 0, 0]), None);
        let te_groot = bezwaar(&gebied(650.0, 650.0), [0, 0, 0]).unwrap();
        assert!(te_groot.contains("640 x 640 meter"), "{te_groot}");
        assert_eq!(bezwaar(&gebied(2000.0, 2000.0), [0, 1, 0]), None);
        // Van 2016 is er alleen 25 cm, wat er ook gekozen is.
        assert_eq!(bezwaar(&gebied(2000.0, 2000.0), [11, 0, 0]), None);
        let te_lang = bezwaar(&gebied(3000.0, 50.0), [0, 0, 0]).unwrap();
        assert!(te_lang.contains("2560 meter"), "{te_lang}");
    }

    #[test]
    fn effen_wit_is_geen_foto() {
        let foto = Foto::van(&Gebied::rond([121_000.0, 487_000.0], 200.0, 200.0), 8);
        let jpg = |lengte| {
            let mut jpg = vec![0; lengte];
            jpg[..2].copy_from_slice(&[0xff, 0xd8]);
            jpg
        };
        // Gemeten bij PDOK: over de grens, en van een plas met een weg.
        assert!(foto.is_leeg(&jpg(37_257)));
        assert!(!foto.is_leeg(&jpg(494_821)));
        assert!(!foto.is_leeg(b"<?xml version"));
    }
}
