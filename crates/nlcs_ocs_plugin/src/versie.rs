//! De versies van de NLCS naast elkaar. Alles wat in de tabellen opzoekt
//! (`snapshot`, `object_tree`, `hoofdgroep_codes`, ...) kijkt naar de actieve
//! versie: die van de tekening die voor staat ([`volg_tekening`]), behalve
//! binnen [`met_versie`].
//!
//! Een versie erbij: zet de tabellen in `data/`, en voeg een regel toe in
//! `build.rs` en in [`VERSIES`].

use super::*;
use ocs_plugin_api::host::XRecordEntry;
use std::cell::Cell;

pub(super) struct Versie {
    /// Zo staat de keuze in de tekening. Niet wijzigen.
    pub(super) sleutel: &'static str,
    pub(super) naam: &'static str,
    /// De tag van nl-digigo/NLCS waar de tabellen van zijn.
    pub(super) uitgave: &'static str,
    pub(super) json: &'static str,
    pub(super) lijntypes: &'static str,
    /// Welke symbolen bij welk object horen.
    pub(super) koppelingen: &'static str,
    /// Map onder `symbolen` met wat anders is dan in de grote bibliotheek (die
    /// is van [`BIBLIOTHEEK`]).
    pub(super) eigen_symbolen: Option<&'static str>,
}

pub(super) static VERSIES: [Versie; 2] = [
    Versie {
        sleutel: "5.0.2",
        naam: "NLCS 5.0.2",
        uitgave: "v5.02def-clean",
        json: include_str!(concat!(env!("OUT_DIR"), "/nlcs_snapshot_5.0.2.json")),
        lijntypes: include_str!("../../../data/nlcs-5.0.2/lijntypes/NLCS-5.0.lin"),
        koppelingen: include_str!("../data/object_symbolen_5.0.2.tsv"),
        eigen_symbolen: Some("nlcs-5.0.2"),
    },
    Versie {
        sleutel: "5.2",
        naam: "NLCS 5.2",
        uitgave: "5.2.2-acceptance",
        json: include_str!(concat!(env!("OUT_DIR"), "/nlcs_snapshot_5.2.json")),
        lijntypes: include_str!("../../../data/nlcs/lijntypes/NLCS-concept-5-2_linetypes.lin"),
        koppelingen: include_str!("../data/object_symbolen.tsv"),
        eigen_symbolen: None,
    },
];

/// De versie van `data/nlcs`, en dus van de grote bibliotheek met symbolen.
pub(super) const BIBLIOTHEEK: usize = 1;

/// Voor een nieuwe tekening, zolang de gebruiker niets anders kiest: de versie
/// die nu geldt. Wordt 1 zodra digiGO 5.2 actueel maakt (verwacht 2 maart 2027).
#[cfg(not(test))]
const fn standaard() -> usize {
    0
}

/// De meeste tests gaan over 5.2. `NLCS_VERSIE=5.0.2 cargo test` draait ze met
/// een andere versie; dan vallen de tests af die een waarde uit 5.2 noemen.
#[cfg(test)]
fn standaard() -> usize {
    static VERSIE: OnceLock<usize> = OnceLock::new();
    *VERSIE.get_or_init(|| {
        let sleutel = std::env::var("NLCS_VERSIE").unwrap_or_default();
        let gevonden = VERSIES.iter().position(|v| v.sleutel == sleutel);
        gevonden.unwrap_or(BIBLIOTHEEK)
    })
}

const WOORDENBOEK: [&str; 1] = ["OPEN_NLCS_STUDIO"];
const RECORD: &str = "NLCS_VERSIE";

thread_local! {
    /// Alleen binnen [`met_versie`].
    static TIJDELIJK: Cell<Option<usize>> = const { Cell::new(None) };
}

/// De versie van de tekening die voor staat, voor alle threads.
#[cfg(not(test))]
fn basis(nieuw: Option<usize>) -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static BASIS: AtomicUsize = AtomicUsize::new(standaard());
    if let Some(nieuw) = nieuw {
        BASIS.store(nieuw, Ordering::SeqCst);
    }
    BASIS.load(Ordering::SeqCst)
}

