//! Ondergrond opmaken: geeft een bestaande ondergrond de opmaak die de gebruiker
//! of het bedrijf wil, bijvoorbeeld alles grijs met groene straatnamen. Volgt
//! na het downloaden van de BGT, en kan ook los.

use super::*;
use acadrust::entities::{Text, TextHorizontalAlignment, TextVerticalAlignment};
use nlcs_core::bgt;
use serde::{Deserialize, Serialize};

pub(super) const CMD_ONDERGROND: &str = "NLCS_ONDERGROND_OPMAKEN";
/// Een huis en een boom op een lijn, met een kwast.
pub(super) const ICOON_ONDERGROND: &str = r##"<path d="M3 19.5H21M4.5 19.5V11.5L8.5 8L12.5 11.5V19.5"/><path stroke="#5fbf5f" d="M17.3 19.5V14.5M17.3 14.5a3.2 3.2 0 1 0-.01 0"/>"##;
/// De eerste schaal zonder Annotatief; de ondergrond heeft een vaste schaal.
const EERSTE_SCHAAL: usize = 1;
const RAND: Color = {
    let [r, g, b] = bgt::RANDKLEUR;
    Color::Rgb { r, g, b }
};
const WIT: Color = Color::Rgb {
    r: 255,
    g: 255,
    b: 255,
};

/// De eigen standaard van een gebruiker of bedrijf. Wat in een ouder bestand
/// ontbreekt, krijgt de standaardwaarde.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Opmaak {
    /// Kleuren zoals PDOK ze toont; anders krijgt alles `kleur`.
    pub in_kleur: bool,
    /// ACI-kleur als `in_kleur` uit staat.
    pub kleur: u8,
    pub vlakken: bool,
    pub straatnamen: bool,
    pub straat_hoogte: String,
    pub straat_kleur: u8,
    pub huisnummers: bool,
}

impl Default for Opmaak {
    fn default() -> Self {
        Self {
            in_kleur: true,
            kleur: 252,
            vlakken: false,
            straatnamen: true,
            straat_hoogte: "T35".to_string(),
            straat_kleur: 3,
            huisnummers: true,
        }
    }
}

fn eigen_pad() -> PathBuf {
    settings_dir().join("ondergrond.json")
}

fn vlakken_pad() -> PathBuf {
    settings_dir().join("bgt-vlakken.txt")
}

/// Onthoudt de keuze voor de volgende download, ook na een herstart.
pub(super) fn onthoud_vlakken(aan: bool) -> std::io::Result<()> {
    std::fs::create_dir_all(settings_dir())?;
    std::fs::write(vlakken_pad(), if aan { "ja\n" } else { "nee\n" })
}

fn bedrijfspad(map: &Path) -> PathBuf {
    map.join("ondergrond").join("opmaak.json")
}

fn lees(pad: &Path) -> Option<Opmaak> {
    serde_json::from_str(&std::fs::read_to_string(pad).ok()?).ok()
}

fn schrijf(pad: &Path, opmaak: &Opmaak) -> Result<(), String> {
    let json = serde_json::to_string_pretty(opmaak).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(pad.parent().unwrap_or(pad))
        .and_then(|()| std::fs::write(pad, json))
        .map_err(|e| format!("de opmaak kon niet worden bewaard: {e}."))
}

impl Opmaak {
    /// Zonder eigen keuze: wat het bedrijf heeft afgesproken, en anders de
    /// standaard van Open NLCS Studio.
    pub(super) fn standaard() -> Self {
        lees(&bedrijfspad(&bedrijfskopie_dir())).unwrap_or_default()
    }

    /// Of er vlakken mee moeten met een download: de laatste keuze van de
    /// gebruiker, en anders de standaard.
    pub(super) fn vlakken_bij_download() -> bool {
        std::fs::read_to_string(vlakken_pad())
            .map_or_else(|_| Self::laad().vlakken, |keuze| keuze.trim() == "ja")
    }

    pub(super) fn laad() -> Self {
        lees(&eigen_pad()).unwrap_or_else(Self::standaard)
    }

