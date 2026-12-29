//! De luchtfoto van PDOK (Beeldmateriaal Nederland) onder de tekening, op
//! RD-coördinaten. Een CAD-tekening verwijst naar een foto en bewaart hem niet
//! zelf, dus het bestand komt in een map bij de tekening.
//!
//! PDOK geeft beelden tot 2500 pixels. Die gaan samen in één bestand: losse beelden
//! krijgen in de tekening elk een kader, en dan lopen er strepen door de foto.

use super::*;
use acadrust::entities::{RasterImage, Text};
use acadrust::CadDocument;
use bgt::{Gebied, Lagen};
use bron::{Keuzes, Vraag};
use image::codecs::jpeg::JpegEncoder;
use image::{GenericImage, ImageFormat, RgbImage};
use ocs_plugin_api::host::DrawOrderPlacement;
use std::sync::atomic::{AtomicBool, Ordering};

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
/// De maat van een foto is een veelvoud hiervan, in centimeters: dat past bij
/// pixels van 8 en van 25 cm, dus alle jaren van een gebied liggen precies gelijk.
const STAP: f64 = 200.0;
const VAN_ACTUEEL: &str = "actueel-";

/// Op het paneel, onder de knop: van wanneer de foto is, en een ander jaar.
pub(super) const CMD_OUDER: &str = "NLCS_LUCHTFOTO_OUDER";
pub(super) const CMD_NIEUWER: &str = "NLCS_LUCHTFOTO_NIEUWER";
pub(super) const DATUM: &str = "luchtfoto_datum";
pub(super) const OUDER: &str = "luchtfoto_ouder";
pub(super) const NIEUWER: &str = "luchtfoto_nieuwer";
/// Zo begint de tekst bij de foto.
const BIJSCHRIFT: &str = "Luchtfoto ";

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
            .map(|maat| ((maat * 100.0 / STAP).ceil().max(1.0) * STAP / cm as f64) as u32);
        Self {
            x,
            y,
            breed,
            hoog,
            cm,
        }
    }

    /// De foto en de opname uit de bestandsnaam, zie `naam`.
    fn uit_naam(pad: &str) -> Option<(String, Self)> {
        let naam = pad.rsplit(['/', '\\']).next()?;
        let mut delen = naam
            .strip_prefix(VOORVOEGSEL)?
            .strip_suffix(".jpg")?
            .split('_');
        let opname = delen.next()?.to_string();
        let cm = delen.next()?.strip_suffix("cm")?.parse().ok()?;
        let x = delen.next()?.parse().ok()?;
        let y = delen.next()?.parse().ok()?;
        let (breed, hoog) = delen.next()?.split_once('x')?;
        let foto = Self {
            x,
            y,
            breed: breed.parse().ok()?,
            hoog: hoog.parse().ok()?,
            cm,
        };
        Some((opname, foto))
    }

    fn gebied(&self) -> Gebied {
        let min = [self.x, self.y].map(|w| w as f64 / 100.0);
        let maat = [self.breed, self.hoog].map(|p| f64::from(p) * self.cm as f64 / 100.0);
        Gebied {
            min,
            max: [min[0] + maat[0], min[1] + maat[1]],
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
    datum: String,
    meest_recent: bool,
}

/// Een foto in de tekening die plaatsmaakt voor een ander jaar.
pub(super) struct Wissel {
    oud: Handle,
    foto: Foto,
    pad: PathBuf,
    datum: String,
}

/// Van wanneer een foto is, uit de naam van het bestand.
fn datum_van(opname: &str, foto: &Foto) -> String {
    match opname.parse() {
        Ok(jaar) => vliegdata::datum(jaar, &foto.gebied()),
        Err(_) => format!("opgehaald op {}", opname.trim_start_matches(VAN_ACTUEEL)),
    }
}

/// Voor in het venster: van wanneer de foto is die er bij deze keuzes komt.
pub(super) fn wanneer(gebied: &Gebied, keuzes: Keuzes) -> String {
    let (naam, laag) = JAREN[keuzes[0].min(JAREN.len() - 1)];
    let Ok(jaar) = laag[..4].parse() else {
        return format!("Foto: {}.", naam.to_lowercase());
    };
    format!("Foto van {}.", vliegdata::datum(jaar, gebied))
}

/// Haalt een foto op en bewaart hem; staat het bestand er al, dan is dat genoeg.
/// `None` als er in dit gebied geen foto is.
fn haal_bestand(
    foto: &Foto,
    laag: &str,
    opname: &str,
    map: &Path,
    stop: &AtomicBool,
) -> Result<Option<PathBuf>, String> {
    let schrijffout = |e: String| {
        format!(
            "De luchtfoto kan niet worden bewaard in {}: {e}. Mag u in die map schrijven?",
            map.display()
        )
    };
    // Eerst de map: is die er niet, dan hoeft er ook niets te worden opgehaald.
    std::fs::create_dir_all(map).map_err(|e| schrijffout(e.to_string()))?;
    let pad = map.join(foto.naam(opname));
    if pad.is_file() {
        return Ok(Some(pad));
    }
    let wit = image::Rgb([255; 3]);
    let mut beeld = RgbImage::from_pixel(foto.breed, foto.hoog, wit);
    let mut leeg = true;
    for groep in foto.stukken().chunks(TAKEN) {
        if stop.load(Ordering::Relaxed) {
            return Err("Gestopt.".to_string());
        }
        let gehaald = bron::tegelijk(groep, |(plek, stuk)| Ok((plek, stuk.haal(laag)?)))
            .map_err(|e| bron::mislukt(&e))?;
        for ((links, boven), stuk) in gehaald {
            if let Some(stuk) = stuk {
                beeld
                    .copy_from(&stuk, links, boven)
                    .map_err(|e| bron::mislukt(&e.to_string()))?;
                leeg = false;
            }
        }
    }
    if leeg {
        return Ok(None);
    }
    bewaar(&beeld, &pad).map_err(schrijffout)?;
    Ok(Some(pad))
}

/// Haalt de foto op en bewaart hem, op een achtergrondtaak.
pub(super) fn haal(vraag: &Vraag) -> Result<Aangewezen, String> {
    let (_, laag) = JAREN[vraag.keuzes[0].min(JAREN.len() - 1)];
    let foto = Foto::van(&vraag.gebied, pixelmaat(vraag.keuzes));
    let nu = bgt::nu();
    let meest_recent = vraag.keuzes[0] == 0;
    let opname = if !meest_recent {
        laag[..4].to_string()
    } else {
        // De datum houdt de bestanden van verschillende jaren uit elkaar.
        foto.jaar_van_actueel(&nu[..4])
            .unwrap_or_else(|| format!("{VAN_ACTUEEL}{}", &nu[..10]))
    };
    let pad = haal_bestand(&foto, laag, &opname, &vraag.map, vraag.stop)?
        .ok_or("Voor dit gebied is er geen luchtfoto. Kies een ander jaar.")?;
    Ok(Aangewezen::Foto(Box::new(FotoOpdracht {
        gebied: vraag.gebied,
        foto,
        pad,
        datum: datum_van(&opname, &foto),
        meest_recent,
    })))
}

/// De plek in `JAREN` van een foto; `None` als het jaar niet te kiezen is.
fn jaarplek(opname: &str) -> Option<usize> {
    let jaar = opname.trim_start_matches(VAN_ACTUEEL).get(..4)?;
    JAREN.iter().position(|(_, laag)| laag.starts_with(jaar))
}

/// Dezelfde plek in een ander jaar. Voor 2021 is er alleen 25 cm; daarna geldt
/// weer de scherpte die de gebruiker het laatst koos.
fn zelfde_plek(foto: &Foto, van: usize, naar: usize, gekozen: usize) -> Foto {
    let gebied = foto.gebied();
    let scherpte = if pixelmaat([van, 0, 0]) == 8 {
        usize::from(foto.cm == 25)
    } else {
        gekozen
    };
    let keuzes = [naar, scherpte, 0];
    let grof = bezwaar(&gebied, keuzes).is_some();
    Foto::van(&gebied, if grof { 25 } else { pixelmaat(keuzes) })
}

/// Haalt voor elke foto het eerstvolgende jaar op dat er is.
fn haal_ander_jaar(
    fotos: &[(Handle, Foto)],
    van: usize,
    ouder: bool,
    map: &Path,
    stop: &AtomicBool,
) -> Result<Aangewezen, String> {
    let gekozen = bron::Bron::Foto.bewaard()[1];
    let jaren: Vec<usize> = if ouder {
        (van + 1..JAREN.len()).collect()
    } else {
        (1..van).rev().collect()
    };
    for naar in jaren {
        let laag = JAREN[naar].1;
        let opname = &laag[..4];
        let mut wissels = Vec::new();
        for (oud, foto) in fotos {
            let foto = zelfde_plek(foto, van, naar, gekozen);
            if let Some(pad) = haal_bestand(&foto, laag, opname, map, stop)? {
                wissels.push(Wissel {
                    oud: *oud,
                    foto,
                    pad,
                    datum: datum_van(opname, &foto),
                });
            }
        }
        if !wissels.is_empty() {
            return Ok(Aangewezen::FotoWissel(wissels));
        }
    }
    let kant = if ouder { "oudere" } else { "nieuwere" };
    Err(format!("Van dit gebied is er geen {kant} luchtfoto."))
}

/// De luchtfoto's in de tekening die van deze plugin zijn.
fn fotos_in(host: &dyn HostApi) -> Vec<(&RasterImage, String, Foto)> {
    host.document()
        .entities()
        .filter_map(|entiteit| match entiteit {
            EntityType::RasterImage(beeld) => {
                let (opname, foto) = Foto::uit_naam(&beeld.file_path)?;
                Some((beeld, opname, foto))
            }
            _ => None,
        })
        .collect()
}

/// Legt alle luchtfoto's onder de rest, ook onder vlakken die net naar achteren
/// zijn gegaan.
pub(super) fn naar_achter(host: &mut dyn HostApi) -> Result<(), String> {
    let fotos: Vec<Handle> = fotos_in(host)
        .iter()
        .map(|(beeld, ..)| beeld.common.handle)
        .collect();
    if fotos.is_empty() {
        return Ok(());
    }
    host.set_draw_order(&fotos, DrawOrderPlacement::Back)
}

impl NlcsOpentoolPlugin {
    /// De datum bij de foto, linksboven erbuiten. Op de laag van de foto: gaat die
    /// uit, dan gaat de datum mee.
    fn foto_met_bijschrift(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        (foto, pad, datum): (&Foto, &Path, &str),
        laag: &str,
    ) -> Vec<EntityType> {
        let units = Self::insert_units(state, host);
        let per_meter = if units == 4 { 1000.0 } else { 1.0 };
        // De grootste teksthoogte van de NLCS: van een hele foto is 2,5 mm niet te lezen.
        let stijl = tekst_stijl_voor(
            units,
            Self::ondergrond_schaal(state),
            TEKST_HOOGTE_OPTIES.len() - 1,
            false,
        )
        .filter(|stijl| Self::ensure_nlcs_tekststijl(stijl, host).is_ok());
        let gebied = foto.gebied();
        // Ook leesbaar als de hele foto in beeld is.
        let letter = stijl
            .as_ref()
            .map_or(per_meter, |stijl| stijl.height_units())
            .max(gebied.maat()[1] / 40.0 * per_meter);
        let mut tekst = Text::with_value(
            format!("{BIJSCHRIFT}{datum}"),
            Vector3::new(
                gebied.min[0] * per_meter,
                gebied.max[1] * per_meter + letter / 2.0,
                0.0,
            ),
        );
        tekst.height = letter;
        if let Some(stijl) = stijl {
            tekst.style = stijl.name.clone();
        }
        tekst.common.layer = laag.to_string();
        tekst.common.color = Color::ByLayer;
        vec![foto.entiteit(pad, per_meter, laag), EntityType::Text(tekst)]
    }

    pub(super) fn teken_foto(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opdracht: FotoOpdracht,
    ) {
        let FotoOpdracht {
            gebied,
            foto,
            pad,
            datum,
            meest_recent,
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
        let nieuw = Self::foto_met_bijschrift(state, host, (&foto, &pad, &datum), &laag);
        let handles = host.add_entities(nieuw);
        if let Err(e) = naar_achter(host) {
            Self::error(
                state,
                host,
                &format!("NLCS Luchtfoto: de foto kon niet naar achteren: {e}."),
            );
        }
        host.end_undo_group();
        host.execute_command(&gebied.zoomopdracht(per_meter));
        Self::toon_foto(state, host);
        if handles.first().is_none_or(|handle| handle.is_null()) {
            return Self::error(
                state,
                host,
                "NLCS Luchtfoto: de foto kon niet worden geplaatst.",
            );
        }
        let recent = if meest_recent {
            ", de meest recente"
        } else {
            ""
        };
        Self::info(
            state,
            host,
            &format!(
                "NLCS Luchtfoto: foto van {datum}{recent} ({} cm), op laag {laag}. Het bestand is \
                 {}; stuur dat mee met de tekening. Bron: Beeldmateriaal Nederland via PDOK, CC \
                 BY 4.0.",
                foto.cm,
                pad.display()
            ),
        );
    }

    /// Een klik op Ouder of Nieuwer: hetzelfde gebied in een ander jaar. Een jaar
    /// dat al eens is opgehaald staat er meteen.
    pub(super) fn wissel_foto(state: &mut PluginState, host: &mut dyn HostApi, ouder: bool) {
        let fotos: Vec<(Handle, String, Foto)> = fotos_in(host)
            .into_iter()
            .map(|(beeld, opname, foto)| (beeld.common.handle, opname, foto))
            .collect();
        let Some(van) = fotos.first().and_then(|(_, opname, _)| jaarplek(opname)) else {
            Self::toon_foto(state, host);
            return Self::error(
                state,
                host,
                "NLCS Luchtfoto: er staat geen luchtfoto in de tekening. Download er eerst een.",
            );
        };
        let Some(sender) = host.plugin_request_sender() else {
            return Self::error(state, host, "NLCS: downloaden kan hier niet.");
        };
        state.wizard.bron = bron::Bron::Foto;
        let stop = Arc::new(AtomicBool::new(false));
        let keuze = Arc::clone(&state.wizard.aangewezen);
        let map = map_voor(host).0;
        host.start_interactive(Box::new(bgt::BgtWacht {
            bron: bron::Bron::Foto,
            stop: Arc::clone(&stop),
        }));
        std::thread::spawn(move || {
            let fotos: Vec<_> = fotos.iter().map(|(h, _, foto)| (*h, *foto)).collect();
            bgt::rond_af(sender.as_ref(), &stop, &keuze, || {
                haal_ander_jaar(&fotos, van, ouder, &map, &stop)
            });
        });
    }

    pub(super) fn zet_andere_foto(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        wissels: Vec<Wissel>,
    ) {
        host.begin_undo_group("NLCS ander jaar luchtfoto");
        let per_meter = if Self::insert_units(state, host) == 4 {
            1000.0
        } else {
            1.0
        };
        for wissel in &wissels {
            let Some(EntityType::RasterImage(oud)) = host.document().get_entity(wissel.oud) else {
                continue;
            };
            let laag = oud.common.layer.clone();
            let mut weg = vec![wissel.oud];
            weg.extend(bijschriften(
                host.document(),
                &wissel.foto.gebied(),
                per_meter,
                &laag,
            ));
            let nieuw = Self::foto_met_bijschrift(
                state,
                host,
                (&wissel.foto, &wissel.pad, &wissel.datum),
                &laag,
            );
            // Eerst de nieuwe: lukt dat niet, dan blijft de oude staan.
            let gelukt = host
                .add_entities(nieuw)
                .first()
                .is_some_and(|handle| !handle.is_null());
            if gelukt {
                host.remove_entities(weg);
            } else {
                Self::error(
                    state,
                    host,
                    "NLCS Luchtfoto: de foto kon niet worden vervangen.",
                );
            }
        }
        if let Err(e) = naar_achter(host) {
            Self::error(
                state,
                host,
                &format!("NLCS Luchtfoto: de foto kon niet naar achteren: {e}."),
            );
        }
        host.end_undo_group();
        Self::toon_foto(state, host);
        if let Some(wissel) = wissels.first() {
            Self::info(
                state,
                host,
                &format!(
                    "NLCS Luchtfoto: foto van {} ({} cm).",
                    wissel.datum, wissel.foto.cm
                ),
            );
        }
    }

    /// Zet op het paneel van wanneer de foto is, of verbergt die regel.
    pub(super) fn toon_foto(state: &mut PluginState, host: &mut dyn HostApi) {
        let eerste = fotos_in(host)
            .first()
            .map(|(_, opname, foto)| (jaarplek(opname), datum_van(opname, foto)));
        let zichtbaar = eerste.is_some();
        let mut zien: HashMap<_, _> = [DATUM, OUDER, NIEUWER]
            .map(|id| (format!("{id}:visible"), DialogValue::Visible(zichtbaar)))
            .into();
        for (id, aan) in [
            (tools::MET_FOTO, zichtbaar),
            (tools::ZONDER_FOTO, !zichtbaar),
        ] {
            zien.insert(id.to_string(), DialogValue::Visible(aan));
        }
        host.update_panel(PANEL_ID, zien);
        state.wizard.foto_strook = zichtbaar;
        if let Some((plek, datum)) = eerste {
            let aan = |aan| DialogValue::Enabled(aan);
            host.update_panel(
                PANEL_ID,
                HashMap::from([
                    (DATUM.to_string(), DialogValue::Text(datum)),
                    (
                        OUDER.to_string(),
                        aan(plek.is_some_and(|plek| plek + 1 < JAREN.len())),
                    ),
                    (NIEUWER.to_string(), aan(plek.is_some_and(|plek| plek > 1))),
                ]),
            );
        }
    }
}

/// De datums die bij een foto op deze plek horen.
fn bijschriften(doc: &CadDocument, gebied: &Gebied, per_meter: f64, laag: &str) -> Vec<Handle> {
    let marge = gebied.maat().map(|m| m * 0.1);
    doc.entities()
        .filter_map(|entiteit| match entiteit {
            EntityType::Text(tekst)
                if tekst.value.starts_with(BIJSCHRIFT) && tekst.common.layer == laag =>
            {
                let plek = [tekst.insertion_point.x, tekst.insertion_point.y];
                (0..2)
                    .all(|i| {
                        let w = plek[i] / per_meter;
                        (gebied.min[i] - marge[i]..=gebied.max[i] + marge[i]).contains(&w)
                    })
                    .then_some(tekst.common.handle)
            }
            _ => None,
        })
        .collect()
}

#[cfg(test)]
pub(super) fn proeffoto() -> FotoOpdracht {
    let gebied = Gebied::rond([121_000.0, 487_000.0], 300.0, 100.0);
    let foto = Foto::van(&gebied, 8);
    FotoOpdracht {
        gebied,
        foto,
        pad: Path::new("/werk/luchtfoto").join(foto.naam("2025")),
        datum: datum_van("2025", &foto),
        meest_recent: false,
    }
}

#[cfg(test)]
pub(super) fn proefwissel(oud: Handle) -> Wissel {
    let foto = zelfde_plek(&proeffoto().foto, 2, 9, 0);
    Wissel {
        oud,
        foto,
        pad: Path::new("/werk/luchtfoto").join(foto.naam("2018")),
        datum: datum_van("2018", &foto),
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

    /// Heen en weer tussen de jaren geeft steeds hetzelfde bestand.
    #[test]
    fn ander_jaar_ligt_precies_gelijk() {
        let scherp = Foto::van(&Gebied::rond([121_000.0, 487_000.0], 333.0, 101.0), 8);
        let grof = zelfde_plek(&scherp, 2, 9, 0);
        assert_eq!((grof.cm, grof.gebied()), (25, scherp.gebied()));
        assert_eq!(zelfde_plek(&grof, 9, 2, 0), scherp);
        assert_eq!(zelfde_plek(&grof, 9, 2, 1).cm, 25);
        let (opname, terug) = Foto::uit_naam(&format!(r"C:\werk\{}", scherp.naam("2025"))).unwrap();
        assert_eq!((opname.as_str(), terug), ("2025", scherp));
        assert_eq!(jaarplek("2025"), Some(2));
        assert_eq!(jaarplek("actueel-2026-12-29"), Some(1));
        assert_eq!(Foto::uit_naam("luchtfoto_van_mij.jpg"), None);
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
