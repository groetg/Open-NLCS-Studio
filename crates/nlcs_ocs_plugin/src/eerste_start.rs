//! De vraag naar de bedrijfsmap bij de eerste start: een venster dat een keer
//! komt, en daarna een melding boven in het paneel voor wie op Later klikt.

use super::instellingen::{
    kaart, knop, meldingregel, teken, teken_aan, Teken, ICOON_BEDRIJF, TEKEN_MAAT,
};
use super::*;
use ocs_plugin_api::dialog::{DialogActionResponse, DialogEvent, TextStyle};

/// Opent het venster ook als de vraag al eens gesteld is.
pub(super) const CMD_VRAAG: &str = "NLCS_BEDRIJFSMAP";
pub(super) const CMD_ZONDER: &str = "NLCS_BEDRIJFSMAP_ZONDER";
/// De melding in het paneel.
const GROEP: &str = "bedrijf_vraag";
pub(super) const NU: &str = "bedrijf_vraag_nu";
pub(super) const ZONDER: &str = "bedrijf_vraag_zonder";

const KEUZE: &str = "start_keuze";
const MAP: &str = "start_map";
const STATUS: &str = "start";
const TERUG: &str = "start_terug";
const UITLEG: &str = "start_uitleg";
const KIES_EEN_MAP: &str = "Kies een map met Bladeren.";

/// Wat de gebruiker eerder antwoordde. Is er een bedrijfsmap, dan telt dit niet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stand {
    NietGevraagd,
    Later,
    Zonder,
}

fn stand_path() -> PathBuf {
    settings_dir().join("bedrijfsmap-vraag.txt")
}

fn stand() -> Stand {
    match std::fs::read_to_string(stand_path()) {
        Ok(tekst) if tekst.trim() == "zonder" => Stand::Zonder,
        Ok(_) => Stand::Later,
        Err(_) => Stand::NietGevraagd,
    }
}

fn bewaar_stand(tekst: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(settings_dir())?;
    std::fs::write(stand_path(), tekst)
}

/// De gebruiker heeft gekozen om zonder bedrijfsmap te werken.
pub(super) fn onthoud_zonder() -> std::io::Result<()> {
    bewaar_stand("zonder")
}

