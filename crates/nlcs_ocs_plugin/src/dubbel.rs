//! Staat een download of KLIC-melding al in de tekening? Dan vraagt de plugin eerst
//! wat er moet gebeuren. Vervangen gaat per object, aan de hand van het kenmerk uit
//! `herkomst.rs` en `klic.rs`: nooit alleen op laagnaam, en nooit wat de gebruiker
//! zelf heeft verplaatst.

use super::*;
use acadrust::entities::{TextHorizontalAlignment, TextVerticalAlignment};
use acadrust::xdata::{ExtendedDataRecord, XDataValue};
use herkomst::XDATA_HERKOMST;
use klic::XDATA_KLIC;

/// Waar een object lag toen de plugin het tekende: zo is een verschoven of
/// gekopieerd object te herkennen.
const KADER: &str = "kader";
const LAAG: &str = "laag";
const KEUZE: &str = "dubbel_keuze";
/// De tekening bewaart het kader in hele centimeters.
const SPELING: f64 = 0.02;
/// Alles in één bericht is voor een grote download te veel.
const PORTIE: usize = 4000;

/// In meters: links, onder, rechts, boven.
type Kader = [f64; 4];

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Keuze {
    Niets,
    Vervangen,
    Toevoegen,
}

/// Wat er nieuw binnenkomt.
#[derive(Debug, Clone, PartialEq)]
struct Nieuw {
    bron: &'static str,
    /// Bij het AHN: welke versie, zie `herkomst::Download`.
    versie: &'static str,
    /// Bij de KLIC: het nummer van de melding. Die heeft geen gebied.
    melding: Option<String>,
    gebied: Kader,
    /// Sleutels van wat wel is opgehaald, maar nu in een andere vorm is getekend: de
    /// losse grenzen bij gesloten percelen.
    niet_getekend: HashSet<String>,
}

fn sleutel(soort: &str, nummer: &str, plek: &str) -> String {
    [soort, nummer, plek].join("|")
}

fn nieuw_van(import: &Aangewezen) -> Option<Nieuw> {
    let uit_gebied = |bron: bron::Bron, gebied: &bgt::Gebied| Nieuw {
        bron: bron.naam(),
        versie: "",
        melding: None,
        gebied: [gebied.min[0], gebied.min[1], gebied.max[0], gebied.max[1]],
        niet_getekend: HashSet::new(),
    };
    match import {
        Aangewezen::Bgt(opdracht) => Some(uit_gebied(bron::Bron::Bgt, &opdracht.gebied)),
        Aangewezen::Bron(opdracht) => Some(Nieuw {
            niet_getekend: opdracht
                .niet_getekend
                .iter()
                .map(|object| sleutel(&object.soort, &object.nummer, ""))
                .collect(),
            ..uit_gebied(opdracht.bron, &opdracht.gebied)
        }),
        // Wie zelf punten aanklikt, haalt geen raster op.
        Aangewezen::Ahn(opdracht) => opdracht.rastergebied().map(|gebied| Nieuw {
            versie: opdracht.versie(),
            ..uit_gebied(bron::Bron::Ahn, gebied)
        }),
        Aangewezen::Klic(opdracht) => Some(Nieuw {
            bron: "KLIC",
            versie: "",
            melding: Some(opdracht.meldnummer().to_string()),
            gebied: [0.0; 4],
            niet_getekend: HashSet::new(),
        }),
        _ => None,
    }
}

fn met_lidwoord(bron: &str) -> String {
    let lidwoord = if bron == "BGT" { "de" } else { "het" };
    format!("{lidwoord} {bron}")
}

/// Waar een object ligt. Bij een symbool of tekst telt het invoegpunt, want de
/// buitenmaat verandert mee met de stijl.
fn kader(entiteit: &EntityType, per_meter: f64) -> Kader {
    let punt = |p: Vector3| [p.x, p.y, p.x, p.y];
    let kader = match entiteit {
        EntityType::Insert(insert) => punt(insert.insert_point),
        EntityType::Text(tekst) => {
            let los = tekst.horizontal_alignment == TextHorizontalAlignment::Left
                && tekst.vertical_alignment == TextVerticalAlignment::Baseline;
            let anker = tekst.alignment_point.filter(|_| !los);
            punt(anker.unwrap_or(tekst.insertion_point))
        }
        EntityType::MText(tekst) => punt(tekst.insertion_point),
        EntityType::MultiLeader(leader) => punt(leader.context.content_base_point),
        _ => {
            let doos = entiteit.as_entity().bounding_box();
            [doos.min.x, doos.min.y, doos.max.x, doos.max.y]
        }
    };
    kader.map(|maat| maat / per_meter)
}

fn kader_tekst(kader: Kader) -> String {
    kader.map(|maat| format!("{maat:.2}")).join(",")
}

fn lees_kader(tekst: &str) -> Option<Kader> {
    let maten: Result<Vec<f64>, _> = tekst.split(',').map(str::parse).collect();
    maten.ok()?.try_into().ok()
}

fn zelfde(a: Kader, b: Kader) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() <= SPELING)
}

fn raakt(a: Kader, b: Kader) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}