    fn hoogte_index(&self) -> usize {
        TEKST_HOOGTE_OPTIES
            .iter()
            .position(|optie| optie.code == self.straat_hoogte)
            .unwrap_or(2)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Bewaren {
    Nee,
    Eigen,
    Bedrijf,
}

/// Wat er in het venster is gekozen.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Opdracht {
    pub opmaak: Opmaak,
    pub schaal_index: usize,
    bewaren: Bewaren,
}

/// De knoppen en velden van beide vensters. Bij een download is de vraag naar de
/// vlakken al gesteld.
pub(super) fn velden(
    opmaak: &Opmaak,
    schaal_index: usize,
    beheer: bool,
    vraag_vlakken: bool,
) -> Vec<DialogControl> {
    let vink = |id: &str, label: &str, default: bool| DialogControl::Checkbox {
        id: id.to_string(),
        label: label.to_string(),
        default,
    };
    let kleur = |id: &str, label: &str, aci: u8| DialogControl::CadColorPicker {
        id: id.to_string(),
        label: label.to_string(),
        default: CadColor::Index(aci),
    };
    let keuze =
        |id: &str, label: &str, options: Vec<String>, default_index: usize| DialogControl::Choice {
            id: id.to_string(),
            label: label.to_string(),
            options,
            default_index,
        };
    let groep = |id: &str, titel: &str, controls: Vec<DialogControl>| DialogControl::Fields {
        id: id.to_string(),
        title: Some(titel.to_string()),
        controls,
        collapsed: false,
    };
    let mut bewaren = vec![
        "Alleen deze keer".to_string(),
        "Bewaar als mijn standaard".to_string(),
    ];
    if beheer {
        bewaren.push("Bewaar als standaard voor het hele bedrijf".to_string());
    }
    vec![
        groep(
            "opm_kleuren",
            "Kleuren",
            vec![
                keuze(
                    "opm_in_kleur",
                    "Ondergrond",
                    vec!["In kleur".to_string(), "Alles in één kleur".to_string()],
                    usize::from(!opmaak.in_kleur),
                ),
                kleur("opm_kleur", "Die ene kleur", opmaak.kleur),
            ]
            .into_iter()
            .chain(vraag_vlakken.then(|| {
                vink(
                    "opm_vlakken",
                    "Gevulde vlakken tonen (alleen in kleur)",
                    opmaak.vlakken,
                )
            }))
            .collect(),
        ),
        groep(
            "opm_namen",
            "Namen en nummers",
            vec![
                vink("opm_straatnamen", "Straatnamen", opmaak.straatnamen),
                keuze(
                    "opm_straat_hoogte",
                    "Hoogte",
                    TEKST_HOOGTE_OPTIES
                        .iter()
                        .map(|optie| {
                            let mm = format!("{:.1}", optie.height_mm).replace('.', ",");
                            format!("{} ({mm} mm)", optie.code)
                        })
                        .collect(),
                    opmaak.hoogte_index(),
                ),
                kleur("opm_straat_kleur", "Kleur", opmaak.straat_kleur),
                vink("opm_huisnummers", "Huisnummers", opmaak.huisnummers),
            ],
        ),
        groep(
            "opm_maten",
            "Maten",
            vec![keuze(
                "opm_schaal",
                "Schaal van de tekening",
                SCHAAL_UI[EERSTE_SCHAAL..]
                    .iter()
                    .map(|(label, _)| label.to_string())
                    .collect(),
                schaal_index.saturating_sub(EERSTE_SCHAAL),
            )],
        ),
        keuze("opm_bewaren", "Deze keuzes", bewaren, 0),
        DialogControl::Button {
            id: "opm_standaard".to_string(),
            label: "Zet de standaard terug".to_string(),
            action: None,
            align_h: None,
            width: None,
        },
    ]
}

/// De waarden voor de knop "Zet de standaard terug".
pub(super) fn standaardwaarden() -> HashMap<String, DialogValue> {
    let opmaak = Opmaak::standaard();
    let keuze = |index| DialogValue::Choice {
        index,
        text: String::new(),
    };
    [
        ("opm_in_kleur", keuze(usize::from(!opmaak.in_kleur))),
        (
            "opm_kleur",
            DialogValue::CadColor(CadColor::Index(opmaak.kleur)),
        ),
        ("opm_vlakken", DialogValue::Bool(opmaak.vlakken)),
        ("opm_straatnamen", DialogValue::Bool(opmaak.straatnamen)),
        ("opm_straat_hoogte", keuze(opmaak.hoogte_index())),
        (
            "opm_straat_kleur",
            DialogValue::CadColor(CadColor::Index(opmaak.straat_kleur)),
        ),
        ("opm_huisnummers", DialogValue::Bool(opmaak.huisnummers)),
    ]
    .into_iter()
    .map(|(id, waarde)| (id.to_string(), waarde))
    .collect()
}

/// De waarden in een groep komen als groep terug; hier staan ze naast elkaar.
fn plat(velden: &HashMap<String, DialogValue>) -> HashMap<&str, &DialogValue> {
    let mut uit = HashMap::new();
    for (id, waarde) in velden {
        match waarde {
            DialogValue::Fields(groep) => uit.extend(plat(groep)),
            _ => {
                uit.insert(id.as_str(), waarde);
            }
        }
    }
    uit
}

pub(super) fn uit_velden(velden: &HashMap<String, DialogValue>) -> Opdracht {
    let velden = plat(velden);
    let basis = Opmaak::default();
    let index = |id: &str| match velden.get(id) {
        Some(DialogValue::Choice { index, .. }) => Some(*index),
        _ => None,
    };
    let vink = |id: &str, anders: bool| match velden.get(id) {
        Some(DialogValue::Bool(aan)) => *aan,
        _ => anders,
    };
    let kleur = |id: &str, anders: u8| match velden.get(id) {
        Some(DialogValue::CadColor(kleur)) => NlcsOpentoolPlugin::cadkleur_naar_aci(*kleur)
            .and_then(|aci| u8::try_from(aci).ok())
            .unwrap_or(anders),
        _ => anders,
    };
    Opdracht {
        opmaak: Opmaak {
            in_kleur: index("opm_in_kleur") != Some(1),
            kleur: kleur("opm_kleur", basis.kleur),
            vlakken: vink("opm_vlakken", basis.vlakken),
            straatnamen: vink("opm_straatnamen", basis.straatnamen),
            straat_hoogte: index("opm_straat_hoogte")
                .and_then(|i| TEKST_HOOGTE_OPTIES.get(i))
                .map_or(basis.straat_hoogte, |optie| optie.code.to_string()),
            straat_kleur: kleur("opm_straat_kleur", basis.straat_kleur),
            huisnummers: vink("opm_huisnummers", basis.huisnummers),
        },
        schaal_index: (index("opm_schaal").unwrap_or(0) + EERSTE_SCHAAL).min(SCHAAL_UI.len() - 1),
        bewaren: match index("opm_bewaren") {
            Some(1) => Bewaren::Eigen,
            Some(2) => Bewaren::Bedrijf,
            _ => Bewaren::Nee,
        },
    }
}

struct OndergrondDialoog {
    opmaak: Opmaak,
    schaal_index: usize,
    beheer: bool,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for OndergrondDialoog {
    fn prompt(&self) -> String {
        "NLCS: kies de opmaak van de ondergrond".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        let mut dialoog = DialogDef::new("Ondergrond opmaken")
            .submit_label("Toepassen")
            .cancel_label("Annuleren")
            .width(460.0)
            .with_control(DialogControl::InfoText {
                text: "Dit geldt voor de bestaande ondergrond in deze tekening: de lagen van OG \
                       met status Bestaand, met de bomen en het straatmeubilair."
                    .to_string(),
                align_h: None,
            });
        for veld in velden(&self.opmaak, self.schaal_index, self.beheer, true) {
            dialoog = dialoog.with_control(veld);
        }
        Some(dialoog)
    }

    fn on_dialog_action(
        &mut self,
        event: ocs_plugin_api::dialog::DialogEvent,
    ) -> ocs_plugin_api::dialog::DialogActionResponse {
        use ocs_plugin_api::dialog::DialogActionResponse as Antwoord;
        match event.control_id.as_str() {
            "opm_standaard" => Antwoord::UpdateValues(standaardwaarden()),
            _ => Antwoord::None,
        }
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(velden) = antwoord else {
            return CommandStep::Cancel;
        };
        *self.keuze.lock().unwrap() = Some(Aangewezen::Ondergrond(uit_velden(&velden)));
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// Een laag van de bestaande ondergrond.
pub(super) fn ondergrondlaag(naam: &str) -> Option<LayerName> {
    LayerName::parse(naam)
        .ok()
        .filter(|laag| laag.status == "B" && bgt::is_ondergrond(&laag.hoofdgroep, &laag.object))
}

/// De kleur van een laag met kleur `eigenlijk`, als er wel of geen gevulde
/// vlakken onder liggen.
pub(super) fn kleur_in_beeld(laag: &LayerName, eigenlijk: Color, gevuld: bool) -> Color {
    match eigenlijk {
        // Rode huisnummers vallen weg op de rode panden van PDOK.
        _ if gevuld && laag.object == bgt::HUISNUMMER => WIT,
        // Kleur 7 is wit op een donkere achtergrond en valt dan weg op de witte
        // wegen en erven. PDOK geeft randen donkergrijs.
        Color::Index(7) if gevuld => RAND,
        kleur => kleur,
    }
}

/// Een tekst met het midden op `plek`.
pub(super) fn tekst(waarde: &str, plek: Vector3, hoek: f64, laag: &str) -> Text {
    let mut tekst = Text::new();
    tekst.common.layer = laag.to_string();
    tekst.value = waarde.to_string();
    tekst.insertion_point = plek;
    tekst.alignment_point = Some(plek);
    tekst.rotation = hoek;
    tekst.horizontal_alignment = TextHorizontalAlignment::Center;
    tekst.vertical_alignment = TextVerticalAlignment::Middle;
    tekst
}

impl NlcsOpentoolPlugin {
    /// De schaal waarmee een ondergrondvenster begint: die van de tool, en bij
    /// Annotatief 1:500.
    pub(super) fn ondergrond_schaal(state: &PluginState) -> usize {
        match state.wizard.schaal_index {
            index if (EERSTE_SCHAAL..SCHAAL_UI.len()).contains(&index) => index,
            _ => SCHAAL_UI
                .iter()
                .position(|(_, noemer)| *noemer == Some("500"))
                .unwrap_or(EERSTE_SCHAAL),
        }
    }

    pub(super) fn start_ondergrond(state: &mut PluginState, host: &mut dyn HostApi) {
        *state.wizard.aangewezen.lock().unwrap() = None;
        if !host
            .document()
            .layers
            .iter()
            .any(|laag| ondergrondlaag(&laag.name).is_some())
        {
            return Self::error(
                state,
                host,
                "NLCS ondergrond: in deze tekening staat geen ondergrond met status Bestaand. \
                 Download eerst de BGT.",
            );
        }
        let vlakken = Self::toont_vlakken(host);
        host.start_interactive(Box::new(OndergrondDialoog {
            opmaak: Opmaak {
                vlakken,
                ..Opmaak::laad()
            },
            schaal_index: Self::ondergrond_schaal(state),
            beheer: state.wizard.bedrijf_beheer,
            keuze: Arc::clone(&state.wizard.aangewezen),
        }));
    }

    pub(super) fn bewaar_opmaak(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opdracht: &Opdracht,
    ) {
        let bewaard = match opdracht.bewaren {
            Bewaren::Nee => return,
            Bewaren::Eigen => schrijf(&eigen_pad(), &opdracht.opmaak)
                .map(|()| "De opmaak van de ondergrond is bewaard als uw standaard."),
            Bewaren::Bedrijf => Self::beheerde_map(state)
                .ok_or_else(|| "u kunt de bedrijfsmap niet wijzigen.".to_string())
                .and_then(|map| schrijf(&bedrijfspad(&map), &opdracht.opmaak))
                .map(|()| {
                    // Anders gaat de oude eigen keuze van de beheerder voor.
                    let _ = std::fs::remove_file(eigen_pad());
                    Self::werk_bedrijf_nu_bij(state, host);
                    "De opmaak van de ondergrond is bewaard voor het hele bedrijf."
                }),
        };
        match bewaard {
            Ok(melding) => Self::info(state, host, melding),
            Err(e) => Self::error(state, host, &format!("NLCS ondergrond: {e}")),
        }
    }

    pub(super) fn maak_ondergrond_op(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opdracht: &Opdracht,
    ) {
        Self::bewaar_opmaak(state, host, opdracht);
        host.begin_undo_group("NLCS ondergrond opmaken");
        Self::pas_opmaak_toe(state, host, &opdracht.opmaak, opdracht.schaal_index);
        host.end_undo_group();
        Self::info(state, host, "NLCS ondergrond: de opmaak is toegepast.");
    }

    /// Staan er al gevulde vlakken in beeld?
    pub(super) fn toont_vlakken(host: &dyn HostApi) -> bool {
        host.document().layers.iter().any(|laag| {
            !laag.is_off()
                && ondergrondlaag(&laag.name).is_some_and(|l| l.variant.as_deref() == Some("V"))
        })
    }

    pub(super) fn pas_opmaak_toe(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opmaak: &Opmaak,
        schaal_index: usize,
    ) {
        let units = Self::insert_units(state, host);
        Self::zet_straatnamen(state, host, opmaak, units, schaal_index);
        Self::zet_huisnummers(state, host, units, schaal_index);
        Self::zet_symbolen(host, units, schaal_index);

        let lagen: Vec<(String, LayerName, Color)> = host
            .document()
            .layers
            .iter()
            .filter_map(|laag| Some((laag.name.clone(), ondergrondlaag(&laag.name)?, laag.color)))
            .collect();
        let een_kleur = Color::from_index(i16::from(opmaak.kleur));
        let gevuld = opmaak.in_kleur && opmaak.vlakken;
        for (naam, laag, nu) in lagen {
            let vulling = laag.variant.as_deref() == Some("V");
            let straatnaam = laag.object == bgt::STRAATNAAM;
            let kleur = if straatnaam {
                Some(Color::from_index(i16::from(opmaak.straat_kleur)))
            } else if vulling {
                None
            } else if !opmaak.in_kleur {
                Some(een_kleur)
            } else {
                // Eerder door Opmaken gekleurd: terug naar de kleur van de NLCS of
                // de afspraak. Een laag met een andere kleur blijft zoals hij is.
                let eigenlijk = if nu == een_kleur || nu == RAND || nu == WIT {
                    status::spec_voor(&laag, "B").and_then(|spec| {
                        let store = eigen_keuzes(&spec, &override_store_path());
                        Self::lijn_keuzes(&spec, &store)
                            .map(|(_, _, geldt)| Color::from_index(geldt.kleur.value as i16))
                    })
                } else {
                    Some(nu)
                };
                eigenlijk
                    .map(|kleur| kleur_in_beeld(&laag, kleur, gevuld))
                    .filter(|kleur| *kleur != nu)
            };
            let uit = if vulling {
                Some(!gevuld)
            } else if straatnaam {
                Some(!opmaak.straatnamen)
            } else if laag.object == bgt::HUISNUMMER {
                Some(!opmaak.huisnummers)
            } else {
                None
            };
            if kleur.is_none() && uit.is_none() {
                continue;
            }
            let config = LayerConfig {
                name: naam.clone(),
                color: kleur,
                off: uit,
                ..Default::default()
            };
            if let Err(e) = host.table_operation(TableOperation::LayerModify { config }) {
                Self::error(
                    state,
                    host,
                    &format!("NLCS ondergrond: laag '{naam}' kon niet worden aangepast: {e}."),
                );
            }
        }
        let stijl = stijl::Stijl::laad();
        Self::zet_stijl(state, host, &stijl, &stijl, opmaak.in_kleur, schaal_index);
        Self::update_panel_preview(state, host);
    }

    /// Zet de straatnamen op de laag, in de stijl en op de hoogte van de opmaak.
    fn zet_straatnamen(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opmaak: &Opmaak,
        units: i16,
        schaal_index: usize,
    ) {
        let mut teksten: Vec<Text> = host
            .document()
            .entities()
            .filter_map(|e| match e {
                EntityType::Text(tekst) => Some(tekst),
                _ => None,
            })
            .filter(|t| {
                ondergrondlaag(&t.common.layer).is_some_and(|l| l.object == bgt::STRAATNAAM)
            })
            .cloned()
            .collect();
        let Some(eerste) = teksten.first() else {
            return;
        };
        let Some(stijl) = tekst_stijl_voor(units, schaal_index, opmaak.hoogte_index(), false)
        else {
            return;
        };
        let Some(mut laag) = ondergrondlaag(&eerste.common.layer) else {
            return;
        };
        laag.variant = Some(opmaak.straat_hoogte.clone());
        let Some(spec) = status::spec_voor(&laag, "B") else {
            return;
        };
        let naam = spec.layer_name.clone();
        if !Self::maak_laag_van(state, host, spec, None, false) {
            return;
        }
        if let Err(e) = Self::ensure_nlcs_tekststijl(&stijl, host) {
            return Self::error(state, host, &format!("NLCS ondergrond: {e}."));
        }
        for tekst in &mut teksten {
            tekst.common.layer = naam.clone();
            tekst.common.layer_handle = None;
            tekst.style = stijl.name.clone();
            tekst.height = stijl.height_units();
        }
        host.update_entities(teksten.into_iter().map(EntityType::Text).collect());
    }

    /// De huisnummers in de NLCS-letter, op de kleinste hoogte.
    fn zet_huisnummers(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        units: i16,
        schaal_index: usize,
    ) {
        let Some(stijl) = tekst_stijl_voor(units, schaal_index, 0, false) else {
            return;
        };
        let hoogte = stijl.height_units();
        let teksten: Vec<EntityType> = host
            .document()
            .entities()
            .filter_map(|e| match e {
                EntityType::Text(tekst) => Some(tekst),
                _ => None,
            })
            .filter(|t| {
                ondergrondlaag(&t.common.layer).is_some_and(|l| l.object == bgt::HUISNUMMER)
                    && (t.style != stijl.name || (t.height - hoogte).abs() > 1e-9)
            })
            .cloned()
            .map(|mut tekst| {
                tekst.style = stijl.name.clone();
                tekst.height = hoogte;
                EntityType::Text(tekst)
            })
            .collect();
        if teksten.is_empty() {
            return;
        }
        if let Err(e) = Self::ensure_nlcs_tekststijl(&stijl, host) {
            return Self::error(state, host, &format!("NLCS ondergrond: {e}."));
        }
        host.update_entities(teksten);
    }

    /// Symbolen met een vaste maat op papier volgen de schaal. Een symbool op ware
    /// grootte blijft zoals het is.
    fn zet_symbolen(host: &mut dyn HostApi, units: i16, schaal_index: usize) {
        let symbolen: Vec<EntityType> = host
            .document()
            .entities()
            .filter_map(|e| match e {
                EntityType::Insert(blok) => Some(blok),
                _ => None,
            })
            .filter(|blok| ondergrondlaag(&blok.common.layer).is_some())
            .filter_map(|blok| {
                let naam = symboolnaam_van_blok(&blok.block_name);
                if !naam.ends_with("-SO") {
                    return None;
                }
                let (factor, _) = Self::schaalfactor_bij(schaal_index, naam, units, 0);
                ((blok.x_scale() - factor).abs() > 1e-9)
                    .then(|| EntityType::Insert(blok.clone().with_uniform_scale(factor)))
            })
            .collect();
        if !symbolen.is_empty() {
            host.update_entities(symbolen);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Het venster geeft velden in een groep genest terug.
    #[test]
    fn keuzes_uit_een_groep() {
        let binnen = HashMap::from([
            ("opm_huisnummers".to_string(), DialogValue::Bool(false)),
            ("opm_vlakken".to_string(), DialogValue::Bool(true)),
        ]);
        let velden = HashMap::from([("groep".to_string(), DialogValue::Fields(binnen))]);
        let opmaak = uit_velden(&velden).opmaak;
        assert_eq!((opmaak.huisnummers, opmaak.vlakken), (false, true));
    }

    #[test]
    fn vlakken_staan_standaard_uit() {
        assert!(!Opmaak::default().vlakken);
        let oud: Opmaak = serde_json::from_str(r#"{"in_kleur":false}"#).unwrap();
        assert!(!oud.vlakken && !oud.in_kleur && oud.straatnamen);
    }
}