/// Het antwoord uit `StartVraag`.
pub(super) enum Antwoord {
    /// Een ingerichte map, zoals hij in het veld stond.
    Map(String),
    Zonder,
    Later,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pagina {
    Vraag,
    Kiezen,
    Inrichten,
}

pub(super) struct StartVraag {
    pagina: Pagina,
    antwoord: Antwoord,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl StartVraag {
    pub(super) fn new(keuze: Arc<Mutex<Option<Aangewezen>>>) -> Self {
        Self {
            pagina: Pagina::Vraag,
            antwoord: Antwoord::Later,
            keuze,
        }
    }

    /// De host kiest de hoogte bij de eerste pagina en houdt die (OCS v2026.53). Die
    /// moet dus de langste zijn.
    fn venster(&self) -> DialogDef {
        let info = |text: &str| DialogControl::InfoText {
            text: text.to_string(),
            align_h: None,
        };
        let map = || DialogControl::FolderPicker {
            id: MAP.to_string(),
            label: "Map".to_string(),
            default_path: String::new(),
        };
        let kop = |titel, uitleg| kaart("start_kop", titel, uitleg, ICOON_BEDRIJF, Vec::new());
        let mut dialoog = DialogDef::new("Open NLCS Studio")
            .cancel_label("Later")
            .width(480.0)
            .validate_on_submit(true);
        let (label, controls) = match self.pagina {
            Pagina::Vraag => (
                "Verder",
                vec![
                    kop(
                        "Welkom bij Open NLCS Studio",
                        "Nog één keuze en u kunt tekenen",
                    ),
                    info(
                        "In een bedrijfsmap staan de tekenafspraken voor iedereen: objecten, \
                         symbolen, kleuren en de legenda.",
                    ),
                    DialogControl::RadioGroup {
                        id: KEUZE.to_string(),
                        label: "Heeft uw bedrijf een bedrijfsmap?".to_string(),
                        options: [
                            "Ja, die map is er al",
                            "Nog niet, ik ga hem inrichten (voor de beheerder)",
                            "Nee, ik werk zonder bedrijfsmap",
                        ]
                        .map(String::from)
                        .to_vec(),
                        default_index: 0,
                        horizontal: false,
                    },
                    knop(UITLEG, "Uitleg over de bedrijfsmap (PDF)", None),
                    info("Later wijzigen kan altijd, in het paneel bij Instellingen."),
                ],
            ),
            Pagina::Kiezen => (
                "Klaar",
                vec![
                    kop("Kies de bedrijfsmap", "Vraag uw beheerder waar hij staat"),
                    map(),
                    meldingregel(STATUS, KIES_EEN_MAP),
                    info(
                        "Op het netwerk, of een map van SharePoint, OneDrive of Nextcloud op deze \
                         computer.",
                    ),
                    knop(TERUG, "Terug", None),
                ],
            ),
            Pagina::Inrichten => (
                "Inrichten",
                vec![
                    kop(
                        "Richt de bedrijfsmap in",
                        "Eén keer, daarna kan iedereen hem kiezen",
                    ),
                    map(),
                    meldingregel(STATUS, KIES_EEN_MAP),
                    info(
                        "Let op de rechten: tekenaars alleen lezen, beheerders wijzigen. Wie in de \
                         map mag schrijven, is beheerder.",
                    ),
                    DialogControl::Row {
                        controls: vec![
                            knop(TERUG, "Terug", None),
                            knop(UITLEG, "Lees eerst de uitleg (PDF)", None),
                        ],
                        align_h: None,
                        align_v: None,
                    },
                ],
            ),
        };
        dialoog = dialoog.submit_label(label);
        for control in controls {
            dialoog = dialoog.with_control(control);
        }
        for (id, waarde) in teken_aan(STATUS, Teken::Neutraal) {
            if waarde == DialogValue::Visible(false) {
                dialoog = dialoog.hidden(id);
            }
        }
        dialoog
    }

    fn ga_naar(&mut self, pagina: Pagina) -> DialogActionResponse {
        self.pagina = pagina;
        DialogActionResponse::ReplaceDialog(Box::new(self.venster()))
    }

    /// Verder, Klaar of Inrichten.
    fn bevestig(&mut self, velden: &HashMap<String, DialogValue>) -> DialogActionResponse {
        if self.pagina == Pagina::Vraag {
            return match velden.get(KEUZE) {
                Some(DialogValue::Choice { index: 1, .. }) => self.ga_naar(Pagina::Inrichten),
                Some(DialogValue::Choice { index: 2, .. }) => {
                    self.antwoord = Antwoord::Zonder;
                    DialogActionResponse::Submit
                }
                _ => self.ga_naar(Pagina::Kiezen),
            };
        }
        let tekst = match velden.get(MAP) {
            Some(DialogValue::FilePath(tekst) | DialogValue::Text(tekst)) => tekst.as_str(),
            _ => "",
        };
        if self.pagina == Pagina::Inrichten {
            if let Some(map) = bedrijf::pad_uit_tekst(tekst).filter(|map| map.is_dir()) {
                if let Err(reden) = bedrijf::richt_in(&map) {
                    return meld(Teken::LetOp, format!("Dit lukt niet: {reden}"));
                }
            }
        }
        let (teken, melding) = beoordeel(tekst, self.pagina);
        if teken != Teken::Goed {
            return meld(teken, melding);
        }
        self.antwoord = Antwoord::Map(tekst.trim().to_string());
        DialogActionResponse::Submit
    }
}

fn meld(teken: Teken, melding: String) -> DialogActionResponse {
    let mut values = HashMap::from(teken_aan(STATUS, teken));
    values.insert(format!("{STATUS}_melding"), DialogValue::Text(melding));
    DialogActionResponse::UpdateValues(values)
}

/// Wat er van een map te zeggen valt, op een regel: het venster groeit niet mee.
/// `Goed` betekent: te gebruiken zoals hij is.
fn beoordeel(tekst: &str, pagina: Pagina) -> (Teken, String) {
    let Some(map) = bedrijf::pad_uit_tekst(tekst) else {
        return (Teken::LetOp, KIES_EEN_MAP.to_string());
    };
    if !map.is_dir() {
        return (Teken::LetOp, "Deze map is niet te vinden.".to_string());
    }
    if bedrijf::is_ingericht(&map) {
        return (Teken::Goed, format!("Gevonden: {}.", bedrijfsinhoud(&map)));
    }
    let melding = match pagina {
        Pagina::Inrichten => "Met Inrichten maakt u hier de bedrijfsmap van.",
        _ => "Dit is nog geen bedrijfsmap. Vraag uw beheerder.",
    };
    (Teken::LetOp, melding.to_string())
}

impl InteractiveCommand for StartVraag {
    fn prompt(&self) -> String {
        "NLCS: kies of u met een bedrijfsmap werkt".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        Some(self.venster())
    }

