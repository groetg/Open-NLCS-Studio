//! Het venster voor een kleur die niet in het palet van de laagbalk staat: alle
//! 255 ACI-kleuren. Niet met de kleurkiezer van de host: diens lijst blijft over
//! het venster "Select Color" heen staan, en in een klein venster valt de knop
//! OK daarvan buiten beeld (gezien in OCS v2026.53). Bovendien kan een laag van
//! ons alleen een ACI-kleur krijgen.

use super::*;
use ocs_plugin_api::dialog::{DialogActionResponse, DialogEvent};

const NUMMER: &str = "kleur_nummer";
const VAKJE: &str = "kleur_gekozen";
const MELDING: &str = "kleur_melding";
/// Een vakje zonder tint: de basiskleuren en de grijzen.
const LOS: &str = "kleur_los_";
const TINT: &str = "kleur_tint_";
const VARIANT: &str = "kleur_variant_";

const GRIJZEN: [u8; 6] = [250, 251, 252, 253, 254, 255];
/// De host zet 20 pixels om een plaatje heen en 8 tussen twee knoppen; zo passen
/// er twaalf op een rij.
const MAAT: f32 = 18.0;
const BREEDTE: f32 = 600.0;

/// De tinten 10, 20, ... 240.
fn tinten() -> impl Iterator<Item = u8> {
    (1..=24).map(|n| n * 10)
}

/// De tien varianten van een tint: eerst de volle, dan de lichte.
fn varianten(tint: u8) -> impl Iterator<Item = u8> {
    [0, 2, 4, 6, 8, 1, 3, 5, 7, 9]
        .into_iter()
        .map(move |n| tint + n)
}

fn tint_van(aci: u8) -> Option<u8> {
    (10..250).contains(&aci).then_some(aci / 10 * 10)
}

pub(super) struct KleurDialoog {
    aci: u8,
    /// Van welke tint de varianten te zien zijn.
    tint: u8,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl KleurDialoog {
    pub(super) fn new(aci: u8, keuze: Arc<Mutex<Option<Aangewezen>>>) -> Self {
        Self {
            aci,
            tint: tint_van(aci).unwrap_or(10),
            keuze,
        }
    }

    fn beeld(&self, met_nummer: bool) -> HashMap<String, DialogValue> {
        let mut values: HashMap<_, _> = (10..250)
            .map(|aci| {
                let aan = tint_van(aci) == Some(self.tint);
                (format!("{VARIANT}{aci}"), DialogValue::Visible(aan))
            })
            .collect();
        let vakje = render_kleur_vakje(Vulkleur::Aci(self.aci));
        values.insert(VAKJE.to_string(), DialogValue::Sketch(vakje));
        values.insert(MELDING.to_string(), DialogValue::Text(self.melding()));
        // Niet terugschrijven terwijl de gebruiker in het veld typt.
        if met_nummer {
            values.insert(NUMMER.to_string(), DialogValue::Text(self.aci.to_string()));
        }
        values
    }

    fn melding(&self) -> String {
        format!("Gekozen: kleur {}", self.aci)
    }

    fn kies(&mut self, aci: u8, met_nummer: bool) -> DialogActionResponse {
        self.aci = aci;
        self.tint = tint_van(aci).unwrap_or(self.tint);
        DialogActionResponse::UpdateValues(self.beeld(met_nummer))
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

fn rij(begin: &str, kleuren: impl Iterator<Item = u8>) -> DialogControl {
    DialogControl::Row {
        controls: kleuren
            .map(|aci| DialogControl::ImageButton {
                id: format!("{begin}{aci}"),
                label: None,
                svg: kleur_svg(aci),
                height: Some(MAAT),
                action: None,
            })
            .collect(),
        align_h: None,
        align_v: None,
    }
}

impl InteractiveCommand for KleurDialoog {
    fn prompt(&self) -> String {
        "NLCS: kies de kleur van de laag".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        let kop = |text: &str| DialogControl::InfoText {
            text: text.to_string(),
            align_h: None,
        };
        let tint: Vec<u8> = tinten().collect();
        let mut dialoog = DialogDef::new("Kleur van deze laag")
            .submit_label("Toepassen")
            .cancel_label("Annuleren")
            .width(BREEDTE)
            .validate_on_submit(true)
            .with_control(kop("Basiskleuren en grijzen"))
            .with_control(rij(LOS, 1..=9))
            .with_control(rij(LOS, GRIJZEN.into_iter()))
            .with_control(kop("Andere kleuren: kies eerst een tint"))
            .with_control(rij(TINT, tint[..12].iter().copied()))
            .with_control(rij(TINT, tint[12..].iter().copied()))
            .with_control(kop("En dan hoe donker of licht"))
            .with_control(rij(VARIANT, tinten().flat_map(varianten)))
            .with_control(DialogControl::Text {
                id: NUMMER.to_string(),
                label: "Of typ het kleurnummer (1 t/m 255)".to_string(),
                default: self.aci.to_string(),
            })
            .with_control(DialogControl::Row {
                controls: vec![
                    DialogControl::Sketch {
                        id: VAKJE.to_string(),
                        width: KLEUR_VAKJE,
                        height: KLEUR_VAKJE,
                        items: render_kleur_vakje(Vulkleur::Aci(self.aci)),
                    },
                    DialogControl::Label {
                        id: MELDING.to_string(),
                        text: self.melding(),
                        align_h: None,
                    },
                ],
                align_h: None,
                align_v: Some(VerticalAlign::Middle),
            });
        for aci in (1..=9).chain(GRIJZEN) {
            dialoog = dialoog.tooltip(format!("{LOS}{aci}"), format!("Kleur {aci}"));
        }
        for aci in 10..250 {
            let id = format!("{VARIANT}{aci}");
            dialoog = dialoog.tooltip(id.clone(), format!("Kleur {aci}"));
            if tint_van(aci) != Some(self.tint) {
                dialoog = dialoog.hidden(id);
            }
        }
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
        let geklikt = [LOS, TINT, VARIANT]
            .iter()
            .find_map(|begin| id.strip_prefix(begin)?.parse().ok());
        match geklikt {
            Some(aci) => self.kies(aci, true),
            None => DialogActionResponse::None,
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

    #[test]
    fn elke_kleur_heeft_een_vakje() {
        let mut alle: Vec<u8> = (1..=9).chain(GRIJZEN).collect();
        alle.extend(tinten().flat_map(varianten));
        alle.sort_unstable();
        assert_eq!(alle, (1..=255).collect::<Vec<u8>>());
    }

    #[test]
    fn klikken_typen_en_toepassen() {
        let keuze = Arc::new(Mutex::new(None));
        let mut dialoog = KleurDialoog::new(7, Arc::clone(&keuze));
        let DialogActionResponse::UpdateValues(beeld) =
            dialoog.on_dialog_action(gebeurtenis("kleur_tint_150", "click", "7"))
        else {
            panic!("een klik werkt het venster bij");
        };
        assert_eq!(beeld["kleur_variant_153"], DialogValue::Visible(true));
        assert_eq!(beeld["kleur_variant_13"], DialogValue::Visible(false));
        assert_eq!(beeld[NUMMER], DialogValue::Text("150".to_string()));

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
