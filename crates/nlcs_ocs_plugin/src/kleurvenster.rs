//! Het venster voor een kleur die niet in het palet van de laagbalk staat: alle
//! 255 ACI-kleuren in een vlak, zoals in BricsCAD. Niet met de kleurkiezer van de
//! host: diens lijst blijft over het venster "Select Color" heen staan, en in een
//! klein venster valt de knop OK daarvan buiten beeld (OCS v2026.53, #6476).
//! Bovendien kan een laag van ons alleen een ACI-kleur krijgen.
//!
//! Losse knoppen krijgen van de host een rand en tussenruimte. Alleen de `Map`
//! (API v95) is een plaatje dat zegt waar er geklikt is; het kleurenvlak is dus
//! een "kaart" van twee tegels. Ze passen precies, zodat slepen of zoomen meteen
//! om een tegel ernaast vraagt; het antwoord daarop zet het vlak terug.

use super::*;
use ocs_plugin_api::dialog::{
    DialogActionResponse, DialogEvent, LonLat, MapTile, MapTileId, MapUpdate, MapView,
};
use std::f64::consts::PI;

const VLAK: &str = "kleur_vlak";
const NUMMER: &str = "kleur_nummer";
const VAKJE: &str = "kleur_gekozen";
const MELDING: &str = "kleur_melding";

const GRIJZEN: [u8; 6] = [250, 251, 252, 253, 254, 255];
/// De rijen van boven naar beneden, als laatste cijfer van de kleur.
const TINTEN: [u8; 10] = [9, 7, 5, 3, 1, 0, 2, 4, 6, 8];

/// Het plaatje is twee vierkante tegels breed, in beeldpunten.
const TEGEL: u32 = 640;
/// Hoe breed een tegel in het venster is. De host tekent hem 256 breed, maal de zoom.
const TEGEL_BEELD: f64 = 320.0;
const TEGEL_ZOOM: u8 = 10;
const TEGEL_PLEK: [u32; 2] = [500, 400];
const RIJ_HOOG: u32 = 54;
const TUSSEN: u32 = 12;
const LIJN: [u8; 3] = [45, 48, 52];
const BREEDTE: f32 = 678.0;

/// Elke kleur met zijn vak: links, boven, rechts, onder.
fn vakken() -> Vec<(u8, [u32; 4])> {
    let breed = 2 * TEGEL;
    let mut uit = Vec::with_capacity(255);
    for (rij, tint) in (0u32..).zip(TINTEN) {
        for kolom in 0..24 {
            let aci = (kolom as u8 + 1) * 10 + tint;
            let x = |k: u32| k * breed / 24;
            uit.push((
                aci,
                [x(kolom), rij * RIJ_HOOG, x(kolom + 1), (rij + 1) * RIJ_HOOG],
            ));
        }
    }
    // Wit staat rechtsonder: daar zet de host een wit vakje voor de bronvermelding.
    let boven = 10 * RIJ_HOOG + TUSSEN;
    for (i, aci) in (0u32..).zip((1..=9).chain(GRIJZEN)) {
        uit.push((aci, [i * breed / 15, boven, (i + 1) * breed / 15, TEGEL]));
    }
    uit
}

fn kleur_op(x: f64, y: f64) -> Option<u8> {
    let binnen = |van: u32, v: f64, tot: u32| f64::from(van) <= v && v < f64::from(tot);
    vakken()
        .into_iter()
        .find(|(_, [l, b, r, o])| binnen(*l, x, *r) && binnen(*b, y, *o))
        .map(|(aci, _)| aci)
}