/// Elke test heeft zijn eigen tekening, op zijn eigen thread.
#[cfg(test)]
fn basis(nieuw: Option<usize>) -> usize {
    thread_local! {
        static BASIS: Cell<usize> = Cell::new(standaard());
    }
    if let Some(nieuw) = nieuw {
        BASIS.set(nieuw);
    }
    BASIS.get()
}

pub(super) fn actief() -> usize {
    TIJDELIJK.get().unwrap_or_else(|| basis(None))
}

/// Neemt de versie van de tekening die voor staat over. Geeft `true` als dat een
/// andere is dan daarvoor.
pub(super) fn volg_tekening(host: &dyn HostApi) -> bool {
    let versie = van_tekening(host).unwrap_or_else(voor_nieuwe_tekening);
    let anders = versie != basis(None);
    basis(Some(versie));
    anders
}

fn standaard_path() -> PathBuf {
    settings_dir().join("nlcs-versie.txt")
}

/// De versie voor een tekening waar nog geen versie in staat.
pub(super) fn voor_nieuwe_tekening() -> usize {
    std::fs::read_to_string(standaard_path())
        .ok()
        .and_then(|tekst| VERSIES.iter().position(|v| v.sleutel == tekst.trim()))
        .unwrap_or_else(standaard)
}

pub(super) fn bewaar_voor_nieuwe_tekening(versie: usize) -> std::io::Result<()> {
    std::fs::create_dir_all(settings_dir())?;
    std::fs::write(standaard_path(), VERSIES[versie].sleutel)
}

/// Voert `doe` uit met `versie` als actieve versie, op deze thread.
pub(super) fn met_versie<T>(versie: usize, doe: impl FnOnce() -> T) -> T {
    /// Zet de vorige versie ook terug als `doe` afbreekt.
    struct Terug(Option<usize>);
    impl Drop for Terug {
        fn drop(&mut self) {
            TIJDELIJK.set(self.0);
        }
    }
    let _terug = Terug(TIJDELIJK.replace(Some(versie)));
    doe()
}

/// Iets dat per versie een keer wordt opgebouwd.
pub(super) struct PerVersie<T>([OnceLock<T>; VERSIES.len()]);

impl<T> PerVersie<T> {
    pub(super) const fn new() -> Self {
        Self([const { OnceLock::new() }; VERSIES.len()])
    }

    pub(super) fn get_or_init(&self, bouw: impl FnOnce() -> T) -> &T {
        self.0[actief()].get_or_init(bouw)
    }

    #[cfg(test)]
    pub(super) fn get(&self) -> Option<&T> {
        self.0[actief()].get()
    }
}

/// De symbolen uit 5.2 die onze tools plaatsen en in 5.0.2 anders heten.
const SYMBOLEN_502: [(&str, &str); 12] = [
    ("SGR-BOOM-SO", "SGR-BOOM_01"),
    (
        "SIE-MEUBILAIR_ANTIPARKEERVOORZIENING_PARKEERBEUGEL-SO",
        "SIE-WEG_PARKEERMAATREGEL_PARKEERBEUGEL",
    ),
    ("SIE-MEUBILAIR_BAK_DRINKBAK-SO", "SIE-WATER_DRINKBAK-SO"),
    ("SIE-MEUBILAIR_FIETSENREK-SO", "SIE-WEG_FIETSREK-SO"),
    ("SIE-MEUBILAIR_FIETSKLUIS-SO", "SIE-FIETSENKLUIS-SO"),
    ("SIE-MEUBILAIR_LICHTMAST-SO", "SIE-WEG_LICHTMAST-SO"),
    ("SIE-MEUBILAIR_ZITBANK-SO", "SIE-WEG_ZITBANK_ZONDER_LEUNING"),
    ("SRI-HULP_ONTSTOPPINGSSTUK-SO", "SRI-HULP_ONTSTOP-SO"),
    ("SRI-KOLK-SO", "SRI-KOLK_STRAAT-SO"),
    ("SRI-PUT_DWA-SO", "SRI-PUT_VWA-SO"),
    (
        "SRI-UITLAATCONSTRUCTIE_UITSTROOMVOORZIENING-SO",
        "SRI-UITSTROOMBAK-SO",
    ),
    ("SVV-MARKERING_BETONNING-SO", "SVV-BETONNING-SO"),
];