fn ligt_in(binnen: Kader, buiten: Kader) -> bool {
    binnen[0] >= buiten[0] - SPELING
        && binnen[1] >= buiten[1] - SPELING
        && binnen[2] <= buiten[2] + SPELING
        && binnen[3] <= buiten[3] + SPELING
}

/// Legt bij elk object uit een download of melding vast waar het ligt, vlak voordat
/// het in de tekening komt.
pub(super) fn leg_plek_vast(entiteiten: &mut [EntityType], per_meter: f64) {
    for entiteit in entiteiten {
        let plek = kader_tekst(kader(entiteit, per_meter));
        let gemeen = entiteit.common_mut();
        for app in [XDATA_HERKOMST, XDATA_KLIC] {
            let Some(record) = gemeen.extended_data.get_record(app) else {
                continue;
            };
            let mut values = record.values.clone();
            values.push(XDataValue::String(format!("{KADER}={plek}")));
            // In de herkomst staat de laag al.
            if app == XDATA_KLIC {
                let laag: String = gemeen.layer.chars().take(120).collect();
                values.push(XDataValue::String(format!("{LAAG}={laag}")));
            }
            gemeen.extended_data.upsert_record(ExtendedDataRecord {
                application_name: app.to_string(),
                values,
            });
        }
    }
}

/// De laag zonder element en schaal: die verandert ook door **Stijl BGT**.
fn zonder_element(laag: &str) -> (String, String) {
    let laag = laag.to_uppercase();
    match LayerName::parse(&laag) {
        Ok(naam) => (
            format!("{}{:?}-{}", naam.status, naam.substatus, naam.discipline),
            format!("{}-{}", naam.hoofdgroep, naam.object),
        ),
        Err(_) => (String::new(), laag),
    }
}

/// Een object in de tekening dat uit dezelfde bron komt.
#[derive(Debug, Clone, PartialEq)]
struct Gevonden {
    handle: Handle,
    /// De laag waarop het nu staat.
    laag: String,
    soort: String,
    opgehaald: String,
    /// Waaraan het bij een volgende download te herkennen is.
    sleutel: String,
    /// Welk onderdeel van het object dit is: de lijn, het vlak of een tekst.
    onderdeel: String,
    nu: Kader,
    toen: Option<Kader>,
    /// Door de gebruiker verplaatst, vervormd, gekopieerd of op een andere laag gezet.
    gewijzigd: bool,
}

impl Gevonden {
    fn lees(entiteit: &EntityType, nieuw: &Nieuw, per_meter: f64) -> Option<Self> {
        let gemeen = entiteit.common();
        let app = match nieuw.melding {
            Some(_) => XDATA_KLIC,
            None => XDATA_HERKOMST,
        };
        let record = gemeen.extended_data.get_record(app)?;
        let rijen: HashMap<&str, &str> = record
            .values
            .iter()
            .filter_map(|waarde| match waarde {
                XDataValue::String(tekst) => tekst.split_once('='),
                _ => None,
            })
            .collect();
        let rij = |sleutel: &str| rijen.get(sleutel).copied().unwrap_or_default();
        let hoort_erbij = match &nieuw.melding {
            Some(nummer) => rij("melding").split(" van ").next() == Some(nummer.as_str()),
            // Een andere versie van het AHN is een andere meting, om te vergelijken.
            None => rij("bron") == nieuw.bron && rij("versie") == nieuw.versie,
        };
        if !hoort_erbij {
            return None;
        }
        // Het nummer van een gemeente is genoeg; één pand in de BGT kan meer
        // huisnummers hebben.
        let plek = match (nieuw.bron, rij("nummer")) {
            ("GWSW", nummer) if !nummer.is_empty() => "",
            _ => rij("plek"),
        };
        let nu = kader(entiteit, per_meter);
        let toen = lees_kader(rij(KADER));
        let getekend_op = rijen.get(LAAG).copied().unwrap_or(&gemeen.layer);
        let laag = zonder_element(getekend_op);
        let sleutel = sleutel(rij("soort"), rij("nummer"), plek);
        Some(Self {
            handle: gemeen.handle,
            laag: gemeen.layer.clone(),
            soort: rij("soort").to_string(),
            opgehaald: rij("opgehaald").chars().take(10).collect(),
            onderdeel: format!(
                "{sleutel}|{}|{}|{}",
                entiteit.as_entity().entity_type(),
                laag.1,
                rij(KADER)
            ),
            sleutel,
            nu,
            toen,
            gewijzigd: zonder_element(&gemeen.layer) != laag
                || toen.is_some_and(|toen| !zelfde(toen, nu)),
        })
    }

    fn in_gebied(&self, nieuw: &Nieuw) -> bool {
        nieuw.melding.is_some()
            || raakt(self.nu, nieuw.gebied)
            || self.toen.is_some_and(|toen| raakt(toen, nieuw.gebied))
    }
}

/// Een object van een plugin van vóór het kenmerk. Dat is niet veilig te vervangen.
fn is_ouder(entiteit: &EntityType, nieuw: &Nieuw, per_meter: f64) -> bool {
    let herkend = match nieuw.bron {
        "BGT" => kantopsluiting::uit_bgt(entiteit),
        "GWSW" => strengen::is_onderdeel(entiteit),
        "AHN" => matches!(entiteit, EntityType::Insert(i) if i.block_name.contains(ahn::BLOK)),
        _ => false,
    };
    herkend
        && entiteit
            .common()
            .extended_data
            .get_record(XDATA_HERKOMST)
            .is_none()
        && raakt(kader(entiteit, per_meter), nieuw.gebied)
}