/// De twee tegels, met een rand om de gekozen kleur.
fn tegels(gekozen: u8) -> Vec<MapTile> {
    let mut beeld = image::RgbImage::from_pixel(2 * TEGEL, TEGEL, image::Rgb(LIJN));
    for (aci, [l, b, r, o]) in vakken() {
        let rgb = NlcsOpentoolPlugin::vulkleur_rgb(Vulkleur::Aci(aci));
        for y in b + 1..o - 1 {
            for x in l + 1..r - 1 {
                let rand = [x - l, y - b, r - 1 - x, o - 1 - y]
                    .into_iter()
                    .min()
                    .unwrap_or(0);
                let kleur = match rand {
                    1..=4 if aci == gekozen => [255; 3],
                    5..=7 if aci == gekozen => [0; 3],
                    // Kleur 7 is wit of zwart, naar de achtergrond.
                    _ if aci == 7 && (x - l) * (o - b) + (y - b) * (r - l) > (r - l) * (o - b) => {
                        [0; 3]
                    }
                    _ => rgb,
                };
                beeld.put_pixel(x, y, image::Rgb(kleur));
            }
        }
    }
    (0..2)
        .map(|i| {
            let mut png = std::io::Cursor::new(Vec::new());
            let deel = image::imageops::crop_imm(&beeld, i * TEGEL, 0, TEGEL, TEGEL).to_image();
            // Schrijven naar het geheugen kan niet misgaan; een lege tegel blijft grijs.
            let _ = deel.write_to(&mut png, image::ImageFormat::Png);
            MapTile {
                id: MapTileId {
                    zoom: TEGEL_ZOOM,
                    x: TEGEL_PLEK[0] + i,
                    y: TEGEL_PLEK[1],
                },
                picture: png.into_inner(),
            }
        })
        .collect()
}

/// Van een beeldpunt van het plaatje naar lengte en breedte op de kaart.
fn naar_kaart(x: f64, y: f64) -> LonLat {
    let wereld = |plek: u32, v: f64| {
        (f64::from(plek) + v / f64::from(TEGEL)) / f64::from(1u32 << TEGEL_ZOOM)
    };
    let breedte = (PI * (1.0 - 2.0 * wereld(TEGEL_PLEK[1], y))).sinh().atan();
    [
        wereld(TEGEL_PLEK[0], x) * 360.0 - 180.0,
        breedte.to_degrees(),
    ]
}

fn van_kaart([lengte, breedte]: LonLat) -> (f64, f64) {
    let punt = |plek: u32, wereld: f64| {
        (wereld * f64::from(1u32 << TEGEL_ZOOM) - f64::from(plek)) * f64::from(TEGEL)
    };
    let y = (1.0 - breedte.to_radians().tan().asinh() / PI) / 2.0;
    (
        punt(TEGEL_PLEK[0], (lengte + 180.0) / 360.0),
        punt(TEGEL_PLEK[1], y),
    )
}

fn uitsnede() -> MapView {
    MapView {
        center: naar_kaart(f64::from(TEGEL), f64::from(TEGEL) / 2.0),
        zoom: f64::from(TEGEL_ZOOM) + (TEGEL_BEELD / 256.0).log2(),
    }
}