/// De naam van een symbool uit 5.2 in de actieve versie.
pub(super) fn symboolnaam(naam: &str) -> &str {
    if actief() == BIBLIOTHEEK {
        return naam;
    }
    SYMBOLEN_502
        .iter()
        .find(|(nieuw, _)| *nieuw == naam)
        .map_or(naam, |(_, oud)| oud)
}

/// De naam van een object uit 5.2 in de actieve versie. Een object dat in 5.2
/// een andere naam kreeg, heeft nog hetzelfde nummer (24 objecten).
pub(super) fn objectnaam(hoofdgroep: &str, naam: &str) -> String {
    let boom = nlcs_boom();
    if actief() == BIBLIOTHEEK || boom.op_naam(hoofdgroep, naam).is_some() {
        return naam.to_string();
    }
    // Bestaat niet in 5.0.2, ook niet onder hetzelfde nummer.
    let anders = match (hoofdgroep, naam) {
        // Het dwarsprofiel gebruikt voor specie al de arcering van zandcement.
        ("VH", "FUNDERING_STELSPECIE") => "FUNDERING_ZANDCEMENTSTABILISATIE",
        ("IE", "MEUBILAIR_ANTIPARKEERVOORZIENING") => "MEUBILAIR_WEGMEUBILAIR_PARKEERMAATREGEL",
        ("IE", "MEUBILAIR_FIETSENREK") => "MEUBILAIR_WEGMEUBILAIR_FIETSENREK",
        ("IE", "MEUBILAIR_FIETSKLUIS") => "FIETSENKLUIS",
        ("IE", "MEUBILAIR_GELEIDECONSTRUCTIE") => "MEUBILAIR",
        ("IE", "CONSTRUCTIEVE AFSCHEIDING") => "TERREINAFSCHEIDING",
        ("IE", "CONSTRUCTIEVE AFSCHEIDING_HEKWERK") => "TERREINAFSCHEIDING_KUNSTMATIG_HEKWERK",
        ("IE", "CONSTRUCTIEVE AFSCHEIDING_HEKWERK_RASTERHEKWERK") => {
            "TERREINAFSCHEIDING_KUNSTMATIG_RASTERHEKWERK"
        }
        ("IE", "CONSTRUCTIEVE AFSCHEIDING_MUUR") => "TERREINAFSCHEIDING_KUNSTMATIG_MUUR",
        _ => "",
    };
    if !anders.is_empty() {
        return anders.to_string();
    }
    met_versie(BIBLIOTHEEK, nlcs_boom)
        .op_naam(hoofdgroep, naam)
        .and_then(|obj| boom.get(&obj.id))
        .filter(|obj| obj.hoofdgroep == hoofdgroep)
        .map_or_else(|| naam.to_string(), |obj| obj.omschrijving.clone())
}

/// Andersom: de naam in 5.2 van een object dat de BGT-tool heeft getekend. De
/// stijl van de ondergrond rekent met die namen.
pub(super) fn bgt_objectnaam(hoofdgroep: &str, naam: String) -> String {
    static NAMEN: PerVersie<HashMap<(String, String), &'static str>> = PerVersie::new();
    if actief() == BIBLIOTHEEK {
        return naam;
    }
    let namen = NAMEN.get_or_init(|| {
        let alle = nlcs_core::bgt::onderdelen();
        alle.iter()
            .map(|plek| {
                let hier = objectnaam(plek.hoofdgroep, plek.object);
                ((plek.hoofdgroep.to_string(), hier), plek.object)
            })
            .filter(|((_, hier), _)| alle.iter().all(|plek| plek.object != hier))
            .collect()
    });
    match namen.get(&(hoofdgroep.to_string(), naam.clone())) {
        Some(nieuw) => nieuw.to_string(),
        None => naam,
    }
}

/// Een laag van onze eigen tools, met de objectnaam van de actieve versie.
pub(super) fn laagnaam(naam: &str) -> String {
    if actief() == BIBLIOTHEEK {
        return naam.to_string();
    }
    LayerName::parse(naam).map_or_else(
        |_| naam.to_string(),
        |laag| {
            let object = objectnaam(&laag.hoofdgroep, &laag.object);
            LayerName { object, ..laag }.to_layer_string()
        },
    )
}