/// Wat er van deze bron al in de tekening staat.
#[derive(Debug, Default, PartialEq)]
struct Aanwezig {
    /// Wat in het gebied ligt, met alle stukken van die objecten.
    in_gebied: Vec<Gevonden>,
    ouder: usize,
    /// Lagen op slot met objecten die weg zouden moeten.
    op_slot: BTreeSet<String>,
}

impl Aanwezig {
    fn zoek(doc: &acadrust::CadDocument, nieuw: &Nieuw, per_meter: f64) -> Self {
        let mut uit = Self::default();
        let mut buiten = Vec::new();
        for entiteit in doc.model_space_entities() {
            match Gevonden::lees(entiteit, nieuw, per_meter) {
                Some(oud) if oud.in_gebied(nieuw) => {
                    if nieuw.bron != "AHN" || oud.soort == ahn::RASTERPUNT {
                        uit.in_gebied.push(oud);
                    }
                }
                Some(oud) => buiten.push(oud),
                None => uit.ouder += usize::from(is_ouder(entiteit, nieuw, per_meter)),
            }
        }
        // Een object kan uit losse stukken bestaan, waarvan er een buiten het gebied ligt.
        let sleutels: HashSet<String> = uit.in_gebied.iter().map(|o| o.sleutel.clone()).collect();
        uit.in_gebied
            .extend(buiten.into_iter().filter(|o| sleutels.contains(&o.sleutel)));
        uit.op_slot = uit
            .in_gebied
            .iter()
            .filter(|oud| !oud.gewijzigd)
            .filter(|oud| doc.layers.get(&oud.laag).is_some_and(|l| l.flags.locked))
            .map(|oud| oud.laag.clone())
            .collect();
        uit
    }

    fn keuzes(&self) -> Vec<Keuze> {
        if self.in_gebied.is_empty() || !self.op_slot.is_empty() {
            vec![Keuze::Niets, Keuze::Toevoegen]
        } else {
            vec![Keuze::Niets, Keuze::Vervangen, Keuze::Toevoegen]
        }
    }

    fn uitleg(&self, nieuw: &Nieuw) -> Vec<String> {
        let mut uit = Vec::new();
        let aantal = self.in_gebied.len();
        let dagen: BTreeSet<&str> = self
            .in_gebied
            .iter()
            .map(|oud| oud.opgehaald.as_str())
            .filter(|dag| !dag.is_empty())
            .collect();
        let datum = |dag: &str| {
            let delen: Vec<&str> = dag.split('-').rev().collect();
            delen.join("-")
        };
        let wanneer = match dagen.into_iter().collect::<Vec<_>>()[..] {
            [] => String::new(),
            [dag] => format!(", opgehaald op {}", datum(dag)),
            [eerste, .., laatste] => format!(
                ", opgehaald van {} tot en met {}",
                datum(eerste),
                datum(laatste)
            ),
        };
        if let Some(nummer) = &nieuw.melding {
            uit.push(format!(
                "KLIC-melding {nummer} staat al in deze tekening: {aantal} onderdelen."
            ));
        } else if aantal > 0 {
            uit.push(format!(
                "In dit gebied staan al {aantal} onderdelen uit {}{wanneer}.",
                met_lidwoord(nieuw.bron)
            ));
        }
        if self.ouder > 0 {
            uit.push(format!(
                "Er staan hier {} onderdelen uit {} van een oudere versie van de plugin. Die kan \
                 de plugin niet veilig vervangen. Verwijder ze zelf als u ze niet meer nodig hebt.",
                self.ouder,
                met_lidwoord(nieuw.bron)
            ));
        }
        if !self.op_slot.is_empty() {
            let lagen: Vec<&str> = self.op_slot.iter().map(String::as_str).take(5).collect();
            uit.push(format!(
                "Vervangen kan nu niet, want er staan lagen op slot: {}{}. Haal het slot eraf en \
                 begin opnieuw.",
                lagen.join(", "),
                if self.op_slot.len() > lagen.len() {
                    " en andere"
                } else {
                    ""
                }
            ));
        } else if aantal > 0 {
            let onbekend =
                nieuw.melding.is_some() && self.in_gebied.iter().any(|o| o.toen.is_none());
            uit.push(if onbekend {
                "Let op: deze melding is met een oudere versie van de plugin getekend. Bij \
                 vervangen verdwijnt alles van deze melding, ook wat u zelf hebt verplaatst."
                    .to_string()
            } else {
                "Bij vervangen blijft staan wat u zelf hebt verplaatst of op een andere laag hebt \
                 gezet. Andere wijzigingen, zoals een eigen kleur, gaan verloren."
                    .to_string()
            });
            uit.push("Met Ctrl+Z draait u alles in één keer terug.".to_string());
        }
        uit
    }
}

/// Onthoudt tijdens het tekenen wat er al stond.
#[derive(Clone)]
pub(super) struct Vervanging {
    nieuw: Nieuw,
    oud: Vec<Gevonden>,
    /// Alles van deze bron van vóór het tekenen, ook buiten het gebied.
    bekend: HashSet<Handle>,
    per_meter: f64,
}