pub(super) struct KleurDialoog {
    aci: u8,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl KleurDialoog {
    pub(super) fn new(aci: u8, keuze: Arc<Mutex<Option<Aangewezen>>>) -> Self {
        Self { aci, keuze }
    }

    /// Het vlak op zijn plek, met de rand om de gekozen kleur.
    fn vlak(&self) -> (String, DialogValue) {
        let beeld = MapUpdate {
            tiles: tegels(self.aci),
            view: Some(uitsnede()),
            area: None,
        };
        (VLAK.to_string(), DialogValue::Map(beeld))
    }

    fn melding(&self) -> String {
        let [r, g, b] = NlcsOpentoolPlugin::vulkleur_rgb(Vulkleur::Aci(self.aci));
        match self.aci {
            7 => "Kleur 7 (wit of zwart)".to_string(),
            aci => format!("Kleur {aci} (RGB {r}, {g}, {b})"),
        }
    }

    fn kies(&mut self, aci: u8, met_nummer: bool) -> DialogActionResponse {
        self.aci = aci;
        let vakje = render_kleur_vakje(Vulkleur::Aci(aci));
        let mut values = HashMap::from([
            self.vlak(),
            (VAKJE.to_string(), DialogValue::Sketch(vakje)),
            (MELDING.to_string(), DialogValue::Text(self.melding())),
        ]);
        // Niet terugschrijven terwijl de gebruiker in het veld typt.
        if met_nummer {
            values.insert(NUMMER.to_string(), DialogValue::Text(aci.to_string()));
        }
        DialogActionResponse::UpdateValues(values)
    }
}

fn lees_nummer(waarde: Option<&DialogValue>) -> Option<u8> {
    match waarde {
        Some(DialogValue::Text(tekst)) => tekst.trim().parse().ok().filter(|aci| *aci > 0),
        _ => None,
    }
}

fn geen_nummer() -> DialogActionResponse {
    let tekst = "Vul een nummer in van 1 tot en met 255.".to_string();
    DialogActionResponse::UpdateValues(HashMap::from([(
        MELDING.to_string(),
        DialogValue::Text(tekst),
    )]))
}

impl InteractiveCommand for KleurDialoog {
    fn prompt(&self) -> String {
        "NLCS: kies de kleur van de laag".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        let vast = |breedte: f32, control| DialogControl::Sized {
            controls: vec![control],
            width: ControlWidth::Fixed(breedte),
        };
        // Een half beeldpunt binnen de tegels, anders hoort die ernaast er ook bij.
        let (breed, hoog) = (2.0 * TEGEL_BEELD as f32 - 1.0, TEGEL_BEELD as f32 - 1.0);
        let dialoog = DialogDef::new("Kleur van deze laag")
            .submit_label("Toepassen")
            .cancel_label("Annuleren")
            .width(BREEDTE)
            .validate_on_submit(true)
            .with_control(vast(
                breed,
                DialogControl::Map {
                    id: VLAK.to_string(),
                    height: hoog,
                    view: uitsnede(),
                    area: Vec::new(),
                    credit: String::new(),
                },
            ))
            .with_control(DialogControl::Row {
                controls: vec![
                    DialogControl::Sketch {
                        id: VAKJE.to_string(),
                        width: KLEUR_VAKJE,
                        height: KLEUR_VAKJE,
                        items: render_kleur_vakje(Vulkleur::Aci(self.aci)),
                    },
                    DialogControl::Sized {
                        controls: vec![DialogControl::Label {
                            id: MELDING.to_string(),
                            text: self.melding(),
                            align_h: None,
                        }],
                        width: ControlWidth::Fill(1),
                    },
                    vast(
                        150.0,
                        DialogControl::Text {
                            id: NUMMER.to_string(),
                            label: "Kleurnummer (1 t/m 255)".to_string(),
                            default: self.aci.to_string(),
                        },
                    ),
                ],
                align_h: None,
                align_v: Some(VerticalAlign::Middle),
            });
        Some(dialoog)
    }