/// De versie die in de tekening is vastgelegd.
pub(super) fn van_tekening(host: &dyn HostApi) -> Option<usize> {
    let record = host.read_xrecord(&WOORDENBOEK, RECORD).ok()?;
    let sleutel = record.first()?.value.as_string()?;
    VERSIES.iter().position(|versie| versie.sleutel == sleutel)
}

pub(super) fn bewaar_in_tekening(host: &mut dyn HostApi, versie: usize) -> Result<(), String> {
    let record = vec![XRecordEntry::string(1, VERSIES[versie].sleutel)];
    match host.read_xrecord(&WOORDENBOEK, RECORD) {
        Ok(_) => host.update_xrecord(&WOORDENBOEK, RECORD, record),
        Err(_) => host.create_xrecord(&WOORDENBOEK, RECORD, record),
    }
    .map(|_| ())
}

const KEUZE_TEKENING: &str = "nlcs_versie_tekening";
const KEUZE_NIEUW: &str = "nlcs_versie_nieuw";

/// Commando's die iets op een NLCS-laag zetten. Daarvoor moet vaststaan volgens
/// welke versie de tekening is; de knoppen onder de boom horen hier ook bij.
pub(super) const TEKENT: [&str; 15] = [
    CMD_ARCERING_START,
    CMD_VLAKVULLING_START,
    CMD_TEKST_START,
    CMD_MAATVOERING_START,
    CMD_SYMBOOL_OBJECT_INVOEGEN,
    talud::CMD_TALUD,
    status::CMD_STATUS_WIJZIGEN,
    legenda::CMD_LEGENDA,
    dwarsprofiel::CMD_VO,
    dwarsprofiel::CMD_DO,
    klic::CMD_KLIC,
    bgt::CMD_BGT,
    bron::CMD_KADASTER,
    bron::CMD_RIOOL,
    bron::CMD_AHN,
];

fn namen() -> Vec<String> {
    VERSIES.iter().map(|v| v.naam.to_string()).collect()
}

/// De kaart in de tab Instellingen.
pub(super) fn kaart() -> DialogControl {
    let keuze = |id: &str, label: &str| DialogControl::Choice {
        id: id.to_string(),
        label: label.to_string(),
        options: namen(),
        default_index: standaard(),
    };
    instellingen::kaart(
        "nlcs_versie_groep",
        "Versie van de NLCS",
        "5.0.2 is geldend, 5.2 is een acceptatieversie",
        r##"<path d="M12 5l7 3.5-7 3.5-7-3.5zM5 12.2l7 3.5 7-3.5M5 15.9l7 3.5 7-3.5"/>"##,
        vec![
            keuze(KEUZE_TEKENING, "Deze tekening"),
            keuze(KEUZE_NIEUW, "Nieuwe tekeningen"),
            DialogControl::InfoText {
                text: "De keuze wordt in de tekening bewaard. Wat er al getekend is, verandert \
                       niet mee."
                    .to_string(),
                align_h: None,
            },
        ],
    )
}