#[derive(Debug, Default, PartialEq)]
struct Opruiming {
    weg: Vec<Handle>,
    /// Nieuw, maar de gebruiker heeft dit onderdeel al op een andere plek of laag.
    overbodig: Vec<Handle>,
    eigen: usize,
}

fn opruiming(nieuw: &Nieuw, oud: &[Gevonden], erbij: &[Gevonden]) -> Opruiming {
    let sleutels: HashSet<&str> = erbij.iter().map(|o| o.sleutel.as_str()).collect();
    let soorten: HashSet<&str> = erbij.iter().map(|o| o.soort.as_str()).collect();
    // Bebouwing en namen uit het Kadaster zijn een keuze in het venster; wat niet is
    // opgehaald, is ook niet vervallen.
    let gevraagd = |soort: &str| {
        nieuw.bron != "Kadaster"
            || ["perceel", "kadastralegrens"].contains(&soort)
            || soorten.contains(soort)
    };
    let (eigen, oorspronkelijk): (Vec<&Gevonden>, Vec<&Gevonden>) =
        oud.iter().partition(|o| o.gewijzigd);
    let weg = oorspronkelijk
        .iter()
        .filter(|o| {
            nieuw.melding.is_some()
                || sleutels.contains(o.sleutel.as_str())
                || nieuw.niet_getekend.contains(&o.sleutel)
                || (ligt_in(o.nu, nieuw.gebied) && gevraagd(&o.soort))
        })
        .map(|o| o.handle)
        .collect();
    // Van een kopie staat het origineel er ook nog: dan hoort het nieuwe er wel bij.
    let origineel: HashSet<&str> = oorspronkelijk
        .iter()
        .map(|o| o.onderdeel.as_str())
        .collect();
    let verplaatst: HashSet<&str> = eigen
        .iter()
        .map(|o| o.onderdeel.as_str())
        .filter(|onderdeel| !origineel.contains(onderdeel))
        .collect();
    Opruiming {
        weg,
        overbodig: erbij
            .iter()
            .filter(|o| verplaatst.contains(o.onderdeel.as_str()))
            .map(|o| o.handle)
            .collect(),
        eigen: eigen.len(),
    }
}