    fn on_dialog_action(&mut self, event: DialogEvent) -> DialogActionResponse {
        let id = event.control_id.as_str();
        if (id, event.action.as_str()) == ("accept", "submit") {
            return match lees_nummer(event.current_values.get(NUMMER)) {
                Some(aci) => {
                    self.aci = aci;
                    DialogActionResponse::Submit
                }
                None => geen_nummer(),
            };
        }
        if id == NUMMER {
            return match lees_nummer(event.value.as_ref()) {
                Some(aci) => self.kies(aci, false),
                None => geen_nummer(),
            };
        }
        match (id, event.action.as_str(), event.value) {
            (VLAK, "click", Some(DialogValue::MapPoints(punten))) => {
                let geklikt = punten.first().and_then(|punt| {
                    let (x, y) = van_kaart(*punt);
                    kleur_op(x, y)
                });
                match geklikt {
                    Some(aci) => self.kies(aci, true),
                    None => DialogActionResponse::None,
                }
            }
            // Bij het openen, en als het vlak versleept is.
            (VLAK, "tiles", _) => DialogActionResponse::UpdateValues(HashMap::from([self.vlak()])),
            _ => DialogActionResponse::None,
        }
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        if !matches!(antwoord, DialogResponse::Submitted(_)) {
            return CommandStep::Cancel;
        }
        let kleur = CadColor::Index(self.aci);
        *self.keuze.lock().unwrap() = Some(Aangewezen::Kleur(kleur));
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gebeurtenis(id: &str, actie: &str, nummer: &str) -> DialogEvent {
        let tekst = DialogValue::Text(nummer.to_string());
        DialogEvent {
            control_id: id.to_string(),
            action: actie.to_string(),
            value: Some(tekst.clone()),
            current_values: HashMap::from([(NUMMER.to_string(), tekst)]),
        }
    }

    fn klik(x: f64, y: f64) -> DialogEvent {
        DialogEvent {
            control_id: VLAK.to_string(),
            action: "click".to_string(),
            value: Some(DialogValue::MapPoints(vec![naar_kaart(x, y)])),
            current_values: HashMap::new(),
        }
    }

    #[test]
    fn elke_kleur_heeft_een_vak_dat_een_klik_herkent() {
        let mut alle = Vec::new();
        for (aci, [l, b, r, o]) in vakken() {
            assert!(r <= 2 * TEGEL && o <= TEGEL);
            let (x, y) = van_kaart(naar_kaart(f64::from(l + r) / 2.0, f64::from(b + o) / 2.0));
            assert_eq!(kleur_op(x, y), Some(aci));
            alle.push(aci);
        }
        alle.sort_unstable();
        assert_eq!(alle, (1..=255).collect::<Vec<u8>>());
        // In de strook ertussen ligt geen kleur.
        assert_eq!(kleur_op(5.0, f64::from(10 * RIJ_HOOG + 3)), None);
    }

    #[test]
    fn het_plaatje_toont_de_kleuren_en_de_keuze() {
        let tegel = |gekozen| {
            let t = tegels(gekozen).remove(0);
            image::load_from_memory(&t.picture).unwrap().to_rgb8()
        };
        // Vak van kleur 10: eerste kolom, zesde rij.
        let (x, y) = (26, 5 * RIJ_HOOG + 27);
        assert_eq!(tegel(5).get_pixel(x, y).0, [255, 0, 0]);
        assert_eq!(tegel(5).get_pixel(3, y).0, [255, 0, 0]);
        assert_eq!(tegel(10).get_pixel(3, y).0, [255, 255, 255]);
        assert_eq!(tegel(10).dimensions(), (TEGEL, TEGEL));
    }

    #[test]
    fn klikken_typen_en_toepassen() {
        let keuze = Arc::new(Mutex::new(None));
        let mut dialoog = KleurDialoog::new(7, Arc::clone(&keuze));
        // Kolom 15, zesde rij: de volle tint 150.
        let DialogActionResponse::UpdateValues(beeld) =
            dialoog.on_dialog_action(klik(760.0, 300.0))
        else {
            panic!("een klik werkt het venster bij");
        };
        assert_eq!(beeld[NUMMER], DialogValue::Text("150".to_string()));
        assert!(matches!(&beeld[VLAK], DialogValue::Map(m) if m.tiles.len() == 2));
        // Verslepen vraagt om tegels; het antwoord zet het vlak terug.
        let DialogActionResponse::UpdateValues(beeld) =
            dialoog.on_dialog_action(gebeurtenis(VLAK, "tiles", ""))
        else {
            panic!("slepen zet het vlak terug");
        };
        assert!(matches!(&beeld[VLAK], DialogValue::Map(m) if m.view == Some(uitsnede())));

        // Een nummer dat niet bestaat, sluit het venster niet.
        for fout in ["", "0", "256", "rood"] {
            let antwoord = dialoog.on_dialog_action(gebeurtenis("accept", "submit", fout));
            assert!(
                matches!(antwoord, DialogActionResponse::UpdateValues(_)),
                "{fout}"
            );
        }
        let antwoord = dialoog.on_dialog_action(gebeurtenis("accept", "submit", "153"));
        assert!(matches!(antwoord, DialogActionResponse::Submit));
        dialoog.on_dialog_response(DialogResponse::Submitted(HashMap::new()));
        let gekozen = keuze.lock().unwrap().take();
        assert!(matches!(
            gekozen,
            Some(Aangewezen::Kleur(CadColor::Index(153)))
        ));

        dialoog.on_dialog_response(DialogResponse::Cancelled);
        assert!(keuze.lock().unwrap().is_none());
    }
}