/// Vraagt eenmalig naar de versie van een tekening waar al NLCS-lagen in staan.
struct VersieDialoog {
    commando: String,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for VersieDialoog {
    fn prompt(&self) -> String {
        "NLCS: kies de versie van deze tekening".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        let info = |text: &str| DialogControl::InfoText {
            text: text.to_string(),
            align_h: None,
        };
        Some(
            DialogDef::new("Versie van de NLCS")
                .submit_label("Verder")
                .cancel_label("Annuleren")
                .with_control(info(
                    "In deze tekening staan al NLCS-lagen, maar niet volgens welke versie van de \
                     NLCS. Kies de versie waarmee u verder tekent.",
                ))
                .with_control(DialogControl::RadioGroup {
                    id: KEUZE_TEKENING.to_string(),
                    label: "Versie".to_string(),
                    options: namen(),
                    default_index: voor_nieuwe_tekening(),
                    horizontal: false,
                })
                .with_control(info(
                    "De keuze wordt in de tekening bewaard. Wijzigen kan in het paneel, bij \
                     Instellingen.",
                )),
        )
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(velden) = antwoord else {
            return CommandStep::Cancel;
        };
        let versie = match velden.get(KEUZE_TEKENING) {
            Some(DialogValue::Choice { index, .. }) => *index,
            _ => voor_nieuwe_tekening(),
        };
        let commando = std::mem::take(&mut self.commando);
        *self.keuze.lock().unwrap() = Some(Aangewezen::Versie(versie, commando));
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

impl NlcsOpentoolPlugin {
    /// Neemt de versie van de tekening die voor staat over, en ververst het
    /// paneel als dat een andere is.
    pub(super) fn volg_versie(state: &mut PluginState, host: &mut dyn HostApi) {
        // De vakdisciplines staan als nummer in de lijst, en 5.2 heeft er een
        // meer; onthoud dus de letters.
        let wizard = &state.wizard;
        let letters = [wizard.discipline_index, wizard.visibility_discipline_index]
            .map(|index| discipline_codes().get(index));
        if !volg_tekening(host) {
            return;
        }
        let [gekozen, zichtbaar] = letters.map(|letters| {
            let zelfde =
                |code: &String| Some(code) == letters || (letters.is_none() && code == "WE");
            let codes = discipline_codes();
            codes
                .iter()
                .position(zelfde)
                .or_else(|| codes.iter().position(|code| code == "WE"))
                .unwrap_or(0)
        });
        state.wizard.discipline_index = gekozen;
        state.wizard.visibility_discipline_index = zichtbaar;
        if !state.wizard.paneel_getoond {
            return;
        }
        host.update_panel(
            PANEL_ID,
            HashMap::from([(
                "discipline".to_string(),
                DialogValue::ChoiceOptions {
                    options: discipline_labels(),
                    selected_index: gekozen,
                },
            )]),
        );
        Self::toon_versie(host);
        Self::toon_keuzes(state, host);
    }

    pub(super) fn toon_versie(host: &mut dyn HostApi) {
        let keuze = |id: &str, selected_index| {
            let options = namen();
            (
                id.to_string(),
                DialogValue::ChoiceOptions {
                    options,
                    selected_index,
                },
            )
        };
        host.update_panel(
            PANEL_ID,
            HashMap::from([
                keuze(KEUZE_TEKENING, actief()),
                keuze(KEUZE_NIEUW, voor_nieuwe_tekening()),
            ]),
        );
    }

    /// Bewaart de versie in de tekening en tekent daarmee verder.
    pub(super) fn kies_tekenversie(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        versie: usize,
    ) -> bool {
        if versie >= VERSIES.len() {
            return false;
        }
        let nodig = van_tekening(host) != Some(versie);
        if let Some(Err(reden)) = nodig.then(|| bewaar_in_tekening(host, versie)) {
            Self::error(
                state,
                host,
                &format!("De versie van de NLCS is niet in de tekening bewaard: {reden}"),
            );
            Self::toon_versie(host);
            return false;
        }
        Self::volg_versie(state, host);
        true
    }

    /// Een keuze in de tab Instellingen. Geeft `false` als `id` daar niet bij hoort.
    pub(super) fn versie_ingesteld(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        id: &str,
        versie: usize,
    ) -> bool {
        match id {
            KEUZE_TEKENING => {
                Self::kies_tekenversie(state, host, versie);
            }
            KEUZE_NIEUW if versie < VERSIES.len() => {
                if let Err(reden) = bewaar_voor_nieuwe_tekening(versie) {
                    Self::error(
                        state,
                        host,
                        &format!("De versie voor nieuwe tekeningen is niet bewaard: {reden}"),
                    );
                }
                Self::volg_versie(state, host);
            }
            _ => return false,
        }
        true
    }

    /// Legt voor het tekenen de versie vast. Bij een tekening met NLCS-lagen
    /// waar geen versie in staat, komt eerst de vraag; dan is dit `false`.
    pub(super) fn versie_staat_vast(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        commando: &str,
    ) -> bool {
        if van_tekening(host).is_some() {
            return true;
        }
        let heeft_lagen = host
            .document()
            .layers
            .iter()
            .any(|laag| controle::beoordeel_naam(&laag.name).is_ok());
        if heeft_lagen {
            host.start_interactive(Box::new(VersieDialoog {
                commando: commando.to_string(),
                keuze: state.wizard.aangewezen.clone(),
            }));
            return false;
        }
        Self::kies_tekenversie(state, host, actief());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::RecordingHost;

    #[test]
    fn elke_versie_heeft_zijn_eigen_tabellen() {
        let kleur = || {
            let mut bomen = object_tree().iter();
            let fietspad =
                bomen.find(|o| o.hoofdgroep == "AM" && o.omschrijving == "AS_PAD_FIETSPAD_RECHT");
            fietspad.unwrap().eigenschappen.bestaand.kleur
        };
        let tel = || (snapshot().objecten.len(), snapshot().symbolen.len());
        assert_eq!(kleur(), 40);
        assert_eq!(tel().0, 4602);
        met_versie(0, || {
            assert_eq!(kleur(), 50);
            let (objecten, symbolen) = tel();
            assert!(objecten > 3691, "{objecten}");
            assert_eq!(symbolen, 3572);
            // De tabel van WH heeft puntkomma's en komma's door elkaar.
            // Voor HC (houtconstructies) heeft 5.0.2 geen tabel.
            for hoofdgroep in hoofdgroep_codes().iter().filter(|c| *c != "HC") {
                let vol = |o: &&nlcs_core::object::NlcsObject| o.hoofdgroep == *hoofdgroep;
                assert!(snapshot().objecten.iter().any(|o| vol(&o)), "{hoofdgroep}");
            }
            let geldig = |o: &nlcs_core::object::NlcsObject| o.hoofdgroep.len() == 2;
            assert!(snapshot().objecten.iter().all(geldig));
        });
        assert_eq!(actief(), BIBLIOTHEEK);
        assert_eq!(kleur(), 40);
    }

    #[test]
    fn de_uitgave_hoort_bij_de_submodule() {
        let map = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/nlcs");
        let uit = std::process::Command::new("git")
            .args(["-C", map, "tag", "--points-at", "HEAD"])
            .output();
        let tags = uit.map_or(String::new(), |uit| {
            String::from_utf8_lossy(&uit.stdout).into_owned()
        });
        // Zonder git of tags valt er niets te vergelijken.
        let mut tags = tags.lines().peekable();
        if tags.peek().is_some() {
            assert!(tags.any(|tag| tag == VERSIES[BIBLIOTHEEK].uitgave));
        }
    }

    /// Wat onze eigen tools in een tekening van 5.0.2 zetten, klopt met 5.0.2.
    #[test]
    fn eigen_tools_tekenen_volgens_de_oude_versie() {
        let teken = |doe: &dyn Fn(&mut PluginState, &mut RecordingHost)| {
            let mut host = RecordingHost::default();
            host.echt = true;
            bewaar_in_tekening(&mut host, 0).unwrap();
            assert!(volg_tekening(&host) || actief() == 0);
            let plugin = NlcsOpentoolPlugin::default();
            let mut state = plugin.state.lock().unwrap();
            let we = discipline_codes().iter().position(|code| code == "WE");
            state.wizard.discipline_index = we.unwrap();
            doe(&mut state, &mut host);
            assert!(host.error_messages.is_empty(), "{:?}", host.error_messages);
            assert!(host.doc.entities().count() > 0);
        };
        let teken_en_controleer = |doe: &dyn Fn(&mut PluginState, &mut RecordingHost)| {
            teken(&|state, host| {
                doe(state, host);
                controle::geen_fouten(&host.doc);
            });
        };
        for beide in [false, true] {
            teken_en_controleer(&|state, host| {
                NlcsOpentoolPlugin::teken_bgt(state, host, bgt::proefopdracht(beide));
            });
            teken_en_controleer(&|state, host| {
                NlcsOpentoolPlugin::teken_bron(state, host, bron::proefriool(beide));
            });
        }
        teken_en_controleer(&|state, host| {
            NlcsOpentoolPlugin::teken_ahn(state, host, ahn::proefhoogtes(Some(10.0)));
        });
        // Alleen of de lagen bestaan: een lijn hoort niet op elk element.
        // Elke laag die het dwarsprofiel bij naam noemt, en die van de legenda.
        teken(&|state, host| {
            let mut tekening = tekening::Tekening {
                schaal: 0.05,
                tekststijl: String::new(),
                objecten: Vec::new(),
            };
            for bron in [include_str!("dwarsprofiel.rs"), "\"X-XX-AL-LEGENDA-GD\""] {
                let code = bron.split("#[cfg(test)]").next().unwrap();
                for naam in code.split('"').filter(|deel| {
                    ["N-WE-", "X-XX-", "B-WE-"]
                        .iter()
                        .any(|b| deel.starts_with(b))
                        && !deel.contains('{')
                }) {
                    let heeft_element = naam.rsplit('-').next().unwrap().len() <= 3
                        && naam.matches('-').count() > 3;
                    let naam = if heeft_element {
                        naam.to_string()
                    } else {
                        format!("{naam}-GD")
                    };
                    let mut lijn = EntityType::Line(
                        ocs_plugin_api::host::document::entities::Line::from_points(
                            Vector3::ZERO,
                            Vector3::new(1.0, 0.0, 0.0),
                        ),
                    );
                    lijn.common_mut().layer = naam;
                    tekening.objecten.push(lijn);
                }
            }
            assert!(tekening.objecten.len() > 15);
            NlcsOpentoolPlugin::plaats_tekening(state, host, tekening).unwrap();
        });
    }

    #[test]
    fn hernoemd_object_houdt_zijn_nummer() {
        met_versie(0, || {
            assert_eq!(
                objectnaam("ZZ", "GRENS_ONDERZOEK"),
                "GRENS_ONDERZOEKSGEBIED"
            );
            assert_eq!(objectnaam("GW", "SLEUF"), "SLEUF");
            assert_eq!(objectnaam("VH", "BESTAAT_NIET"), "BESTAAT_NIET");
        });
        assert_eq!(objectnaam("ZZ", "GRENS_ONDERZOEK"), "GRENS_ONDERZOEK");
    }

    /// Kiezen, vragen, wisselen van tekening en de vakdiscipline onthouden.
    #[test]
    fn versie_hoort_bij_de_tekening() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        let nummer = |plugin: &NlcsOpentoolPlugin| {
            let state = plugin.state.lock().unwrap();
            let obj = NlcsOpentoolPlugin::selected_object(&state).unwrap();
            let code = &discipline_codes()[state.wizard.discipline_index];
            (code.clone(), obj.omschrijving.clone())
        };
        let eerst = nummer(&plugin);
        assert_eq!(eerst.0, "WE");
        assert_eq!((van_tekening(&host), actief()), (None, 1));

        // De keuze in het paneel komt in de tekening.
        {
            let state = plugin.state.get_mut().unwrap();
            assert!(NlcsOpentoolPlugin::versie_ingesteld(
                state,
                &mut host,
                KEUZE_TEKENING,
                0
            ));
            assert!(!NlcsOpentoolPlugin::versie_ingesteld(
                state, &mut host, "status", 0
            ));
        }
        assert_eq!((van_tekening(&host), actief()), (Some(0), 0));
        assert_eq!(nummer(&plugin), eerst);

        // Een andere tekening, zonder versie: die voor nieuwe tekeningen.
        let mut ander = RecordingHost::default();
        plugin.dispatch(&mut ander, CMD_LAAG);
        assert_eq!(actief(), 1);
        // Een lege tekening krijgt de versie bij het eerste tekenen.
        let knop = GEOMETRIE_KNOPPEN[0].command_id;
        plugin.dispatch(&mut ander, knop);
        assert_eq!(van_tekening(&ander), Some(1));
        assert!(ander.interactive.is_none());

        // Een tekening met NLCS-lagen maar zonder versie: eerst vragen.
        let mut oud = RecordingHost::default();
        let laag = acadrust::Layer::new("N-WE-VH-KANTVERHARDING-G");
        oud.doc.layers.add(laag).unwrap();
        plugin.dispatch(&mut oud, knop);
        assert_eq!(van_tekening(&oud), None);
        let mut vraag = oud.interactive.take().expect("de vraag naar de versie");
        let keuze = DialogValue::Choice {
            index: 0,
            text: String::new(),
        };
        let velden = HashMap::from([(KEUZE_TEKENING.to_string(), keuze)]);
        vraag.on_dialog_response(DialogResponse::Submitted(velden));
        plugin.on_notification_with_host(
            &mut oud,
            None,
            HostNotification::CommandStateChanged {
                command: None,
                tab_id: 0,
            },
        );
        assert_eq!((van_tekening(&oud), actief()), (Some(0), 0));
        assert_eq!(oud.executed_commands, vec![GEOMETRIE_KNOPPEN[0].native]);

        bewaar_voor_nieuwe_tekening(0).unwrap();
        assert_eq!(voor_nieuwe_tekening(), 0);
    }
}