struct DubbelDialoog {
    titel: String,
    uitleg: Vec<String>,
    keuzes: Vec<Keuze>,
    import: Option<Box<Aangewezen>>,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for DubbelDialoog {
    fn prompt(&self) -> String {
        format!("NLCS: {}", self.titel)
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        let mut dialoog = DialogDef::new(self.titel.clone())
            // Breed genoeg om alle keuzes zonder schuifbalk te laten zien.
            .width(620.0)
            .submit_label("Verder")
            .cancel_label("Annuleren");
        for regel in &self.uitleg {
            dialoog = dialoog.with_control(DialogControl::InfoText {
                text: regel.clone(),
                align_h: None,
            });
        }
        let naam = |keuze: &Keuze| match keuze {
            Keuze::Niets => "Niets veranderen",
            Keuze::Vervangen => "Vervangen door de nieuwe gegevens",
            Keuze::Toevoegen => "Toch toevoegen, naast wat er al staat",
        };
        Some(dialoog.with_control(DialogControl::RadioGroup {
            id: KEUZE.to_string(),
            label: "Wat wilt u doen?".to_string(),
            options: self.keuzes.iter().map(|k| naam(k).to_string()).collect(),
            default_index: 0,
            horizontal: false,
        }))
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(velden) = antwoord else {
            return CommandStep::Cancel;
        };
        let keuze = match velden.get(KEUZE) {
            Some(DialogValue::Choice { index, .. }) => self.keuzes.get(*index).copied(),
            _ => None,
        };
        match (keuze, self.import.take()) {
            (Some(keuze), Some(import)) if keuze != Keuze::Niets => {
                *self.keuze.lock().unwrap() = Some(Aangewezen::Dubbel(import, keuze));
                CommandStep::Done
            }
            _ => CommandStep::Cancel,
        }
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

impl NlcsOpentoolPlugin {
    fn per_meter(state: &PluginState, host: &dyn HostApi) -> f64 {
        if Self::insert_units(state, host) == 4 {
            1000.0
        } else {
            1.0
        }
    }

    /// Tekent een download of melding, of vraagt eerst wat er moet gebeuren als die
    /// er al staat.
    pub(super) fn teken_import(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        import: Aangewezen,
    ) {
        // Op papier staat geen ondergrond waar dit bij hoort.
        let nieuw = nieuw_van(&import).filter(|_| !Self::op_papier(host));
        if let Some(nieuw) = nieuw {
            let per_meter = Self::per_meter(state, host);
            let aanwezig = Aanwezig::zoek(host.document(), &nieuw, per_meter);
            if !aanwezig.in_gebied.is_empty() || aanwezig.ouder > 0 {
                let wat = match nieuw.melding {
                    Some(_) => "Deze KLIC-melding".to_string(),
                    None => format!("{} in dit gebied", nieuw.bron),
                };
                return host.start_interactive(Box::new(DubbelDialoog {
                    titel: format!("{wat} staat al in de tekening"),
                    uitleg: aanwezig.uitleg(&nieuw),
                    keuzes: aanwezig.keuzes(),
                    import: Some(Box::new(import)),
                    keuze: Arc::clone(&state.wizard.aangewezen),
                }));
            }
        }
        Self::teken_zonder_vraag(state, host, import);
    }

    /// Het antwoord uit `DubbelDialoog`.
    pub(super) fn teken_dubbel(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        import: Aangewezen,
        keuze: Keuze,
    ) {
        if keuze == Keuze::Vervangen {
            let Some(nieuw) = nieuw_van(&import) else {
                return;
            };
            let per_meter = Self::per_meter(state, host);
            let doc = host.document();
            // Opnieuw kijken: het venster houdt de tekening niet tegen.
            let aanwezig = Aanwezig::zoek(doc, &nieuw, per_meter);
            if !aanwezig.op_slot.is_empty() {
                return Self::error(
                    state,
                    host,
                    "NLCS: er is niets vervangen, want er staat een laag op slot.",
                );
            }
            let bekend = doc
                .entities()
                .filter(|e| Gevonden::lees(e, &nieuw, per_meter).is_some())
                .map(|e| e.common().handle)
                .collect();
            state.wizard.vervanging = Some(Vervanging {
                nieuw,
                oud: aanwezig.in_gebied,
                bekend,
                per_meter,
            });
        }
        Self::teken_zonder_vraag(state, host, import);
        // Is er niets getekend, dan mag dit niet voor de volgende import gelden.
        state.wizard.vervanging = None;
    }

    fn teken_zonder_vraag(state: &mut PluginState, host: &mut dyn HostApi, import: Aangewezen) {
        match import {
            Aangewezen::Klic(opdracht) => Self::teken_klic(state, host, *opdracht),
            Aangewezen::Bgt(opdracht) => Self::teken_bgt(state, host, *opdracht),
            Aangewezen::Bron(opdracht) => Self::teken_bron(state, host, *opdracht),
            Aangewezen::Ahn(opdracht) => Self::teken_ahn(state, host, *opdracht),
            _ => {}
        }
    }

    /// Sluit de stap voor Ctrl+Z. Vervangt de import een oudere, dan gaat die nu pas
    /// weg. Is niet alles getekend, dan gaat juist het nieuwe weer weg. `None`: er is
    /// niets veranderd, en dat is al gemeld.
    pub(super) fn sluit_import(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        volledig: bool,
    ) -> Option<String> {
        let Some(vervanging) = state.wizard.vervanging.take() else {
            host.end_undo_group();
            return Some(String::new());
        };
        let Vervanging {
            nieuw,
            oud,
            bekend,
            per_meter,
        } = vervanging;
        let erbij: Vec<Gevonden> = host
            .document()
            .entities()
            .filter(|e| !bekend.contains(&e.common().handle))
            .filter_map(|e| Gevonden::lees(e, &nieuw, per_meter))
            .collect();
        if !volledig || erbij.is_empty() {
            Self::verwijder(host, erbij.iter().map(|o| o.handle).collect());
            host.end_undo_group();
            Self::error(
                state,
                host,
                &format!(
                    "NLCS {}: er is niets vervangen, want niet alles kon worden getekend. De \
                     oude gegevens staan er nog.",
                    nieuw.bron
                ),
            );
            return None;
        }
        let plan = opruiming(&nieuw, &oud, &erbij);
        let aantal = plan.weg.len();
        Self::verwijder(host, plan.overbodig);
        let gelukt = Self::verwijder(host, plan.weg);
        host.end_undo_group();
        if gelukt < aantal {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS {}: {} oude onderdelen konden niet weg en staan nu dubbel.",
                    nieuw.bron,
                    aantal - gelukt
                ),
            );
        }
        let mut tekst = format!("{gelukt} oude onderdelen zijn vervangen.");
        if plan.eigen > 0 {
            tekst += &format!(
                " {} onderdelen hebt u zelf verplaatst, gekopieerd of op een andere laag gezet; \
                 die zijn blijven staan.",
                plan.eigen
            );
        }
        Self::info(state, host, &format!("NLCS {}: {tekst}", nieuw.bron));
        Some(tekst)
    }

    fn verwijder(host: &mut dyn HostApi, handles: Vec<Handle>) -> usize {
        handles
            .chunks(PORTIE)
            .map(|deel| host.remove_entities(deel.to_vec()))
            .map(|uitkomst| uitkomst.into_iter().filter(|ok| *ok).count())
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::RecordingHost;

    const X: f64 = 121_000.0;
    const Y: f64 = 487_000.0;

    struct Proef {
        plugin: NlcsOpentoolPlugin,
        host: RecordingHost,
    }

    impl Proef {
        fn nieuw() -> Self {
            let mut host = RecordingHost::default();
            host.echt = true;
            Self {
                plugin: NlcsOpentoolPlugin::default(),
                host,
            }
        }

        fn met(import: Aangewezen) -> Self {
            let mut proef = Self::nieuw();
            proef.importeer(import);
            assert!(proef.host.interactive.is_none() || proef.venster().is_none());
            proef.host.interactive = None;
            proef
        }

        fn importeer(&mut self, import: Aangewezen) {
            let state = self.plugin.state.get_mut().unwrap();
            NlcsOpentoolPlugin::teken_import(state, &mut self.host, import);
        }

        /// De keuzes in het venster, als dat openstaat.
        fn venster(&self) -> Option<Vec<String>> {
            let dialoog = self.host.interactive.as_ref()?.modal_dialog()?;
            dialoog
                .rows
                .iter()
                .flat_map(|rij| &rij.controls)
                .find_map(|c| match c {
                    DialogControl::RadioGroup {
                        id,
                        options,
                        default_index,
                        ..
                    } if id == KEUZE => {
                        assert_eq!(*default_index, 0);
                        Some(options.clone())
                    }
                    _ => None,
                })
        }

        /// Kiest in het venster, zoals de gebruiker.
        fn kies(&mut self, index: usize) {
            let mut venster = self.host.interactive.take().unwrap();
            venster.on_dialog_response(DialogResponse::Submitted(HashMap::from([(
                KEUZE.to_string(),
                DialogValue::Choice {
                    index,
                    text: String::new(),
                },
            )])));
            let state = self.plugin.state.get_mut().unwrap();
            let gekozen = state.wizard.aangewezen.lock().unwrap().take();
            if let Some(Aangewezen::Dubbel(import, keuze)) = gekozen {
                NlcsOpentoolPlugin::teken_dubbel(state, &mut self.host, *import, keuze);
            }
            assert!(state.wizard.vervanging.is_none());
        }

        fn handles(&self) -> BTreeSet<u64> {
            let doc = &self.host.doc;
            doc.entities().map(|e| e.common().handle.value()).collect()
        }

        /// Nummer en plek van elke boom, op volgorde.
        fn bomen(&self) -> Vec<(String, [f64; 2])> {
            let mut uit: Vec<_> = self
                .host
                .doc
                .entities()
                .filter_map(|e| match e {
                    EntityType::Insert(i) => Some((
                        herkomst::waarde(&i.common, "nummer")
                            .unwrap_or("eigen")
                            .to_string(),
                        [i.insert_point.x - X, i.insert_point.y - Y],
                    )),
                    _ => None,
                })
                .collect();
            uit.sort_by(|a, b| a.partial_cmp(b).unwrap());
            uit
        }

        fn wijzig(&mut self, nummer: &str, doe: impl Fn(&mut Insert)) {
            let handle = self.boom(nummer).common.handle;
            let Some(EntityType::Insert(boom)) = self.host.doc.get_entity_mut(handle) else {
                panic!()
            };
            doe(boom);
        }

        fn boom(&self, nummer: &str) -> Insert {
            let gevonden = self.host.doc.entities().find_map(|e| match e {
                EntityType::Insert(i) if herkomst::waarde(&i.common, "nummer") == Some(nummer) => {
                    Some(i.clone())
                }
                _ => None,
            });
            gevonden.unwrap()
        }
    }

    fn bomen(lijst: &[(&str, [f64; 2])]) -> Aangewezen {
        let lijst: Vec<_> = lijst
            .iter()
            .map(|(n, [x, y])| (*n, [X + x, Y + y]))
            .collect();
        Aangewezen::Bgt(Box::new(bgt::proefbomen(&lijst)))
    }

    fn verwacht(lijst: &[(&str, [f64; 2])]) -> Vec<(String, [f64; 2])> {
        lijst.iter().map(|(n, p)| (n.to_string(), *p)).collect()
    }

    type Maak = fn() -> Aangewezen;

    /// Elke bron twee keer: vervangen geeft precies hetzelfde aantal, in één stap voor
    /// Ctrl+Z, ook als de tekening tussendoor is opgeslagen.
    #[test]
    fn twee_keer_dezelfde_import() {
        let bronnen: [(&str, Maak); 6] = [
            ("BGT", || {
                Aangewezen::Bgt(Box::new(bgt::proefopdracht(true)))
            }),
            ("GWSW 2D", || {
                Aangewezen::Bron(Box::new(bron::proefriool(false)))
            }),
            ("GWSW 3D", || {
                Aangewezen::Bron(Box::new(bron::proefriool(true)))
            }),
            ("AHN", || {
                Aangewezen::Ahn(Box::new(ahn::proefhoogtes(Some(5.0))))
            }),
            ("KLIC", || {
                Aangewezen::Klic(Box::new(klic::proefmelding("26G1", "2026-01-02")))
            }),
            ("KLIC later", || {
                Aangewezen::Klic(Box::new(klic::proefmelding("26G1", "2026-03-04")))
            }),
        ];
        for (naam, maak) in bronnen {
            let mut proef = Proef::met(maak());
            let pad = std::env::temp_dir().join(format!(
                "nlcs-dubbel-{}-{}.dwg",
                std::process::id(),
                naam.replace(' ', "_")
            ));
            acadrust::DwgWriter::write_to_file(&pad, &proef.host.doc).unwrap();
            proef.host.doc = acadrust::DwgReader::from_file(&pad)
                .unwrap()
                .read()
                .unwrap()
                .into();
            std::fs::remove_file(&pad).unwrap();
            let eerst = proef.handles();
            assert!(eerst.len() > 1, "{naam}");

            // Niets veranderen.
            proef.importeer(maak());
            assert_eq!(proef.venster().unwrap().len(), 3, "{naam}");
            proef.kies(0);
            assert_eq!(proef.handles(), eerst, "{naam}");

            proef.host.undo_groups.clear();
            proef.importeer(maak());
            proef.kies(1);
            assert!(
                proef.host.error_messages.is_empty(),
                "{:?}",
                proef.host.error_messages
            );
            assert_eq!(proef.host.undo_groups.len(), 2, "{naam}");
            let daarna = proef.handles();
            assert_eq!(daarna.len(), eerst.len(), "{naam}");
            assert!(daarna.is_disjoint(&eerst), "{naam}");
            proef.host.interactive = None;

            proef.importeer(maak());
            proef.kies(2);
            assert_eq!(proef.handles().len(), 2 * eerst.len(), "{naam}");
        }
    }

    #[test]
    fn gedeeltelijke_overlap_gaat_per_object() {
        let mut proef = Proef::met(bomen(&[
            ("blijft", [10.0, 0.0]),
            ("gekapt", [20.0, 0.0]),
            ("buiten", [80.0, 0.0]),
        ]));
        // Eigen werk op dezelfde laag, zonder kenmerk.
        let mut eigen = proef.boom("gekapt");
        eigen.common.handle = Handle::NULL;
        eigen.common.extended_data = Default::default();
        proef
            .host
            .doc
            .add_entity(EntityType::Insert(eigen))
            .unwrap();

        proef.importeer(bomen(&[("blijft", [10.0, 0.0]), ("nieuw", [30.0, 0.0])]));
        proef.kies(1);
        let goed = [
            ("blijft", [10.0, 0.0]),
            ("buiten", [80.0, 0.0]),
            ("eigen", [20.0, 0.0]),
            ("nieuw", [30.0, 0.0]),
        ];
        assert_eq!(proef.bomen(), verwacht(&goed));
    }

    /// Van losse grenzen naar gesloten percelen en terug, ook waar een perceel buiten het
    /// gebied steekt: er blijft niets van de andere vorm over.
    #[test]
    fn percelen_wisselen_van_vorm() {
        let maak = |gesloten| Aangewezen::Bron(Box::new(bron::proefkadaster(gesloten)));
        let lijnen = |proef: &Proef| {
            let mut uit: Vec<(String, bool)> = proef
                .host
                .doc
                .entities()
                .filter_map(|e| match e {
                    EntityType::LwPolyline(l) => {
                        let nummer = herkomst::waarde(&l.common, "nummer").unwrap();
                        Some((nummer.to_string(), l.is_closed))
                    }
                    _ => None,
                })
                .collect();
            uit.sort();
            uit
        };
        let los = lijnen(&Proef::met(maak(false)));
        let dicht = lijnen(&Proef::met(maak(true)));
        assert_eq!((los.len(), dicht.len()), (4, 4));
        let mut proef = Proef::met(maak(false));
        proef.importeer(maak(true));
        proef.kies(1);
        assert_eq!(lijnen(&proef), dicht);
        proef.importeer(maak(false));
        proef.kies(1);
        assert_eq!(lijnen(&proef), los);
        assert!(proef.host.error_messages.is_empty());
    }

    /// Een object uit losse stukken, waarvan er een buiten het gebied ligt.
    #[test]
    fn stuk_buiten_het_gebied_hoort_erbij() {
        let alle = [
            ("los", [10.0, 0.0]),
            ("los", [300.0, 0.0]),
            ("ander", [300.0, 9.0]),
        ];
        let mut proef = Proef::met(bomen(&alle));
        let nieuw = nieuw_van(&bomen(&[])).unwrap();
        let aanwezig = Aanwezig::zoek(&proef.host.doc, &nieuw, 1.0);
        assert_eq!(aanwezig.in_gebied.len(), 2);
        proef.importeer(bomen(&alle[..2]));
        proef.kies(1);
        let goed = [
            ("ander", [300.0, 9.0]),
            ("los", [10.0, 0.0]),
            ("los", [300.0, 0.0]),
        ];
        assert_eq!(proef.bomen(), verwacht(&goed));
    }

    #[test]
    fn wat_de_gebruiker_verplaatste_blijft_staan() {
        let alle = [
            ("gekopieerd", [10.0, 0.0]),
            ("gewoon", [15.0, 0.0]),
            ("verschoven", [20.0, 0.0]),
            ("vervalt", [30.0, 0.0]),
        ];
        let mut proef = Proef::met(bomen(&alle));
        proef.wijzig("verschoven", |boom| boom.insert_point.x += 2.0);
        proef.wijzig("vervalt", |boom| {
            boom.common.layer = boom.common.layer.replacen("B-", "V-", 1);
        });
        let mut kopie = proef.boom("gekopieerd");
        kopie.common.handle = Handle::NULL;
        kopie.insert_point.y += 5.0;
        proef
            .host
            .doc
            .add_entity(EntityType::Insert(kopie))
            .unwrap();
        let oud = [proef.boom("verschoven"), proef.boom("vervalt")].map(|b| b.common.handle);

        proef.importeer(bomen(&alle));
        proef.kies(1);
        // Niets dubbel, en het origineel van de kopie is er nog.
        let goed = [
            ("gekopieerd", [10.0, 0.0]),
            ("gekopieerd", [10.0, 5.0]),
            ("gewoon", [15.0, 0.0]),
            ("verschoven", [22.0, 0.0]),
            ("vervalt", [30.0, 0.0]),
        ];
        assert_eq!(proef.bomen(), verwacht(&goed));
        assert!(oud.iter().all(|h| proef.host.doc.get_entity(*h).is_some()));
        let gemeld = proef.host.info_messages.iter();
        assert!(
            gemeld
                .clone()
                .any(|m| m.contains("3 onderdelen hebt u zelf")),
            "{:?}",
            proef.host.info_messages
        );
    }

    #[test]
    fn laag_op_slot_of_half_getekend_verandert_niets() {
        let mut proef = Proef::met(bomen(&[("a", [10.0, 0.0])]));
        let laag = proef.boom("a").common.layer;
        let eerst = proef.handles();
        proef.host.doc.layers.get_mut(&laag).unwrap().lock();
        proef.importeer(bomen(&[("a", [10.0, 0.0])]));
        assert_eq!(proef.venster().unwrap().len(), 2);
        proef.host.interactive = None;
        proef.host.doc.layers.get_mut(&laag).unwrap().flags.locked = false;

        // Gaat er na het tekenen iets mis, dan gaat het nieuwe weer weg.
        let import = bomen(&[("a", [10.0, 0.0])]);
        let nieuw = nieuw_van(&import).unwrap();
        let state = proef.plugin.state.get_mut().unwrap();
        let oud = Aanwezig::zoek(&proef.host.doc, &nieuw, 1.0).in_gebied;
        let bekend = oud.iter().map(|o| o.handle).collect();
        let mut extra = match proef.host.doc.get_entity(oud[0].handle) {
            Some(e) => e.clone(),
            None => panic!(),
        };
        extra.common_mut().handle = Handle::NULL;
        proef.host.doc.add_entity(extra).unwrap();
        state.wizard.vervanging = Some(Vervanging {
            nieuw,
            oud,
            bekend,
            per_meter: 1.0,
        });
        let uit = NlcsOpentoolPlugin::sluit_import(state, &mut proef.host, false);
        assert_eq!(uit, None);
        assert_eq!(proef.handles(), eerst);
        assert!(proef
            .host
            .error_messages
            .last()
            .unwrap()
            .contains("niets vervangen"));
    }

    #[test]
    fn zelf_aangeklikte_hoogtes_en_een_andere_melding_tellen_niet() {
        let mut proef = Proef::met(Aangewezen::Klic(Box::new(klic::proefmelding("26G1", "x"))));
        let eerst = proef.handles().len();
        proef.importeer(Aangewezen::Klic(Box::new(klic::proefmelding("26G12", "x"))));
        assert!(proef.venster().is_none());
        assert_eq!(proef.handles().len(), 2 * eerst);

        let mut proef = Proef::met(Aangewezen::Ahn(Box::new(ahn::proefhoogtes(Some(5.0)))));
        proef.importeer(Aangewezen::Ahn(Box::new(ahn::proefhoogtes(None))));
        assert!(proef.venster().is_none());
        // Een andere versie is een andere meting, op een eigen laag.
        proef.importeer(Aangewezen::Ahn(Box::new(ahn::proefversie("AHN6"))));
        assert!(proef.venster().is_none());
        proef.importeer(Aangewezen::Ahn(Box::new(ahn::proefversie("AHN6"))));
        assert!(proef.venster().is_some());
    }

    /// Een download van vóór het kenmerk wordt gemeld, maar nooit gewist.
    #[test]
    fn oudere_download_is_niet_te_vervangen() {
        let bronnen: [(&str, Maak); 3] = [
            ("BGT", || {
                Aangewezen::Bgt(Box::new(bgt::proefopdracht(true)))
            }),
            ("GWSW", || {
                Aangewezen::Bron(Box::new(bron::proefriool(false)))
            }),
            ("AHN", || {
                Aangewezen::Ahn(Box::new(ahn::proefhoogtes(Some(5.0))))
            }),
        ];
        for (naam, maak) in bronnen {
            let mut proef = Proef::met(maak());
            let handles = proef.handles();
            for handle in handles {
                let entiteit = proef.host.doc.get_entity_mut(Handle::new(handle)).unwrap();
                entiteit
                    .common_mut()
                    .extended_data
                    .remove_record(XDATA_HERKOMST);
            }
            proef.importeer(maak());
            let keuzes = proef.venster().expect(naam);
            assert_eq!(keuzes.len(), 2, "{naam}");
        }
    }

    /// De opmaak na het tekenen en een tekening in millimeters mogen geen wijziging van
    /// de gebruiker lijken.
    #[test]
    fn net_getekend_is_niet_gewijzigd() {
        for maak in [
            (|| Aangewezen::Bgt(Box::new(bgt::proefopdracht(true)))) as Maak,
            || Aangewezen::Bron(Box::new(bron::proefriool(true))),
        ] {
            let mut proef = Proef::nieuw();
            proef.host.insunits = 4.0;
            proef.importeer(maak());
            let nieuw = nieuw_van(&maak()).unwrap();
            let oud = Aanwezig::zoek(&proef.host.doc, &nieuw, 1000.0).in_gebied;
            assert_eq!(oud.len(), proef.handles().len());
            assert!(
                oud.iter().all(|o| !o.gewijzigd && o.toen.is_some()),
                "{oud:?}"
            );
        }
    }
}