    fn on_dialog_action(&mut self, event: DialogEvent) -> DialogActionResponse {
        match (event.control_id.as_str(), event.action.as_str()) {
            ("accept", "submit") => self.bevestig(&event.current_values),
            (TERUG, "click") => self.ga_naar(Pagina::Vraag),
            (UITLEG, "click") => match (instellingen::open_uitleg(), self.pagina) {
                // De eerste pagina heeft geen regel voor een melding; de PDF
                // staat ook onder Instellingen.
                (Err(reden), Pagina::Inrichten) => meld(Teken::LetOp, reden),
                _ => DialogActionResponse::None,
            },
            (MAP, _) => match event.value {
                Some(DialogValue::FilePath(tekst) | DialogValue::Text(tekst)) => {
                    let (teken, melding) = beoordeel(&tekst, self.pagina);
                    meld(teken, melding)
                }
                _ => DialogActionResponse::None,
            },
            _ => DialogActionResponse::None,
        }
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        let gekozen = match antwoord {
            DialogResponse::Submitted(_) => std::mem::replace(&mut self.antwoord, Antwoord::Later),
            DialogResponse::Cancelled => Antwoord::Later,
        };
        *self.keuze.lock().unwrap() = Some(Aangewezen::Bedrijfsmap(gekozen));
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// De melding boven in de tab Tekenen; `toon_melding` bepaalt of hij er staat.
pub(super) fn paneelmelding() -> DialogControl {
    DialogControl::Fields {
        id: GROEP.to_string(),
        title: None,
        controls: vec![
            DialogControl::Row {
                controls: vec![
                    DialogControl::Sized {
                        controls: vec![teken("bedrijf_vraag_teken", Teken::LetOp)],
                        width: ControlWidth::Fixed(TEKEN_MAAT),
                    },
                    DialogControl::Sized {
                        controls: vec![DialogControl::StyledText {
                            text: "De bedrijfsmap is nog niet ingesteld.".to_string(),
                            style: TextStyle::Strong,
                            align_h: None,
                        }],
                        width: ControlWidth::Fill(1),
                    },
                ],
                align_h: None,
                align_v: Some(VerticalAlign::Middle),
            },
            DialogControl::Row {
                controls: vec![
                    DialogControl::StyledButton {
                        id: NU.to_string(),
                        label: "Nu instellen".to_string(),
                        style: ButtonStyle::Primary,
                        // Met commando: een venster vanuit een paneelmelding kan bij
                        // de starttab uitkomen, zie `kleur_ander`.
                        action: Some(CMD_VRAAG.to_string()),
                        align_h: None,
                        width: None,
                    },
                    knop(ZONDER, "Ik werk zonder", None),
                ],
                align_h: None,
                align_v: None,
            },
        ],
        collapsed: false,
    }
}

pub(super) fn melding_zichtbaar() -> (String, DialogValue) {
    let aan = bedrijfsmap().is_none() && stand() == Stand::Later;
    (GROEP.to_string(), DialogValue::Visible(aan))
}

impl NlcsOpentoolPlugin {
    /// Stelt de vraag als dat nog nooit gebeurd is. Aanroepen als het paneel in
    /// beeld komt: dan staat er zeker een tekening voor, en zonder tekening
    /// toont de host geen venster.
    pub(super) fn vraag_bedrijfsmap(state: &mut PluginState, host: &mut dyn HostApi) {
        if state.wizard.bedrijf_gevraagd
            || bedrijfsmap().is_some()
            || stand() != Stand::NietGevraagd
        {
            return;
        }
        Self::open_bedrijfsvraag(state, host);
    }

    pub(super) fn open_bedrijfsvraag(state: &mut PluginState, host: &mut dyn HostApi) {
        state.wizard.bedrijf_gevraagd = true;
        host.start_interactive(Box::new(StartVraag::new(state.wizard.aangewezen.clone())));
    }

    pub(super) fn bedrijfsmap_beantwoord(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        antwoord: Antwoord,
    ) {
        let bewaard = match antwoord {
            Antwoord::Map(map) => {
                state.wizard.bedrijf_veld = map;
                Self::kies_bedrijfsmap(state, host, false);
                let melding = format!("NLCS bedrijfsmap: {}", state.wizard.bedrijf_melding);
                Self::info(state, host, &melding);
                Ok(())
            }
            Antwoord::Zonder => onthoud_zonder(),
            // Wie eerder "zonder" koos en het venster nu sluit, houdt die keuze.
            Antwoord::Later if stand() == Stand::Zonder => Ok(()),
            Antwoord::Later => bewaar_stand("later"),
        };
        if let Err(e) = bewaard {
            Self::error(state, host, &format!("NLCS: uw keuze is niet bewaard: {e}"));
        }
        Self::toon_bedrijf(state, host);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gebeurtenis(id: &str, actie: &str, waarde: Option<DialogValue>) -> DialogEvent {
        DialogEvent {
            control_id: id.to_string(),
            action: actie.to_string(),
            value: waarde.clone(),
            current_values: waarde
                .map(|waarde| {
                    let id = if matches!(waarde, DialogValue::Choice { .. }) {
                        KEUZE
                    } else {
                        MAP
                    };
                    HashMap::from([(id.to_string(), waarde)])
                })
                .unwrap_or_default(),
        }
    }

    fn keuze(index: usize) -> Option<DialogValue> {
        Some(DialogValue::Choice {
            index,
            text: String::new(),
        })
    }

    fn vraag() -> (StartVraag, Arc<Mutex<Option<Aangewezen>>>) {
        let gedeeld = Arc::default();
        (StartVraag::new(Arc::clone(&gedeeld)), gedeeld)
    }

    fn klaar(mut vraag: StartVraag, gedeeld: &Mutex<Option<Aangewezen>>) -> Antwoord {
        vraag.on_dialog_response(DialogResponse::Submitted(HashMap::new()));
        match gedeeld.lock().unwrap().take() {
            Some(Aangewezen::Bedrijfsmap(antwoord)) => antwoord,
            _ => panic!("geen antwoord"),
        }
    }

    #[test]
    fn zonder_bedrijfsmap_is_meteen_klaar() {
        let (mut v, gedeeld) = vraag();
        let uit = v.on_dialog_action(gebeurtenis("accept", "submit", keuze(2)));
        assert_eq!(uit, DialogActionResponse::Submit);
        assert!(matches!(klaar(v, &gedeeld), Antwoord::Zonder));
    }

    #[test]
    fn een_tekenaar_kan_alleen_een_ingerichte_map_kiezen() {
        let map = settings_dir().join("bedrijf");
        std::fs::create_dir_all(&map).unwrap();
        let pad = || Some(DialogValue::FilePath(map.display().to_string()));
        let (mut v, gedeeld) = vraag();
        let uit = v.on_dialog_action(gebeurtenis("accept", "submit", keuze(0)));
        assert!(matches!(uit, DialogActionResponse::ReplaceDialog(_)));
        for waarde in [None, pad()] {
            let uit = v.on_dialog_action(gebeurtenis("accept", "submit", waarde));
            assert!(matches!(uit, DialogActionResponse::UpdateValues(_)));
        }
        // Kiezen richt niets in.
        assert_eq!(std::fs::read_dir(&map).unwrap().count(), 0);

        bedrijf::richt_in(&map).unwrap();
        let uit = v.on_dialog_action(gebeurtenis("accept", "submit", pad()));
        assert_eq!(uit, DialogActionResponse::Submit);
        assert!(matches!(klaar(v, &gedeeld), Antwoord::Map(p) if p == map.display().to_string()));
        let _ = std::fs::remove_dir_all(settings_dir());
    }

    #[test]
    fn een_beheerder_richt_de_map_in() {
        let map = settings_dir().join("bedrijf");
        std::fs::create_dir_all(&map).unwrap();
        let pad = || Some(DialogValue::FilePath(map.display().to_string()));
        let (mut v, gedeeld) = vraag();
        v.on_dialog_action(gebeurtenis("accept", "submit", keuze(1)));
        // Alleen kiezen doet nog niets met de map.
        v.on_dialog_action(gebeurtenis(MAP, "pick", pad()));
        assert!(!bedrijf::is_ingericht(&map));
        let uit = v.on_dialog_action(gebeurtenis("accept", "submit", pad()));
        assert_eq!(uit, DialogActionResponse::Submit);
        assert!(bedrijf::is_ingericht(&map));
        assert!(matches!(klaar(v, &gedeeld), Antwoord::Map(_)));
        let _ = std::fs::remove_dir_all(settings_dir());
    }
}
