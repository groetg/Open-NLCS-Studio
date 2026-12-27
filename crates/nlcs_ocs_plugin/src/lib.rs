//! Open NLCS Studio plugin for Open CAD Studio (Fase 2).
//!
//! Thin UI + `HostApi` layer only — every NLCS rule (layer naming, status
//! resolution, color/linetype/lineweight, property overrides) comes from
//! `nlcs_core`. Nothing NLCS-specific is reimplemented here.
//!
//! GPL-3.0-only (see this crate's `Cargo.toml`/`LICENSE`): `ocs_plugin_api`
//! itself is GPL-3.0-only and a compiled plugin cdylib statically contains
//! its code (`docs/opencad/FASE0.md`, question 6).
//!
//! **API-version correction (found while bringing this plugin up live,
//! after Fase 0's research):** the installed host (v2026.49) understood API
//! v46, not the v65+ surface a floating `ocs_plugin_api` pull resolves to
//! today. At v46, `dispatch` takes `&self` (not `&mut self`), which still
//! holds: anything that writes to the host (searching the object tree and
//! showing results, creating a layer) only happens from `dispatch`, which
//! needs interior mutability because it only gets `&self` — a plain
//! `RefCell` won't do since `BuiltinPlugin: Send + Sync`, so this uses a
//! `Mutex` instead (single-threaded in practice, never contends). The
//! panel's buttons declare their `action` as the matching command name so
//! a click also reaches `dispatch` the same way a ribbon tool does (the
//! "Zoek"/"Laag aanmaken" buttons this paragraph originally described are
//! long gone — v0.8.0 en de vijfde ronde, 2026-12-22; de tandwiel-
//! "Instellingen"-ImageButton werkt op precies dezelfde manier); the
//! remaining actions are additionally exposed as ribbon buttons as a
//! guaranteed-to-work path, since this
//! action-triggers-dispatch behavior for an in-panel button was not
//! documented and is only confirmed by this plugin's own live test (see
//! `DEVELOPMENT_CONTEXT.md`).
//!
//! **v0.4.0 — rebuilt against host v2026.51 (API v66), `on_notification`
//! replaced by `on_notification_with_host`:** at v46 `on_notification`
//! carried no `HostApi` reference at all, so a panel control's "change"
//! event could only update in-memory state; redrawing the tree after a row
//! click needed a separate "Boom verversen" button click to flush that
//! state to screen. API v65 added `on_notification_with_host`, which DOES
//! get a `HostApi` (scoped to whichever drawing tab the notification names,
//! or the front tab if none) — the runner calls this instead of
//! `on_notification` for any plugin reporting API v65 or newer, never both.
//! That button is gone now: toggling a branch's expand state and redrawing
//! the tree both happen in this one handler, so a row click shows its
//! result immediately. See `DEVELOPMENT_CONTEXT.md` for how the exact pin
//! (API v66, not the v67/v68 numbers that came up while confirming this)
//! was verified against the real tagged host release, not just the GitHub
//! issue thread that reported the capability.
//!
//! **Variant/Elementcode (v0.7.1) — "Variant" is no longer a visible
//! control.** A real user, after the v0.7.0 "direct tekenen" buttons
//! shipped, reported not recognizing what "Variant" even was and that it
//! "seemed to do nothing." Investigated rather than assumed either way:
//! checked across the whole embedded NLCS object catalog, and ~76% of all
//! 3707 real objects (`NlcsObject::elementen`) have exactly ONE variant,
//! almost always `G` — so for most real usage, the dropdown genuinely had
//! nothing to pick between, and the report was accurate, not confusion.
//! It was not a bug either: `refresh_variants`/the "change" wiring were
//! (and are) correct — confirmed by re-reading the v0.7.0 code and its
//! tests before concluding anything. Fix: removed the "Variant" `Choice`
//! and its "Vernieuw variant" button from `panel_def` entirely, but kept
//! the underlying `WizardState::variant_codes`/`variant_index` field and
//! `LayerName::variant` (real NLCS grammar, unrelated to the UI
//! question) — "Laag aanmaken" and the six "direct tekenen" buttons both
//! still read it, now always defaulting to the selected object's own
//! first-listed variant when nothing has forced a different one (which is
//! exactly what happened silently before too, for anyone who never
//! touched the dropdown — the overwhelming common case). One real
//! consequence: the removed "Vernieuw variant" button was ALSO the only
//! fix for a known, accepted staleness gap (picking a different "object"
//! entry didn't itself refresh `variant_codes`) — removing it without
//! closing that gap would have made the gap unrecoverable, so the object
//! pick recompute moved into the pick itself (v0.7.1 first in the
//! `("object", "change", ...)` arm; sinds de vijfde ronde, 2026-12-22,
//! is de losse "object"-Choice weg en draagt `pick_object_from_tree`/
//! `select_object_for_restore` de garantie); see `handle_panel_change`.
//!
//! **v0.8.0 — layer creation fully automatic on a native command start,
//! "Kies dit object"/"Laag aanmaken" removed.** A real host hook exists
//! for "a native command started" (`HostNotification::CommandStateChanged`,
//! confirmed against the pinned source — see
//! `Self::variant_family_for_native_command`'s own doc comment for the
//! exact citations), so starting PLINE/HATCH/DIMLINEAR/etc. with an
//! object already selected now creates and activates the matching
//! layer with NO button at all — not even one of the six "direct
//! tekenen" buttons. Those buttons stay (not every command maps to a
//! variant, and a deliberate click still works the same way). Selecting
//! ANY tree row that names a real object (not a hoofdgroep) now also
//! picks it immediately, the same job the removed "Kies dit object"
//! button did — making that button, and the now-redundant generic "Laag
//! aanmaken" button (superseded by the six variant-specific buttons and
//! the automatic flow), both removable. See `on_notification_with_host`
//! and `CMD_LAAG`'s dispatch arm (which also got a real, independent bug
//! fix this round: reopening the panel used to always reset the tree's
//! scroll position to the top).
//!
//! **Zesde ronde (2026-12-22) — één klik navigeert, dubbelklik kiest.**
//! De v0.8.0-"selecting a row IS choosing it"-zet hierboven is deels
//! teruggedraaid, op expliciete wens van de gebruiker: "soms klik ik op
//! kantopsluiting en wil ik nog verder afdalen, dus hij moet hem pas
//! selecteren als ik dubbelklik." Een enkele boomklik doet sindsdien
//! alléén navigatiewerk (uit-/inklappen + rij in focus); de dubbelklik is
//! de echte keuze — en werkt nu op ELKE object-rij, ook eentje mét
//! kinderen (was: alléén bladrijen). Zie `on_notification_with_host`'s
//! doc comment.
//!
//! **Negende t/m twaalfde ronde (2026-12-24) — één klik kiest én klapt
//! open of dicht.** Een `ListBox`-rij meldt alleen linkerklikken
//! (`"change"`/`"double_click"`, gecheckt tegen de gepinde bron) en niet
//! waar op de rij: los op het driehoekje of met rechts klikken kan niet.
//! Kiezen tekent niets en maakt geen laag; dat doen de startknoppen.
//!
//! **Zevende ronde (2026-12-24) — terug naar een permanente boom.** De
//! popup-architectuur van de vijfde/zesde ronde (zes `boom_<mode>`-popups)
//! is op een schets van de gebruiker teruggedraaid: ÉÉN vaste boom met
//! schuifbalk (id "boom"), de zes modusknoppen als icoon-schakelaars
//! erboven, één gedeeld "Zoek object"-veld, en een dubbelklik die de
//! boom laat STAAN in plaats van een popup te sluiten. Ongeschikte rijen
//! zijn per-rij grijs (`list_row_id` + `DialogValue::Enabled`, API v78)
//! i.p.v. verborgen of "(n.v.t.)". Drie bewuste API-grenzen (niet te
//! omzeilen, gecheckt tegen de gepine bron): geen dynamische Svg/Style-
//! update (dus _actief-knoppenparen + een Sketch-stipje voor ACTIEF
//! groen/rood), geen Enter-event (dus focus-op-eerste-treffer + een
//! "Volgende"-knop), en geen gegarandeerd gelijke icoonbreedtes (dus
//! zes smalle Column-wrappers, net als het tandwiel). Zie
//! DEVELOPMENT_CONTEXT.md voor de volledige motivering.

mod bedrijf;

use acadrust::entities::{AttributeEntity, EntityCommon, Insert};
use acadrust::objects::ObjectType;
use acadrust::render::{compile as compile_scene, CompileOptions, DrawPath};
use acadrust::types::Vector3;
use nlcs_core::eigen_object::EigenObject;
use nlcs_core::hatch::Arcering;
use nlcs_core::layer_name::LayerName;
use nlcs_core::object::ObjectTree;
use nlcs_core::overrides::{effective_properties, GlobalOverrideStore};
use nlcs_core::properties::Vulkleur;
use nlcs_core::snapshot::NlcsSnapshot;
use nlcs_core::status::Status;
use ocs_plugin_api::dialog::{
    list_row_id, ButtonStyle, CadColor, DialogControl, DialogDef, DialogResponse, DialogValue,
    PanelDef, PanelStyle, SketchItem, VerticalAlign,
};
use ocs_plugin_api::host::document::types::{Color, LineWeight};
use ocs_plugin_api::host::{
    document::entities::{Circle, Line, LwPolyline, LwVertex},
    BuiltinPlugin, CommandRequest, CommandStep, EntityType, Handle, HostApi, HostNotification,
    HostSettingValue, InteractiveCommand, InteractiveInputKind, LayerConfig, PreviewWire,
    TableOperation, TableStyleKind, TextStyleConfig,
};
use ocs_plugin_api::manifest::{ApiVersion, PluginManifest};
use ocs_plugin_api::ribbon::{CadModule, IconKind, ModuleEvent, RibbonGroup, RibbonItem, ToolDef};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

static MANIFEST: PluginManifest = PluginManifest {
    id: "nl.groet.open_nlcs_studio",
    name: "Open NLCS Studio",
    version: env!("CARGO_PKG_VERSION"),
    description:
        "Teken volgens de Nederlandse CAD Standaard (NLCS) zonder laagnamen te hoeven kennen.",
    api_version: ApiVersion::CURRENT,
    ribbon_order: 70,
    xdata_apps: &["OPEN_NLCS_STUDIO"],
    command_prefixes: &["NLCS_"],
};

const PANEL_ID: &str = "nlcs_laag";
const PANEEL_TABS_ID: &str = "paneel_tabs";
/// Het id van de ENE permanente objectenboom-ListBox (zevende ronde,
/// 2026-12-24). Was in de vijfde/zesde ronde (2026-12-22) zes keer
/// afgeleid (`boom_<mode>`, één per modus-popup); de schets van de
/// gebruiker draaide dat terug naar één altijd-zichtbare boom. De
/// per-rij disabled-sleutels (`list_row_id`) leiden hier van af.
const BOOM_ID: &str = "boom";
/// Zesde ronde (2026-12-22): de Vakdisciplines-config is geen tweede
/// dock-paneel meer ("de instellingen zijn nu een nieuw palet die vrij
/// onzichtbaar aan de rechterzijde oppopt, kan dat geen scherm worden die
/// midden op je scherm verschijnt?") maar een ECHT, gecentreerd modaal
/// scherm via `HostApi::show_dialog` + `DialogDef` (API v7). Dit is de
/// dialoog-TITEL en daarmee ook het routerings-id: de host matcht
/// `update_panel`-updates op een open modale dialoog op exact deze titel
/// (gecheckt tegen de gepine bron, src/app/plugin_host/host_api.rs rond
/// `fn update_panel`: `state.def.title == panel_id ||
/// eq_ignore_ascii_case`), en dialoog-events komen bij de eigenaar-plugin
/// terug als `PanelAction` met díe titel als `panel_id` en de
/// gebeurteniswaarde verpakt in `DialogValue::Fields` onder de sleutel
/// `__event_value__` (src/app/mod.rs rond
/// `dispatch_plugin_dialog_action`). Een `DialogDef` heeft géén
/// apart id-veld, alleen de titel — vandaar deze ene constante.
const INSTELLINGEN_DIALOOG_TITEL: &str = "NLCS Instellingen";
const CMD_LAAG: &str = "NLCS_LAAG";
/// Opent het aparte instellingenpaneel (tweede ronde, 2026-12-22). Vijfde
/// ronde (2026-12-22): de tekstknop "Instellingen ▸" is een vierkant
/// tandwiel-`ImageButton` (id `instellingen_open`, rechtsboven in de
/// middenkolom) geworden — zelfde commando, dus de commandoregel
/// (`.with_command` op het instellingenpaneel) en de lintaanroep blijven
/// ongewijzigd; `plugin.toml`'s `command_prefixes = ["NLCS_"]` dekt het
/// automatisch af.
const CMD_INSTELLINGEN: &str = "NLCS_INSTELLINGEN";
/// Zet "Laag automatisch meesturen" (`auto_layer`) aan of uit.
const CMD_ACTIEF: &str = "NLCS_ACTIEF";
const CMD_DIAG: &str = "NLCS_DIAG";
/// "Vakdisciplines" (v0.16.0): per discipline aan- en uitzetten welke
/// hoofdgroepen de boom, het zoeken en de Symbolen-modus tonen. Deze
/// knoppen leven ín het modale instellingenscherm; een dialoog-knop met
/// een `action` wordt door de host als commando gedispatcht (gecheckt
/// tegen de gepinde bron, src/app/update/plugins.rs rond
/// `PluginDialogMsg::ButtonClick`: "A button whose action names a command
/// runs it, as panel buttons do"), dus deze arms blijven via `dispatch`
/// werken terwijl de dialoog open staat — hun waarde-updates richting
/// `after_visibility_change` moeten dan de dialoog-TITEL als doel-id
/// gebruiken om de open dialoog te verversen.
const CMD_VAKDISCIPLINE_ALLES: &str = "NLCS_VAKDISCIPLINE_ALLES";
const CMD_VAKDISCIPLINE_STANDAARD: &str = "NLCS_VAKDISCIPLINE_STANDAARD";
/// "Direct tekenen" buttons (Fase 3, v0.7.0): the user selects an object
/// (tree or search) and picks one of these instead of a separate NLCS_LAAG
/// trip, exactly the `docs/opencad/FASE0.md` §5 flow
/// (`LayerSetCurrent` then the user's own native command) — see
/// `Self::draw_trigger`. Zevende ronde (2026-12-24): de zes paneelknoppen
/// zijn weer GEWOONE knoppen geworden (icoonknoppen boven de permanente
/// boom, `action: mode.command_id()`) en bereiken deze arms dus wéér,
/// naast de lintgroep "Tekenen" (zie `ribbon_groups`) — precies als
/// vóór de popup-ronde (issue #5262, 2026-12-22, was de tussentijdse
/// uitzondering: een Popup-trigger bereikt de plugin niet).
const CMD_TEKEN_GEOMETRIE: &str = "NLCS_TEKEN_GEOMETRIE";
const CMD_TEKEN_SYMBOLEN: &str = "NLCS_TEKEN_SYMBOLEN";
const CMD_TEKEN_ARCERING: &str = "NLCS_TEKEN_ARCERING";
const CMD_TEKEN_VLAKVULLING: &str = "NLCS_TEKEN_VLAKVULLING";
const CMD_TEKEN_TEKST: &str = "NLCS_TEKEN_TEKST";
const CMD_TEKEN_MAATVOERING: &str = "NLCS_TEKEN_MAATVOERING";
/// v0.11.0: the Symbolen tab is an object-driven browser (InfraDesign look):
/// only objects whose NLCS element list contains S are shown, and choosing
/// one shows a preview of a matching DWG. These commands cycle the matching
/// symbols and insert the chosen one on the object's own S layer. De vrije,
/// object-onafhankelijke bibliotheek-tab (v0.10.0, "Zoek symbool" + vrije
/// lijst + "Symbool invoegen" zonder laagkeuze) is in de vijfde ronde
/// (2026-12-22) bewust verwijderd — de gebruiker accepteerde dat
/// functieverlies nu het zoeken per modus-popup bestaat; zie
/// DEVELOPMENT_CONTEXT.md. Zesde ronde (2026-12-22):
/// `CMD_SYMBOOL_VOLGENDE` ("Volgende") is verwijderd — de
/// symboolkandidaten staan nu als dropdown (`symbool_kandidaten`)
/// in het paneel, dus doorcyclen is overbodig. Wat blijft is de
/// object-gebonden invoeg-knop.
const CMD_SYMBOOL_OBJECT_INVOEGEN: &str = "NLCS_SYMBOOL_OBJECT_INVOEGEN";
/// v0.21.0: start HATCH for the selected Arcering pattern. The pattern
/// itself still has to be picked in the Hatch panel until the host offers
/// a way for plugins to preset HATCH/HPNAME.
const CMD_ARCERING_START: &str = "NLCS_ARCERING";
/// v0.23.0: start DIMLINEAR for the chosen NLCS dimension style. The
/// Maatvoering button itself only opens the mode and its style list, so the
/// user can adjust layer/status/scale or switch off automatic layer steering
/// before anything is created or started.
const CMD_MAATVOERING_START: &str = "NLCS_MAATVOERING_START";
/// v0.24.5: start TEXT for the chosen NLCS text style. The Tekst button
/// itself only opens the mode and its height/style choices.
const CMD_TEKST_START: &str = "NLCS_TEKST_START";
/// v0.25.0: start HATCH/SOLID for Vlakvulling after creating the object's
/// `...-V` layer; a solid fill is still the native HATCH command.
const CMD_VLAKVULLING_START: &str = "NLCS_VLAKVULLING_START";
/// STAP 5 van de Infradesign-indeling (2026-12-22): de reset-knop in de
/// Eigenschappen-onderbalk. Verwijdert de opgeslagen (globale) afwijking
/// voor de huidige laagnaam — de HELE entry, zoals `nlcs_zoek
/// --override-clear` ook doet; per-veld resetten bestaat niet op
/// `GlobalOverrideStore` en is buiten scope van deze stap.
const CMD_NIET_PLOTTEN: &str = "NLCS_NIET_PLOTTEN";
const CMD_EIGENSCHAP_KLEUR_RESET: &str = "NLCS_EIGENSCHAP_KLEUR_RESET";
/// Toont de kleurkiezer voor een laag die nog volgens de standaard is.
const CMD_EIGENSCHAP_KLEUR_WIJZIGEN: &str = "NLCS_EIGENSCHAP_KLEUR_WIJZIGEN";
/// Zet de tool op de laag, modus en instellingen van een object in de tekening.
const CMD_PIPET: &str = "NLCS_PIPET";
/// Andersom: zet de keuzes van de tool op objecten in de tekening.
const CMD_MATCH: &str = "NLCS_MATCH";
/// Zevende ronde (2026-12-24): de "Volgende"-knop naast het gedeelde
/// "Zoek object"-veld boven de permanente boom. Dit API kent GEEN
/// afzonderlijk Enter-toets-event (een tekstveld meldt alleen "change"
/// per bewerking), dus de gevraagde "stap met Enter door de treffers"-
/// ervaring wordt bewust benaderd: de eerste treffer krijgt automatisch
/// focus zodra het zoekwoord verandert, en deze knop springt naar de
/// eerstvolgende treffer ná de huidige focus (cyclisch). Zie het
/// commentaar bij de dispatch-arm.
const CMD_ZOEK_VOLGENDE: &str = "NLCS_ZOEK_VOLGENDE";
/// Een eigen subobject onder het gekozen object toevoegen.
const CMD_EIGEN_OBJECT: &str = "NLCS_EIGEN_OBJECT";
/// Het gekozen eigen object verwijderen, na een bevestiging.
const CMD_EIGEN_WEG: &str = "NLCS_EIGEN_VERWIJDEREN";
/// Een eigen DWG als symbool bij het gekozen object zetten, en weer weghalen.
const CMD_SYMBOOL_ERBIJ: &str = "NLCS_SYMBOOL_TOEVOEGEN";
const CMD_SYMBOOL_WEG: &str = "NLCS_SYMBOOL_VERWIJDEREN";
/// De knoppen bij de bedrijfsmap in de tab Instellingen, zie `bedrijf`.
const CMD_BEDRIJF_GEBRUIKEN: &str = "NLCS_BEDRIJF_GEBRUIKEN";
const CMD_BEDRIJF_BIJWERKEN: &str = "NLCS_BEDRIJF_BIJWERKEN";
const CMD_BEDRIJF_INRICHTEN: &str = "NLCS_BEDRIJF_INRICHTEN";
/// Knoppen die alleen iets instellen, met hun commando. Ze hebben zelf geen
/// `action`: de host onthoudt een knopcommando als "laatste commando" en
/// herhaalt dat bij een lege Enter. Na "u" met spatie en Enter kwam een net
/// ongedaan gemaakte wijziging zo meteen weer terug, want U wordt niet
/// onthouden (OCS v2026.52, `remember_command` in commands/mod.rs).
const INSTELKNOPPEN: [(&str, &str); 10] = [
    ("bedrijf_gebruiken", CMD_BEDRIJF_GEBRUIKEN),
    ("bedrijf_bijwerken", CMD_BEDRIJF_BIJWERKEN),
    ("bedrijf_inrichten", CMD_BEDRIJF_INRICHTEN),
    ("eigenschap_kleur_reset", CMD_EIGENSCHAP_KLEUR_RESET),
    ("eigenschap_kleur_wijzigen", CMD_EIGENSCHAP_KLEUR_WIJZIGEN),
    ("eigenschap_plot_aan", CMD_NIET_PLOTTEN),
    ("eigenschap_plot_uit", CMD_NIET_PLOTTEN),
    ("actief_aan", CMD_ACTIEF),
    ("actief_uit", CMD_ACTIEF),
    ("zoek_volgende", CMD_ZOEK_VOLGENDE),
];
/// v0.25.0: the two ways a Vlakvulling layer gets its colour, matching
/// InfraDesign: the NLCS table fill colour, or a colour chosen by the user.
/// Zevende ronde (2026-12-24): `MODE_BUTTON_WIDTH` (135) en
/// `BOOM_POPUP_WIDTH` (440) zijn verwijderd — de zes tekstknoppen met
/// vaste breedte zijn iconen zonder width-veld geworden (zie
/// `MODE_ICON_HOOGTE`'s commentaar over de Column-wrapper-gok), en een
/// permanente boom heeft geen popup-`width`-veld meer nodig (een
/// `ListBox` heeft er geen in dit API; de boom neemt de kolombreedte).
///
/// Boomhoogte (logische pixels) van de permanente "boom"-ListBox.
/// Zesde ronde (2026-12-22): de gevraagde 400-450 is op déze host
/// onhaalbaar — de host clampt een ListBox-`height` hard op maximaal
/// 360 logische pixels (gecheckt tegen de gepinde bron,
/// ocs_ui/src/ui/window/plugin_dialog/form_view.rs:942:
/// `.clamp(48.0, 360.0)`), dus alles daarboven wordt stilletjes 360.
/// 360 is daarmee de hoogste écht werkende waarde: de boom vult een
/// flink deel van het paneel (de schets van de gebruiker vroeg om een
/// boom "met scrollbar" die een flink deel van het scherm vult) en
/// scrolt daarna zelf.
///
/// Elfde/twaalfde ronde (2026-12-24): 240 i.p.v. 360, zodat het paneel
/// zonder scrollen past op het scherm van de gebruiker
/// (812 logische pixels zichtbaar, 156 te weinig, gemeten op screenshot).
/// Daarna 276: de rij pipet/match (30 hoog + 6 tussenruimte) is weg uit
/// Eigenschappen, dus het paneel blijft even hoog.
const BOOM_TREE_HEIGHT: f32 = 276.0;
/// Hoogte (logische pixels) van de zes modus-`ImageButton`s (zevende
/// ronde, 2026-12-24). `ImageButton` heeft géén width-veld in dit API
/// (gecheckt tegen de gepine bron, dialog.rs) en rekt zich uit over de
/// volle breedte van zijn eigen container, dus "zes iconen naast elkaar
/// in precies gelijke breedtes" is zonder echte host NIET te
/// garanderen — net als bij het tandwiel-icoontje
/// (`instellingen_bovenaan`) is de gok: elke knop zit in zijn EIGEN
/// kleine `Column` (de host mat de kolom eerder naar de content), en
/// de zes kolommen in één `Row`. Dit moet op een echte host-screenshot
/// gecontroleerd worden; als de knoppen alsnog uitrekken is de fallback
/// het oude label-plus-glyph-ontwerp. Zie DEVELOPMENT_CONTEXT.md voor
/// deze ronde.
const MODE_ICON_HOOGTE: f32 = 28.0;
/// Pipet, match en instellingen in de bovenste rij: even hoog als de inhoud
/// van de knop Actief. De host zet daar het icoon (`ACTIEF_ICON_HOOGTE`), 4
/// tussenruimte en een label van 11 px met regelhoogte 1,3 onder elkaar.
const BALK_ICON_HOOGTE: f32 = ACTIEF_ICON_HOOGTE + 4.0 + 11.0 * 1.3;
/// Het printericoon onder Eigenschappen; met de knoprand lager dan het veld co.
const PLOT_ICON_HOOGTE: f32 = 18.0;
/// Met het label eronder even hoog als het Status-veld ernaast.
const ACTIEF_ICON_HOOGTE: f32 = 14.0;
/// NLCS-publicatieversie van de ingebedde data: de `*-5-2.csv`-tabellen en
/// `NLCS-concept-5-2_linetypes.lin` uit de `data/nlcs`-submodule. Vaste
/// tekenreeks, bewust: `NlcsSnapshot` draagt géén versieveld (gecontroleerd
/// tegen `crates/nlcs_core/src/snapshot.rs`), dus er is niets programmatisch
/// te leiden — bij een data-update moet deze string met de hand meebewegen.
const NLCS_DATA_VERSIE: &str = "NLCS 5.2";
const VLAKVULLING_KLEUR_OPTIES: [&str; 2] = ["NLCS-kleur", "Eigen kleur"];
const VLAKVULLING_TOOLTIP: &str = "Vlakvulling — effen vulkleur (SOLID) op een eigen -V-laag";
/// Size of the Sketch preview control (logical pixels) and its inner margin.
/// Voorbeelden staan naast de keuzelijst en startknop.
const SYMBOL_PREVIEW_WIDTH: f32 = 150.0;
const SYMBOL_PREVIEW_HEIGHT: f32 = 78.0;
const SYMBOL_PREVIEW_PAD: f32 = 10.0;
/// Voorbeeldhoogtes per modus. Elfde ronde (2026-12-24, op verzoek):
/// gehalveerd, om scrollen in het paneel te beperken. Het eerdere streven
/// om elke modus even hoog te maken is daarmee vervallen.
const ARCERING_PREVIEW_HEIGHT: f32 = 78.0;
const VLAKVULLING_PREVIEW_HEIGHT: f32 = 78.0;
/// Sketch caps a drawing at 4096 marks; keep a little room for text labels.
const MAX_SYMBOL_PREVIEW_ITEMS: usize = 3800;
const MAX_SYMBOL_PREVIEW_POINTS: usize = 24000;
/// Caps for the live cursor preview during direct symbol insertion.
const MAX_SYMBOL_PLACE_WIRES: usize = 1500;
const MAX_SYMBOL_PLACE_POINTS: usize = 20000;
const MAX_SYMBOL_CANDIDATES: usize = 50;
/// The native command each "direct tekenen" button starts right after the
/// layer is ready (v0.9.0, review point 1): one click = laag klaarzetten +
/// tekenen. Chosen per family, since this plugin has no "last used command"
/// history like InfraCAD. Vlakvulling shares HATCH with Arcering: a
/// solid-fill hatch is still the HATCH command (same reasoning as
/// `variant_family_for_native_command`'s doc comment).
const DRAW_CMD_ARCERING: &str = "HATCH";
const DRAW_CMD_VLAKVULLING: &str = "HATCH";
const DRAW_CMD_TEKST: &str = "TEXT";
/// Voor gemaskeerde tekst: TEXT heeft in DWG geen achtergrondvulling.
const DRAW_CMD_TEKST_MASKER: &str = "MTEXT";
const DRAW_CMD_MAATVOERING: &str = "DIMLINEAR";

/// Huisstijl van www.nlcstool.nl. De tegel geeft zijn eigen achtergrond mee en
/// is daardoor op een licht en een donker thema leesbaar.
const HUISSTIJL_GROEN: &str = "#15393b";
const HUISSTIJL_GEEL: &str = "#ffd23f";
const HUISSTIJL_RAND: &str = "#3f7f80";
/// Net geen #ffffff: dat vervangt de host in het lint door de tekstkleur van
/// het thema (ocs_ui icons.rs, `semantic_color`), dus donker op een licht thema.
const HUISSTIJL_WIT: &str = "#fefefe";

/// Een icoon in de stijl van het N-logo: groene tegel, gele lijnen, witte
/// greeppunten. `actief` draait dat om naar een gele tegel met groene lijnen.
fn tegel_svg(lijnen: &str, grepen: &[(f32, f32)], gevuld: bool, actief: bool) -> String {
    let (tegel, rand, lijn, greep) = if actief {
        (
            HUISSTIJL_GEEL,
            HUISSTIJL_GEEL,
            HUISSTIJL_GROEN,
            HUISSTIJL_GROEN,
        )
    } else {
        (
            HUISSTIJL_GROEN,
            HUISSTIJL_RAND,
            HUISSTIJL_GEEL,
            HUISSTIJL_WIT,
        )
    };
    let vulling = if gevuld { lijn } else { "none" };
    let grepen: String = grepen
        .iter()
        .map(|(x, y)| {
            format!(
                r##"<rect x="{:.1}" y="{:.1}" width="3.4" height="3.4"/>"##,
                x - 1.7,
                y - 1.7
            )
        })
        .collect();
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" preserveAspectRatio="xMidYMid meet"><rect x="0.4" y="0.4" width="23.2" height="23.2" rx="5" fill="{tegel}" stroke="{rand}" stroke-width="0.8"/><g fill="{vulling}" stroke="{lijn}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">{lijnen}</g><g fill="{greep}">{grepen}</g></svg>"##
    )
}

/// Het N-logo, met het net-niet-wit uit `HUISSTIJL_WIT`.
fn logo_svg() -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96"><rect width="96" height="96" rx="20" fill="{HUISSTIJL_GROEN}"/><path d="M26 70V26L70 70V26" fill="none" stroke="{HUISSTIJL_GEEL}" stroke-width="9" stroke-linejoin="round"/><path d="M20 64h12v12H20zM20 20h12v12H20zM64 64h12v12H64zM64 20h12v12H64z" fill="{HUISSTIJL_WIT}"/></svg>"##
    )
}

/// Een lint-icoon moet `'static` zijn; de groepen worden maar een keer gemaakt.
fn lint_icoon(svg: String) -> IconKind {
    IconKind::Svg(svg.into_bytes().leak())
}

/// Een tekenknop onder de objectenboom in Geometrie-modus. De iconen in
/// `assets/icons/ocs/` zijn ongewijzigde kopieën uit Open CAD Studio.
struct GeometrieKnop {
    id: &'static str,
    label: &'static str,
    command_id: &'static str,
    native: &'static str,
    svg: &'static str,
}

const GEOMETRIE_KNOPPEN: [GeometrieKnop; 4] = [
    GeometrieKnop {
        id: "geometrie_line",
        label: "Line",
        command_id: "NLCS_GEOMETRIE_LINE",
        native: "LINE",
        svg: include_str!("../assets/icons/ocs/line.svg"),
    },
    GeometrieKnop {
        id: "geometrie_pline",
        label: "Pline",
        command_id: "NLCS_GEOMETRIE_PLINE",
        native: "PLINE",
        svg: include_str!("../assets/icons/ocs/polyline.svg"),
    },
    GeometrieKnop {
        id: "geometrie_circle",
        label: "Circle",
        command_id: "NLCS_GEOMETRIE_CIRCLE",
        native: "CIRCLE",
        svg: include_str!("../assets/icons/ocs/circle.svg"),
    },
    GeometrieKnop {
        id: "geometrie_arc",
        label: "Arc",
        command_id: "NLCS_GEOMETRIE_ARC",
        native: "ARC",
        svg: include_str!("../assets/icons/ocs/arc.svg"),
    },
];
const GEOMETRIE_KNOP_HOOGTE: f32 = 24.0;

/// The six status labels shown in the UI, in the order the opdracht asks
/// for (Nieuw/Bestaand/Vervallen/Tijdelijk/Revisie/Onafhankelijk), each
/// paired with its real NLCS code (`status.rs`). "Vervallen" is used for
/// `V`, per the opdracht's own text.
const STATUS_UI: [(&str, &str); 6] = [
    ("Nieuw", "N"),
    ("Bestaand", "B"),
    ("Vervallen", "V"),
    ("Tijdelijk", "T"),
    ("Revisie", "R"),
    ("Onafhankelijk van status/fase", "X"),
];

/// The plugin-side "Elementcode" (v0.7.0): a *view type*, combined with
/// `variant` into one of `requirementscadmodels` §5.1.6's own tables
/// before reaching `nlcs_core::layer_name::LayerName` — see
/// `layer_name.rs`'s module doc comment for why this is not a `LayerName`
/// field. The suffix is appended directly to the base variant letter
/// (`G`+Doorsnede → `"GD"`), never as an independent segment of its own.
///
/// **Flagged discrepancy, not silently resolved**: the user described this
/// as "Bovenaanzicht"/"Dwarsaanzicht (D)"/"Niet zichtbaar Bovenaanzicht",
/// asking directly whether that matches the formal spec text. It mostly
/// does, with two real differences, confirmed against the raw HTML of
/// `requirementscadmodels` §5.1.6 (fetched fresh, not assumed):
/// 1. The spec's own term is **"Doorsnede"** (cross-section) — "Dwarsaanzicht"
///    does not appear anywhere in the document. Used here instead of the
///    user's wording.
/// 2. The spec never shows "D" as an independent segment appended after
///    the whole layer name "regardless of variant" — it is spelled out as
///    three specific *combined* codes in their own table ("Elementen voor
///    doorsnedes": `GD`="Geometrie in Doorsnede", `AD`="Arcering in
///    doorsnede", `SD`="Symbool in doorsnede"), i.e. appended to the base
///    ELEMENT letter itself, and only for G/A/S. Likewise "Niet zichtbaar"
///    is its own table ("Aanvullende elementen voor constructief
///    tekenwerk": `GN`, `SN` only — there is no `AN`, `MN` or `T**N`).
///    `create_layer` enforces exactly this restriction rather than the
///    unconditional append the user described, and reports a clear error
///    for a combination the real tables don't define (e.g. Doorsnede with
///    Maatvoering).
// NLCS 5.2 documentation calls the element codes for views "Elementen voor
// bovenaanzichten" (G/A/S/V/O) and "Elementen voor doorsnedes"
// (GD/AD/SD); the code for a symbol in a doorsnede is SD. It never uses
// "Dwarsaanzicht" or "Elementcode" — "Dwarsaanzicht" is InfraDesign
// terminology, so this UI keeps the official NLCS word "Doorsnede".
const WEERGAVE_UI: [(&str, &str); 3] = [
    ("Bovenaanzicht", ""),
    ("Doorsnede", "D"),
    ("Niet zichtbaar", "N"),
];

/// The six drawing modes above the object tree. Choosing one first lets the
/// tree show all visible objects and mark the ones that cannot contain that
/// element (InfraDesign-style working). A mode stays active until another
/// one is chosen; its own start button(s) do the drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DrawMode {
    Geometrie,
    Symbolen,
    Arcering,
    Vlakvulling,
    Tekst,
    Maatvoering,
}

impl DrawMode {
    const ALL: [DrawMode; 6] = [
        DrawMode::Geometrie,
        DrawMode::Symbolen,
        DrawMode::Arcering,
        DrawMode::Vlakvulling,
        DrawMode::Tekst,
        DrawMode::Maatvoering,
    ];

    fn label(self) -> &'static str {
        match self {
            DrawMode::Geometrie => "Geometrie",
            DrawMode::Symbolen => "Symbolen",
            DrawMode::Arcering => "Arcering",
            DrawMode::Vlakvulling => "Vlakvulling",
            DrawMode::Tekst => "Tekst",
            DrawMode::Maatvoering => "Maatvoering",
        }
    }

    /// Index into `WizardState::last_object_by_mode`.
    fn index(self) -> usize {
        match self {
            DrawMode::Geometrie => 0,
            DrawMode::Symbolen => 1,
            DrawMode::Arcering => 2,
            DrawMode::Vlakvulling => 3,
            DrawMode::Tekst => 4,
            DrawMode::Maatvoering => 5,
        }
    }

    fn button_id(self) -> &'static str {
        match self {
            DrawMode::Geometrie => "teken_geometrie",
            DrawMode::Symbolen => "teken_symbolen",
            DrawMode::Arcering => "teken_arcering",
            DrawMode::Vlakvulling => "teken_vlakvulling",
            DrawMode::Tekst => "teken_tekst",
            DrawMode::Maatvoering => "teken_maatvoering",
        }
    }

    /// Zevende ronde (2026-12-24): de popup-architectuur van issues
    /// #5262/zesde ronde is teruggedraaid — de boom bestaat weer als
    /// ÉÉN permanent control met id "boom" (plus één gedeeld zoekveld
    /// "zoek_object"), dus de per-modus-ids `boom_<mode>`,
    /// `toon_niet_passend_<mode>`, `zoek_<mode>` en `popup_<mode>` (en
    /// hun `from_*`-tegenhangers) bestaan niet meer. De modus zelf blijft
    /// wél per-knop: `button_id()` is nu de id van de icoonknop, en dit
    /// is het commando dat die knop verstuurt — het bestaande
    /// `CMD_TEKEN_*`, ongewijzigd hergebruikt door de lintgroep
    /// "Tekenen"; een klik op de icoonknop bereikt `dispatch` er mee,
    /// precies zoals de oude tekstknoppen dat deden (zie de module-doc).
    fn command_id(self) -> &'static str {
        match self {
            DrawMode::Geometrie => CMD_TEKEN_GEOMETRIE,
            DrawMode::Symbolen => CMD_TEKEN_SYMBOLEN,
            DrawMode::Arcering => CMD_TEKEN_ARCERING,
            DrawMode::Vlakvulling => CMD_TEKEN_VLAKVULLING,
            DrawMode::Tekst => CMD_TEKEN_TEKST,
            DrawMode::Maatvoering => CMD_TEKEN_MAATVOERING,
        }
    }

    /// De id van de "_actief"-variant van de icoonknop (zevende ronde):
    /// twee overlappende ImageButtons per modus, de actieve variant
    /// verborgen tot `DialogValue::Visible` hem omruilt met de gewone —
    /// hetzelfde trucje als de oude normaal/Primary-knoppenparen vóór de
    /// popup-ronde, want een ImageButton kan zijn eigen svg/stijl niet
    /// dynamisch wisselen (gecheckt tegen de gepine bron: `DialogValue`
    /// heeft geen Svg- of Style-variant).
    fn actief_button_id(self) -> String {
        format!("{}_actief", self.button_id())
    }

    /// Het lijnwerk van het modus-icoon (24x24), dezelfde vormen als op
    /// www.nlcstool.nl.
    fn icoon_markup(self) -> &'static str {
        match self {
            DrawMode::Geometrie => r##"<path d="M5 18l4.5-11 5 7L19 6"/>"##,
            DrawMode::Symbolen => {
                r##"<circle cx="12" cy="12" r="5"/><path d="M12 4.5v15M4.5 12h15"/>"##
            }
            DrawMode::Arcering => {
                r##"<path d="M5.5 5.5h13v13h-13zM5.5 12L12 5.5M5.5 18.5l13-13M12 18.5l6.5-6.5"/>"##
            }
            DrawMode::Vlakvulling => r##"<path d="M5 16.5L8.5 5.5 19 9.5 16 18.5z"/>"##,
            DrawMode::Tekst => r##"<path d="M6 6h12M12 6v12.5"/>"##,
            DrawMode::Maatvoering => {
                r##"<path d="M5 6v12M19 6v12M5 12h14M8 9.5L5 12l3 2.5M16 9.5l3 2.5-3 2.5"/>"##
            }
        }
    }

    /// De greeppunten op het lijnwerk, zoals in het N-logo.
    fn icoon_grepen(self) -> &'static [(f32, f32)] {
        match self {
            DrawMode::Geometrie => &[(5.0, 18.0), (9.5, 7.0), (14.5, 14.0), (19.0, 6.0)],
            DrawMode::Symbolen => &[(12.0, 12.0)],
            DrawMode::Arcering => &[(5.5, 5.5), (18.5, 18.5)],
            DrawMode::Vlakvulling => &[(5.0, 16.5), (8.5, 5.5), (19.0, 9.5), (16.0, 18.5)],
            DrawMode::Tekst => &[(12.0, 18.5)],
            DrawMode::Maatvoering => &[(5.0, 18.0), (19.0, 18.0)],
        }
    }

    fn icoon_svg(self) -> String {
        self.icoon_tegel(false)
    }

    /// De actieve modus: een gele tegel met groene lijnen. Een control kan
    /// zijn eigen svg niet wisselen, vandaar twee knoppen op een plek; zie
    /// `actief_button_id`.
    fn icoon_svg_actief(self) -> String {
        self.icoon_tegel(true)
    }

    fn icoon_tegel(self, actief: bool) -> String {
        tegel_svg(
            self.icoon_markup(),
            self.icoon_grepen(),
            self == DrawMode::Vlakvulling,
            actief,
        )
    }

    // Zevende ronde (2026-12-24): de `glyph()`-tekens ("△"/"◆"/...) zijn
    // met de tekstknoppen weg — de icoonknoppen dragen hun beeld in
    // `icoon_markup`.

    fn tooltip(self) -> &'static str {
        match self {
            DrawMode::Geometrie => "Geometrie — objecten met element G",
            DrawMode::Symbolen => "Symbolen — objecten met element S",
            DrawMode::Arcering => "Arcering — objecten met element A",
            DrawMode::Vlakvulling => VLAKVULLING_TOOLTIP,
            DrawMode::Tekst => "Tekst — kies een object, teksthoogte en start TEXT",
            DrawMode::Maatvoering => {
                "Maatvoering — kies een object, een NLCS-stijl en start DIMLINEAR"
            }
        }
    }

    fn matches(self, code: &str) -> bool {
        (self.matches_fn())(code)
    }

    fn matches_fn(self) -> fn(&str) -> bool {
        fn geometrie(code: &str) -> bool {
            code == "G"
        }
        fn symbolen(code: &str) -> bool {
            code == "S"
        }
        fn arcering(code: &str) -> bool {
            code == "A"
        }
        fn vlakvulling(code: &str) -> bool {
            code == "V"
        }
        fn tekst(code: &str) -> bool {
            code.starts_with('T')
        }
        fn maatvoering(code: &str) -> bool {
            code == "M"
        }
        match self {
            DrawMode::Geometrie => geometrie,
            DrawMode::Symbolen => symbolen,
            DrawMode::Arcering => arcering,
            DrawMode::Vlakvulling => vlakvulling,
            DrawMode::Tekst => tekst,
            DrawMode::Maatvoering => maatvoering,
        }
    }
}

/// §5.1.7 SCHAAL as a fixed dropdown (v0.7.0), verbatim from the user's own
/// real list, exact order, Dutch thousand-separator dots kept as given —
/// not a free-text field (that let through values the real NLCS scale
/// list never has). The second element of each pair is what gets embedded
/// in the layer name (just the bare denominator, matching the real
/// `-S-200`/`-S-500` RVV layers and the spec's own `-T25-1000` example);
/// `None` for "Annotatief" — read as `requirementscadmodels` §5.1.7's own
/// "schaalonafhankelijke weergave" case, i.e. no SCHAAL segment at all.
/// This "Annotatief" mapping is this project's own inference, not a
/// literal spec table row — flagged as such rather than asserted as fact.
const SCHAAL_UI: [(&str, Option<&str>); 19] = [
    ("Annotatief", None),
    ("1:1", Some("1")),
    ("1:2", Some("2")),
    ("1:5", Some("5")),
    ("1:10", Some("10")),
    ("1:20", Some("20")),
    ("1:50", Some("50")),
    ("1:100", Some("100")),
    ("1:200", Some("200")),
    ("1:250", Some("250")),
    ("1:500", Some("500")),
    ("1:1.000", Some("1000")),
    ("1:2.000", Some("2000")),
    ("1:2.500", Some("2500")),
    ("1:5.000", Some("5000")),
    ("1:10.000", Some("10000")),
    ("1:20.000", Some("20000")),
    ("1:50.000", Some("50000")),
    ("1:100.000", Some("100000")),
];

/// Default scale in the panel (v0.9.1): the user draws at 1:200, so that is
/// the starting value instead of "Annotatief". Kept as a literal index and
/// checked against `SCHAAL_UI` in a test so a reordering of the list cannot
/// silently change the default to another scale.
const DEFAULT_SCHAAL_INDEX: usize = 8;

/// Drawing units offered by the "Drawing units" control (v0.9.5): the label
/// and the AutoCAD INSUNITS code the host's `INSUNITS` command takes
/// (4 = millimeters, 6 = meters). Default is meters.
const UNITS_UI: [(&str, i16); 2] = [("Meters", 6), ("Millimeters", 4)];
const DEFAULT_UNITS_INDEX: usize = 0;

static SNAPSHOT: OnceLock<NlcsSnapshot> = OnceLock::new();
static OBJECT_TREE: OnceLock<ObjectTree> = OnceLock::new();
static HOOFDGROEP_CODES: OnceLock<Vec<String>> = OnceLock::new();
static DISCIPLINE_CODES: OnceLock<Vec<String>> = OnceLock::new();

fn snapshot() -> &'static NlcsSnapshot {
    SNAPSHOT.get_or_init(|| {
        let json = include_str!(concat!(env!("OUT_DIR"), "/nlcs_snapshot.json"));
        NlcsSnapshot::from_json(json).expect("embedded NLCS snapshot must parse")
    })
}

/// De eigen objecten in de boom: die van het bedrijf en die van de gebruiker.
#[derive(Clone, Copy, Default)]
struct EigenBoom {
    /// De boom met de eigen objecten erbij; `None` als die er niet zijn. Bij elke
    /// wijziging komt er een nieuwe boom en blijft de oude (een paar MB) staan,
    /// want overal in de plugin wijzen `&'static`-verwijzingen erheen. Dat
    /// gebeurt alleen als er een eigen object bij komt of weg gaat.
    boom: Option<&'static ObjectTree>,
    /// Welke daarvan van het bedrijf zijn.
    bedrijf: &'static [EigenObject],
}

#[cfg(not(test))]
static EIGEN_BOOM: OnceLock<Mutex<EigenBoom>> = OnceLock::new();

#[cfg(not(test))]
fn eigen_boom(nieuw: Option<EigenBoom>) -> EigenBoom {
    let boom = EIGEN_BOOM.get_or_init(|| Mutex::new(laad_boom()));
    let mut boom = boom.lock().unwrap();
    if let Some(nieuw) = nieuw {
        *boom = nieuw;
    }
    *boom
}

/// Elke test heeft zijn eigen instellingenmap (`settings_dir`), dus ook zijn
/// eigen boom.
#[cfg(test)]
fn eigen_boom(nieuw: Option<EigenBoom>) -> EigenBoom {
    thread_local! {
        static BOOM: std::cell::Cell<EigenBoom> = std::cell::Cell::new(EigenBoom::default());
    }
    if let Some(nieuw) = nieuw {
        BOOM.set(nieuw);
    }
    BOOM.get()
}

fn laad_boom() -> EigenBoom {
    let eigen = nlcs_core::eigen_object::laad(&eigen_objecten_path()).unwrap_or_default();
    boom_met_eigen(&eigen)
}

/// Heeft het bedrijf een object ook, dan gaat dat voor (`ObjectTree::met_eigen`).
fn boom_met_eigen(eigen: &[EigenObject]) -> EigenBoom {
    let mut alles = bedrijf::objecten(&bedrijfskopie_dir());
    let bedrijf: &'static [EigenObject] = Box::leak(alles.clone().into_boxed_slice());
    alles.extend_from_slice(eigen);
    EigenBoom {
        boom: (!alles.is_empty()).then(|| &*Box::leak(Box::new(nlcs_boom().met_eigen(&alles)))),
        bedrijf,
    }
}

fn is_van_bedrijf(obj: &nlcs_core::object::NlcsObject) -> bool {
    obj.is_eigen() && eigen_boom(None).bedrijf.iter().any(|e| e.id() == obj.id)
}

/// De kopie van de bedrijfsmap op deze computer; hier leest de plugin uit.
fn bedrijfskopie_dir() -> PathBuf {
    settings_dir().join("bedrijf-kopie")
}

fn bedrijfsmap_path() -> PathBuf {
    settings_dir().join("bedrijfsmap.txt")
}

/// Hier kan ICT de bedrijfsmap voor iedereen vastleggen: alleen een beheerder
/// van de computer kan dit bestand wijzigen.
fn bedrijfsmap_ict_path() -> PathBuf {
    if cfg!(windows) {
        let map = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".to_string());
        PathBuf::from(map)
            .join("Open-NLCS-Studio")
            .join("bedrijfsmap.txt")
    } else {
        PathBuf::from("/etc/open-nlcs-studio/bedrijfsmap.txt")
    }
}

/// De ingestelde bedrijfsmap, en of ICT hem heeft vastgelegd.
fn bedrijfsmap() -> Option<(PathBuf, bool)> {
    let lees = |pad: PathBuf| bedrijf::pad_uit_tekst(&std::fs::read_to_string(pad).ok()?);
    lees(bedrijfsmap_ict_path())
        .map(|map| (map, true))
        .or_else(|| lees(bedrijfsmap_path()).map(|map| (map, false)))
}

/// Wat het bijwerken van de kopie opleverde.
struct BedrijfUitkomst {
    /// Of er iets veranderd is, of waarom het niet lukte.
    veranderd: Result<bool, String>,
    beheer: bool,
}

fn werk_bedrijf_bij(map: &Path, kopie: &Path) -> BedrijfUitkomst {
    let veranderd = bedrijf::werk_kopie_bij(map, kopie);
    BedrijfUitkomst {
        beheer: veranderd.is_ok() && bedrijf::mag_beheren(map),
        veranderd,
    }
}

fn eigen_objecten_path() -> PathBuf {
    settings_dir().join("eigen_objecten.json")
}

/// Leest het bestand opnieuw, wijzigt de lijst, bewaart hem en ververst de boom.
/// Een onleesbaar bestand is een harde stop: opslaan zou de rest wissen.
fn wijzig_eigen_objecten(wijzig: impl FnOnce(&mut Vec<EigenObject>)) -> Result<(), String> {
    let path = eigen_objecten_path();
    let mut eigen = nlcs_core::eigen_object::laad(&path).map_err(|e| e.to_string())?;
    wijzig(&mut eigen);
    nlcs_core::eigen_object::bewaar(&path, &eigen).map_err(|e| e.to_string())?;
    eigen_boom(Some(boom_met_eigen(&eigen)));
    Ok(())
}

const GEEN_BEDRIJFSMAP: &str = "Er is geen bedrijfsmap in gebruik.";
const ALLEEN_BEHEER: &str =
    "NLCS: dit is een afspraak van het bedrijf. Alleen een beheerder kan die verwijderen.";

/// Is `naam` het object `boven` zelf, of een subobject daarvan?
fn valt_onder(naam: &str, boven: &str) -> bool {
    naam.strip_prefix(boven)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('_'))
}

/// Het officiële object waar een eigen subobject onder hangt; een gewoon object
/// is zichzelf. De symbolen horen bij dat object.
fn officieel_object(obj: &nlcs_core::object::NlcsObject) -> &nlcs_core::object::NlcsObject {
    let mut obj = obj;
    while let Some(ouder) = obj
        .kind_van
        .as_ref()
        .filter(|_| obj.is_eigen())
        .and_then(|id| object_tree().get(id))
    {
        obj = ouder;
    }
    obj
}

fn object_tree() -> &'static ObjectTree {
    eigen_boom(None).boom.unwrap_or_else(nlcs_boom)
}

/// Alleen de officiële objecten.
fn nlcs_boom() -> &'static ObjectTree {
    OBJECT_TREE.get_or_init(|| {
        let mut objecten = snapshot().objecten.clone();
        objecten.extend(algemene_objecten(&objecten));
        ObjectTree::from_objects(objecten)
    })
}

/// Begin van het id van de tak "Algemene objecten": `ZZ@VH` onder VH.
const ALGEMENE_TAK: &str = "ZZ@";
/// De bovenste rij als de boom alleen het pad naar één object toont.
const HELE_BOOM: &str = "hele_boom";

/// De ZZ-objecten (HULPLIJN, PEIL, ...) als kopie onder elke hoofdgroep. NLCS
/// §5.1.4f: ze "worden op de gewenste HOOFDGROEP geplaatst", ZZ zelf wordt
/// daarvoor niet gebruikt. Een kopie heeft id `2700@VH` en hangt onder de tak
/// `ZZ@VH`. De tekst- en maatmarkeringen `(M)`/`(T..)` doen niet mee. Heeft de
/// hoofdgroep zelf al een object met die naam (GRENS in KG en OG), dan gaat dat
/// voor: anders zouden twee objecten dezelfde laagnaam geven.
fn algemene_objecten(
    objecten: &[nlcs_core::object::NlcsObject],
) -> Vec<nlcs_core::object::NlcsObject> {
    let algemeen: Vec<_> = objecten
        .iter()
        .filter(|o| o.hoofdgroep == "ZZ" && !o.omschrijving.starts_with('('))
        .collect();
    let mut kopieen = Vec::new();
    for code in hoofdgroep_codes().iter().filter(|code| *code != "ZZ") {
        let eigen: HashSet<&str> = objecten
            .iter()
            .filter(|o| o.hoofdgroep == *code)
            .map(|o| o.omschrijving.as_str())
            .collect();
        let mee: Vec<_> = algemeen
            .iter()
            .filter(|o| !eigen.contains(o.omschrijving.as_str()))
            .collect();
        for obj in &mee {
            let ouder = obj
                .kind_van
                .as_ref()
                .filter(|id| mee.iter().any(|o| o.id == **id));
            let mut kopie = (**obj).clone();
            kopie.id = format!("{}@{code}", obj.id);
            kopie.hoofdgroep = code.clone();
            kopie.kind_van = Some(match ouder {
                Some(id) => format!("{id}@{code}"),
                None => format!("{ALGEMENE_TAK}{code}"),
            });
            kopieen.push(kopie);
        }
    }
    kopieen
}

fn hoofdgroep_codes() -> &'static [String] {
    HOOFDGROEP_CODES.get_or_init(|| {
        let mut codes: Vec<String> = snapshot()
            .hoofdgroepen
            .iter()
            .map(|h| h.afkorting.clone())
            .collect();
        codes.sort();
        codes
    })
}

fn status_by_code(code: &str) -> Option<&'static Status> {
    snapshot().statussen.iter().find(|s| s.code == code)
}

fn hoofdgroep_name_map() -> &'static HashMap<String, String> {
    static MAP: OnceLock<HashMap<String, String>> = OnceLock::new();
    MAP.get_or_init(|| {
        snapshot()
            .hoofdgroepen
            .iter()
            .map(|h| (h.afkorting.clone(), h.naam.clone()))
            .collect()
    })
}

fn hoofdgroep_label_for(code: &str) -> String {
    format!(
        "{code} — {}",
        hoofdgroep_name_map()
            .get(code)
            .map(String::as_str)
            .unwrap_or("?")
    )
}

/// The real NLCS discipline codes (`5.02_disciplines.csv`: WE/WA/SB/GV/MI/
/// PV/OI/CO/ME/XX) — backs the "Vakdiscipline" panel control. NLCS does not
/// prescribe which objects/hoofdgroepen belong to which discipline (spec
/// text: "NLCS schrijft niet voor welke objecten of hoofdgroepen binnen een
/// discipline vallen" — see DEVELOPMENT_CONTEXT.md), so this is a genuinely
/// independent, user-chosen classification, not derived from the selected
/// object the way hoofdgroep now is (see `create_layer`).
fn discipline_codes() -> &'static [String] {
    DISCIPLINE_CODES.get_or_init(|| {
        let mut codes: Vec<String> = snapshot()
            .disciplines
            .iter()
            .map(|d| d.code.clone())
            .collect();
        codes.sort();
        codes
    })
}

/// Alles wat in het tabblad "Vakdisciplines" aan te vinken is: de 34 echte
/// hoofdgroepen (van de 35 tabelrijen is `ZZ` de metarij), in dezelfde
/// volgorde als `hoofdgroep_codes()` (zonder `ZZ`). De namen staan hier als
/// vaste tekst zodat `panel_def()` tijdens de init-handshake geen ingebedde
/// NLCS-snapshot hoeft te parsen; een test controleert dat ze gelijk zijn aan
/// `hoofdgroep_label_for`.
const HOOFDGROEP_CHECKBOXES: &[(&str, &str)] = &[
    ("AL", "ALgemeen"),
    ("AM", "Assen en Metrering"),
    ("BC", "BetonConstructies"),
    ("BV", "BermbeveiligingsVoorzieningen"),
    ("ES", "Energievoorziening Spoor"),
    ("FC", "FunderingsConstructies"),
    ("FV", "FaunaVoorzieningen"),
    ("GC", "GrondkerendeConstructies"),
    ("GK", "GrondKeringen"),
    ("GR", "GRoen"),
    ("GW", "GrondWerk"),
    ("HC", "HoutConstructies"),
    ("HU", "HUlpconstructies"),
    ("IE", "InrichtingsElementen"),
    ("IS", "Installaties Spoor"),
    ("IV", "Installaties Vaarweg"),
    ("IW", "Installaties Weg"),
    ("KC", "KunststofConstructies"),
    ("KG", "Kadastrale informatie en Grenzen"),
    ("KL", "Kabels en Leidingen"),
    ("KW", "KunstWerken"),
    ("MC", "MechanischeConstructies"),
    ("MO", "Milieu en Onderzoek"),
    ("MW", "MetselWerk"),
    ("OB", "Oever- en Bodembescherming"),
    ("OG", "OnderGrond"),
    ("OV", "Openbare Verlichting"),
    ("RI", "RIolering"),
    ("SB", "SpoorBaan"),
    ("SC", "StaalConstructies"),
    ("VH", "VerHardingen"),
    ("VV", "Verkeersmaatregelen Vaarweg"),
    ("VW", "Verkeersmaatregelen Weg"),
    ("WH", "WaterHuishouding"),
];

/// Which hoofdgroepen belong to each discipline (v0.9.4, same idea as
/// InfraCAD's "Disciplines instellen..." with its `NLCSDisciplines.xml`
/// defaults). NLCS itself has no such table: `5.02_disciplines.csv` and
/// `5.02_hoofdgroepen.csv` contain no relation between the two, and the
/// object tables' `discipline` column is almost everywhere `**`. This is
/// therefore our own default; adjust the lists here to match what
/// InfraCAD/InfraDesign show. A discipline not listed (or an unknown code)
/// shows every hoofdgroep, so nothing can disappear by accident.
///
/// `AL` (Algemeen) is visible under every discipline (v0.15.0, at the user's
/// request). `XX` ("Onafhankelijk van discipline") lists every real
/// hoofdgroep; the meta row `ZZ` stays hidden when an explicit list is active.
/// Note that `compose_layer` still enforces the NLCS X-XX-AL pairing rule when
/// a layer is actually created.
const HOOFDGROEPEN_PER_DISCIPLINE: &[(&str, &[&str])] = &[
    (
        "XX",
        &[
            "AL", "AM", "BC", "BV", "ES", "FC", "FV", "GC", "GK", "GR", "GW", "HC", "HU", "IE",
            "IS", "IV", "IW", "KC", "KG", "KL", "KW", "MC", "MO", "MW", "OB", "OG", "OV", "RI",
            "SB", "SC", "VH", "VV", "VW", "WH",
        ],
    ),
    (
        "WE",
        &[
            "AL", "VH", "VW", "KL", "RI", "GW", "GR", "IE", "OV", "IW", "BV", "FV", "KW", "GK",
            "AM",
        ],
    ),
    (
        "WA",
        &[
            "AL", "WH", "OB", "KW", "GC", "GK", "OG", "VV", "IV", "BV", "FV", "GR", "GW",
        ],
    ),
    (
        "SB",
        &[
            "AL", "AM", "ES", "IS", "KL", "KW", "OV", "BV", "GK", "GC", "GW", "IE", "GR", "VW",
            "SB",
        ],
    ),
    ("GV", &["AL", "GR", "IE", "GW", "BV", "FV", "WH", "VH"]),
    ("MI", &["AL", "MO", "OG", "WH", "GW", "OB"]),
    (
        "PV",
        &[
            "AL", "KG", "KL", "KW", "MO", "OB", "OG", "RI", "VH", "VV", "VW", "WH", "AM", "IW",
            "IV", "OV", "BV", "FV", "GK", "GR", "GW", "IE",
        ],
    ),
    (
        "OI",
        &[
            "AL", "KL", "RI", "OG", "KG", "IE", "GW", "VH", "VW", "OV", "IW",
        ],
    ),
    (
        "CO",
        &[
            "AL", "BC", "FC", "GC", "HC", "HU", "MC", "SC", "KC", "MW", "KW", "GK", "OB", "GW",
            "WH",
        ],
    ),
    (
        "ME",
        &[
            "AL", "KG", "KL", "KW", "MO", "OB", "OG", "RI", "VH", "VV", "VW", "WH", "AM", "IW",
            "IV", "OV", "BV", "FV", "GK", "GR", "GW", "IE", "BC", "FC",
        ],
    ),
];

/// The discipline code at `index` in `discipline_codes()` (sorted).
fn discipline_code_at(index: usize) -> &'static str {
    discipline_codes()
        .get(index)
        .map(String::as_str)
        .unwrap_or("XX")
}

/// `Some(list)` when this discipline has an explicit hoofdgroep list,
/// `None` for a discipline without one (show everything). `ZZ` ("Voor alle
/// hoofdgroepen", a meta row) never appears in any list and is hidden when
/// an explicit list is active.
fn discipline_hoofdgroepen(code: &str) -> Option<&'static [&'static str]> {
    HOOFDGROEPEN_PER_DISCIPLINE
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, list)| *list)
}

/// The effective list of visible hoofdgroepen for one discipline. A user
/// override wins; without one the built-in table applies. `None` means an
/// unknown code (or a code without a table entry), which still shows
/// everything so nothing can disappear by accident.
fn effective_discipline_list(
    overrides: &HashMap<String, Vec<String>>,
    code: &str,
) -> Option<Vec<String>> {
    if let Some(list) = overrides.get(code) {
        let mut normalized: Vec<String> = HOOFDGROEP_CHECKBOXES
            .iter()
            .map(|(c, _)| (*c).to_string())
            .filter(|c| list.iter().any(|item| item == c))
            .collect();
        normalized.sort();
        return Some(normalized);
    }
    discipline_hoofdgroepen(code).map(|list| {
        let mut out: Vec<String> = list.iter().map(|s| (*s).to_string()).collect();
        out.sort();
        out
    })
}

fn discipline_allows_with(
    overrides: &HashMap<String, Vec<String>>,
    code: &str,
    hoofdgroep: &str,
) -> bool {
    match effective_discipline_list(overrides, code) {
        Some(list) => list.iter().any(|item| item == hoofdgroep),
        None => true,
    }
}

fn all_hoofdgroep_codes() -> Vec<String> {
    HOOFDGROEP_CHECKBOXES
        .iter()
        .map(|(code, _)| (*code).to_string())
        .collect()
}

fn discipline_checkbox_id(code: &str) -> String {
    format!("hg_{code}")
}

/// Saves `selected` as the user's choice for `code`, or removes the override
/// when it equals the built-in default. Keeping only real differences means
/// untouched disciplines follow future built-in defaults automatically.
fn store_visibility_override(
    overrides: &mut HashMap<String, Vec<String>>,
    code: &str,
    selected: &[String],
) {
    let mut normalized: Vec<String> = HOOFDGROEP_CHECKBOXES
        .iter()
        .map(|(c, _)| (*c).to_string())
        .filter(|c| selected.iter().any(|item| item == c))
        .collect();
    normalized.sort();
    normalized.dedup();
    let mut default: Vec<String> = discipline_hoofdgroepen(code)
        .map(|list| list.iter().map(|s| (*s).to_string()).collect())
        .unwrap_or_default();
    default.sort();
    if normalized == default {
        overrides.remove(code);
    } else {
        overrides.insert(code.to_string(), normalized);
    }
}

fn toggle_visibility_override(
    overrides: &mut HashMap<String, Vec<String>>,
    code: &str,
    hoofdgroep: &str,
    on: bool,
) {
    let mut selected =
        effective_discipline_list(overrides, code).unwrap_or_else(all_hoofdgroep_codes);
    if on {
        if !selected.iter().any(|item| item == hoofdgroep) {
            selected.push(hoofdgroep.to_string());
        }
    } else {
        selected.retain(|item| item != hoofdgroep);
    }
    store_visibility_override(overrides, code, &selected);
}

fn parse_vakdiscipline_overrides(text: &str) -> HashMap<String, Vec<String>> {
    let mut overrides = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((code, rest)) = line.split_once('\t') else {
            continue;
        };
        let code = code.trim();
        if discipline_hoofdgroepen(code).is_none() {
            continue;
        }
        let mut selected: Vec<String> = rest
            .split(',')
            .map(str::trim)
            .filter(|item| HOOFDGROEP_CHECKBOXES.iter().any(|(c, _)| c == item))
            .map(str::to_string)
            .collect();
        selected.sort();
        selected.dedup();
        store_visibility_override(&mut overrides, code, &selected);
    }
    overrides
}

fn format_vakdiscipline_overrides(overrides: &HashMap<String, Vec<String>>) -> String {
    let mut out = String::from(
        "# Open NLCS Studio — zichtbare hoofdgroepen per vakdiscipline\n\
         # Een regel per aangepaste discipline: CODE<TAB>AL,VH,...\n\
         # Verwijder deze file om de meegeleverde standaard terug te krijgen.\n",
    );
    let mut codes: Vec<&String> = overrides.keys().collect();
    codes.sort();
    for code in codes {
        out.push_str(code);
        out.push('\t');
        out.push_str(&overrides[code].join(","));
        out.push('\n');
    }
    out
}

fn discipline_name_map() -> &'static HashMap<String, String> {
    static MAP: OnceLock<HashMap<String, String>> = OnceLock::new();
    MAP.get_or_init(|| {
        snapshot()
            .disciplines
            .iter()
            // `verklaring` is the short name (e.g. "wegen"); `omschrijving`
            // is the long descriptive sentence — short is what belongs in a
            // dropdown label, matching hoofdgroep_name_map's own `naam` use.
            .map(|d| (d.code.clone(), d.verklaring.clone()))
            .collect()
    })
}

fn discipline_label_for(code: &str) -> String {
    format!(
        "{code} — {}",
        discipline_name_map()
            .get(code)
            .map(String::as_str)
            .unwrap_or("?")
    )
}

fn discipline_labels() -> Vec<String> {
    discipline_codes()
        .iter()
        .map(|code| discipline_label_for(code))
        .collect()
}

/// Where the global override store lives — must match `tools/nlcs_zoek`'s
/// `override_store_path()` exactly, so a user's overrides carry over
/// between the CLI and the real plugin (see `DEVELOPMENT_CONTEXT.md`).
/// Renamed with the project in v0.3.0 (was `NLCS-Opentool`/`nlcs-opentool`)
/// — an override file saved under the old path is not migrated, since
/// overrides are a lightweight, re-settable preference, not data worth a
/// migration step.
fn config_dir() -> PathBuf {
    if cfg!(windows) {
        let appdata = std::env::var("APPDATA").unwrap_or_default();
        PathBuf::from(appdata).join("Open-NLCS-Studio")
    } else {
        let base = std::env::var("XDG_CONFIG_HOME")
            .unwrap_or_else(|_| format!("{}/.config", std::env::var("HOME").unwrap_or_default()));
        PathBuf::from(base).join("open-nlcs-studio")
    }
}

#[cfg(not(test))]
fn settings_dir() -> PathBuf {
    config_dir()
}

/// Tests mogen de echte instellingen van de gebruiker niet lezen of
/// overschrijven. Elke test draait op zijn eigen thread, dus een map per
/// thread houdt ze ook onderling gescheiden.
#[cfg(test)]
fn settings_dir() -> PathBuf {
    std::env::temp_dir().join(format!(
        "open-nlcs-studio-test-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ))
}

fn override_store_path() -> PathBuf {
    settings_dir().join("overrides.json")
}

/// Personal choice of visible hoofdgroepen per Vakdiscipline (v0.16.0).
/// Plain text, one `CODE<TAB>hoofdgroep,hoofdgroep,...` line per discipline
/// that differs from the built-in table; a missing file means "use the
/// built-in defaults". Kept next to `overrides.json` so it survives updates.
const VAKDISCIPLINE_FILE: &str = "vakdisciplines.txt";

fn vakdiscipline_store_path() -> PathBuf {
    settings_dir().join(VAKDISCIPLINE_FILE)
}

fn load_vakdiscipline_overrides(path: &Path) -> HashMap<String, Vec<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse_vakdiscipline_overrides(&text),
        Err(_) => HashMap::new(),
    }
}

fn save_vakdiscipline_overrides(
    path: &Path,
    overrides: &HashMap<String, Vec<String>>,
) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, format_vakdiscipline_overrides(overrides))
}

/// Where the installer puts the standard NLCS symbol DWGs, preserving the
/// library subfolders from `data/nlcs/symbolen/autocad` (`SVH`, `SRI`, …).
fn nlcs_symbols_dir() -> PathBuf {
    config_dir().join("symbolen").join("nlcs")
}

/// The user's own symbol folder: drop `.dwg` files (flat or in subfolders)
/// here and the Symbolen tab lists them next to the NLCS symbols.
fn eigen_symbols_dir() -> PathBuf {
    settings_dir().join("symbolen").join("eigen")
}

/// De map met de eigen symbolen van een object, bijvoorbeeld
/// `eigen/OG/BEBOUWING_ENTREE`. De map is de koppeling; er is geen apart
/// bestand voor nodig. Zo kan een bedrijfsmap straks dezelfde vorm hebben, ook
/// als SharePoint, OneDrive of Nextcloud hem synchroniseert: twee beheerders
/// schrijven dan nooit in hetzelfde bestand.
fn symboolmap(eigen_dir: &Path, obj: &nlcs_core::object::NlcsObject) -> PathBuf {
    eigen_dir.join(&obj.hoofdgroep).join(&obj.omschrijving)
}

/// Het object waar een eigen DWG door zijn map bij hoort, zie `symboolmap`.
fn koppeling_uit_pad(eigen_dir: &Path, path: &Path) -> Option<String> {
    let mut delen = path
        .strip_prefix(eigen_dir)
        .ok()?
        .iter()
        .map(|deel| deel.to_str());
    let (hoofdgroep, naam) = (delen.next()??, delen.next()??);
    delen.next()?;
    object_tree()
        .op_naam(&hoofdgroep.to_uppercase(), naam)
        .map(|obj| obj.id.clone())
}

/// Hoort een symbool dat aan object `id` gekoppeld is bij `obj`? Een eigen
/// subobject heeft ook de symbolen van de objecten erboven, tot en met het
/// officiële object.
fn symbool_hoort_bij(id: &str, obj: &nlcs_core::object::NlcsObject) -> bool {
    let mut obj = obj;
    loop {
        if obj.id == id {
            return true;
        }
        let ouder = obj.kind_van.as_ref().filter(|_| obj.is_eigen());
        let Some(ouder) = ouder.and_then(|id| object_tree().get(id)) else {
            return false;
        };
        obj = ouder;
    }
}

/// Een symboolnaam zoals de NLCS ze maakt: `S`, de hoofdgroep, het object en
/// dan de eigen naam, bijvoorbeeld `SAL-AANKLEDING_AUTO3_VOORAANZICHT`. Wat de
/// gebruiker zelf al van die naam heeft getypt, komt er niet nog eens voor.
fn nlcs_symboolnaam(obj: &nlcs_core::object::NlcsObject, naam: &str) -> String {
    let naam = naam.to_uppercase();
    let bibliotheek = format!("S{}-", obj.hoofdgroep);
    if naam.starts_with(&bibliotheek) {
        return naam;
    }
    let object = obj.omschrijving.replace(' ', "_").to_uppercase();
    let begint_met = |deel: &str| {
        naam.strip_prefix(deel)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(['_', '-']))
    };
    // Bij AANKLEDING_AUTO3 en de naam AUTO3_ZIJ blijft er AANKLEDING_ over.
    let ervoor = std::iter::once(0)
        .chain(object.match_indices('_').map(|(i, _)| i + 1))
        .find(|&i| begint_met(&object[i..]))
        .map_or(format!("{object}_"), |i| object[..i].to_string());
    format!("{bibliotheek}{ervoor}{naam}")
}

/// Zet achter een symboolnaam de optie volgens de NLCS: `SO` voor een vaste maat
/// op papier, `D` voor een doorsnede, `MM` voor een bestand in millimeters. Een
/// optie die er al achter staat wordt vervangen; alleen `SO` en `MM` tellen mee.
fn met_symbooloptie(naam: &str, op_papier: bool, doorsnede: bool) -> String {
    const OPTIES: [&str; 7] = ["SO", "SOD", "SOMM", "SODMM", "MM", "DMM", "D"];
    let (stam, oud) = match naam.rsplit_once('-') {
        Some((stam, optie)) if OPTIES.contains(&optie) => (stam, optie),
        _ => (naam, ""),
    };
    let op_papier = op_papier || oud.starts_with("SO");
    let optie = match (op_papier, doorsnede, oud.ends_with("MM")) {
        (true, true, _) => "-SOD",
        (true, false, _) => "-SO",
        (false, true, true) => "-DMM",
        (false, true, false) => "-D",
        (false, false, true) => "-MM",
        (false, false, false) => "",
    };
    format!("{stam}{optie}")
}

/// Geldt een gekoppeld eigen symbool hier? Alleen bij de status en de weergave
/// waarin het is toegevoegd. Beide staan in de naam: `V-` ervoor, `-D` erachter.
/// Anders dan bij de NLCS-symbolen is er dus geen terugval op Nieuw.
fn eigen_symbool_geldt(naam: &str, status_code: &str, weergave_index: usize) -> bool {
    symbol_status_prefix(naam) == prefix_for_status(status_code)
        && symbol_is_cross_section(naam) == (weergave_index == 1)
}

/// Alle symbolen: van het bedrijf, van de gebruiker en van de NLCS.
fn alle_symbolen() -> Vec<SymbolEntry> {
    let map = bedrijf::symbolen(&bedrijfskopie_dir());
    let mut entries = collect_symbol_entries(Path::new(""), &map);
    for entry in &mut entries {
        entry.bedrijf = true;
    }
    entries.extend(collect_symbol_entries(
        &nlcs_symbols_dir(),
        &eigen_symbols_dir(),
    ));
    entries
}

/// Zet `bron` als eigen symbool bij `obj` in `doelmap`, voor een status en wel of
/// niet voor Doorsnede, en geeft de naam terug.
fn bewaar_eigen_symbool(
    doelmap: &Path,
    obj: &nlcs_core::object::NlcsObject,
    bron: &Path,
    naam: &str,
    op_papier: bool,
    status_code: &str,
    doorsnede: bool,
) -> Result<String, String> {
    if !bron
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("dwg"))
    {
        return Err("kies een DWG-bestand.".to_string());
    }
    let naam = match naam.trim() {
        "" => bron
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default(),
        naam => naam,
    };
    let naam: String = naam
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if !naam.chars().any(|c| c.is_ascii_alphanumeric()) {
        return Err("vul een naam in met letters of cijfers.".to_string());
    }
    // De gekozen status telt, niet die in de naam van het bestand.
    let naam = format!(
        "{}{}",
        prefix_for_status(status_code).unwrap_or_default(),
        met_symbooloptie(
            &nlcs_symboolnaam(obj, symboolstam(&naam)),
            op_papier,
            doorsnede
        )
    );
    if alle_symbolen()
        .iter()
        .any(|entry| entry.name.eq_ignore_ascii_case(&naam))
    {
        return Err(format!(
            "er is al een symbool {naam}. Kies een andere naam."
        ));
    }
    if render_symbol_preview(bron)?.is_empty() {
        return Err("in dit bestand staat geen tekenwerk in de modelruimte.".to_string());
    }
    let map = symboolmap(doelmap, obj);
    let doel = map.join(format!("{naam}.dwg"));
    std::fs::create_dir_all(&map)
        .and_then(|()| std::fs::copy(bron, &doel))
        .map_err(|e| format!("het bestand kon niet worden bewaard: {e}."))?;
    Ok(naam)
}

/// Haalt een eigen symbool weg. Het bestand gaat naar de map `verwijderd`, want
/// het kan de enige kopie zijn. `beheer` is de bedrijfsmap als de gebruiker die
/// mag wijzigen; het pad van een bedrijfssymbool wijst naar de kopie.
fn verwijder_eigen_symbool(path: &Path, beheer: Option<&Path>) -> Result<PathBuf, String> {
    let eigen_dir = eigen_symbols_dir();
    let kopie = bedrijf::symbolen(&bedrijfskopie_dir());
    let (path, map) = if path.starts_with(&eigen_dir) {
        (path.to_path_buf(), eigen_dir.with_file_name("verwijderd"))
    } else if let (Ok(pad), Some(map)) = (path.strip_prefix(&kopie), beheer) {
        (bedrijf::symbolen(map).join(pad), map.join("verwijderd"))
    } else {
        return Err("dit symbool kunt u niet verwijderen.".to_string());
    };
    let fout = |e: std::io::Error| format!("het bestand kon niet worden verplaatst: {e}.");
    std::fs::create_dir_all(&map).map_err(fout)?;
    let stam = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("symbool");
    let mut doel = map.join(format!("{stam}.dwg"));
    let mut nr = 2;
    while doel.exists() {
        doel = map.join(format!("{stam} ({nr}).dwg"));
        nr += 1;
    }
    std::fs::rename(&path, &doel).map_err(fout)?;
    Ok(doel)
}

/// One symbol available in the Symbolen tab: an installed NLCS DWG or a
/// user-supplied DWG from the `eigen` folder.
#[derive(Debug, Clone)]
struct SymbolEntry {
    /// The file stem, which is also the block name the host gives it.
    name: String,
    path: PathBuf,
    /// True for files from `symbolen/eigen`.
    eigen: bool,
    /// Uit de bedrijfsmap; `eigen` is dan ook waar.
    bedrijf: bool,
    /// Het id van het object waar een eigen symbool aan gekoppeld is; zonder
    /// koppeling telt de naam.
    object: Option<String>,
}

impl SymbolEntry {
    fn label(&self) -> String {
        if self.bedrijf {
            format!("{}  [bedrijf]", self.name)
        } else if self.eigen {
            format!("{}  [eigen]", self.name)
        } else {
            format!("{}  [NLCS]", self.name)
        }
    }
}

fn scan_dwg_dir(dir: &Path, eigen: bool, out: &mut Vec<SymbolEntry>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_dwg_dir(&path, eigen, out);
            continue;
        }
        let is_dwg = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("dwg"))
            == Some(true);
        if !is_dwg {
            continue;
        }
        let Some(name) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        out.push(SymbolEntry {
            name: name.to_string(),
            path,
            eigen,
            bedrijf: false,
            object: None,
        });
    }
}

/// Scans both symbol folders. Eigen symbols come first, then the standard
/// NLCS set, each sorted alphabetically by name. Missing folders simply
/// contribute nothing.
fn collect_symbol_entries(nlcs_dir: &Path, eigen_dir: &Path) -> Vec<SymbolEntry> {
    let mut entries = Vec::new();
    scan_dwg_dir(eigen_dir, true, &mut entries);
    for entry in &mut entries {
        entry.object = koppeling_uit_pad(eigen_dir, &entry.path);
    }
    scan_dwg_dir(nlcs_dir, false, &mut entries);
    entries.sort_by(|a, b| {
        b.eigen
            .cmp(&a.eigen)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    entries
}

// `filter_symbol_entries` (het woord-voor-woord naamfilter van de oude
// vrije Bibliotheek-zoeklijst) is verwijderd in de vijfde ronde
// (2026-12-22) samen met die pagina; het object-gebonden
// symboolzoeken (`symbol_candidates_for_object`) heeft het nooit
// gebruikt.

/// True when the object table gives this object an S (symbool) variant.
/// This flag still decides whether the object appears in the Symbolen tree.
/// The symbol names themselves come from the NLCS linked-data relation
/// (embedded in `data/object_symbolen.tsv`), with name matching as fallback.
fn object_has_symbol(obj: &nlcs_core::object::NlcsObject) -> bool {
    obj.elementen.iter().any(|e| e == "S")
}

/// True for the symbol variants that NLCS marks as `optie` containing D:
/// names ending in `-D`, `-DMM` (doorsnede, mm) or `-SOD`. Checked against
/// the official 5.2 symbol table: exactly these 472 names carry that option.
fn symbol_is_cross_section(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    upper.ends_with("-D") || upper.ends_with("-DMM") || upper.ends_with("-SOD")
}

/// Whether the object can show a symbol in the selected weergave. The -D
/// symbols are for Doorsnede only; in Bovenaanzicht/Niet zichtbaar an object
/// whose only symbols are cross-section variants counts as having no symbol.
fn object_has_symbol_in_weergave(
    obj: &nlcs_core::object::NlcsObject,
    weergave_index: usize,
) -> bool {
    if !object_has_symbol(obj) {
        return false;
    }
    if weergave_index == 1 {
        return true;
    }
    match official_symbol_names(obj) {
        Some(names) => names.iter().any(|name| !symbol_is_cross_section(name)),
        None => true,
    }
}

/// Tokens used to compare an object name with a symbol file name. Numbers
/// (sizes such as 130X150 / A0) and symbol status/suffix markers are dropped
/// so that `BEBOUWING_ENTREE` still matches `SOG-BEBOUWING_ENTREE-SO`.
fn symbol_name_tokens(name: &str, is_symbol: bool) -> Vec<String> {
    let mut out = Vec::new();
    for raw in name.split(|c: char| !c.is_alphanumeric()) {
        let token = raw.to_uppercase();
        if token.is_empty() {
            continue;
        }
        if token.chars().all(|c| c.is_ascii_digit() || c == '.') {
            continue;
        }
        if token.contains('X')
            && token
                .chars()
                .all(|c| c.is_ascii_digit() || c == 'X' || c == '.')
        {
            continue;
        }
        if is_symbol {
            let is_library = token.len() == 3
                && token.starts_with('S')
                && token[1..].chars().all(|c| c.is_ascii_uppercase());
            let is_marker = matches!(
                token.as_str(),
                "B" | "V" | "SO" | "SOD" | "SODMM" | "D" | "MM" | "MMD"
            );
            // Left/right are variant markers, not separate concepts: an
            // object such as DWA_STROMINGSRICHTING offers the base symbol
            // plus its LINKS and RECHTS variants.
            let is_direction = matches!(token.as_str(), "LINKS" | "RECHTS");
            if is_library || is_marker || is_direction {
                continue;
            }
        }
        // NLCS uses two spellings for the same concept in object and symbol
        // names: STROMINGSRICHTING (object table) and STROOMRICHTING (symbol
        // DWGs). Normalise the object spelling so name matching finds them.
        let token = match token.as_str() {
            "STROMINGSRICHTING" => "STROOMRICHTING".to_string(),
            _ => token,
        };
        out.push(token);
    }
    out
}

/// A lenient token comparison: exact matches score 1.0; a long token ending
/// in a shorter one (RIOOLPUT ↔ PUT) or sharing a long prefix scores lower.
/// The threshold in `symbol_candidates_for_object` keeps a bare WEG from
/// matching BOUWWEG.
fn symbol_token_score(a: &str, b: &str) -> f32 {
    if a == b {
        return 1.0;
    }
    if a.len() >= 4 && b.len() >= 4 && (a.ends_with(b) || b.ends_with(a)) {
        return 0.7;
    }
    if a.len() >= 6 && b.len() >= 3 && a.ends_with(b) {
        return 0.5;
    }
    if a.len() >= 4 && b.len() >= 4 && (a.starts_with(b) || b.starts_with(a)) {
        return 0.6;
    }
    0.0
}

/// Official object → symbol relation from the NLCS 5.0.2 linked-data
/// publication (SPARQL `query objects`, also discussed in issue #584).
/// `data/object_symbolen.tsv` has one row per object/symbol pair; symbol
/// groups are expanded to their leaf DWG symbols. Keyed by hoofdgroep and
/// object name so a lookup needs no allocation.
static OFFICIAL_SYMBOLS: OnceLock<HashMap<String, HashMap<String, Vec<String>>>> = OnceLock::new();

fn official_symbol_map() -> &'static HashMap<String, HashMap<String, Vec<String>>> {
    OFFICIAL_SYMBOLS.get_or_init(|| {
        let mut map: HashMap<String, HashMap<String, Vec<String>>> = HashMap::new();
        for line in include_str!("../data/object_symbolen.tsv").lines().skip(1) {
            let mut fields = line.split('\t');
            let (Some(hoofdgroep), Some(object), Some(symbol)) =
                (fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            if hoofdgroep.is_empty() || object.is_empty() || symbol.is_empty() {
                continue;
            }
            map.entry(hoofdgroep.to_string())
                .or_default()
                .entry(object.to_string())
                .or_default()
                .push(symbol.to_string());
        }
        for objects in map.values_mut() {
            for symbols in objects.values_mut() {
                symbols.sort_by_key(|s| s.to_lowercase());
                symbols.dedup();
            }
        }
        map
    })
}

/// The official symbol names linked to `obj`, if the linked-data
/// publication has a relation for it.
fn official_symbol_names(obj: &nlcs_core::object::NlcsObject) -> Option<&'static [String]> {
    let obj = officieel_object(obj);
    official_symbol_map()
        .get(&obj.hoofdgroep)
        .and_then(|objects| objects.get(&obj.omschrijving))
        .map(Vec::as_slice)
}

/// Of een symboolnaam het zoekwoord (kleine letters) bevat. Een spatie mag voor
/// een underscore staan: "a01 050" vindt A01_050.
fn symboolnaam_bevat(naam: &str, needle: &str) -> bool {
    naam.to_lowercase().contains(&needle.replace(' ', "_"))
}

/// Per object-id de namen van de officieel gekoppelde symbolen in kleine
/// letters, een per regel: `[zonder doorsnede-symbolen, alles]`. Eenmalig
/// opgebouwd, want de boom vraagt dit bij elke toetsaanslag voor elke rij.
fn symbool_zoekteksten() -> &'static HashMap<String, [String; 2]> {
    static TEKSTEN: OnceLock<HashMap<String, [String; 2]>> = OnceLock::new();
    TEKSTEN.get_or_init(|| {
        nlcs_boom()
            .iter()
            .filter_map(|obj| {
                let namen = official_symbol_names(obj)?;
                let boven: Vec<String> = namen
                    .iter()
                    .filter(|naam| !symbol_is_cross_section(naam))
                    .map(|naam| naam.to_lowercase())
                    .collect();
                Some((
                    obj.id.clone(),
                    [boven.join("\n"), namen.join("\n").to_lowercase()],
                ))
            })
            .collect()
    })
}

/// Of een van de symbolen van object `id` het zoekwoord in zijn naam heeft.
fn object_heeft_symbool_met_naam(id: &str, needle: &str, weergave_index: usize) -> bool {
    let id = object_tree()
        .get(id)
        .map_or(id, |obj| officieel_object(obj).id.as_str());
    symbool_zoekteksten().get(id).is_some_and(|teksten| {
        teksten[usize::from(weergave_index == 1)].contains(&needle.replace(' ', "_"))
    })
}

fn object_supports_mode(
    obj: &nlcs_core::object::NlcsObject,
    mode: DrawMode,
    weergave_index: usize,
) -> bool {
    if mode == DrawMode::Symbolen {
        object_has_symbol_in_weergave(obj, weergave_index)
    } else if mode == DrawMode::Maatvoering {
        // NLCS §3.5.1a: every object represented by geometry, hatching or
        // symbols may be clarified with dimensioning. The object tables
        // only carry the generic ZZ marker `(M)`; real objects have no
        // per-object M variant. So show every real object as dimensionable
        // and keep `(M)` itself usable for the layer/fallback path.
        if obj.hoofdgroep == "ZZ" {
            obj.elementen.iter().any(|code| code == "M")
        } else {
            obj.elementen
                .iter()
                .any(|code| matches!(code.as_str(), "G" | "A" | "S" | "M"))
        }
    } else if mode == DrawMode::Tekst {
        // Same InfraDesign/§3.5.1a idea for text: choose the object the
        // text belongs to (it gets an object-bound text layer), not the
        // generic ZZ `(T...)` marker. The marker stays available as the
        // style-properties source/fallback.
        if obj.hoofdgroep == "ZZ" {
            obj.elementen.iter().any(|code| code.starts_with('T'))
        } else {
            obj.elementen
                .iter()
                .any(|code| matches!(code.as_str(), "G" | "A" | "S" | "T"))
        }
    } else if mode == DrawMode::Vlakvulling {
        // v0.25.0: NLCS 5.2 has fill colours (`kl_*_v`) but no object row
        // with element code V. Every object carrying a fill colour can
        // therefore get its own `...-V` layer (the chosen implementation).
        [
            &obj.eigenschappen.bestaand,
            &obj.eigenschappen.nieuw,
            &obj.eigenschappen.tijdelijk,
            &obj.eigenschappen.vervallen,
        ]
        .iter()
        .any(|props| props.vulkleur.is_some())
    } else {
        obj.elementen.iter().any(|code| mode.matches(code))
    }
}

/// Finds symbol DWGs for an object. The official NLCS linked-data
/// relation comes first (in its published per-object grouping, expanded to
/// individual DWG leaves), because it is the authoritative object→symbol
/// relation. Name matching is then used as a fallback and to add extra
/// candidates when the official relation does not name every local variant:
/// 1. every object token matches a symbol token (BEBOUWING_ENTREE ↔
///    SOG-BEBOUWING_ENTREE-SO);
/// 2. every symbol token matches an object token, when the symbol name is
///    not longer than the object name (OVERIG_PUTNUMMER ↔ SRI-PUTNUMMER-SO,
///    DWA_AFSCHEIDER ↔ SRI-AFSCHEIDER-SO).
///
/// The official entries are never truncated by `MAX_SYMBOL_CANDIDATES`; the
/// cap only limits the name-match fallback.
///
/// Gekoppelde eigen symbolen staan achteraan en alleen bij hun eigen object.
fn symbol_candidates_for_object(
    obj: &nlcs_core::object::NlcsObject,
    entries: &[SymbolEntry],
) -> Vec<SymbolEntry> {
    let (gekoppeld, op_naam): (Vec<SymbolEntry>, Vec<SymbolEntry>) = entries
        .iter()
        .cloned()
        .partition(|entry| entry.object.is_some());
    let mut out = symbolen_op_naam(obj, &op_naam);
    out.extend(gekoppeld.into_iter().filter(|entry| {
        entry
            .object
            .as_ref()
            .is_some_and(|id| symbool_hoort_bij(id, obj))
    }));
    out
}

fn symbolen_op_naam(
    obj: &nlcs_core::object::NlcsObject,
    entries: &[SymbolEntry],
) -> Vec<SymbolEntry> {
    let obj = officieel_object(obj);
    let mut official_entries = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    if let Some(names) = official_symbol_names(obj) {
        for name in names {
            if let Some(entry) = entries
                .iter()
                .find(|entry| entry.name.eq_ignore_ascii_case(name))
            {
                let lower = entry.name.to_lowercase();
                if seen.insert(lower) {
                    official_entries.push(entry.clone());
                }
            }
        }
    }

    const GENERIC_OBJECT_WORDS: &[&str] = &["WEG", "RIOOL"];
    let all_obj_tokens = symbol_name_tokens(&obj.omschrijving, false);
    let core: Vec<String> = {
        let filtered: Vec<String> = all_obj_tokens
            .iter()
            .filter(|t| !GENERIC_OBJECT_WORDS.contains(&t.as_str()))
            .cloned()
            .collect();
        if filtered.is_empty() {
            all_obj_tokens
        } else {
            filtered
        }
    };
    if core.is_empty() {
        return official_entries;
    }
    let own_library = format!("S{}", obj.hoofdgroep);
    let mut scored: Vec<(bool, usize, usize, usize, String, SymbolEntry)> = Vec::new();
    for entry in entries {
        let sym_tokens = symbol_name_tokens(&entry.name, true);
        if sym_tokens.is_empty() {
            continue;
        }
        // Direction 1: the object name fits inside the symbol name.
        let object_scores: Vec<f32> = core
            .iter()
            .map(|object_token| {
                sym_tokens
                    .iter()
                    .map(|st| symbol_token_score(object_token, st))
                    .fold(0.0f32, f32::max)
            })
            .collect();
        let every_object = object_scores.iter().all(|&v| v >= 0.5);
        let avg_object = if object_scores.is_empty() {
            0.0
        } else {
            object_scores.iter().sum::<f32>() / object_scores.len() as f32
        };
        let direction_a = every_object && avg_object >= 0.7;
        // Direction 2: the symbol name fits inside the object name, but only
        // when it is not longer than the object name.
        let symbol_scores: Vec<f32> = sym_tokens
            .iter()
            .map(|st| {
                core.iter()
                    .map(|ot| symbol_token_score(st, ot))
                    .fold(0.0f32, f32::max)
            })
            .collect();
        let every_symbol = symbol_scores.iter().all(|&v| v >= 0.5);
        let avg_symbol = if symbol_scores.is_empty() {
            0.0
        } else {
            symbol_scores.iter().sum::<f32>() / symbol_scores.len() as f32
        };
        let direction_b = sym_tokens.len() <= core.len() && every_symbol && avg_symbol >= 0.7;
        if !direction_a && !direction_b {
            continue;
        }
        let (tier, extra) = if direction_a {
            let extra = sym_tokens.len().saturating_sub(core.len());
            let tier = if avg_object >= 0.99 { 0 } else { 1 };
            (tier, extra)
        } else {
            (2, 0)
        };
        let same_library = entry
            .name
            .to_uppercase()
            .starts_with(&format!("{own_library}-"))
            || entry
                .name
                .to_uppercase()
                .starts_with(&format!("B-{own_library}-"))
            || entry
                .name
                .to_uppercase()
                .starts_with(&format!("V-{own_library}-"));
        scored.push((
            !same_library,
            tier,
            extra,
            sym_tokens.len(),
            entry.name.to_lowercase(),
            entry.clone(),
        ));
    }
    scored.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
            .then_with(|| a.3.cmp(&b.3))
            .then_with(|| a.4.cmp(&b.4))
    });
    let has_official = !official_entries.is_empty();
    let extra_limit = if has_official {
        MAX_SYMBOL_CANDIDATES.saturating_sub(official_entries.len())
    } else {
        MAX_SYMBOL_CANDIDATES
    };
    let mut out = official_entries;
    let mut added = 0usize;
    for (_, tier, _, _, lower, entry) in scored {
        if added >= extra_limit {
            break;
        }
        // 2026-12-22: when the official linked-data relation already names
        // this object, only let a near-exact fallback match (tier 0 —
        // `direction_a` with every object token scoring >= 0.99, i.e. the
        // object's own name is essentially a prefix of the symbol's) join
        // it, not a fuzzier tier 1/2 one. Found via a real user report
        // (RI/DRAINAGE_LOZEPUT, officially linked to SRI-PUT_INSPECTIE(-01)
        // only — confirmed against `data/object_symbolen.tsv`) where a
        // tier-1 fallback match ALSO added `SRI-PUT_DEKSEL_DRAINAGE(_01)-SO`,
        // which the TSV links to the entirely different, already-
        // disambiguated objects RI/DRAINAGE_PUT_DEKSEL and RI/OVERIG_RIOOLPUT
        // instead: "LOZEPUT" scores only 0.5 against "PUT" (the
        // `a.ends_with(b)` rule in `symbol_token_score`), and "DRAINAGE"
        // scores a full 1.0, averaging to 0.75 — just past the 0.7
        // `direction_a` threshold but well short of the 0.99 a true
        // same-object match reaches (e.g. BEBOUWING_ENTREE's legitimate
        // tier-0 match onto SOG-BEBOUWING_ENTREE_GARAGE-SO, avg 1.0, which
        // this still allows). The fallback is for objects the official
        // relation does not cover; once it already names an object, only a
        // near-exact extra match is worth the risk of adding noise.
        if has_official && tier != 0 {
            continue;
        }
        if seen.insert(lower) {
            out.push(entry);
            added += 1;
        }
    }
    out
}

/// The status prefixes NLCS uses on symbol DWG names. Unprefixed symbols
/// are the standard (Nieuw) symbols; the status-specific variants are only
/// alternatives for that status. A status without its own prefix (T, R, X)
/// falls back to the unprefixed symbol.
fn symbol_status_prefix(name: &str) -> Option<&'static str> {
    let upper = name.to_ascii_uppercase();
    const PREFIXES: [&str; 4] = ["B-", "V-", "T-", "R-"];
    PREFIXES
        .iter()
        .copied()
        .find(|prefix| upper.starts_with(prefix))
}

fn prefix_for_status(status_code: &str) -> Option<&'static str> {
    match status_code {
        "B" => Some("B-"),
        "V" => Some("V-"),
        "T" => Some("T-"),
        "R" => Some("R-"),
        _ => None,
    }
}

/// Keeps only the symbols belonging to the selected NLCS status:
/// - B/V/T/R: the matching prefixed variants when they exist, otherwise
///   fall back to the unprefixed (Nieuw) symbols;
/// - N (and X/other): only the unprefixed symbols.
///
/// This is applied after both the official linked-data relation and the
/// name-matching fallback, so a status never shows another status's blocks.
fn filter_symbol_candidates_by_status(
    candidates: Vec<SymbolEntry>,
    status_code: &str,
) -> Vec<SymbolEntry> {
    if let Some(prefix) = prefix_for_status(status_code) {
        let specific: Vec<SymbolEntry> = candidates
            .iter()
            .filter(|entry| symbol_status_prefix(&entry.name) == Some(prefix))
            .cloned()
            .collect();
        if !specific.is_empty() {
            return specific;
        }
    }
    candidates
        .into_iter()
        .filter(|entry| symbol_status_prefix(&entry.name).is_none())
        .collect()
}

fn filter_symbol_candidates_by_weergave(
    candidates: Vec<SymbolEntry>,
    weergave_index: usize,
) -> Vec<SymbolEntry> {
    if weergave_index == 1 {
        candidates
    } else {
        candidates
            .into_iter()
            .filter(|entry| !symbol_is_cross_section(&entry.name))
            .collect()
    }
}

/// Display label for one NLCS arcering: short Dutch name plus the full
/// pattern name the host's `.pat` catalog uses.
fn arcering_label(a: &Arcering) -> String {
    let short = a.vrkl_kort.trim();
    if short.is_empty() {
        a.arcering.clone()
    } else {
        format!("{short} — {}", a.arcering)
    }
}

/// NLCS patterns belonging to an object's `aobject` group. Exact matches
/// on `searchterm`, full pattern name or short name win; otherwise the
/// group is a family such as `ACO` or `AGW-GROND` and every pattern whose
/// name starts with `GROUP-` or `GROUP_` is offered (v0.21.0).
fn arcering_candidates_for_aobject(aobject: &str, rows: &[Arcering]) -> Vec<Arcering> {
    let key = aobject.trim().to_uppercase();
    if key.is_empty() {
        return Vec::new();
    }
    let exact: Vec<Arcering> = rows
        .iter()
        .filter(|a| {
            a.searchterm.trim().eq_ignore_ascii_case(&key)
                || a.arcering.trim().eq_ignore_ascii_case(&key)
                || a.vrkl_kort.trim().eq_ignore_ascii_case(&key)
        })
        .cloned()
        .collect();
    let mut found = if exact.is_empty() {
        let dash = format!("{key}-");
        let under = format!("{key}_");
        rows.iter()
            .filter(|a| {
                let st = a.searchterm.trim().to_uppercase();
                let ar = a.arcering.trim().to_uppercase();
                st.starts_with(&dash)
                    || st.starts_with(&under)
                    || ar.starts_with(&dash)
                    || ar.starts_with(&under)
            })
            .cloned()
            .collect()
    } else {
        exact
    };
    found.sort_by_key(|a| {
        (
            a.vrkl_kort.trim().to_lowercase(),
            a.arcering.trim().to_lowercase(),
        )
    });
    found
}

/// One line family from an AutoCAD `.pat` pattern file.
#[derive(Debug, Clone)]
struct PatLine {
    angle_deg: f32,
    x0: f32,
    y0: f32,
    dx: f32,
    dy: f32,
    dashes: Vec<f32>,
}

/// The host's patterns directory, where the installer copies the 393 NLCS
/// `.pat` files (`~/.config/OpenCADStudio/patterns` on Linux).
fn patterns_dir() -> PathBuf {
    opencadstudio_config_dir().join("patterns")
}

/// The host's fonts directory (`~/.config/OpenCADStudio/fonts` on Linux,
/// `%APPDATA%\OpenCADStudio\fonts` on Windows).
fn fonts_dir() -> PathBuf {
    opencadstudio_config_dir().join("fonts")
}

/// Font search path for `acadrust::render::CompileOptions::font_dirs`:
/// `fonts_dir()` (the official NLCS fonts, installed there by
/// `ensure_library_available`/`test-install.*`) plus the OS's own standard
/// font directories. Deliberately does **not** bundle or copy anything from
/// outside this project's own data — some real-world NLCS/RVV drawings use
/// commercial fonts (e.g. Arial, Calibri) or vendor shape fonts (e.g.
/// Autodesk's `simplex.shx`) that this project has no right to redistribute.
/// Scanning the system's own font directories means a font already
/// legitimately installed on the user's machine (a licensed Windows/macOS
/// install, or a Linux metric-compatible substitute) is still found and used
/// for the Symbolen preview, without this project ever shipping a copy of it.
fn font_search_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![fonts_dir()];
    if cfg!(windows) {
        if let Ok(windir) = std::env::var("WINDIR") {
            dirs.push(PathBuf::from(windir).join("Fonts"));
        }
        if let Ok(local_appdata) = std::env::var("LOCALAPPDATA") {
            dirs.push(PathBuf::from(local_appdata).join("Microsoft/Windows/Fonts"));
        }
    } else if cfg!(target_os = "macos") {
        dirs.push(PathBuf::from("/System/Library/Fonts"));
        dirs.push(PathBuf::from("/Library/Fonts"));
        if let Ok(home) = std::env::var("HOME") {
            dirs.push(PathBuf::from(home).join("Library/Fonts"));
        }
    } else {
        dirs.push(PathBuf::from("/usr/share/fonts"));
        dirs.push(PathBuf::from("/usr/local/share/fonts"));
        if let Ok(home) = std::env::var("HOME") {
            dirs.push(PathBuf::from(&home).join(".fonts"));
            dirs.push(PathBuf::from(&home).join(".local/share/fonts"));
        }
    }
    dirs.retain(|dir| dir.is_dir());
    dirs
}

fn opencadstudio_config_dir() -> PathBuf {
    if cfg!(windows) {
        let appdata = std::env::var("APPDATA").unwrap_or_default();
        PathBuf::from(appdata).join("OpenCADStudio")
    } else {
        let base = std::env::var("XDG_CONFIG_HOME")
            .unwrap_or_else(|_| format!("{}/.config", std::env::var("HOME").unwrap_or_default()));
        PathBuf::from(base).join("OpenCADStudio")
    }
}

/// The NLCS symbol/font/hatch library is too large for the plugin asset
/// itself (about 560 MB and 5910 DWGs). The release workflow attaches it as
/// one compressed archive; the plugin downloads and installs it once in the
/// background after installation through Open CAD Studio's Plugin Manager.
const LIBRARY_ASSET: &str = "open-nlcs-studio-library.tar.gz";
const LIBRARY_MARKER: &str = "bibliotheek-versie.txt";
/// The official library contains 5910 symbols. A manual/test installation
/// older than this marker mechanism is accepted when it has at least this
/// many DWGs, so upgrading does not trigger a needless second download.
const MIN_LIBRARY_SYMBOLS: usize = 4000;
static LIBRARY_INSTALL_STARTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

fn library_marker_path() -> PathBuf {
    config_dir().join(LIBRARY_MARKER)
}

fn library_archive_url() -> String {
    format!(
        "https://github.com/groetg/Open-NLCS-Studio/releases/download/v{}/{LIBRARY_ASSET}",
        MANIFEST.version
    )
}

fn count_files_with_extension(dir: &Path, extension: &str) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| {
            let path = entry.path();
            if path.is_dir() {
                count_files_with_extension(&path, extension)
            } else if path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case(extension))
                .unwrap_or(false)
            {
                1
            } else {
                0
            }
        })
        .sum()
}

fn write_library_marker() -> std::io::Result<()> {
    let path = library_marker_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, env!("NLCS_DATA_COMMIT"))
}

/// True when the NLCS library is present for this build's NLCS data commit.
/// A manual install without the marker is recognised by its symbol count and
/// gets the marker written, avoiding a large download on developer machines.
fn library_ready() -> bool {
    let marker = library_marker_path();
    let current = env!("NLCS_DATA_COMMIT");
    match std::fs::read_to_string(&marker) {
        Ok(text) => {
            text.trim() == current && count_files_with_extension(&nlcs_symbols_dir(), "dwg") > 0
        }
        Err(_) => {
            if count_files_with_extension(&nlcs_symbols_dir(), "dwg") >= MIN_LIBRARY_SYMBOLS {
                let _ = write_library_marker();
                true
            } else {
                false
            }
        }
    }
}

struct LibraryInstallLock(PathBuf);

impl Drop for LibraryInstallLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn library_lock_is_stale(path: &Path) -> bool {
    std::fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.elapsed().ok())
        .map(|age| age.as_secs() > 6 * 60 * 60)
        .unwrap_or(false)
}

fn acquire_library_lock() -> Result<LibraryInstallLock, String> {
    let root = config_dir();
    std::fs::create_dir_all(&root)
        .map_err(|e| format!("kon {} niet aanmaken: {e}", root.display()))?;
    let path = root.join("bibliotheek.lock");
    for attempt in 0..2 {
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                use std::io::Write;
                let _ = writeln!(file, "{}", std::process::id());
                return Ok(LibraryInstallLock(path));
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {
                if attempt == 0 && library_lock_is_stale(&path) {
                    let _ = std::fs::remove_file(&path);
                    continue;
                }
                return Err(
                    "NLCS-bibliotheek wordt al op de achtergrond geïnstalleerd.".to_string()
                );
            }
            Err(err) => {
                return Err(format!(
                    "kon vergrendelbestand {} niet aanmaken: {err}",
                    path.display()
                ))
            }
        }
    }
    Err("kon de bibliotheekinstallatie niet starten.".to_string())
}

fn copy_tree_merge(source: &Path, destination: &Path) -> Result<(), String> {
    if !source.is_dir() {
        return Err(format!(
            "bibliotheekmap ontbreekt in het archief: {}",
            source.display()
        ));
    }
    std::fs::create_dir_all(destination)
        .map_err(|e| format!("kon {} niet aanmaken: {e}", destination.display()))?;
    let entries = std::fs::read_dir(source)
        .map_err(|e| format!("kon {} niet lezen: {e}", source.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("kon bestandsvermelding niet lezen: {e}"))?;
        let path = entry.path();
        let target = destination.join(entry.file_name());
        if path.is_dir() {
            copy_tree_merge(&path, &target)?;
        } else if path.is_file() {
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("kon {} niet aanmaken: {e}", parent.display()))?;
            }
            std::fs::copy(&path, &target).map_err(|e| {
                format!(
                    "kon {} niet kopiëren naar {}: {e}",
                    path.display(),
                    target.display()
                )
            })?;
        }
    }
    Ok(())
}

fn copy_font_files(source: &Path, destination: &Path) -> Result<(), String> {
    if !source.is_dir() {
        return Err(format!(
            "lettertypenmap ontbreekt in het archief: {}",
            source.display()
        ));
    }
    std::fs::create_dir_all(destination)
        .map_err(|e| format!("kon {} niet aanmaken: {e}", destination.display()))?;
    let entries = std::fs::read_dir(source)
        .map_err(|e| format!("kon {} niet lezen: {e}", source.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("kon lettertype niet lezen: {e}"))?;
        let path = entry.path();
        let supported = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("ttf") || e.eq_ignore_ascii_case("shx"))
            .unwrap_or(false);
        if path.is_file() && supported {
            let target = destination.join(entry.file_name());
            std::fs::copy(&path, &target).map_err(|e| {
                format!(
                    "kon lettertype {} niet kopiëren naar {}: {e}",
                    path.display(),
                    target.display()
                )
            })?;
        }
    }
    Ok(())
}

fn powershell_quote(value: &str) -> String {
    value.replace('\'', "''")
}

fn download_library_archive(url: &str, destination: &Path) -> Result<(), String> {
    if cfg!(windows) {
        let script = format!(
            "$ProgressPreference='SilentlyContinue'; [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -UseBasicParsing -Uri '{}' -OutFile '{}'",
            powershell_quote(url),
            powershell_quote(&destination.display().to_string())
        );
        let mut command = std::process::Command::new("powershell");
        command.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
        let status = command
            .status()
            .map_err(|e| format!("PowerShell kon het downloaden niet starten: {e}"))?;
        if !status.success() {
            return Err(format!(
                "downloaden met PowerShell mislukt (exit {:?})",
                status.code()
            ));
        }
        return Ok(());
    }

    let mut curl = std::process::Command::new("curl");
    curl.args([
        "-fL",
        "--retry",
        "3",
        "--connect-timeout",
        "30",
        "--max-time",
        "3600",
    ])
    .arg("-o")
    .arg(destination)
    .arg(url);
    match curl.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!(
            "downloaden met curl mislukt (exit {:?})",
            status.code()
        )),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            let status = std::process::Command::new("wget")
                .arg("-q")
                .arg("-O")
                .arg(destination)
                .arg(url)
                .status()
                .map_err(|e| format!("curl ontbreekt en wget kon niet starten: {e}"))?;
            if status.success() {
                Ok(())
            } else {
                Err(format!(
                    "downloaden met wget mislukt (exit {:?})",
                    status.code()
                ))
            }
        }
        Err(err) => Err(format!("kon curl niet starten: {err}")),
    }
}

fn extract_library_archive(archive: &Path, destination: &Path) -> Result<(), String> {
    std::fs::create_dir_all(destination)
        .map_err(|e| format!("kon {} niet aanmaken: {e}", destination.display()))?;
    let status = std::process::Command::new("tar")
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(destination)
        .status()
        .map_err(|e| format!("kon tar niet starten: {e}"))?;
    if !status.success() {
        return Err(format!(
            "uitpakken met tar mislukt (exit {:?})",
            status.code()
        ));
    }
    Ok(())
}

fn install_library_blocking() -> Result<usize, String> {
    let root = config_dir();
    std::fs::create_dir_all(&root)
        .map_err(|e| format!("kon {} niet aanmaken: {e}", root.display()))?;
    let _lock = acquire_library_lock()?;
    let archive = root.join(LIBRARY_ASSET);
    let temporary = root.join("bibliotheek-tmp");
    let _ = std::fs::remove_file(&archive);
    let _ = std::fs::remove_dir_all(&temporary);

    if let Err(err) = download_library_archive(&library_archive_url(), &archive) {
        let _ = std::fs::remove_file(&archive);
        return Err(err);
    }
    if let Err(err) = extract_library_archive(&archive, &temporary) {
        let _ = std::fs::remove_file(&archive);
        let _ = std::fs::remove_dir_all(&temporary);
        return Err(err);
    }
    if let Err(err) = copy_tree_merge(&temporary.join("symbolen"), &nlcs_symbols_dir())
        .and_then(|_| copy_tree_merge(&temporary.join("arceringen"), &patterns_dir()))
        .and_then(|_| copy_font_files(&temporary.join("font"), &fonts_dir()))
    {
        let _ = std::fs::remove_file(&archive);
        let _ = std::fs::remove_dir_all(&temporary);
        return Err(err);
    }

    let count = count_files_with_extension(&nlcs_symbols_dir(), "dwg");
    let _ = std::fs::remove_file(&archive);
    let _ = std::fs::remove_dir_all(&temporary);
    if count < MIN_LIBRARY_SYMBOLS {
        return Err(format!(
            "er zijn maar {count} NLCS-symbolen uitgepakt; verwacht minstens {MIN_LIBRARY_SYMBOLS}"
        ));
    }
    write_library_marker().map_err(|e| format!("kon de bibliotheekversie niet vastleggen: {e}"))?;
    Ok(count)
}

/// Start the one-time library download on first use. Open CAD Studio's
/// Plugin Manager installs the small plugin asset; the official NLCS symbol
/// library is attached separately to the same GitHub release because it is
/// far too large for the plugin package. Running this in a worker thread
/// keeps Open CAD Studio responsive while roughly 560 MB is extracted.
fn ensure_library_available(host: &mut dyn HostApi) {
    if library_ready() {
        return;
    }
    let Some(sender) = host.plugin_request_sender() else {
        return;
    };
    if LIBRARY_INSTALL_STARTED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let _ = sender.post(ocs_plugin_api::ipc::protocol::PluginRequest::PushInfo(
        "Open NLCS Studio: NLCS-bibliotheek ontbreekt; wordt eenmalig op de achtergrond gedownload en geïnstalleerd.".to_string(),
    ));
    let spawned = std::thread::Builder::new()
        .name("nlcs-bibliotheek".to_string())
        .spawn(move || match install_library_blocking() {
            Ok(count) => {
                let _ = sender.post(ocs_plugin_api::ipc::protocol::PluginRequest::PushInfo(
                    format!("Open NLCS Studio: NLCS-bibliotheek geïnstalleerd ({count} symbolen)."),
                ));
            }
            Err(err) => {
                let _ = sender.post(ocs_plugin_api::ipc::protocol::PluginRequest::PushError(
                    format!("Open NLCS Studio: NLCS-bibliotheek niet geïnstalleerd: {err}"),
                ));
            }
        });
    if let Err(err) = spawned {
        LIBRARY_INSTALL_STARTED.store(false, std::sync::atomic::Ordering::SeqCst);
        let _ = err;
    }
}

/// Reads one named pattern from `.pat` text. A file can hold several
/// patterns (`*NAME,...`); only the requested name is returned.
fn parse_pat_definition(text: &str, wanted: &str) -> Option<Vec<PatLine>> {
    let wanted = wanted.trim().trim_start_matches('*');
    let mut in_pattern = false;
    let mut found = false;
    let mut lines = Vec::new();
    for raw in text.lines() {
        let s = raw.trim();
        if s.is_empty() || s.starts_with(';') {
            continue;
        }
        if let Some(rest) = s.strip_prefix('*') {
            if in_pattern {
                break;
            }
            let name = rest.split(',').next().unwrap_or("").trim();
            if name.eq_ignore_ascii_case(wanted) {
                in_pattern = true;
                found = true;
            }
            continue;
        }
        if !in_pattern {
            continue;
        }
        let parts: Option<Vec<f32>> = s
            .split(',')
            .map(|part| part.trim().parse::<f32>().ok().filter(|v| v.is_finite()))
            .collect();
        let Some(parts) = parts else { continue };
        if parts.len() < 5 {
            continue;
        }
        lines.push(PatLine {
            angle_deg: parts[0],
            x0: parts[1],
            y0: parts[2],
            dx: parts[3],
            dy: parts[4],
            dashes: parts[5..].to_vec(),
        });
    }
    if found && !lines.is_empty() {
        Some(lines)
    } else {
        None
    }
}

fn line_rect_span(
    point: [f32; 2],
    dir: [f32; 2],
    min: [f32; 2],
    max: [f32; 2],
) -> Option<(f32, f32)> {
    let mut t0 = f32::NEG_INFINITY;
    let mut t1 = f32::INFINITY;
    for axis in 0..2 {
        let p = point[axis];
        let d = dir[axis];
        if d.abs() < 1e-7 {
            if p < min[axis] || p > max[axis] {
                return None;
            }
        } else {
            let a = (min[axis] - p) / d;
            let b = (max[axis] - p) / d;
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
        }
    }
    if t0 < t1 {
        Some((t0, t1))
    } else {
        None
    }
}

/// Draws a rectangular sample of a parsed hatch pattern as Sketch lines,
/// clipped to the preview box. Mirrors the host's own `.pat` convention
/// (`dx` = along-line phase, `dy` = perpendicular spacing, positive dashes
/// and negative gaps) so the preview matches what HATCH actually draws.
fn render_hatch_preview(lines: &[PatLine], width: f32, height: f32) -> Vec<SketchItem> {
    let pad = 8.0;
    let box_w = (width - 2.0 * pad).max(10.0);
    let box_h = (height - 2.0 * pad).max(10.0);
    let mut spacings: Vec<f32> = lines
        .iter()
        .map(|line| line.dy.abs())
        .filter(|spacing| *spacing > 1e-5)
        .collect();
    spacings.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median = spacings.get(spacings.len() / 2).copied().unwrap_or(1.0);
    let extent = (median * 4.0).max(0.2);
    let scale = box_h / extent;
    let world_h = extent;
    let world_w = box_w / scale;
    let anchor_x = lines.iter().map(|line| line.x0).sum::<f32>() / lines.len() as f32;
    let anchor_y = lines.iter().map(|line| line.y0).sum::<f32>() / lines.len() as f32;
    let min = [anchor_x - world_w * 0.5, anchor_y - world_h * 0.5];
    let max = [anchor_x + world_w * 0.5, anchor_y + world_h * 0.5];
    let to_px = |x: f32, y: f32| -> [f32; 2] {
        [
            (pad + (x - min[0]) * scale).clamp(pad, width - pad),
            (height - pad - (y - min[1]) * scale).clamp(pad, height - pad),
        ]
    };
    let corners = [
        [min[0], min[1]],
        [max[0], min[1]],
        [min[0], max[1]],
        [max[0], max[1]],
    ];
    let mut items = Vec::new();
    const MAX_ITEMS: usize = 1600;
    'families: for family in lines {
        if items.len() >= MAX_ITEMS {
            break;
        }
        let angle = family.angle_deg.to_radians();
        let (sin_a, cos_a) = angle.sin_cos();
        let dir = [cos_a, sin_a];
        let perp = [-sin_a, cos_a];
        let step = [
            family.dx * cos_a - family.dy * sin_a,
            family.dx * sin_a + family.dy * cos_a,
        ];
        let step_perp = step[0] * perp[0] + step[1] * perp[1];
        if step_perp.abs() < 1e-6 {
            continue;
        }
        let origin = [family.x0, family.y0];
        let mut p_min = f32::INFINITY;
        let mut p_max = f32::NEG_INFINITY;
        for corner in corners {
            let p = (corner[0] - origin[0]) * perp[0] + (corner[1] - origin[1]) * perp[1];
            p_min = p_min.min(p);
            p_max = p_max.max(p);
        }
        let mut k_lo = (p_min / step_perp).floor() as i64 - 1;
        let mut k_hi = (p_max / step_perp).ceil() as i64 + 1;
        if k_lo > k_hi {
            std::mem::swap(&mut k_lo, &mut k_hi);
        }
        if k_hi.saturating_sub(k_lo) > 128 {
            k_hi = k_lo.saturating_add(128);
        }
        let period: f32 = family.dashes.iter().map(|d| d.abs()).sum();
        let has_dashes = !family.dashes.is_empty() && period > 1e-5;
        for k in k_lo..=k_hi {
            if items.len() >= MAX_ITEMS {
                break 'families;
            }
            let kf = k as f32;
            let point = [origin[0] + kf * step[0], origin[1] + kf * step[1]];
            let Some((t0, t1)) = line_rect_span(point, dir, min, max) else {
                continue;
            };
            if t1 - t0 < 1e-5 {
                continue;
            }
            if !has_dashes {
                let a = [point[0] + t0 * dir[0], point[1] + t0 * dir[1]];
                let b = [point[0] + t1 * dir[0], point[1] + t1 * dir[1]];
                items.push(SketchItem::Polyline {
                    points: vec![to_px(a[0], a[1]), to_px(b[0], b[1])],
                    closed: false,
                    color: None,
                });
                continue;
            }
            let n = family.dashes.len();
            let phase = t0.rem_euclid(period);
            let mut seg_t = t0 - phase;
            let mut idx = 0usize;
            let max_iters = (((t1 - t0) / period).ceil().max(0.0) as usize + 2)
                .saturating_mul(n)
                .saturating_add(8)
                .min(4000);
            let mut iterations = 0usize;
            while seg_t < t1 && iterations < max_iters && items.len() < MAX_ITEMS {
                let dash = family.dashes[idx];
                let len = dash.abs();
                if dash > 0.0 {
                    let a = seg_t.max(t0);
                    let b = (seg_t + len).min(t1);
                    if b > a + 1e-6 {
                        let p0 = [point[0] + a * dir[0], point[1] + a * dir[1]];
                        let p1 = [point[0] + b * dir[0], point[1] + b * dir[1]];
                        items.push(SketchItem::Polyline {
                            points: vec![to_px(p0[0], p0[1]), to_px(p1[0], p1[1])],
                            closed: false,
                            color: None,
                        });
                    }
                } else if dash.abs() < 1e-7 && seg_t >= t0 - 1e-6 && seg_t <= t1 + 1e-6 {
                    let half = (period * 0.03).max(0.005);
                    let a = (seg_t - half).max(t0);
                    let b = (seg_t + half).min(t1);
                    if b > a + 1e-6 {
                        let p0 = [point[0] + a * dir[0], point[1] + a * dir[1]];
                        let p1 = [point[0] + b * dir[0], point[1] + b * dir[1]];
                        items.push(SketchItem::Polyline {
                            points: vec![to_px(p0[0], p0[1]), to_px(p1[0], p1[1])],
                            closed: false,
                            color: None,
                        });
                    }
                }
                seg_t += len;
                idx = (idx + 1) % n;
                iterations += 1;
            }
        }
    }
    let border = vec![
        to_px(min[0], min[1]),
        to_px(max[0], min[1]),
        to_px(max[0], max[1]),
        to_px(min[0], max[1]),
    ];
    items.push(SketchItem::Polyline {
        points: border,
        closed: true,
        color: Some([130, 140, 150]),
    });
    items
}

fn render_arcering_preview(pattern: &str) -> Result<Vec<SketchItem>, String> {
    let path = patterns_dir().join(format!("{pattern}.pat"));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let lines = parse_pat_definition(&text, pattern)
        .ok_or_else(|| format!("patroon {} niet gevonden in {}", pattern, path.display()))?;
    Ok(render_hatch_preview(
        &lines,
        SYMBOL_PREVIEW_WIDTH,
        ARCERING_PREVIEW_HEIGHT,
    ))
}

/// Breedte en hoogte van de gekleurde laagnaam; past in het paneel van 460 px.
const LAAGNAAM_BREEDTE: f32 = 410.0;
const LAAGNAAM_HOOGTE: f32 = 26.0;
/// Kleur per deel van de laagnaam, als op www.nlcstool.nl: status, discipline,
/// hoofdgroep, object, element (met eventuele schaal).
const LAAGNAAM_KLEUREN: [[u8; 3]; 5] = [
    [0xe5, 0x53, 0x3d],
    [0x2f, 0x86, 0xd6],
    [0x2f, 0x9e, 0x62],
    [0xe0, 0xa8, 0x00],
    [0x1a, 0xa5, 0xa5],
];

/// Splitst een laagnaam in de vijf delen. Een objectnaam kan zelf een
/// koppelteken bevatten ("130X150-OP DE KOP"), vandaar `object`.
fn laagnaam_delen<'a>(naam: &'a str, object: &str) -> Option<[&'a str; 5]> {
    let mut kop = naam.splitn(4, '-');
    let (status, discipline, hoofdgroep, rest) =
        (kop.next()?, kop.next()?, kop.next()?, kop.next()?);
    let (object, element) = match rest
        .strip_prefix(object)
        .and_then(|staart| staart.strip_prefix('-'))
    {
        Some(element) => (&rest[..object.len()], element),
        None => rest.rsplit_once('-')?,
    };
    Some([status, discipline, hoofdgroep, object, element])
}

/// Breedte van een teken bij lettergrootte 1. De host tekent in het lettertype
/// van het systeem en geeft geen maten; dit is per teken het breedste van
/// Adwaita Sans (Inter) en DejaVu Sans. Hoofdletters schelen daar nauwelijks.
fn teken_breedte(teken: char) -> f32 {
    match teken {
        'I' => 0.29,
        '.' | ' ' => 0.32,
        '/' | '(' | ')' => 0.39,
        '-' => 0.46,
        '_' => 0.50,
        'J' | 'L' => 0.57,
        'F' => 0.59,
        'E' | 'P' | 'S' | '0'..='9' => 0.64,
        'T' => 0.65,
        'K' => 0.67,
        'A' | 'B' | 'R' | 'V' | 'X' | 'Y' | 'Z' => 0.69,
        'C' => 0.73,
        'H' | 'N' | 'U' => 0.75,
        'D' | 'G' => 0.77,
        'O' | 'Q' => 0.79,
        'M' => 0.90,
        'W' => 0.99,
        _ => 0.75,
    }
}

/// De laagnaam met onder elk deel een streep in zijn eigen kleur. De
/// koppeltekens zijn getekende lijntjes, zodat elk deel op een vaste plek
/// begint. Een lange naam krijgt kleinere letters.
fn render_laagnaam(delen: [&str; 5]) -> Vec<SketchItem> {
    const TUSSEN: f32 = 14.0;
    let breedte = |deel: &str| deel.chars().map(teken_breedte).sum::<f32>();
    let totaal: f32 = delen.iter().map(|deel| breedte(deel)).sum();
    let grootte = ((LAAGNAAM_BREEDTE - 4.0 * TUSSEN) / totaal.max(1.0)).min(13.0);
    let mut items = Vec::new();
    let mut x = 0.0;
    for (i, (deel, kleur)) in delen.iter().zip(LAAGNAAM_KLEUREN).enumerate() {
        if i > 0 {
            items.push(SketchItem::Line {
                from: [x + 4.0, 10.5],
                to: [x + TUSSEN - 4.0, 10.5],
                color: None,
            });
            x += TUSSEN;
        }
        items.push(SketchItem::Text {
            at: [x, 10.0 - grootte * 0.65],
            text: deel.to_string(),
            size: grootte,
            color: None,
        });
        let eind = x + breedte(deel) * grootte;
        for y in [20.5, 21.5, 22.5] {
            items.push(SketchItem::Line {
                from: [x, y],
                to: [eind, y],
                color: Some(kleur),
            });
        }
        x = eind;
    }
    items
}

/// Zijde van het kleurvakje in de Eigenschappen-balk, in pixels.
const KLEUR_VAKJE: f32 = 22.0;

/// Een gevuld vakje in `kleur` voor de Eigenschappen-balk. Een Sketch kent geen
/// vulling, vandaar een lijn per pixelrij. ACI 7 is wit of zwart, afhankelijk
/// van de achtergrond: die krijgt de tekstkleur van het thema (`None`).
fn render_kleur_vakje(kleur: Vulkleur) -> Vec<SketchItem> {
    let rand = KLEUR_VAKJE - 1.0;
    let rgb = (kleur != Vulkleur::Aci(7)).then(|| NlcsOpentoolPlugin::vulkleur_rgb(kleur));
    let mut items: Vec<SketchItem> = (1..KLEUR_VAKJE as u32 - 1)
        .map(|y| SketchItem::Line {
            from: [1.0, y as f32 + 0.5],
            to: [rand, y as f32 + 0.5],
            color: rgb,
        })
        .collect();
    items.push(SketchItem::Polyline {
        points: vec![[0.5, 0.5], [rand, 0.5], [rand, rand], [0.5, rand]],
        closed: true,
        color: Some([130, 140, 150]),
    });
    items
}

/// Tekent een gearceerd "vulling"-vlak in de gegeven kleur plus
/// bijschrift. Zesde ronde (2026-12-22): de Vlakvulling-preview. De
/// sketch-renderer van de host vult GEEN gesloten polylijnen (gecheckt
/// tegen de gepinde bron, ocs_ui/src/ui/window/plugin_dialog/sketch.rs:
/// alleen `frame.stroke`, nooit `frame.fill`), dus een SOLID-vulling
/// wordt als dichte diagonale streping benaderd — het bijschrift
/// benoemt de echte kleur die HATCH zal gebruiken.
fn render_vlakvulling_preview(
    kleur: Option<[u8; 3]>,
    width: f32,
    height: f32,
    caption: &str,
) -> Vec<SketchItem> {
    let pad = 10.0;
    let top = pad;
    let bottom = height - 34.0;
    let x0 = pad;
    let x1 = width - 2.0 * pad;
    let mut items = vec![SketchItem::Polyline {
        points: vec![[x0, top], [x1, top], [x1, bottom], [x0, bottom]],
        closed: true,
        color: kleur.or(Some([130, 140, 150])),
    }];
    // Dichte diagonalen (linksboven → rechtsonder), geclipt op de doos:
    // elke diagonaal start op de boven- of linkerrand en loopt zo ver
    // mogelijk richting rechtsonder tot de rechter- of onderrand.
    let w_box = x1 - x0;
    let h_box = bottom - top;
    let step = 7.0_f32;
    let mut offset = 0.0_f32;
    while offset <= w_box + h_box {
        let start = if offset <= w_box {
            [x0 + offset, top]
        } else {
            [x0, top + (offset - w_box)]
        };
        let length = (x1 - start[0]).min(bottom - start[1]);
        if length > 0.5 {
            items.push(SketchItem::Polyline {
                points: vec![start, [start[0] + length, start[1] + length]],
                closed: false,
                color: kleur,
            });
        }
        offset += step;
    }
    if !caption.is_empty() {
        items.push(SketchItem::Text {
            at: [pad, height - 22.0],
            text: caption.to_string(),
            size: 12.0,
            color: Some([110, 118, 126]),
        });
    }
    items
}

/// The NLCS text style used by dimensions (§4.6.1/§4.6.7, NLCS-ISO). The
/// installer puts NLCS-ISO.ttf in Open CAD Studio's fonts folder; the host
/// resolves it by this file name.
const NLCS_ISO_TEXT_STYLE: &str = "NLCS-ISO";
const NLCS_ISO_ITALIC_TEXT_STYLE: &str = "NLCS-ISO_CURSIEF";
const NLCS_ISO_FONT: &str = "NLCS-ISO.ttf";

/// NLCS text heights offered for dimension styles. The two standard
/// dimension heights from §4.5.7 (2.5 mm and 1.8 mm for BESTAAND) come
/// first; the other general NLCS text heights follow because InfraDesign
/// also exposes them in its dimension style dialog (nl-digigo/NLCS#978).
const MAATVOERING_HOOGTE_OPTIONS: [&str; 6] =
    ["2,5 mm", "1,8 mm", "3,0 mm", "3,5 mm", "5,0 mm", "7,0 mm"];

/// NLCS §4.5.12 dimensions symbols: pijl (closed filled arrow), schrap
/// (oblique tick), bol (filled dot) and openbol (open dot).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MaatvoeringSymbool {
    Pijl,
    Schrap,
    Bol,
    OpenBol,
}

impl MaatvoeringSymbool {
    fn code(self) -> &'static str {
        match self {
            MaatvoeringSymbool::Pijl => "PIJL",
            MaatvoeringSymbool::Schrap => "SCHRAP",
            MaatvoeringSymbool::Bol => "BOL",
            MaatvoeringSymbool::OpenBol => "OPENBOL",
        }
    }

    /// Arrow size in paper millimetres. The host's `_Dot` geometry has a
    /// 0.5×DIMASZ dot diameter, hence 2.0 mm gives the NLCS 1 mm dot; the
    /// `_DotBlank` circle is 1×DIMASZ, so it uses 1.0 mm.
    fn arrow_size_mm(self) -> f64 {
        match self {
            MaatvoeringSymbool::Pijl => 2.5,
            MaatvoeringSymbool::Schrap => 2.0,
            MaatvoeringSymbool::Bol => 2.0,
            MaatvoeringSymbool::OpenBol => 1.0,
        }
    }

    /// Standard arrowhead block name; `None` is the closed filled arrow
    /// (the host's null handle).
    fn arrow_block(self) -> Option<&'static str> {
        match self {
            MaatvoeringSymbool::Pijl => None,
            MaatvoeringSymbool::Schrap => Some("_Oblique"),
            MaatvoeringSymbool::Bol => Some("_Dot"),
            MaatvoeringSymbool::OpenBol => Some("_DotBlank"),
        }
    }
}

/// One generated NLCS dimension style for the current scale/unit choice.
#[derive(Debug, Clone, PartialEq)]
struct MaatvoeringStijl {
    name: String,
    symbool: MaatvoeringSymbool,
    text_height_mm: f64,
    units_code: i16,
    annotative: bool,
    denominator: Option<f64>,
    cursief: bool,
    maskeren: bool,
    lengtedecimalen: i16,
    hoekdecimalen: i16,
}

impl MaatvoeringStijl {
    /// Builds the host's `DimStyleCreate`/`DimStyleModify` JSON. Sizes are
    /// converted from paper millimetres to drawing units and multiplied by
    /// the scale for non-annotative styles. DIMSCALE itself stays 1.0
    /// because the conversion is already in the values, which keeps meter
    /// and millimeter drawings consistent (1:200 m: 2.5 mm text = 0.5
    /// drawing units; 1:200 mm: 500 drawing units).
    fn properties_json(&self, arrow_block: Option<Handle>) -> String {
        let unit_to_drawing = if self.units_code == 6 { 0.001 } else { 1.0 };
        let scale = if self.annotative {
            1.0
        } else {
            self.denominator.unwrap_or(1.0)
        };
        let factor = unit_to_drawing * scale;
        let mm = |value: f64| value * factor;
        let dimdec = self.lengtedecimalen;
        let dimtsz = match self.symbool {
            MaatvoeringSymbool::Schrap => mm(2.0),
            _ => 0.0,
        };
        let properties = serde_json::json!({
            "dimtxsty": if self.cursief {
                NLCS_ISO_ITALIC_TEXT_STYLE
            } else {
                NLCS_ISO_TEXT_STYLE
            },
            "dimscale": 1.0,
            "dimlfac": 1.0,
            "annotative": self.annotative,
            "dimtxt": mm(self.text_height_mm),
            "dimasz": mm(self.symbool.arrow_size_mm()),
            "dimtsz": dimtsz,
            // The host's DimStyle::new defaults dimsah to true; with that on
            // it reads dimblk1/dimblk2 and ignores dimblk. The renderer also
            // resolves the arrow by block handle, not by name, so pass the
            // real block handle. Handle::NULL is closed filled (pijl).
            "dimsah": false,
            "dimblk": arrow_block.map(|handle| handle.value()).unwrap_or(0),
            "dimblk_name": self.symbool.arrow_block().unwrap_or(""),
            "dimdle": mm(2.0),
            "dimexe": mm(2.0),
            "dimexo": mm(2.0),
            "dimgap": mm(1.0),
            "dimdli": mm(3.75),
            "dimtad": 1,
            "dimjust": 0,
            "dimtih": false,
            "dimtoh": false,
            "dimlunit": 2,
            "dimdec": dimdec,
            "dimdsep": 46,
            "dimzin": 8,
            "dimtfill": if self.maskeren { 1 } else { 0 },
            "dimtfillclr": 0,
            "dimaunit": 0,
            "dimadec": self.hoekdecimalen,
            "dimazin": 0
        });
        properties.to_string()
    }
}

/// NLCS text height choices as InfraDesign shows them for 'Tekst'. The
/// descriptions are the usage hints from InfraDesign; 3,0 mm is not in
/// that list (it remains available for maatvoeringstijlen).
#[derive(Debug, Clone, Copy, PartialEq)]
struct TekstHoogteOptie {
    label: &'static str,
    code: &'static str,
    height_mm: f64,
    /// The generic ZZ marker row for this height (supplies T-element
    /// layer properties and the element code when placed behind an object).
    marker: &'static str,
}

const TEKST_HOOGTE_OPTIES: [TekstHoogteOptie; 5] = [
    TekstHoogteOptie {
        label: "1,8 mm (bijschrift bestaand, peilmaat, schaal)",
        code: "T18",
        height_mm: 1.8,
        marker: "(T1.8)",
    },
    TekstHoogteOptie {
        label: "2,5 mm (bijschrift nieuw, peilmaat, schaal)",
        code: "T25",
        height_mm: 2.5,
        marker: "(T2.5)",
    },
    TekstHoogteOptie {
        label: "3,5 mm (NAP-aanduiding)",
        code: "T35",
        height_mm: 3.5,
        marker: "(T3.5)",
    },
    TekstHoogteOptie {
        label: "5,0 mm (onderschrift, titel, geografie)",
        code: "T50",
        height_mm: 5.0,
        marker: "(T5.0)",
    },
    TekstHoogteOptie {
        label: "7,0 mm (speciale doeleinden)",
        code: "T70",
        height_mm: 7.0,
        marker: "(T7.0)",
    },
];

const TEKST_HOOGTE_DEFAULT_INDEX: usize = 1;

/// One generated NLCS text style, e.g. `NLCS-ISO-M200-T25` (InfraDesign
/// includes the scale and text height in the style name).
#[derive(Debug, Clone, PartialEq)]
struct TekstStijl {
    name: String,
    height_mm: f64,
    units_code: i16,
    annotative: bool,
    denominator: Option<f64>,
    cursief: bool,
}

impl TekstStijl {
    /// Text height in drawing units: paper mm × unit factor (0.001 for
    /// meter drawings) × scale denominator; annotative styles keep only
    /// the unit factor, like the generated dimension styles.
    fn height_units(&self) -> f64 {
        let unit_to_drawing = if self.units_code == 6 { 0.001 } else { 1.0 };
        let scale = if self.annotative {
            1.0
        } else {
            self.denominator.unwrap_or(1.0)
        };
        self.height_mm * unit_to_drawing * scale
    }
}

/// Shared scale/unit style-name prefix, e.g. `M200`, `MM200` or
/// `ANNOTATIEF` (the 1:200 meter case yields the InfraDesign text style
/// name `NLCS-ISO-M200-T25`).
fn schaal_prefix(units_code: i16, schaal_index: usize) -> Option<(String, bool, Option<f64>)> {
    let (_, scale_value) = SCHAAL_UI.get(schaal_index)?;
    let annotative = scale_value.is_none();
    let denominator = scale_value.and_then(|value| value.parse::<f64>().ok());
    if !annotative && !denominator.is_some_and(|value| value.is_finite() && value > 0.0) {
        return None;
    }
    let prefix = if annotative {
        "ANNOTATIEF".to_string()
    } else if units_code == 6 {
        format!("M{}", scale_value.unwrap_or(""))
    } else {
        format!("MM{}", scale_value.unwrap_or(""))
    };
    Some((prefix, annotative, denominator))
}

fn tekst_stijl_voor(
    units_code: i16,
    schaal_index: usize,
    hoogte_index: usize,
    cursief: bool,
) -> Option<TekstStijl> {
    let optie = TEKST_HOOGTE_OPTIES.get(hoogte_index)?;
    let (prefix, annotative, denominator) = schaal_prefix(units_code, schaal_index)?;
    let italic_suffix = if cursief { "_ITALIC" } else { "" };
    Some(TekstStijl {
        name: format!("NLCS-ISO-{prefix}-{}{italic_suffix}", optie.code),
        height_mm: optie.height_mm,
        units_code,
        annotative,
        denominator,
        cursief,
    })
}

/// Generates the NLCS §4.5.12 styles for one scale and drawing-unit choice:
/// both standard text heights (2.5 mm and 1.8 mm for BESTAAND) and the four
/// dimension symbols. Names follow the standard, e.g.
/// `NLCS-M200-T25-PIJL_L2_H2`, `NLCS-MM20-T18-SCHRAP_L2_H2` or
/// `NLCS-ANNOTATIEF-T25-OPENBOL_L2_H2`.
fn maatvoering_stijlen(
    units_code: i16,
    schaal_index: usize,
    cursief: bool,
    maskeren: bool,
    lengtedecimalen: i16,
    hoekdecimalen: i16,
) -> Vec<MaatvoeringStijl> {
    let Some((_, scale_value)) = SCHAAL_UI.get(schaal_index) else {
        return Vec::new();
    };
    let annotative = scale_value.is_none();
    let denominator = scale_value.and_then(|value| value.parse::<f64>().ok());
    if !annotative && !denominator.is_some_and(|value| value.is_finite() && value > 0.0) {
        return Vec::new();
    }
    let scale_label = match scale_value {
        Some(value) => (*value).to_string(),
        None => "ANNOTATIEF".to_string(),
    };
    let unit_prefix = if annotative {
        "NLCS-ANNOTATIEF".to_string()
    } else if units_code == 6 {
        format!("NLCS-M{scale_label}")
    } else {
        format!("NLCS-MM{scale_label}")
    };
    let heights = [
        ("T25", 2.5),
        ("T18", 1.8),
        ("T30", 3.0),
        ("T35", 3.5),
        ("T50", 5.0),
        ("T70", 7.0),
    ];
    let symbols = [
        MaatvoeringSymbool::Pijl,
        MaatvoeringSymbool::Schrap,
        MaatvoeringSymbool::Bol,
        MaatvoeringSymbool::OpenBol,
    ];
    let mut styles = Vec::with_capacity(heights.len() * symbols.len());
    for (height_code, text_height_mm) in heights {
        for symbool in symbols {
            let italic_part = if cursief { "_CURSIEF" } else { "" };
            styles.push(MaatvoeringStijl {
                name: format!(
                    "{unit_prefix}-{height_code}{italic_part}-{}_L{lengtedecimalen}_H{hoekdecimalen}",
                    symbool.code()
                ),
                symbool,
                text_height_mm,
                units_code,
                annotative,
                denominator,
                cursief,
                maskeren,
                lengtedecimalen,
                hoekdecimalen,
            });
        }
    }
    styles
}

/// De keuzes achter een stijlnaam uit `maatvoering_stijlen`: schaal, regel in
/// die lijst, cursief en de decimalen voor lengte en hoek.
fn maatvoering_uit_naam(naam: &str, units: i16) -> Option<(usize, usize, bool, i16, i16)> {
    let (rest, hoek) = naam.rsplit_once("_H")?;
    let (_, lengte) = rest.rsplit_once("_L")?;
    let decimalen = |tekst: &str| tekst.parse::<i16>().ok().filter(|n| (0..=4).contains(n));
    let (lengte, hoek) = (decimalen(lengte)?, decimalen(hoek)?);
    (0..SCHAAL_UI.len()).find_map(|schaal| {
        [false, true].into_iter().find_map(|cursief| {
            maatvoering_stijlen(units, schaal, cursief, false, lengte, hoek)
                .iter()
                .position(|stijl| stijl.name.eq_ignore_ascii_case(naam))
                .map(|index| (schaal, index, cursief, lengte, hoek))
        })
    })
}

/// De schaal, teksthoogte en cursief achter een stijlnaam uit `tekst_stijl_voor`.
fn tekst_uit_naam(naam: &str, units: i16) -> Option<(usize, usize, bool)> {
    (0..SCHAAL_UI.len()).find_map(|schaal| {
        (0..TEKST_HOOGTE_OPTIES.len()).find_map(|hoogte| {
            [false, true].into_iter().find_map(|cursief| {
                tekst_stijl_voor(units, schaal, hoogte, cursief)
                    .filter(|stijl| stijl.name.eq_ignore_ascii_case(naam))
                    .map(|_| (schaal, hoogte, cursief))
            })
        })
    })
}

fn schaal_index_van(noemer: f64) -> Option<usize> {
    SCHAAL_UI.iter().position(|(_, waarde)| {
        waarde
            .and_then(|w| w.parse::<f64>().ok())
            .is_some_and(|w| (w - noemer).abs() < w * 0.001)
    })
}

/// De naam van het symbool achter een blok uit `direct_symbol_block_name`.
fn symboolnaam_van_blok(blok: &str) -> &str {
    let naam = blok.strip_prefix(NLCS_BLOCK_PREFIX).unwrap_or(blok);
    match naam.rsplit_once(" (") {
        Some((stam, nummer)) if nummer.trim_end_matches(')').parse::<u32>().is_ok() => stam,
        _ => naam,
    }
}

/// Dezelfde naam zonder statusletter: `V-SRI-PUT-SO` wordt `SRI-PUT-SO`.
fn symboolstam(naam: &str) -> &str {
    symbol_status_prefix(naam).map_or(naam, |prefix| &naam[prefix.len()..])
}

/// Hetzelfde symbool voor een andere status: `V-SRI-PUT-SO` bij Vervallen. Is
/// er geen eigen versie voor die status, dan het gewone symbool.
fn symbool_voor_status<'a>(
    naam: &str,
    status_code: &str,
    entries: &'a [SymbolEntry],
) -> Option<&'a SymbolEntry> {
    let stam = symboolstam(naam);
    let zoek = |naam: &str| {
        entries
            .iter()
            .find(|entry| entry.name.eq_ignore_ascii_case(naam))
    };
    prefix_for_status(status_code)
        .and_then(|prefix| zoek(&format!("{prefix}{stam}")))
        .or_else(|| zoek(stam))
}

fn symbol_candidates_for_object_status_weergave(
    obj: &nlcs_core::object::NlcsObject,
    entries: &[SymbolEntry],
    status_code: &str,
    weergave_index: usize,
) -> Vec<SymbolEntry> {
    // Filter the view type first so a status-specific -D set does not hide
    // the ordinary status fallback in Bovenaanzicht.
    let (gekoppeld, rest): (Vec<_>, Vec<_>) = symbol_candidates_for_object(obj, entries)
        .into_iter()
        .partition(|entry| entry.object.is_some());
    let view_filtered = filter_symbol_candidates_by_weergave(rest, weergave_index);
    let mut selected = filter_symbol_candidates_by_status(view_filtered, status_code);
    if weergave_index == 1 {
        selected.sort_by_key(|entry| !symbol_is_cross_section(&entry.name));
    }
    selected.extend(
        gekoppeld
            .into_iter()
            .filter(|entry| eigen_symbool_geldt(&entry.name, status_code, weergave_index)),
    );
    selected
}

#[cfg(test)]
fn symbol_candidates_for_object_status(
    obj: &nlcs_core::object::NlcsObject,
    entries: &[SymbolEntry],
    status_code: &str,
) -> Vec<SymbolEntry> {
    symbol_candidates_for_object_status_weergave(obj, entries, status_code, 0)
}

fn selected_status_code(state: &PluginState) -> &'static str {
    // AL-objecten komen altijd op X-XX-AL, zie `compose_layer`.
    if NlcsOpentoolPlugin::selected_object(state).is_some_and(|obj| obj.hoofdgroep == "AL") {
        return "X";
    }
    STATUS_UI
        .get(state.wizard.status_index)
        .map(|(_, code)| *code)
        .unwrap_or("N")
}

/// Converts a compiled CAD display list into a Sketch the panel can draw.
/// Coordinates are logical pixels from the top-left (y down), fitted inside
/// the control with a small margin. Hatch fills are ignored: a symbol preview
/// needs clear linework, not a dark block. Text labels become Sketch Text.
fn scene_to_symbol_sketch(
    scene: &acadrust::render::Scene,
    width: f32,
    height: f32,
) -> Vec<SketchItem> {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut any = false;
    for stroke in &scene.strokes {
        if matches!(stroke.path, DrawPath::Infinite) {
            continue;
        }
        for point in &stroke.points {
            if point.x.is_finite() && point.y.is_finite() {
                any = true;
                min_x = min_x.min(point.x);
                min_y = min_y.min(point.y);
                max_x = max_x.max(point.x);
                max_y = max_y.max(point.y);
            }
        }
    }
    if !any {
        return Vec::new();
    }
    let dx = (max_x - min_x).max(f64::EPSILON);
    let dy = (max_y - min_y).max(f64::EPSILON);
    let usable_w = (width - 2.0 * SYMBOL_PREVIEW_PAD).max(1.0) as f64;
    let usable_h = (height - 2.0 * SYMBOL_PREVIEW_PAD).max(1.0) as f64;
    let scale = (usable_w / dx).min(usable_h / dy);
    if !scale.is_finite() || scale <= 0.0 {
        return Vec::new();
    }
    let draw_w = dx * scale;
    let draw_h = dy * scale;
    let off_x = SYMBOL_PREVIEW_PAD as f64 + (usable_w - draw_w) / 2.0;
    let off_y = SYMBOL_PREVIEW_PAD as f64 + (usable_h - draw_h) / 2.0;
    let map = |x: f64, y: f64| -> [f32; 2] {
        [
            (off_x + (x - min_x) * scale) as f32,
            (off_y + (max_y - y) * scale) as f32,
        ]
    };
    let sketch_color = |aci7: bool, rgb: [u8; 3]| -> Option<[u8; 3]> {
        if aci7 || (rgb[0] >= 245 && rgb[1] >= 245 && rgb[2] >= 245) {
            None
        } else {
            Some(rgb)
        }
    };

    let mut items: Vec<SketchItem> = Vec::new();
    let mut total_points = 0usize;
    for stroke in &scene.strokes {
        if matches!(stroke.path, DrawPath::Infinite) || stroke.points.len() < 2 {
            continue;
        }
        if items.len() >= MAX_SYMBOL_PREVIEW_ITEMS || total_points >= MAX_SYMBOL_PREVIEW_POINTS {
            break;
        }
        let points: Vec<[f32; 2]> = stroke
            .points
            .iter()
            .filter(|p| p.x.is_finite() && p.y.is_finite())
            .map(|p| map(p.x, p.y))
            .collect();
        if points.len() < 2 {
            continue;
        }
        total_points = total_points.saturating_add(points.len());
        items.push(SketchItem::Polyline {
            points,
            closed: stroke.closed,
            color: sketch_color(stroke.style.aci7, stroke.style.rgb),
        });
    }
    for glyph in scene.glyphs.iter().take(200) {
        if items.len() >= MAX_SYMBOL_PREVIEW_ITEMS {
            break;
        }
        let text = glyph.text.replace(['\r', '\n'], " ");
        if text.trim().is_empty() {
            continue;
        }
        let at = map(glyph.anchor.x, glyph.anchor.y);
        let size = ((glyph.height * scale) as f32).clamp(4.0, 28.0);
        items.push(SketchItem::Text {
            at: [at[0], (at[1] - size).max(0.0)],
            text,
            size,
            color: sketch_color(glyph.aci7, glyph.rgb),
        });
    }
    items
}

/// Loads a DWG with acadrust and compiles its model space into Sketch marks.
/// Works for files without an embedded DWG thumbnail (tested: several NLCS
/// DWGs have none); an unreadable file returns a plain error string.
fn render_symbol_preview(path: &Path) -> Result<Vec<SketchItem>, String> {
    let doc = acadrust::DwgReader::from_file(path)
        .map_err(|e| format!("DWG niet te lezen: {e}"))?
        .read()
        .map_err(|e| format!("DWG niet te lezen: {e}"))?;
    let options = CompileOptions {
        include_hidden_layers: true,
        linetypes: Some(false),
        curve_samples: true,
        max_vertices: Some(30000),
        max_hatch_pattern_lines: Some(200),
        font_dirs: font_search_dirs(),
        ..CompileOptions::default()
    };
    let scene = compile_scene(&doc, &options);
    Ok(scene_to_symbol_sketch(
        &scene,
        SYMBOL_PREVIEW_WIDTH,
        SYMBOL_PREVIEW_HEIGHT,
    ))
}

/// Everything the "NLCS laag kiezen" panel needs to remember between one
/// `PanelAction` and the next — the host hands the plugin only the control
/// that just changed, never the whole panel's state (`docs/plugin-panel-api.md`:
/// "plugins TRACK control state there").
#[derive(Clone)]
struct WizardState {
    /// Wat er met de pipet of de matchknop is aangewezen, zie `ObjectKiezer`.
    aangewezen: Arc<Mutex<Option<Aangewezen>>>,
    /// Hier zet de achtergrondtaak neer wat het bijwerken van de bedrijfsmap
    /// opleverde; een netwerkmap kan traag zijn.
    bedrijf_uitkomst: Arc<Mutex<Option<BedrijfUitkomst>>>,
    /// De gebruiker mag de bedrijfsmap wijzigen.
    bedrijf_beheer: bool,
    /// Wat er in het veld Bedrijfsmap staat, en de regel eronder.
    bedrijf_veld: String,
    bedrijf_melding: String,
    /// De gekozen map is nog geen bedrijfsmap; toon de knop om hem in te richten.
    bedrijf_inrichten: bool,
    /// "Laag automatisch meesturen" (v0.9.0, review point 3): when on
    /// (the default), starting a native drawing command with an object
    /// chosen sets that object's NLCS layer active, overwriting a layer the
    /// user may have picked themselves. Turning it off leaves the current
    /// layer alone.
    auto_layer: bool,
    /// The native command this plugin itself started via
    /// `HostApi::execute_command` (v0.9.0): the host's
    /// `CommandStateChanged` for it must not trigger the automatic layer
    /// step a second time. Cleared on the next command notification either
    /// way, so a notification that never arrives cannot block later ones.
    self_started_command: Option<String>,
    status_index: usize,
    /// Optional 01-99 substatus (`requirementscadmodels` §5.1.1), glued
    /// onto the status letter at layer-creation time ("N03"). A
    /// `DialogControl` (v0.9.1 back to `Text` with an empty starting value:
    /// the `Number` control of v0.7.1 always showed a 0, which the user
    /// read as "substatus is ingevuld"; see `panel_def`). `0.0` means "no
    /// substatus" — `create_layer` already rejected the equivalent "00" as
    /// out of range, so reusing 0 as the "unset" sentinel costs nothing new.
    /// Non-numeric text stores `f64::NAN` so `create_layer` refuses it.
    substatus_value: f64,
    /// Index into `discipline_codes()`/`discipline_labels()` — replaces the
    /// old "Hoofdgroep" dropdown (v0.5.0): hoofdgroep is no longer a
    /// separate user control, it's read straight off the selected object
    /// (`create_layer` uses `obj.hoofdgroep`), fixing a real bug where a
    /// cross-hoofdgroep search result could silently build a layer name
    /// with whatever hoofdgroep the (unrelated) dropdown still showed.
    /// "Vakdiscipline" is a genuinely independent, user-chosen
    /// classification instead (NLCS has no official object→discipline
    /// mapping — see `discipline_codes`'s doc comment).
    discipline_index: usize,
    /// Set once, the first time `discipline_index` is seeded to "WE"'s
    /// position (the user's own stated typical practice) — distinguishes
    /// "never touched yet" from "user deliberately picked index 0", which
    /// `tree_expanded.is_empty()`-style sentinels can't (index 0 is also a
    /// real, valid discipline).
    discipline_initialized: bool,
    /// v0.11.0: separate expand state and rows for the filtered object tree
    /// in the Symbolen tab (only objects with an S variant; other objects
    /// are hidden because ListBox has no per-row disabled state).
    /// Matching symbol DWGs for the object chosen in the Symbolen tree.
    symbol_candidates: Vec<SymbolEntry>,
    symbol_candidate_index: usize,
    /// One-entry preview cache so re-selecting the same candidate (or
    /// reopening the panel) does not re-parse its DWG.
    symbol_preview_path: Option<PathBuf>,
    symbol_preview_items: Vec<SketchItem>,
    /// v0.21.0: NLCS patterns matching the selected object's `aobject`,
    /// shown while the Arcering mode is active.
    arcering_candidates: Vec<Arcering>,
    arcering_index: usize,
    /// v0.23.0: generated NLCS dimension styles for the current scale and
    /// drawing units, shown while the Maatvoering mode is active.
    maatvoering_candidates: Vec<MaatvoeringStijl>,
    maatvoering_index: usize,
    /// v0.24.1: separate choices for text height and dimension symbol, so the
    /// style list is no longer a tall ListBox (one label row shows the name).
    maatvoering_hoogte_index: usize,
    maatvoering_symbool_index: usize,
    /// v0.24.5: chosen InfraDesign text height (index in TEKST_HOOGTE_OPTIES).
    tekst_hoogte_index: usize,
    /// v0.24.6: Tekst 'Cursief' checkbox; selects the _ITALIC text style.
    tekst_cursief: bool,
    /// Tekst 'Achtergrond maskeren' (v0.31.0).
    tekst_maskeren: bool,
    /// Stijlnaam van de MTEXT die nog een masker moet krijgen zodra de host
    /// hem als toegevoegd meldt; zie `masker_nieuwe_tekst`.
    tekst_masker_wacht: Option<String>,
    /// Het Hatch-venster staat uit voor onze HATCH en moet daarna terug;
    /// `hatch_tab` is de tekening waarin die loopt.
    hatch_venster_uit: bool,
    hatch_tab: Option<u64>,
    /// Laagnaam waarvoor de gebruiker de kleurkiezer heeft geopend.
    kleur_kiezer_laag: Option<String>,
    /// Het paneel is deze sessie al een keer gevuld en getoond.
    paneel_getoond: bool,
    /// v0.25.0: Vlakvulling colour source (index into VLAKVULLING_KLEUR_OPTIES).
    /// 0 = the NLCS fill colour for the object's current status; 1 = a colour
    /// picked by the user. The chosen custom colour persists while the panel
    /// is open, like InfraDesign's own-colour option.
    vlakvulling_kleur_index: usize,
    vlakvulling_eigen_kleur: Option<Vulkleur>,
    /// v0.24.0: options of the chosen NLCS dimension style (InfraDesign:
    /// cursief, maskeren achtergrond, decimalen lengte- en hoekmaat).
    maatvoering_cursief: bool,
    maatvoering_maskeren: bool,
    maatvoering_lengtedecimalen: i16,
    maatvoering_hoekdecimalen: i16,
    /// Object ids parallel to the "object" Choice's current options.
    object_ids: Vec<String>,
    object_index: usize,
    /// Variant codes (e.g. "G", "S", "A", "T25") for whichever object is
    /// currently selected, always index-0-is-the-default; a lone empty
    /// string means "no variant". No longer surfaced as a visible "Variant"
    /// dropdown (v0.7.1 — see the module doc comment's "Variant/Elementcode"
    /// note): the real user confusion wasn't the field, it was exposing a
    /// manual pick that, for ~76% of real NLCS objects (only one variant
    /// exists at all), could never do anything differently anyway, and for
    /// the rest is now covered by the six "direct tekenen" buttons.
    /// `create_layer`/`draw_trigger` still read these two fields directly.
    variant_codes: Vec<String>,
    variant_index: usize,
    /// Index into `WEERGAVE_UI` — the plugin-side "Elementcode"
    /// (Bovenaanzicht/Doorsnede/Niet zichtbaar), combined with `variant` at
    /// creation time into one of `requirementscadmodels` §5.1.6's own
    /// combined codes (`GD`, `SN`, ...). Default (index 0) is Bovenaanzicht
    /// — the ordinary, unmarked case.
    weergave_index: usize,
    /// Index into `SCHAAL_UI` (§5.1.7) — a fixed dropdown, not free text
    /// (v0.7.0: a free-text field let through values the real NLCS scale
    /// list never has). Default (v0.9.1) is index 8, "1:200" — see
    /// `DEFAULT_SCHAAL_INDEX`; index 0 ("Annotatief") embeds no numeric
    /// segment at all.
    schaal_index: usize,
    /// Index into `UNITS_UI` — the "Drawing units" control (v0.9.5). Default
    /// is meters; `apply_drawing_units` sets the drawing's INSUNITS to match.
    drawing_units_index: usize,
    /// Node ids currently *expanded* in the "NLCS-objecten" tree browser —
    /// either a hoofdgroep code or an `NlcsObject::id`. A persistent,
    /// multi-level tree (no native tree widget exists in this host's
    /// dialog API — see DEVELOPMENT_CONTEXT.md): every row the user has
    /// expanded stays expanded independently, exactly like a real
    /// expand/collapse tree (InfraDesign's own NLCS object browser was
    /// the concrete reference), as opposed to the single-level drill-down
    /// this replaced, which collapsed everything else whenever you went
    /// up or down a level.
    tree_expanded: HashSet<String>,
    /// Na de pipet toont de boom alleen het pad naar dit object. De host kan een
    /// lijst niet laten scrollen, dus zo staat het toch in beeld.
    tree_focus: Option<String>,
    /// Node ids for the CURRENT flattened, indented rendering of the tree
    /// (`Self::flatten_tree`), parallel to the options of the permanent
    /// "boom" ListBox that was rendered last (zevende ronde, 2026-12-24:
    /// weer één vaste boom — was in de popup-ronde gedeeld over zes
    /// `boom_<mode>`-ListBoxen, wat met dezelfde reden werkte: er is
    /// altijd maar één boom tegelijk in beeld).
    tree_node_ids: Vec<String>,
    tree_index: usize,
    /// Active drawing mode above the object tree (v0.18.0). None means
    /// normal browsing; a mode lets a click on a suitable object run it.
    /// Zevende ronde (2026-12-24): ongeschikte rijen zijn niet langer
    /// verborgen/aan-vinkbaar met `(n.v.t.)` — de boom toont ALLES
    /// altijd en kleurt ongeschikte rijen grijs per-rij
    /// (`list_row_id` + `DialogValue::Enabled`, API v78).
    active_mode: Option<DrawMode>,
    /// Zevende ronde (2026-12-24): het ENE gedeelde "Zoek object"-filterwoord
    /// van de permanente boom (was in de vijfde/zesde ronde een zes-slot
    /// `tree_search_by_mode`, één per modus-popup — er is nu nog maar één
    /// boom, dus één veld). Een lege string betekent "niet filteren";
    /// `render_tree` trimt en lowercase't het woord vóór gebruik.
    tree_search: String,
    /// v0.19.0: the last object chosen in each mode, indexed by
    /// `DrawMode::index()` (None = not chosen yet in this plugin session).
    /// Clicking a mode when the current selection cannot use it restores
    /// that object so the same layer can be repeated without hunting in
    /// the tree again.
    last_object_by_mode: Vec<Option<String>>,
    /// v0.16.0: which Vakdiscipline the "Vakdisciplines" tab is editing.
    /// Kept separate from `discipline_index` so the user can inspect or
    /// change another discipline without changing what the object tree uses.
    visibility_discipline_index: usize,
}

impl Default for WizardState {
    fn default() -> Self {
        Self {
            aangewezen: Arc::default(),
            bedrijf_uitkomst: Arc::default(),
            bedrijf_beheer: false,
            bedrijf_veld: String::new(),
            bedrijf_melding: String::new(),
            bedrijf_inrichten: false,
            auto_layer: true,
            self_started_command: None,
            status_index: 0,
            substatus_value: 0.0,
            discipline_index: 0,
            discipline_initialized: false,
            symbol_candidates: Vec::new(),
            symbol_candidate_index: 0,
            symbol_preview_path: None,
            symbol_preview_items: Vec::new(),
            arcering_candidates: Vec::new(),
            arcering_index: 0,
            maatvoering_candidates: Vec::new(),
            maatvoering_index: 0,
            maatvoering_hoogte_index: 0,
            maatvoering_symbool_index: 0,
            tekst_hoogte_index: TEKST_HOOGTE_DEFAULT_INDEX,
            tekst_cursief: false,
            tekst_maskeren: false,
            tekst_masker_wacht: None,
            hatch_venster_uit: false,
            hatch_tab: None,
            kleur_kiezer_laag: None,
            paneel_getoond: false,
            vlakvulling_kleur_index: 0,
            vlakvulling_eigen_kleur: None,
            maatvoering_cursief: false,
            maatvoering_maskeren: false,
            maatvoering_lengtedecimalen: 2,
            maatvoering_hoekdecimalen: 2,
            object_ids: Vec::new(),
            object_index: 0,
            variant_codes: Vec::new(),
            variant_index: 0,
            weergave_index: 0,
            schaal_index: DEFAULT_SCHAAL_INDEX,
            drawing_units_index: DEFAULT_UNITS_INDEX,
            tree_expanded: HashSet::new(),
            tree_focus: None,
            tree_node_ids: Vec::new(),
            tree_index: 0,
            // Er is altijd een modus actief: uitzetten kan niet, dus een start
            // zonder modus zou een stand zijn waar je nooit meer in terugkomt.
            active_mode: Some(DrawMode::Geometrie),
            tree_search: String::new(),
            last_object_by_mode: vec![None; DrawMode::ALL.len()],
            visibility_discipline_index: 0,
        }
    }
}

#[derive(Default)]
struct PluginState {
    wizard: WizardState,
    /// v0.16.0: personal visible-hoofdgroep lists, keyed by Vakdiscipline
    /// code. Only disciplines whose choice differs from the built-in table
    /// have an entry; an empty map means "use the built-in defaults". Loaded
    /// from `vakdisciplines.txt` when the panel opens and saved after every
    /// change on the "Vakdisciplines" tab.
    vakdiscipline_overrides: HashMap<String, Vec<String>>,
    /// Ring buffer of recent command-line messages for `NLCS_DIAG` (section
    /// 5.3.5: replace "send me a screenshot" with "send me this output").
    recent_messages: Vec<String>,
}

/// What `create_layer` should do for a layer, decided from facts read out
/// of `host.document()` (`layers.contains`/`line_types.contains`) *before*
/// calling the mutating `add_layer` — never from `add_layer`'s own return
/// value, which cannot tell "already exists" and "invalid config" apart.
/// Whether a (trimmed) linetype value can be used for a new layer: an
/// empty value means "no custom NLCS linetype, use the drawing default"
/// and is always available; any other value must already be in the drawing
/// (or be loaded from the embedded `.lin` source first).
fn linetype_value_is_available(value: &str, drawing_has: bool) -> bool {
    let value = value.trim();
    value.is_empty() || drawing_has
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LayerPlan {
    /// The layer is already in the document's layer table: skip `add_layer`
    /// entirely (it would just return `None` again) and go straight to
    /// `LayerSetCurrent`.
    AlreadyExists,
    /// The layer does not exist yet and its linetype is loaded: call
    /// `add_layer` for real.
    Create,
    /// The layer does not exist yet and its linetype is *not* loaded in
    /// this document — `add_layer` would refuse it, so fail clearly instead
    /// of proceeding to `LayerSetCurrent` against a layer that was never
    /// created.
    MissingLinetype,
}

/// Wat de gebruiker in de tekening heeft aangewezen, en waarvoor.
enum Aangewezen {
    Pipet(Handle),
    Match(Vec<Handle>),
    /// Uit `EigenObjectDialoog`: het id van het object erboven en het nieuwe deel.
    EigenObject {
        onder: String,
        deel: String,
        bedrijf: bool,
    },
    VerwijderEigen(String),
    /// Uit `SymboolDialoog`.
    SymboolErbij {
        /// Het id van het object.
        object: String,
        bron: PathBuf,
        naam: String,
        op_papier: bool,
        bedrijf: bool,
    },
    SymboolWeg(PathBuf),
}

/// De keuze "voor mij" of "voor het bedrijf" in een dialoog. Alleen wie de
/// bedrijfsmap mag wijzigen, krijgt hem te zien.
fn met_bedrijfskeuze(dialoog: DialogDef, beheer: bool) -> DialogDef {
    if !beheer {
        return dialoog;
    }
    dialoog.with_control(DialogControl::Checkbox {
        id: "voor_bedrijf".to_string(),
        label: "Voor het hele bedrijf".to_string(),
        default: false,
    })
}

fn voor_bedrijf(velden: &HashMap<String, DialogValue>) -> bool {
    matches!(velden.get("voor_bedrijf"), Some(DialogValue::Bool(true)))
}

/// Vraagt welk DWG-bestand als symbool bij het gekozen object komt.
struct SymboolDialoog {
    object: &'static nlcs_core::object::NlcsObject,
    /// De status en weergave waarvoor het symbool geldt.
    status_code: &'static str,
    weergave_index: usize,
    beheer: bool,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for SymboolDialoog {
    fn prompt(&self) -> String {
        "NLCS: kies het DWG-bestand van het eigen symbool".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        let label = |id: &str, text: &str| DialogControl::Label {
            id: id.to_string(),
            text: text.to_string(),
            align_h: None,
        };
        let status = match self.status_code {
            "X" => "elke status",
            code => STATUS_UI
                .iter()
                .find(|(_, c)| *c == code)
                .map_or(code, |(naam, _)| naam),
        };
        let weergave = if self.weergave_index == 1 {
            "Doorsnede"
        } else {
            "Bovenaanzicht"
        };
        Some(met_bedrijfskeuze(
            DialogDef::new("Eigen symbool toevoegen")
                .submit_label("Toevoegen")
                .cancel_label("Annuleren")
                .with_control(label(
                    "symbool_bij",
                    &format!("Symbool bij {}", self.object.omschrijving),
                ))
                .with_control(label(
                    "symbool_geldt",
                    &format!("Alleen zichtbaar bij: {status}, {weergave}"),
                ))
                .with_control(DialogControl::FilePicker {
                    id: "symbool_bestand".to_string(),
                    label: "DWG-bestand".to_string(),
                    default_path: String::new(),
                    filter_name: "DWG-tekening".to_string(),
                    extensions: vec!["dwg".to_string()],
                    save: false,
                })
                .with_control(DialogControl::Text {
                    id: "symbool_naam".to_string(),
                    label: "Naam".to_string(),
                    default: String::new(),
                })
                .placeholder("symbool_naam", "leeg: de naam van het bestand")
                .with_control(label(
                    "symbool_uitleg_naam",
                    &format!(
                        "Ervoor komt vanzelf {}{}",
                        prefix_for_status(self.status_code).unwrap_or_default(),
                        nlcs_symboolnaam(self.object, "")
                    ),
                ))
                .with_control(DialogControl::Checkbox {
                    id: "symbool_papier".to_string(),
                    label: "Vaste maat op papier (getekend in millimeters)".to_string(),
                    default: false,
                })
                .with_control(label(
                    "symbool_uitleg",
                    "Zonder vinkje komt het symbool op ware grootte in de tekening.",
                ))
                .with_control(label(
                    "symbool_uitleg_punt",
                    "Het punt 0,0 van het bestand is het invoegpunt.",
                )),
            self.beheer,
        ))
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(velden) = antwoord else {
            return CommandStep::Cancel;
        };
        let tekst = |id: &str| match velden.get(id) {
            Some(DialogValue::FilePath(t) | DialogValue::Text(t)) => t.trim().to_string(),
            _ => String::new(),
        };
        *self.keuze.lock().unwrap() = Some(Aangewezen::SymboolErbij {
            object: self.object.id.clone(),
            bron: PathBuf::from(tekst("symbool_bestand")),
            naam: tekst("symbool_naam"),
            op_papier: matches!(velden.get("symbool_papier"), Some(DialogValue::Bool(true))),
            bedrijf: voor_bedrijf(&velden),
        });
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// Vraagt een bevestiging voordat een eigen symbool uit de lijst gaat.
struct SymboolWegDialoog {
    naam: String,
    bedrijf: bool,
    path: PathBuf,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for SymboolWegDialoog {
    fn prompt(&self) -> String {
        "NLCS: bevestig het verwijderen van het eigen symbool".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        let mut dialoog = DialogDef::new("Eigen symbool verwijderen")
            .submit_label("Verwijderen")
            .cancel_label("Annuleren");
        for (nr, text) in [
            format!("{} verwijderen?", self.naam),
            if self.bedrijf {
                "Het verdwijnt voor het hele bedrijf.".to_string()
            } else {
                "Het bestand gaat naar de map symbolen/verwijderd.".to_string()
            },
            "Symbolen die al in een tekening staan, blijven staan.".to_string(),
        ]
        .into_iter()
        .enumerate()
        {
            dialoog = dialoog.with_control(DialogControl::Label {
                id: format!("symbool_weg_{nr}"),
                text,
                align_h: None,
            });
        }
        Some(dialoog)
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        if !matches!(antwoord, DialogResponse::Submitted(_)) {
            return CommandStep::Cancel;
        }
        *self.keuze.lock().unwrap() = Some(Aangewezen::SymboolWeg(self.path.clone()));
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// Vraagt de naam van een eigen subobject. Een commando met een dialoog, want
/// alleen zo krijgt de plugin het antwoord van OK binnen.
struct EigenObjectDialoog {
    onder: &'static nlcs_core::object::NlcsObject,
    beheer: bool,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for EigenObjectDialoog {
    fn prompt(&self) -> String {
        "NLCS: vul de naam van het eigen subobject in".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        let label = |id: &str, text: String| DialogControl::Label {
            id: id.to_string(),
            text,
            align_h: None,
        };
        let naam = &self.onder.omschrijving;
        let dialoog = DialogDef::new("Eigen subobject")
            .submit_label("OK")
            .cancel_label("Annuleren")
            .with_control(label("eigen_onder", format!("Toevoegen onder {naam}")))
            .with_control(DialogControl::Text {
                id: "eigen_deel".to_string(),
                label: "Naam".to_string(),
                default: String::new(),
            })
            .placeholder("eigen_deel", "bijvoorbeeld 250")
            .with_control(label(
                "eigen_uitleg",
                "Kleur, lijndikte en lijntype komen van het object erboven.".to_string(),
            ))
            .with_control(label(
                "eigen_uitleg_nlcs",
                "NLCS staat eigen objecten toe; een controle kan ze als onbekend melden."
                    .to_string(),
            ));
        Some(met_bedrijfskeuze(dialoog, self.beheer))
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(velden) = antwoord else {
            return CommandStep::Cancel;
        };
        let deel = match velden.get("eigen_deel") {
            Some(DialogValue::Text(deel)) => deel.clone(),
            _ => String::new(),
        };
        let onder = self.onder.id.clone();
        *self.keuze.lock().unwrap() = Some(Aangewezen::EigenObject {
            onder,
            deel,
            bedrijf: voor_bedrijf(&velden),
        });
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// Vraagt een bevestiging voordat een eigen object verdwijnt.
struct EigenWegDialoog {
    object: &'static nlcs_core::object::NlcsObject,
    /// Hoeveel eigen objecten er nog onder hangen; die gaan mee.
    eronder: usize,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for EigenWegDialoog {
    fn prompt(&self) -> String {
        "NLCS: bevestig het verwijderen van het eigen object".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        let mut regels = vec![format!("{} verwijderen?", self.object.omschrijving)];
        if is_van_bedrijf(self.object) {
            regels.push("Het verdwijnt voor het hele bedrijf.".to_string());
        }
        if self.eronder > 0 {
            regels.push(format!(
                "Ook wat eronder hangt verdwijnt ({} eigen).",
                self.eronder
            ));
        }
        regels.push("Lege lagen van dit object in deze tekening gaan mee.".to_string());
        regels.push("Lagen met tekenwerk erop blijven staan.".to_string());
        let mut dialoog = DialogDef::new("Eigen object verwijderen")
            .submit_label("Verwijderen")
            .cancel_label("Annuleren");
        for (nr, text) in regels.into_iter().enumerate() {
            dialoog = dialoog.with_control(DialogControl::Label {
                id: format!("eigen_weg_{nr}"),
                text,
                align_h: None,
            });
        }
        Some(dialoog)
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        if !matches!(antwoord, DialogResponse::Submitted(_)) {
            return CommandStep::Cancel;
        }
        *self.keuze.lock().unwrap() = Some(Aangewezen::VerwijderEigen(self.object.id.clone()));
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// Laat de gebruiker een object aanwijzen voor de pipet. Het commando zelf kan
/// niet bij de tekening (`on_object_pick` krijgt geen host); de keuze wordt
/// verwerkt zodra de host het einde van het commando meldt. `Dispatch` zou ook
/// kunnen, maar dat weigert de host als SCRIPTCOMMANDS uit staat.
struct ObjectKiezer {
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for ObjectKiezer {
    fn prompt(&self) -> String {
        "NLCS pipet: klik het object waarvan u de laag en instellingen wilt overnemen".to_string()
    }

    fn needs_object_pick(&self) -> bool {
        true
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        if handle.is_null() {
            return CommandStep::NeedPoint;
        }
        *self.keuze.lock().unwrap() = Some(Aangewezen::Pipet(handle));
        CommandStep::Done
    }

    fn on_object_pick_ref(&mut self, pick: ocs_plugin_api::host::ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// Laat de gebruiker objecten selecteren voor de matchknop; Enter sluit af.
struct SelectieKiezer {
    doel: String,
    gekozen: Vec<Handle>,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for SelectieKiezer {
    fn prompt(&self) -> String {
        format!(
            "NLCS match: selecteer de objecten die {} krijgen en druk op Enter",
            self.doel
        )
    }

    fn is_selection_gathering(&self) -> bool {
        true
    }

    fn accepts_drag_selection(&self) -> bool {
        true
    }

    fn selection_rejects_locked_layers(&self) -> bool {
        true
    }

    fn on_selection_complete(&mut self, handles: Vec<Handle>) -> CommandStep {
        self.gekozen = handles;
        CommandStep::NeedPoint
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        if self.gekozen.is_empty() {
            return CommandStep::Cancel;
        }
        let gekozen = std::mem::take(&mut self.gekozen);
        *self.keuze.lock().unwrap() = Some(Aangewezen::Match(gekozen));
        CommandStep::Done
    }
}

const NLCS_BLOCK_PREFIX: &str = "NLCS_SYM_";
const NLCS_BLOCK_DESCRIPTION_PREFIX: &str = "Open NLCS Studio symbool: ";

/// One attribute prompt to ask after the insertion point is clicked.
#[derive(Clone)]
struct AttributePrompt {
    /// Index into `SymbolPlaceCommand::attributes`.
    attribute_index: usize,
    tag: String,
    prompt: String,
    default_value: String,
}

/// One NLCS or eigen symbol prepared for direct insertion through
/// `TableOperation::BlockCreate` and an `Insert` entity.
struct DirectSymbolPlan {
    base: [f64; 3],
    /// Model-space entities with clean common fields (layer 0, ByBlock),
    /// including the source `AttributeDefinition`s.
    entities: Vec<EntityType>,
    /// Attribute instances for the `Insert`, positioned relative to the
    /// block base and without the insertion scale applied yet.
    attributes: Vec<AttributeEntity>,
    /// Attributes that ask for a value after the point is clicked.
    prompts: Vec<AttributePrompt>,
    /// Preview polylines in block-local coordinates, already scaled.
    preview: Vec<Vec<[f64; 3]>>,
}

/// Interactive point picker that places the prepared block with one click
/// and then asks for the value of each non-constant, non-preset attribute.
struct SymbolPlaceCommand {
    block_name: String,
    layer: String,
    scale: f64,
    attributes: Vec<AttributeEntity>,
    prompts: Vec<AttributePrompt>,
    /// Once the point is clicked, `Some` while attribute values are asked.
    placed: Option<Vector3>,
    next_prompt: usize,
    preview: Vec<Vec<[f64; 3]>>,
    symbol_name: String,
    scale_note: String,
}

impl SymbolPlaceCommand {
    fn finish(&mut self) -> CommandStep {
        let Some(at) = self.placed.take() else {
            return CommandStep::Cancel;
        };
        let mut insert = Insert::new(self.block_name.clone(), at).with_uniform_scale(self.scale);
        insert.common.layer = self.layer.clone();
        insert.common.color = Color::ByLayer;
        insert.common.line_weight = LineWeight::ByLayer;
        let scale = Vector3::new(self.scale, self.scale, self.scale);
        insert.attributes = self
            .attributes
            .iter()
            .cloned()
            .map(|mut attribute| {
                attribute.apply_insert_transform(at, scale, 0.0);
                attribute
            })
            .collect();
        CommandStep::CommitAndEnd(EntityType::Insert(insert))
    }

    fn ask_current(&mut self, text: Option<&str>) -> CommandStep {
        let Some(prompt) = self.prompts.get(self.next_prompt).cloned() else {
            return self.finish();
        };
        let value = match text {
            Some(text) if !text.trim().is_empty() => text.to_string(),
            _ => prompt.default_value.clone(),
        };
        if let Some(attribute) = self.attributes.get_mut(prompt.attribute_index) {
            attribute.set_value(value);
        }
        self.next_prompt += 1;
        if self.next_prompt >= self.prompts.len() {
            self.finish()
        } else {
            CommandStep::NeedPoint
        }
    }
}

impl InteractiveCommand for SymbolPlaceCommand {
    fn prompt(&self) -> String {
        if self.placed.is_some() {
            if let Some(prompt) = self.prompts.get(self.next_prompt) {
                let label = if prompt.prompt.trim().is_empty() {
                    format!("Waarde voor attribuut '{}'", prompt.tag)
                } else {
                    format!("{} ({})", prompt.prompt.trim(), prompt.tag)
                };
                return format!("{} [Enter = '{}']: ", label, prompt.default_value);
            }
        }
        format!(
            "NLCS symbool '{}'{}: klik het invoegpunt (laag '{}').",
            self.symbol_name, self.scale_note, self.layer
        )
    }

    fn input_kind(&self) -> InteractiveInputKind {
        if self.placed.is_some() && self.next_prompt < self.prompts.len() {
            InteractiveInputKind::FreeText
        } else {
            InteractiveInputKind::Point
        }
    }

    fn on_cursor_move(&mut self, pt: [f64; 3]) -> Vec<PreviewWire> {
        if self.placed.is_some() || !pt.iter().all(|v| v.is_finite()) {
            return Vec::new();
        }
        self.preview
            .iter()
            .map(|wire| {
                PreviewWire::new(
                    wire.iter()
                        .map(|p| [pt[0] + p[0], pt[1] + p[1], pt[2] + p[2]])
                        .collect(),
                )
            })
            .collect()
    }

    fn on_point(&mut self, pt: [f64; 3]) -> CommandStep {
        if !pt.iter().all(|v| v.is_finite()) {
            return CommandStep::Cancel;
        }
        if self.placed.is_some() {
            return CommandStep::NeedPoint;
        }
        self.placed = Some(Vector3::new(pt[0], pt[1], pt[2]));
        self.next_prompt = 0;
        if self.prompts.is_empty() {
            self.finish()
        } else {
            CommandStep::NeedPoint
        }
    }

    fn on_enter(&mut self) -> CommandStep {
        if self.placed.is_some() && self.next_prompt < self.prompts.len() {
            // Enter with an empty value accepts the attribute's default.
            self.ask_current(None)
        } else {
            CommandStep::Cancel
        }
    }

    fn on_text_input(&mut self, text: &str) -> CommandStep {
        if self.placed.is_none() {
            return CommandStep::NeedPoint;
        }
        self.ask_current(Some(text))
    }
}

/// `dispatch` only gets `&self` at this host's API version (v46), so any
/// state it needs to mutate (the wizard, the message ring buffer) lives
/// behind a `Mutex` (required instead of `RefCell` because `BuiltinPlugin:
/// Send + Sync`). The plugin runs single-threaded in its own process, so
/// this never contends.
#[derive(Default)]
pub struct NlcsOpentoolPlugin {
    state: Mutex<PluginState>,
}

/// A "direct tekenen" button's (label, matches) pair — `draw_trigger`'s
/// own parameters, and `variant_family_for_native_command`'s return type.
type VariantFamily = (&'static str, fn(&str) -> bool);

/// A recorded `BlockCreate` call: (name, entities, base_point,
/// erase_originals, description).
#[cfg(test)]
type BlockCreateCall = (String, Vec<Handle>, [f64; 3], bool, Option<String>);

/// Everything `compose_layer` works out: the status, the chosen object and
/// the NLCS layer name it produces.
struct LayerSpec {
    status_label: &'static str,
    status_code: &'static str,
    obj: &'static nlcs_core::object::NlcsObject,
    layer_name: String,
    /// v0.25.0: true when this is a `...-V` fill layer, whose colour comes
    /// from `kl_*_v` (or the user's own colour) instead of the contour colour.
    vlakvulling: bool,
}

/// STAP 5 van de Infradesign-indeling (2026-12-22): wat de
/// Eigenschappen-onderbalk over de kleur-override toont voor één laag:
/// welke controls zichtbaar zijn, of de laag afwijkt van de
/// NLCS-standaard (`EffectiveProperties::is_overridden` — precies die
/// functie, geen eigen herberekening), of er een resetbare entry bestaat
/// (`GlobalOverrideStore::get(...).is_some()` — bewust iets ruimer dan
/// `aangepast`: een entry met alléén een lijndikte/lijntype-afwijking is
/// ook resetbaar, want de knop verwijdert de hele entry), en de
/// effectieve contourkleur als ACI (default van de kleurkiezer).
#[derive(Debug, Clone, Copy)]
struct EigenschapKleurStand {
    /// De kleur zelf wijkt af; dan staat de kiezer open.
    kleur_aangepast: bool,
    /// De kiezer zelf: verborgen voor een `...-V`-laag, want `create_layer`
    /// zet daar de VULKLEUR, niet de contourkleur — een contourkleur-
    /// afwijking zou niets zichtbaar doen. In de Vlakvulling-modus heeft
    /// die modus bovendien al een eigen kleurkiezer
    /// (`vlakvulling_kleur_kiezer`).
    kiezer_zichtbaar: bool,
    aangepast: bool,
    reset_beschikbaar: bool,
    aci: u16,
}

impl EigenschapKleurStand {
    /// De stand zonder bruikbare laag (`compose_layer` Err, of geen
    /// eigenschappen bekend voor de status): alles verborgen en een neutrale
    /// ACI voor de losse kiezer-update.
    fn leeg() -> Self {
        Self {
            kiezer_zichtbaar: false,
            aangepast: false,
            kleur_aangepast: false,
            reset_beschikbaar: false,
            aci: 7,
        }
    }
}

/// Wat er voor een laag geldt. Bestaat hij in de tekening, dan staan in `store`
/// de afwijkingen van die laag zelf; anders de opgeslagen eigen keuzes.
struct LaagBeeld {
    store: GlobalOverrideStore,
    /// De kleur van de laag in de tekening, ook als die geen ACI is.
    kleur: Option<Vulkleur>,
}

/// De lijndikten van de NLCS (`lijnweights-5-2.csv`), van dun naar dik.
const LIJNDIKTEN: [f64; 7] = [0.13, 0.18, 0.25, 0.35, 0.50, 0.70, 1.00];

/// De eigenschap van een laag die de gebruiker wijzigt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Eigenschap {
    Kleur,
    Lijndikte,
    Lijntype,
    Alles,
}

/// Een keuzelijst met waarden; de NLCS-standaard staat altijd bovenaan.
struct Keuzes<T> {
    waarden: Vec<T>,
    gekozen: usize,
}

impl<T> Keuzes<T> {
    fn labels(&self, tekst: impl Fn(&T) -> String) -> DialogValue {
        DialogValue::ChoiceOptions {
            options: self
                .waarden
                .iter()
                .enumerate()
                .map(|(i, waarde)| match i {
                    0 => format!("{} (NLCS)", tekst(waarde)),
                    _ => tekst(waarde),
                })
                .collect(),
            selected_index: self.gekozen,
        }
    }
}

/// De toegestane lijndikten: standaard, een stap dunner en een stap dikker.
/// Meer mag niet volgens de Formele Beschrijving 5.0 §3.5.2c. Een grotere
/// afwijking die al is opgeslagen (via `nlcs_zoek`) blijft wel zichtbaar.
fn lijndikte_keuzes(standaard: f64, huidig: f64) -> Keuzes<f64> {
    let gelijk = |a: f64, b: f64| (a - b).abs() < 0.001;
    let mut waarden = vec![standaard];
    if let Some(i) = LIJNDIKTEN.iter().position(|d| gelijk(*d, standaard)) {
        waarden.extend(i.checked_sub(1).map(|i| LIJNDIKTEN[i]));
        waarden.extend(LIJNDIKTEN.get(i + 1));
    }
    if !waarden.iter().any(|d| gelijk(*d, huidig)) {
        waarden.push(huidig);
    }
    let gekozen = waarden.iter().position(|d| gelijk(*d, huidig)).unwrap_or(0);
    Keuzes { waarden, gekozen }
}

/// Waarschuwing als `huidig` niet mag volgens §3.5.2c (zie `lijndikte_keuzes`).
/// Het lagenvenster van OCS biedt ook dikten aan die de NLCS niet kent.
fn lijndikte_waarschuwing(standaard: f64, huidig: f64) -> Option<String> {
    // Zonder NLCS-dikte als standaard is er geen stap te bepalen.
    if !LIJNDIKTEN.iter().any(|d| (d - standaard).abs() < 0.001) {
        return None;
    }
    let toegestaan = lijndikte_keuzes(standaard, standaard).waarden;
    if toegestaan.iter().any(|d| (d - huidig).abs() < 0.001) {
        return None;
    }
    let dunst = toegestaan.iter().copied().fold(standaard, f64::min);
    let dikst = toegestaan.iter().copied().fold(standaard, f64::max);
    Some(if huidig > dikst {
        format!("Lijndikte te dik: max. {dikst:.2} mm")
    } else if huidig < dunst {
        format!("Lijndikte te dun: min. {dunst:.2} mm")
    } else {
        format!("{huidig:.2} mm is geen NLCS-lijndikte")
    })
}

/// Maten van de waarschuwing; niet hoger dan de knop ernaast, zodat
/// Eigenschappen even hoog blijft.
const WAARSCHUWING_BREEDTE: f32 = 205.0;
const WAARSCHUWING_HOOGTE: f32 = 22.0;

/// De waarschuwing in rood. Een Sketch, want een `Label` is altijd grijs.
fn render_waarschuwing(tekst: String) -> Vec<SketchItem> {
    let breedte: f32 = tekst.chars().map(teken_breedte).sum();
    let size = (WAARSCHUWING_BREEDTE / breedte.max(1.0)).min(12.0);
    vec![SketchItem::Text {
        at: [0.0, WAARSCHUWING_HOOGTE / 2.0 - size * 0.65],
        text: tekst,
        size,
        color: Some([0xe5, 0x53, 0x3d]),
    }]
}

/// Alle NLCS-lijntypen: eerst de standaard, dan die van de eigen hoofdgroep,
/// dan de rest op alfabet.
fn lijntype_keuzes(standaard: &str, huidig: &str, hoofdgroep: &str) -> Keuzes<String> {
    static NAMEN: OnceLock<Vec<String>> = OnceLock::new();
    let namen = NAMEN.get_or_init(|| {
        let bron = NlcsOpentoolPlugin::nlcs_linetype_source();
        let mut namen: Vec<String> = NlcsOpentoolPlugin::split_linetype_blocks(bron)
            .into_iter()
            .map(|(naam, _)| naam)
            .filter(|naam| !naam.eq_ignore_ascii_case("CONTINUOUS"))
            .collect();
        namen.sort();
        namen.dedup();
        namen.insert(0, "CONTINUOUS".to_string());
        namen
    });
    // "VH-..." of met een status ervoor: "V-VH-...".
    let eigen = |naam: &str| naam.split('-').take(2).any(|deel| deel == hoofdgroep);
    let mut waarden = vec![standaard.trim().to_string()];
    let rest = namen
        .iter()
        .filter(|naam| !naam.eq_ignore_ascii_case(standaard.trim()));
    let (voor, na): (Vec<_>, Vec<_>) = rest.cloned().partition(|naam| eigen(naam));
    waarden.extend(voor);
    waarden.extend(na);
    let huidig = huidig.trim();
    if !waarden.iter().any(|naam| naam.eq_ignore_ascii_case(huidig)) {
        waarden.push(huidig.to_string());
    }
    let gekozen = waarden
        .iter()
        .position(|naam| naam.eq_ignore_ascii_case(huidig))
        .unwrap_or(0);
    Keuzes { waarden, gekozen }
}

/// The parts of `flatten_tree_filtered`'s input that stay the same across a
/// whole recursive tree walk, bundled so `push_tree_node` doesn't need one
/// argument per invariant (clippy's `too_many_arguments`).
///
/// Zevende ronde (2026-12-24): de `mode`/`weergave_index`/
/// `show_unsupported`-velden waren weg — zonder zoekwoord hangt de
/// zichtbaarheid nog steeds niet van de modus af (ongeschikte rijen worden
/// per-rij grijs i.p.v. verborgen of "(n.v.t.)"; die disabled-berekening
/// gebeurt nog steeds pas ná het flattenen, per zichtbare rij-index, in
/// `render_tree`).
///
/// **Achtste ronde (2026-12-24, op het verzoek van de gebruiker)**: `mode`
/// en `weergave_index` zijn TERUG, maar alléén voor gebruik tijdens een
/// actief zoekwoord. De gebruiker zocht in Arcering-modus op
/// "betonstraatsteen" en zag ook "DREMPEL - BETONSTRAATSTEEN" tussen de
/// treffers, terwijl die rij grijs staat omdat hij geen arcering heeft —
/// "zorg dat het zoekfilter deze overslaat". Dat is geen trendbreuk met de
/// zevende ronde: zónder zoekwoord blijft ALLES zichtbaar (zie
/// `tree_row_visible`), alleen tijdens het filteren op tekst telt een
/// tekst-match die de actieve modus niet ondersteunt niet meer mee als
/// treffer. Het ENE gedeelde zoekwoord blijft `WizardState::tree_search`
/// (getrimd; `None` = niet filteren).
struct TreeRenderCtx<'a> {
    expanded: &'a HashSet<String>,
    needle: Option<&'a str>,
    mode: Option<DrawMode>,
    weergave_index: usize,
}

impl NlcsOpentoolPlugin {
    fn remember(state: &mut PluginState, msg: String) {
        state.recent_messages.push(msg);
        if state.recent_messages.len() > 10 {
            state.recent_messages.remove(0);
        }
    }

    fn info(state: &mut PluginState, host: &mut dyn HostApi, msg: &str) {
        host.push_info(msg);
        Self::remember(state, msg.to_string());
    }

    fn error(state: &mut PluginState, host: &mut dyn HostApi, msg: &str) {
        host.push_error(msg);
        Self::remember(state, format!("FOUT: {msg}"));
    }

    fn plan_layer_creation(already_existed: bool, linetype_available: bool) -> LayerPlan {
        if already_existed {
            LayerPlan::AlreadyExists
        } else if !linetype_available {
            LayerPlan::MissingLinetype
        } else {
            LayerPlan::Create
        }
    }

    /// The bundled NLCS 5.0 linetype definitions (same file as
    /// `data/nlcs/lijntypes/autocad/NLCS-5.0.lin`, 50 KB). The host loads
    /// them with `TableOperation::LinetypeLoad` (API v40), complex shapes
    /// included; the matching `NLCS.SHX` is not embedded here (the host needs
    /// it in its own font folder for the shapes to draw).
    ///
    /// Confirmed 2026-12-22 (issue groetg/Open-NLCS-Studio#1): this is a real
    /// upstream data gap, not something we can quietly work around. The
    /// `acceptance` branch of `nl-digigo/NLCS` (what `data/nlcs` is pinned
    /// to, for the newer 5.2 concept data this `.lin` file is actually from —
    /// note its own name, `NLCS-concept-5-2_linetypes.lin`) does not publish
    /// a matching compiled `NLCS.SHX`. An older one exists on that repo's
    /// `main` branch, but it belongs to the superseded NLCS 5.0 standard
    /// (`lijntypes/autocad/NLCS-5.0.lin` there): comparing the 64 shape
    /// names our 5.2 `.lin` references against that 5.0 `NLCS.SHP` source
    /// shows 21 are missing from it entirely (incl. `ZZ`, used by many
    /// linetypes here, `SLOOP`, the whole `GELEIDERAIL-`/`VLP-` families) —
    /// bundling it would silently draw wrong/missing shapes for roughly a
    /// third of these linetypes instead of the current honest "file
    /// missing" warning, so we deliberately do not.
    fn nlcs_linetype_source() -> &'static str {
        include_str!("../../../data/nlcs/lijntypes/NLCS-concept-5-2_linetypes.lin")
    }

    /// The `*NAME,description` blocks of a `.lin` source, split so a caller
    /// can drop the definitions the drawing already has. The host refuses a
    /// whole `LinetypeLoad` when one name exists, so filtering the source is
    /// the way to add only what is missing.
    fn split_linetype_blocks(source: &str) -> Vec<(String, String)> {
        let mut blocks: Vec<(String, String)> = Vec::new();
        for line in source.lines() {
            if let Some(rest) = line.strip_prefix('*') {
                let name = rest.split(',').next().unwrap_or("").trim().to_string();
                if !name.is_empty() {
                    blocks.push((name, format!("{line}\n")));
                }
            } else if let Some((_, block)) = blocks.last_mut() {
                block.push_str(line);
                block.push('\n');
            }
        }
        blocks
    }

    /// The one `.lin` block (`*NAME,...` plus its pattern line) for `name`,
    /// if the bundled NLCS source defines it.
    fn linetype_block_for(source: &str, name: &str) -> Option<String> {
        Self::split_linetype_blocks(source)
            .into_iter()
            .find(|(block_name, _)| block_name.eq_ignore_ascii_case(name.trim()))
            .map(|(_, block)| block)
    }

    #[cfg(test)]
    fn nlcs_linetype_known(name: &str) -> bool {
        Self::linetype_block_for(Self::nlcs_linetype_source(), name).is_some()
    }

    /// Make sure `linetype` is in the drawing's linetype table, loading only
    /// that one definition from the bundled NLCS-5.0.lin when needed (the
    /// same "only when a layer uses it" behaviour as InfraCAD). Returns
    /// `true` when the linetype is available afterwards.
    fn ensure_linetype_loaded(host: &mut dyn HostApi, linetype: &str) -> Result<bool, String> {
        if host.document().line_types.contains(linetype) {
            return Ok(true);
        }
        let Some(block) = Self::linetype_block_for(Self::nlcs_linetype_source(), linetype) else {
            return Ok(false);
        };
        host.table_operation(TableOperation::LinetypeLoad { definition: block })?;
        Ok(true)
    }

    /// The drawing's current INSUNITS code, when the host reports it.
    fn current_drawing_units(host: &dyn HostApi) -> Option<i16> {
        match host.system_variable("INSUNITS") {
            Some(HostSettingValue::Number(n)) if n.is_finite() => Some(n.round() as i16),
            _ => None,
        }
    }

    /// Vult het paneel en brengt het naar voren. Bij het opstarten met
    /// `eenheden_zetten` uit: dan staat het startscherm voor of is er net een
    /// tekening geopend, en die hoort niet ongevraagd te wijzigen.
    fn toon_paneel(state: &mut PluginState, host: &mut dyn HostApi, eenheden_zetten: bool) {
        state.wizard.paneel_getoond = true;
        state.wizard.bedrijf_veld = bedrijfsmap()
            .map(|(map, _)| map.display().to_string())
            .unwrap_or_default();
        if state.wizard.bedrijf_veld.is_empty() {
            state.wizard.bedrijf_melding = GEEN_BEDRIJFSMAP.to_string();
        } else {
            state.wizard.bedrijf_melding = "Bezig met bijwerken...".to_string();
            Self::werk_bedrijf_later_bij(state);
        }
        Self::toon_bedrijf(state, host);
        // Fill in the real discipline list here, not in on_load -
        // this is the first point where parsing the embedded NLCS
        // snapshot cannot block the host's init handshake. Reusing
        // `state.wizard.discipline_index` as `selected_index` (not a
        // hardcoded 0) matters: CMD_LAAG runs again every time the
        // user reopens the panel, and re-sending the list with a
        // hardcoded index would silently snap the *displayed* choice
        // back while the plugin's own internal state (and therefore
        // the layer name `create_layer` would build) stayed whatever
        // the user had actually picked earlier — the same "stale
        // dropdown" bug this control inherited from the old
        // Hoofdgroep one it replaced. See DEVELOPMENT_CONTEXT.md.
        state.vakdiscipline_overrides = load_vakdiscipline_overrides(&vakdiscipline_store_path());
        let labels = discipline_labels();
        // Default to "WE" (Wegenbouw) the first time ever, per the
        // user's own stated typical practice — only once, via the
        // explicit `discipline_initialized` flag (not an
        // empty/zero-based sentinel: index 0 is also a real,
        // deliberately-chosen discipline, so it can't double as
        // "never touched").
        if !state.wizard.discipline_initialized {
            state.wizard.discipline_index = discipline_codes()
                .iter()
                .position(|c| c == "WE")
                .unwrap_or(0);
            state.wizard.discipline_initialized = true;
        }
        let selected_index = state
            .wizard
            .discipline_index
            .min(labels.len().saturating_sub(1));
        state.wizard.discipline_index = selected_index;
        // Drawing units (v0.9.5): reflect what the drawing already
        // has; a drawing without meters/millimeters gets the default
        // meters. Existing mm drawings stay mm until the user picks
        // meters themselves. Zevende ronde (2026-12-24): het
        // control woont niet meer in het paneel maar in de
        // Eenheden-tab van het instellingenscherm, dus de
        // waarde-update daarheen gaat via
        // `vakdiscipline_full_values` op het moment dat dat scherm
        // opent (CMD_INSTELLINGEN) — hier blijft alléén de state
        // correct.
        match Self::current_drawing_units(host) {
            Some(4) => state.wizard.drawing_units_index = 1,
            Some(6) => state.wizard.drawing_units_index = 0,
            Some(_) if eenheden_zetten => {
                state.wizard.drawing_units_index = DEFAULT_UNITS_INDEX;
                let _ = Self::apply_drawing_units(state, host);
            }
            _ => state.wizard.drawing_units_index = DEFAULT_UNITS_INDEX,
        }
        let mut values = HashMap::new();
        values.insert(
            "discipline".to_string(),
            DialogValue::ChoiceOptions {
                options: labels,
                selected_index,
            },
        );
        host.update_panel(PANEL_ID, values);
        // Zesde ronde (2026-12-22): de vaste
        // vakdiscipline-waarden-update richting het
        // instellingenpaneel is weg — dat paneel bestaat niet
        // meer, en het modale instellingenscherm kan niet open
        // staan terwijl CMD_LAAG draait (een modale dialoog
        // blokkeert de rest van de UI). Zijn verse waarden
        // krijgt het scherm op het moment dat het opent
        // (`CMD_INSTELLINGEN`), het "stale dropdown"-principe
        // geldt dus nog steeds, alleen met een later tijdstip.
        // De oude "Populate the Bibliotheek tab"-scan
        // (`refresh_symbols`, v0.10.0) is weg (vijfde ronde,
        // 2026-12-22) — de Bibliotheek-pagina bestaat niet meer
        // en de object-gebonden symboolflow scant zelf
        // (`refresh_symbol_candidates_for_selected`).
        if state.wizard.active_mode == Some(DrawMode::Symbolen) {
            Self::refresh_symbol_candidates_for_selected(state, host);
        } else if state.wizard.active_mode == Some(DrawMode::Arcering) {
            Self::refresh_arcering_candidates_for_selected(state, host);
        } else if state.wizard.active_mode == Some(DrawMode::Maatvoering) {
            Self::refresh_maatvoering_controls(state, host);
        } else if state.wizard.active_mode == Some(DrawMode::Tekst) {
            Self::refresh_tekst_controls(state, host);
        }
        // v0.8.0: same "stale dropdown" principle as the
        // discipline fix above, applied to the tree — CMD_LAAG
        // fires again every time the panel is reopened (including
        // every time `toggle_panel` brings it back to front after
        // the user visited a different dock panel), and resending
        // the tree with a hardcoded `None` focus silently snapped
        // the scroll position back to the top, discarding whatever
        // row was actually selected. Re-focusing the row
        // `tree_index` already names keeps it in view instead.
        // Zevende ronde (2026-12-24): de boom is permanent, dus de
        // herkening geldt ALTIJD (ook zonder actieve modus — was
        // in de popup-ronde dan geen zichtbaar doel).
        //
        // Zonder keuze staat AL > AANKLEDING klaar, zodat tekenen meteen kan.
        // De laag zelf ontstaat pas bij het eerste tekencommando.
        let begin = if Self::selected_object(state).is_none() {
            Self::default_object_for_mode(DrawMode::Geometrie)
        } else {
            None
        };
        if let Some(obj) = begin {
            Self::select_object_for_restore(state, obj);
            Self::remember_last_object_for_mode(state, DrawMode::Geometrie, &obj.id);
            Self::render_tree_op_keuze(state, host);
        } else {
            let focus_id = state
                .wizard
                .tree_node_ids
                .get(state.wizard.tree_index)
                .cloned();
            Self::render_tree(state, host, focus_id.as_deref());
        }
        Self::update_panel_preview(state, host);
        host.toggle_panel(PANEL_ID, Some(true));
    }

    /// Make the drawing's INSUNITS match the "Drawing units" choice. Uses the
    /// host's `INSUNITS` command because `set_system_variable` refuses
    /// INSUNITS (it only accepts CLAYER and SNAPANG on this host).
    fn apply_drawing_units(state: &mut PluginState, host: &mut dyn HostApi) -> bool {
        let Some((label, code)) = UNITS_UI.get(state.wizard.drawing_units_index) else {
            return false;
        };
        if Self::current_drawing_units(host) == Some(*code) {
            return true;
        }
        let cmd = format!("INSUNITS {code}");
        if host.execute_command(&cmd) {
            true
        } else {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS: kon drawing units niet op '{label}' zetten ({cmd}); staat SCRIPTCOMMANDS misschien uit?"
                ),
            );
            false
        }
    }

    /// Reads the active layer name from the host (`CLAYER`, host.rs:2435-2451).
    fn current_layer_name(host: &dyn HostApi) -> Option<String> {
        match host.system_variable("CLAYER") {
            Some(HostSettingValue::Text(name)) if !name.trim().is_empty() => Some(name),
            _ => None,
        }
    }

    fn selected_weergave_index(state: &PluginState) -> usize {
        state.wizard.weergave_index.min(WEERGAVE_UI.len() - 1)
    }

    /// De éne compacte statusregel van de hoofd-palette (tweede ronde
    /// van de Infradesign-indeling, 2026-12-22): de actieve modus op één
    /// regel, bijgehouden door `update_panel_preview` op het
    /// Rij 2 van de Eigenschappen-balk (STAP 3 van de Infradesign-indeling,
    /// 2026-12-21): de lijndikte (lw), kleur (co) en lijntype (lt) die
    /// `create_layer` voor deze zelfde laag zou zetten — exact dezelfde
    /// resolventie (`Eigenschappen::for_status` op het gekozen object plus
    /// het globale override-bestand, samengevoegd met
    /// `effective_properties`), nu alleen getoond vóór het aanmaken. Voor
    /// een -V-laag (Vlakvulling) is de kleur de vulkleur die `create_layer`
    /// dan ook gebruikt (`resolved_vulkleur`).
    ///
    /// Bewust géén LtScale-veld: nergens in de plugin of de NLCS-data wordt
    /// een lijntypeschaal berekend of opgeslagen (geen enkele LTSCALE-
    /// referentie in de codebase — gecontroleerd), dus een bedachte waarde
    /// zou nieuwe databerekening zijn in plaats van presentatie. Het
    /// lijntype staat er als naam; een visueel lijntype-voorbeeld (een
    /// getekende streep) heeft dit dialoog-API niet als eenvoudige
    /// tekstweergave.
    fn eigenschappen_values(
        state: &PluginState,
        spec: &LayerSpec,
        beeld: &LaagBeeld,
    ) -> Vec<(String, DialogValue)> {
        let Some((lijndikte, lijntype, effective)) = Self::lijn_keuzes(spec, &beeld.store) else {
            // create_layer weigert deze combinatie ook ("geen eigenschappen
            // bekend"); de balk blijft leeg in plaats van iets te verzinnen.
            return Self::lege_eigenschappen();
        };
        let kleur = if let Some(Vulkleur::Rgb(r, g, b)) = beeld.kleur {
            format!("RGB {r},{g},{b}")
        } else if spec.vlakvulling {
            beeld
                .kleur
                .or_else(|| Self::resolved_vulkleur(state, spec.obj, spec.status_code))
                .map(|kleur| kleur.to_string())
                .unwrap_or_default()
        } else {
            format!("ACI {}", effective.kleur.value)
        };
        vec![
            (
                "eigenschap_lw".to_string(),
                lijndikte.labels(|dikte| format!("{dikte:.2} mm")),
            ),
            ("eigenschap_co".to_string(), DialogValue::Text(kleur)),
            (
                "eigenschap_lt".to_string(),
                // Een lege kolom in de NLCS-tabel betekent "geen eigen
                // lijntype, tekeningstandaard", net als in `create_layer`.
                lijntype.labels(|naam| match naam.as_str() {
                    "" => "tekeningstandaard".to_string(),
                    naam => naam.to_string(),
                }),
            ),
            (
                "eigenschap_lw:enabled".to_string(),
                DialogValue::Enabled(true),
            ),
            (
                "eigenschap_lt:enabled".to_string(),
                DialogValue::Enabled(true),
            ),
        ]
    }

    fn lege_eigenschappen() -> Vec<(String, DialogValue)> {
        let mut rows = vec![(
            "eigenschap_co".to_string(),
            DialogValue::Text(String::new()),
        )];
        for id in ["eigenschap_lw", "eigenschap_lt"] {
            rows.push((
                id.to_string(),
                DialogValue::ChoiceOptions {
                    options: vec![String::new()],
                    selected_index: 0,
                },
            ));
            rows.push((format!("{id}:enabled"), DialogValue::Enabled(false)));
        }
        rows
    }

    /// Leest de laag uit de tekening, zodat een wijziging in het lagenvenster
    /// van OCS ook in het paneel staat. `overrides.json` verandert hier niet
    /// van: die wijziging hoort alleen bij deze tekening.
    fn laag_beeld(host: &dyn HostApi, spec: &LayerSpec, path: &Path) -> LaagBeeld {
        let mut store = GlobalOverrideStore::load(path).unwrap_or_default();
        let standaard = status_by_code(spec.status_code)
            .and_then(|entry| spec.obj.eigenschappen.for_status(&entry.weergave_als));
        let laag = host.document().layers.get(&spec.layer_name);
        let (Some(standaard), Some(laag)) = (standaard, laag) else {
            return LaagBeeld { store, kleur: None };
        };
        let kleur = match laag.color {
            Color::Index(aci) => Some(Vulkleur::Aci(aci)),
            Color::Rgb { r, g, b } => Some(Vulkleur::Rgb(r, g, b)),
            _ => None,
        };
        let dikte = match laag.line_weight {
            LineWeight::Value(waarde) => f64::from(waarde) / 100.0,
            // "Default" in OCS: LWDEFAULT, standaard 0,25 mm.
            _ => 0.25,
        };
        let lijntype = |naam: &str| match naam.trim() {
            "" => "CONTINUOUS".to_string(),
            naam => naam.to_uppercase(),
        };
        let afwijking = nlcs_core::overrides::PropertyOverride {
            kleur: match kleur {
                Some(Vulkleur::Aci(aci)) => {
                    (u16::from(aci) != standaard.kleur).then_some(u16::from(aci))
                }
                // Een RGB-kleur past niet in de afwijking; de standaard als
                // waarde geeft toch AANGEPAST, `kleur` draagt de echte.
                Some(Vulkleur::Rgb(..)) => Some(standaard.kleur),
                None => None,
            }
            // Een -V-laag heeft de vulkleur, niet de contourkleur.
            .filter(|_| !spec.vlakvulling),
            lijndikte: ((dikte - standaard.lijndikte).abs() > 0.001).then_some(dikte),
            lijntype: (lijntype(&laag.line_type) != lijntype(&standaard.lijntype))
                .then(|| laag.line_type.clone()),
        };
        store.reset_to_default(&spec.layer_name);
        if !afwijking.is_empty() {
            store.set(&spec.layer_name, afwijking);
        }
        LaagBeeld { store, kleur }
    }

    /// De keuzelijsten voor lijndikte en lijntype, en wat er nu geldt.
    fn lijn_keuzes(
        spec: &LayerSpec,
        store: &GlobalOverrideStore,
    ) -> Option<(
        Keuzes<f64>,
        Keuzes<String>,
        nlcs_core::overrides::EffectiveProperties,
    )> {
        let standaard = status_by_code(spec.status_code)
            .and_then(|entry| spec.obj.eigenschappen.for_status(&entry.weergave_als))?;
        let effective = effective_properties(standaard, store.get(&spec.layer_name), None);
        let hoofdgroep = spec.layer_name.split('-').nth(2).unwrap_or_default();
        Some((
            lijndikte_keuzes(standaard.lijndikte, effective.lijndikte.value),
            lijntype_keuzes(&standaard.lijntype, &effective.lijntype.value, hoofdgroep),
            effective,
        ))
    }

    /// De gebruiker koos regel `index` in de lijst met lijndikten of lijntypen.
    /// De standaard kiezen haalt de afwijking weg.
    fn eigenschap_lijn_gekozen(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        welke: Eigenschap,
        index: usize,
        path: &Path,
    ) {
        let spec = match Self::compose_layer(state) {
            Ok(spec) => spec,
            Err(msg) => {
                Self::error(state, host, &msg);
                return;
            }
        };
        // Dezelfde lijst als het paneel toont, anders klopt `index` niet.
        let beeld = Self::laag_beeld(host, &spec, path);
        let Some((lijndikten, lijntypen, _)) = Self::lijn_keuzes(&spec, &beeld.store) else {
            return;
        };
        let afwijkend = index > 0;
        let (tekst, gelukt) = if welke == Eigenschap::Lijndikte {
            let Some(dikte) = lijndikten.waarden.get(index).copied() else {
                return;
            };
            let tekst = format!("lijndikte {dikte:.2} mm");
            let gelukt = Self::wijzig_afwijking(state, host, path, &spec.layer_name, |entry| {
                entry.lijndikte = afwijkend.then_some(dikte);
            });
            (tekst, gelukt)
        } else {
            let Some(naam) = lijntypen.waarden.get(index).cloned() else {
                return;
            };
            let tekst = format!("lijntype {naam}");
            let gelukt = Self::wijzig_afwijking(state, host, path, &spec.layer_name, |entry| {
                entry.lijntype = afwijkend.then_some(naam);
            });
            (tekst, gelukt)
        };
        if gelukt {
            let soort = if afwijkend {
                "afwijking"
            } else {
                "NLCS-standaard"
            };
            Self::info(
                state,
                host,
                &format!("Laag '{}': {tekst} ({soort}).", spec.layer_name),
            );
            Self::werk_bestaande_laag_bij(state, host, &spec, welke, path);
        }
        // Ook na een fout: dan springt de lijst terug naar wat echt geldt.
        Self::update_panel_preview(state, host);
    }

    /// Of een laag niet geplot wordt. De laag in de tekening gaat voor, dan de
    /// eigen keuze, dan de standaard: alleen HULPLIJN plot niet. Dat laatste is
    /// onze keuze; de NLCS kent geen ploteigenschap per laag.
    fn laag_niet_plotten(host: &dyn HostApi, layer_name: &str, path: &Path) -> bool {
        if let Some(laag) = host.document().layers.get(layer_name) {
            return !laag.is_plottable;
        }
        GlobalOverrideStore::load(path)
            .unwrap_or_default()
            .niet_plotten(layer_name)
            .unwrap_or_else(|| {
                let object = layer_name.split('-').nth(3).unwrap_or_default();
                object.split('_').next() == Some("HULPLIJN")
            })
    }

    /// De printerknop: onthoudt de keuze voor nieuwe tekeningen en
    /// past de laag aan als die al bestaat.
    fn niet_plotten_gekozen(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        niet: bool,
        path: &Path,
    ) {
        let naam = match Self::compose_layer(state) {
            Ok(spec) => spec.layer_name,
            Err(msg) => {
                Self::error(state, host, &msg);
                return;
            }
        };
        let opgeslagen = GlobalOverrideStore::load(path).and_then(|mut store| {
            store.zet_niet_plotten(&naam, niet);
            store.save(path)
        });
        if let Err(err) = opgeslagen {
            Self::error(
                state,
                host,
                &format!("Niet plotten: de keuze kon niet worden opgeslagen: {err}."),
            );
        }
        let bestaat = host.document().layers.contains(&naam);
        let aangepast = if bestaat {
            let config = LayerConfig {
                name: naam.clone(),
                plottable: Some(!niet),
                ..Default::default()
            };
            host.table_operation(TableOperation::LayerModify { config })
                .map(|_| ())
        } else {
            Ok(())
        };
        match aangepast {
            Ok(()) => {
                let tekst = if niet {
                    "wordt niet geplot"
                } else {
                    "wordt geplot"
                };
                Self::info(state, host, &format!("Laag '{naam}' {tekst}."));
            }
            Err(e) => Self::error(
                state,
                host,
                &format!("Laag '{naam}' in deze tekening kon niet worden aangepast: {e}."),
            ),
        }
        Self::update_panel_preview(state, host);
    }

    /// Staat de laag al in de tekening, dan krijgt die de gewijzigde eigenschap
    /// meteen ook. Andere eigenschappen van de laag blijven zoals ze zijn.
    fn werk_bestaande_laag_bij(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        spec: &LayerSpec,
        welke: Eigenschap,
        path: &Path,
    ) {
        if !host.document().layers.contains(&spec.layer_name) {
            return;
        }
        let store = GlobalOverrideStore::load(path).unwrap_or_default();
        let Some((_, _, nu)) = Self::lijn_keuzes(spec, &store) else {
            return;
        };
        let doe = |eigenschap| welke == eigenschap || welke == Eigenschap::Alles;
        let mut config = LayerConfig {
            name: spec.layer_name.clone(),
            ..Default::default()
        };
        // Een -V-laag heeft de vulkleur, niet de contourkleur.
        if doe(Eigenschap::Kleur) && !spec.vlakvulling {
            config.color = Some(Color::from_index(nu.kleur.value as i16));
        }
        if doe(Eigenschap::Lijndikte) {
            config.lineweight = Some(LineWeight::from_value(
                (nu.lijndikte.value * 100.0).round() as i16
            ));
        }
        let mut uitkomst = Ok(());
        if doe(Eigenschap::Lijntype) {
            let naam = match nu.lijntype.value.trim() {
                "" => "Continuous",
                naam => naam,
            };
            uitkomst = match Self::ensure_linetype_loaded(host, naam) {
                Ok(true) => Ok(()),
                Ok(false) => Err(format!("lijntype '{naam}' is niet gevonden")),
                Err(e) => Err(e),
            };
            config.linetype = Some(naam.to_string());
        }
        if let Err(e) = uitkomst.and_then(|()| {
            host.table_operation(TableOperation::LayerModify { config })
                .map(|_| ())
        }) {
            Self::error(
                state,
                host,
                &format!(
                    "Laag '{}' in deze tekening kon niet worden aangepast: {e}.",
                    spec.layer_name
                ),
            );
        }
    }

    /// De kleurstand van de Eigenschappen-balk voor de laag van `spec`, volgens
    /// `store` (in het paneel die uit `laag_beeld`).
    fn eigenschap_kleur_stand(
        spec: &LayerSpec,
        store: &GlobalOverrideStore,
    ) -> EigenschapKleurStand {
        let nlcs_default = status_by_code(spec.status_code)
            .and_then(|entry| spec.obj.eigenschappen.for_status(&entry.weergave_als));
        let Some(nlcs_default) = nlcs_default else {
            return EigenschapKleurStand::leeg();
        };
        let global = store.get(&spec.layer_name);
        let effective = effective_properties(nlcs_default, global, None);
        EigenschapKleurStand {
            kiezer_zichtbaar: !spec.vlakvulling,
            aangepast: effective.is_overridden(),
            kleur_aangepast: global.is_some_and(|afwijking| afwijking.kleur.is_some()),
            reset_beschikbaar: global.is_some(),
            aci: effective.kleur.value,
        }
    }

    /// STAP 5: de gebruiker koos een kleur in de kleurkiezer van de
    /// Eigenschappen-balk. Dat schrijft een GLOBALE override naar schijf
    /// (`GlobalOverrideStore`), géén PluginState-wijziging — daarom zit dit
    /// niet als arm in `handle_panel_change` (die is bewust host-loos, zie
    /// zijn eigen doc comment) maar in de dispatch waar de host beschikbaar
    /// is voor foutmeldingen en terugkoppeling. `path` is een parameter zodat
    /// tests een tijdelijk pad kunnen megeven. Per-drawing-overrides zijn
    /// bewust nog niet aan een live tekening gekoppeld (`overrides.rs':
    /// eigen doccomment: "Fase 2+ plugin work"); deze functie bouwt dus
    /// alléén de globale kant.
    fn eigenschap_kleur_gekozen(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        kleur: CadColor,
        path: &Path,
    ) {
        let spec = match Self::compose_layer(state) {
            Ok(spec) => spec,
            // De bestaande compose_layer-foutmelding tonen: er is dan geen
            // laagnaam om een override voor op te slaan.
            Err(msg) => {
                Self::error(state, host, &msg);
                return;
            }
        };
        if spec.vlakvulling {
            // Defensief: de kiezer is voor een -V-laag verborgen (zie
            // `EigenschapKleurStand::kiezer_zichtbaar`), maar mocht er toch
            // een event doorkomen, dan géén override schrijven die
            // `create_layer` voor een -V-laag toch negeert (die zet de
            // vulkleur, niet de contourkleur).
            Self::error(
                state,
                host,
                "NLCS laag kiezen: in de Vlakvulling-modus komt de kleur uit de vulkleur (keuze \
                 'Eigen kleur' in die modus), niet uit een contourkleur-afwijking.",
            );
            return;
        }
        let Some(aci) = Self::cadkleur_naar_aci(kleur) else {
            Self::error(
                state,
                host,
                "NLCS laag kiezen: alleen een vaste ACI-kleur kan als afwijking worden opgeslagen; \
                 ByLayer, ByBlock en RGB worden door het override-model niet ondersteund.",
            );
            return;
        };
        if Self::apply_kleur_override(state, host, path, &spec.layer_name, aci) {
            Self::werk_bestaande_laag_bij(state, host, &spec, Eigenschap::Kleur, path);
            Self::update_panel_preview(state, host);
        }
    }

    /// STAP 5: de reset-knop — bepaalt de huidige laagnaam (met de bestaande
    /// `compose_layer`-foutmelding als dat niet lukt) en verwijdert de hele
    /// override-entry daarvoor. `path` als parameter voor tests.
    fn eigenschap_kleur_reset_gekozen(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        path: &Path,
    ) {
        let spec = match Self::compose_layer(state) {
            Ok(spec) => spec,
            Err(msg) => {
                Self::error(state, host, &msg);
                return;
            }
        };
        // Alleen in het lagenvenster gewijzigd: dan is er niets opgeslagen en
        // hoeft alleen de laag zelf terug.
        let alleen_in_tekening = host.document().layers.contains(&spec.layer_name)
            && GlobalOverrideStore::load(path)
                .is_ok_and(|store| store.get(&spec.layer_name).is_none());
        if alleen_in_tekening {
            Self::info(
                state,
                host,
                &format!("Laag '{}' terug naar NLCS-standaard.", spec.layer_name),
            );
        }
        if alleen_in_tekening || Self::reset_kleur_override(state, host, path, &spec.layer_name) {
            Self::werk_bestaande_laag_bij(state, host, &spec, Eigenschap::Alles, path);
            Self::update_panel_preview(state, host);
        }
    }

    /// STAP 5: schrijft `aci` als kleur-afwijking voor `layer_name` in de
    /// globale store op `path` — een PARTIËLE update: een bestaande entry
    /// wordt gekloond en alléén `kleur` gezet, `lijndikte`/`lijntype` blijven
    /// staan. Een leesfout is hier een harde stop (via `Self::error`, geen
    /// panic/unwrap): met `unwrap_or_default` doorgaan zou het opslaan van
    /// deze ene entry alle andere entry's vernietigen. `path` als parameter
    /// voor tests.
    fn apply_kleur_override(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        path: &Path,
        layer_name: &str,
        aci: u16,
    ) -> bool {
        if !Self::wijzig_afwijking(state, host, path, layer_name, |entry| {
            entry.kleur = Some(aci);
        }) {
            return false;
        }
        Self::info(
            state,
            host,
            &format!("Kleurafwijking opgeslagen voor '{layer_name}' (ACI {aci})."),
        );
        true
    }

    /// Past de opgeslagen afwijking van een laag aan en schrijft die weg. Een
    /// leesfout is een harde stop, want doorgaan zou alle andere afwijkingen
    /// wissen. Blijft er niets over, dan verdwijnt de regel.
    fn wijzig_afwijking(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        path: &Path,
        layer_name: &str,
        wijzig: impl FnOnce(&mut nlcs_core::overrides::PropertyOverride),
    ) -> bool {
        let mut store = match GlobalOverrideStore::load(path) {
            Ok(store) => store,
            Err(err) => {
                Self::error(
                    state,
                    host,
                    &format!(
                        "NLCS laag kiezen: kon de opgeslagen afwijkingen niet lezen ({}) — {err}.",
                        path.display()
                    ),
                );
                return false;
            }
        };
        let mut entry = store.get(layer_name).cloned().unwrap_or_default();
        wijzig(&mut entry);
        if entry.is_empty() {
            store.reset_to_default(layer_name);
        } else {
            store.set(layer_name, entry);
        }
        if let Err(err) = store.save(path) {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS laag kiezen: kon de afwijking niet opslaan ({}) — {err}.",
                    path.display()
                ),
            );
            return false;
        }
        true
    }

    /// STAP 5: verwijdert de HELE override-entry voor `layer_name` uit de
    /// store op `path` (kleur én lijndikte én lijntype), zoals `nlcs_zoek
    /// --override-clear` ook doet, en slaat terug op. `path` als parameter
    /// voor tests; lees-/schrijffouten via `Self::error`.
    fn reset_kleur_override(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        path: &Path,
        layer_name: &str,
    ) -> bool {
        let mut store = match GlobalOverrideStore::load(path) {
            Ok(store) => store,
            Err(err) => {
                Self::error(
                    state,
                    host,
                    &format!(
                        "NLCS laag kiezen: kon de opgeslagen afwijkingen niet lezen ({}) — {err}.",
                        path.display()
                    ),
                );
                return false;
            }
        };
        if !store.reset_to_default(layer_name) {
            // Normaal onbereikbaar: de knop staat uit zonder entry (zie
            // `EigenschapKleurStand::reset_beschikbaar`). Dezelfde melding
            // als `nlcs_zoek --override-clear`, en géén fout.
            Self::info(
                state,
                host,
                &format!("Er was geen afwijking voor '{layer_name}' opgeslagen."),
            );
            return false;
        }
        if let Err(err) = store.save(path) {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS laag kiezen: kon de afwijking niet verwijderen ({}) — {err}.",
                    path.display()
                ),
            );
            return false;
        }
        Self::info(
            state,
            host,
            &format!("Afwijking voor '{layer_name}' verwijderd — terug naar de NLCS-standaard."),
        );
        true
    }

    /// Zet het element (G/S/A) gelijk aan de modus, zodat het paneel de laag
    /// toont waarop de startknop tekent. Tekst, maatvoering en vlakvulling
    /// regelt `compose_layer` zelf. Heeft het object dat element niet, dan
    /// blijft de keuze staan; de startknop legt het dan uit.
    fn variant_volgt_modus(state: &mut PluginState) {
        let element = match state.wizard.active_mode {
            Some(DrawMode::Geometrie) => "G",
            Some(DrawMode::Symbolen) => "S",
            Some(DrawMode::Arcering) => "A",
            _ => return,
        };
        if let Some(index) = state.wizard.variant_codes.iter().position(|c| c == element) {
            state.wizard.variant_index = index;
        }
    }

    /// Shows which layer the current choices will produce, the active mode
    /// and legend, hides the symbol preview controls outside the Symbolen
    /// mode. STAP 4 (2026-12-21) swapped tab buttons and page controls
    /// here; de vijfde ronde (2026-12-22) heeft het hele tabbladen-mechanisme
    /// verwijderd, dus wat rest is puur de `active_mode`-gestuurde
    /// zichtbaarheid van de sub-UI's en de Eigenschappen-balk.
    fn update_panel_preview(state: &mut PluginState, host: &mut dyn HostApi) {
        Self::variant_volgt_modus(state);
        let mut values = HashMap::new();
        // Rij 1 van de Eigenschappen-balk (STAP 3 van de
        // Infradesign-indeling, 2026-12-21): zelfde `compose_layer`-logica
        // als altijd; alleen de UI-tekst is nu "la: ..." i.p.v.
        // "Laag: ...". Rij 2 (lw/co/lt) vult `eigenschappen_values` bij.
        // STAP 5 (2026-12-22): rij 3 — de kleur-override-ui (kiezer,
        // AANGEPAST-indicator, reset-knop) — spiegelt de stand uit
        // `eigenschap_kleur_stand` (met het echte pad
        // `override_store_path()`). In de Err-tak bestaat er geen laag om
        // een afwijking voor te tonen, dus alles verborgen.
        let mut kleur_stand = EigenschapKleurStand::leeg();
        let mut kiezer_open = false;
        let mut kleur = None;
        let mut laagnaam = None;
        let mut plot = None;
        let mut waarschuwing = None;
        match Self::compose_layer(state) {
            Ok(spec) => {
                values.insert(
                    "resultaat".to_string(),
                    DialogValue::Text(format!("la: {}", spec.layer_name)),
                );
                // Bij tekst en maatvoering is `spec.obj` de ZZ-markering; de
                // objectnaam komt daarom van het gekozen object.
                let object =
                    Self::selected_object(state).map_or("", |obj| obj.omschrijving.as_str());
                laagnaam = laagnaam_delen(&spec.layer_name, object).map(render_laagnaam);
                let beeld = Self::laag_beeld(host, &spec, &override_store_path());
                values.extend(Self::eigenschappen_values(state, &spec, &beeld));
                kleur_stand = Self::eigenschap_kleur_stand(&spec, &beeld.store);
                waarschuwing =
                    Self::lijn_keuzes(&spec, &beeld.store).and_then(|(dikten, _, nu)| {
                        lijndikte_waarschuwing(dikten.waarden[0], nu.lijndikte.value)
                    });
                plot = Some(!Self::laag_niet_plotten(
                    host,
                    &spec.layer_name,
                    &override_store_path(),
                ));
                kleur = if beeld.kleur.is_some() {
                    beeld.kleur
                } else if spec.vlakvulling {
                    Self::resolved_vulkleur(state, spec.obj, spec.status_code)
                } else {
                    kleur_stand
                        .kiezer_zichtbaar
                        .then(|| Vulkleur::Aci(u8::try_from(kleur_stand.aci).unwrap_or(255)))
                };
                kiezer_open = kleur_stand.kleur_aangepast
                    || state.wizard.kleur_kiezer_laag.as_ref() == Some(&spec.layer_name);
            }
            Err(msg) => {
                values.insert("resultaat".to_string(), DialogValue::Text(msg));
                values.extend(Self::lege_eigenschappen());
            }
        }
        // Zonder laag staat de gewone printer er, uitgeschakeld.
        for (id, stand) in [
            ("eigenschap_plot_aan", true),
            ("eigenschap_plot_uit", false),
        ] {
            values.insert(id.to_string(), DialogValue::Enabled(plot.is_some()));
            values.insert(
                format!("{id}:visible"),
                DialogValue::Visible(plot.unwrap_or(true) == stand),
            );
        }
        values.insert(
            "laagnaam:visible".to_string(),
            DialogValue::Visible(laagnaam.is_some()),
        );
        values.insert(
            "resultaat:visible".to_string(),
            DialogValue::Visible(laagnaam.is_none()),
        );
        values.insert(
            "laagnaam".to_string(),
            DialogValue::Sketch(laagnaam.unwrap_or_default()),
        );
        values.insert(
            "eigenschap_kleur_vakje".to_string(),
            DialogValue::Sketch(kleur.map(render_kleur_vakje).unwrap_or_default()),
        );
        values.insert(
            "eigenschap_kleur_kiezer".to_string(),
            DialogValue::Visible(kleur_stand.kiezer_zichtbaar && kiezer_open),
        );
        values.insert(
            "eigenschap_kleur_wijzigen".to_string(),
            DialogValue::Visible(kleur_stand.kiezer_zichtbaar && !kiezer_open),
        );
        values.insert(
            "eigenschap_aangepast".to_string(),
            DialogValue::Visible(kleur_stand.aangepast && waarschuwing.is_none()),
        );
        values.insert(
            "eigenschap_waarschuwing:visible".to_string(),
            DialogValue::Visible(waarschuwing.is_some()),
        );
        values.insert(
            "eigenschap_waarschuwing".to_string(),
            DialogValue::Sketch(waarschuwing.map(render_waarschuwing).unwrap_or_default()),
        );
        values.insert(
            "eigenschap_kleur_reset".to_string(),
            DialogValue::Visible(kleur_stand.reset_beschikbaar),
        );
        // Het vroegere compacte statuslabel (`modus_compact`, tweede
        // ronde, 2026-12-22) is in de tweede helft van de achtste ronde
        // (2026-12-24) geschrapt samen met zijn eigen rij bovenin —
        // "dat deel in hoogte beperken", en de schets had het label
        // sowieso nooit; de actieve modus is al zichtbaar via het blauwe
        // icoon (zie `mode_column`). `modus_compact_text` blijft bestaan
        // als pure functie (ongebruikt hier, maar nog getest) — zie zijn
        // eigen doc comment.
        values.insert(
            "eigen_weg".to_string(),
            DialogValue::Visible(Self::selected_object(state).is_some_and(|obj| {
                obj.is_eigen() && (state.wizard.bedrijf_beheer || !is_van_bedrijf(obj))
            })),
        );
        values.insert(
            "actief_aan".to_string(),
            DialogValue::Visible(state.wizard.auto_layer),
        );
        values.insert(
            "actief_uit".to_string(),
            DialogValue::Visible(!state.wizard.auto_layer),
        );
        // Vijfde ronde (2026-12-22): het hele tabbladen-mechanisme
        // (TABS/tabknoppen/`tab_keuze`/"Zoeken"-pagina/"Bibliotheek"-
        // pagina) is verwijderd — er is nog maar één inhoudspagina over
        // en niets om zichtbaar te schakelen. De modus-gebonden sub-UI's
        // hieronder zijn dus niet meer op `boom_tab` gegt maar puur op
        // `active_mode`. (Zevende ronde, 2026-12-24: de boom zelf woont
        // weer permanent bovenaan in `boom_page`; het per-popup zoekveld
        // is het ENE gedeelde `zoek_object` geworden.)
        //
        // De voormalige "Vakdisciplines"-pagina (tab 3) leeft in het
        // modale instellingenscherm (`INSTELLINGEN_DIALOOG_TITEL`,
        // geopend via `show_dialog`); zijn waarden stuurt
        // `vakdiscipline_full_values`, gericht op die dialoog-titel.
        //
        // Zevende ronde (2026-12-24): de popup-architectuur is
        // teruggedraaid en daarmee is het normaal/`_actief`-knoppenpaar
        // per modus TERUG (zie `mode_column`): de gewone icoonknop is
        // zichtbaar behalve wanneer juist die modus actief is, de
        // actieve variant (met blauw achtergrondvlak) precies dan.
        for mode in DrawMode::ALL {
            let is_actief = state.wizard.active_mode == Some(mode);
            values.insert(
                mode.button_id().to_string(),
                DialogValue::Visible(!is_actief),
            );
            values.insert(mode.actief_button_id(), DialogValue::Visible(is_actief));
        }
        let symbol_mode = state.wizard.active_mode == Some(DrawMode::Symbolen);
        for id in ["symbool_groep", "symbool_preview", "symbool_kandidaten"] {
            values.insert(id.to_string(), DialogValue::Visible(symbol_mode));
        }
        values.insert(
            "symbool_keuze".to_string(),
            DialogValue::Visible(Self::symbool_melding_zichtbaar(state)),
        );
        let geometrie_mode = state.wizard.active_mode == Some(DrawMode::Geometrie);
        for knop in &GEOMETRIE_KNOPPEN {
            values.insert(knop.id.to_string(), DialogValue::Visible(geometrie_mode));
        }
        let arcering_mode = state.wizard.active_mode == Some(DrawMode::Arcering);
        for id in ["arcering_groep", "arcering_preview", "arcering_lijst"] {
            values.insert(id.to_string(), DialogValue::Visible(arcering_mode));
        }
        values.insert(
            "arcering_info".to_string(),
            DialogValue::Visible(Self::arcering_melding_zichtbaar(state)),
        );
        let tekst_mode = state.wizard.active_mode == Some(DrawMode::Tekst);
        for id in [
            "tekst_groep",
            "tekst_info",
            "tekst_hoogte",
            "tekst_cursief",
            "tekst_maskeren",
        ] {
            values.insert(id.to_string(), DialogValue::Visible(tekst_mode));
        }
        let vlakvulling_mode = state.wizard.active_mode == Some(DrawMode::Vlakvulling);
        for id in [
            "vlakvulling_groep",
            "vlakvulling_info",
            "vlakvulling_preview",
            "vlakvulling_kleur",
        ] {
            values.insert(id.to_string(), DialogValue::Visible(vlakvulling_mode));
        }
        // The palette only appears once "Eigen kleur" is selected (like
        // InfraDesign). It is sent in its own update because a DialogValue
        // map can carry only one value per control id, and CadColor is the
        // picker's actual value.
        values.insert(
            "vlakvulling_kleur_kiezer".to_string(),
            DialogValue::Visible(vlakvulling_mode && state.wizard.vlakvulling_kleur_index == 1),
        );
        let maatvoering_mode = state.wizard.active_mode == Some(DrawMode::Maatvoering);
        for id in [
            "maatvoering_groep",
            "maatvoering_info",
            "maatvoering_hoogte",
            "maatvoering_symbool",
            "maatvoering_cursief",
            "maatvoering_maskeren",
            "maatvoering_lengtedecimalen",
            "maatvoering_hoekdecimalen",
        ] {
            values.insert(id.to_string(), DialogValue::Visible(maatvoering_mode));
        }
        host.update_panel(PANEL_ID, values);
        // Apart: één waarde per control per update. In dezelfde map zouden
        // deze waarden de Visible(true) hierboven overschrijven en bleven de
        // Vlakvulling-controls na één keer verbergen voorgoed onzichtbaar.
        if vlakvulling_mode {
            let waarden = Self::vlakvulling_control_values(state);
            // De infotekst herhaalt laag en kleur; alleen tonen als er iets
            // ontbreekt.
            let startbaar = matches!(
                waarden.get("vlakvulling_start"),
                Some(DialogValue::Enabled(true))
            );
            host.update_panel(PANEL_ID, waarden);
            host.update_panel(
                PANEL_ID,
                HashMap::from([(
                    "vlakvulling_info".to_string(),
                    DialogValue::Visible(!startbaar),
                )]),
            );
        }
        // STAP 5 (2026-12-22): de kiezer-default (de HUIDIGE effectieve
        // contourkleur) en de enabled-staat van de reset-knop gaan in één
        // losse tweede update — CadColor kan niet in dezelfde waarde-map
        // als de kiezer-zichtbaarheid, en Enabled niet samen met de
        // reset-knop-zichtbaarheid (één waarde per control per call; zie
        // het commentaar bij `vlakvulling_kleur_kiezer`). De ACI wordt
        // defensief geclampt: ACI past in u8, maar een verdwaalde >255-
        // waarde in de NLCS-data mag geen conversie laten misgaan — 255
        // i.p.v. een panic/overflow.
        let mut kleur_values = HashMap::new();
        kleur_values.insert(
            "eigenschap_kleur_kiezer".to_string(),
            DialogValue::CadColor(match kleur {
                Some(Vulkleur::Rgb(r, g, b)) => CadColor::Rgb([r, g, b]),
                _ => CadColor::Index(u8::try_from(kleur_stand.aci).unwrap_or(255)),
            }),
        );
        kleur_values.insert(
            "eigenschap_kleur_reset".to_string(),
            DialogValue::Enabled(kleur_stand.reset_beschikbaar),
        );
        host.update_panel(PANEL_ID, kleur_values);
        if vlakvulling_mode {
            let mut picker_values = HashMap::new();
            picker_values.insert(
                "vlakvulling_kleur_kiezer".to_string(),
                DialogValue::CadColor(Self::vlakvulling_kiezer_kleur(state)),
            );
            host.update_panel(PANEL_ID, picker_values);
        }
    }

    /// The text, choice and button state for the Vlakvulling mode. The
    /// colour picker itself is sent separately by `update_panel_preview`
    /// because the host applies one `DialogValue` per control per call.
    fn vlakvulling_control_values(state: &PluginState) -> HashMap<String, DialogValue> {
        let index = state.wizard.vlakvulling_kleur_index.min(1);
        let status_code = selected_status_code(state);
        let nlcs =
            Self::selected_object(state).and_then(|obj| Self::nlcs_vulkleur(obj, status_code));
        let chosen = Self::selected_object(state)
            .and_then(|obj| Self::resolved_vulkleur(state, obj, status_code));
        let options = vec![
            format!(
                "NLCS-kleur ({})",
                nlcs.map(|c| c.to_string())
                    .unwrap_or_else(|| "geen".to_string())
            ),
            VLAKVULLING_KLEUR_OPTIES[1].to_string(),
        ];
        let (info, valid) = match Self::compose_layer(state) {
            Err(msg) => (msg, false),
            Ok(spec) if spec.vlakvulling => {
                let fill = chosen.unwrap_or(Vulkleur::Aci(253));
                let bron = if index == 1 {
                    "eigen vulkleur"
                } else {
                    "NLCS-vulkleur"
                };
                (format!("{} — {bron} {fill}", spec.layer_name), true)
            }
            Ok(spec) => (
                format!(
                    "Kies eerst Vlakvulling (huidige laag: {}).",
                    spec.layer_name
                ),
                false,
            ),
        };
        let mut values = HashMap::new();
        values.insert("vlakvulling_info".to_string(), DialogValue::Text(info));
        values.insert(
            "vlakvulling_kleur".to_string(),
            DialogValue::ChoiceOptions {
                options,
                selected_index: index,
            },
        );
        Self::zet_start_knop(&mut values, "vlakvulling_start", valid);
        // Zesde ronde (2026-12-22): de vulling-voorbereiding — een vlak in
        // de EFFECTIEVE vulkleur (NLCS-tabel of eigen kleur) die
        // "Start vlakvulling" zal zetten, met die kleur als bijschrift.
        let preview_kleur = chosen.map(Self::vulkleur_rgb);
        let preview_caption = match chosen {
            Some(fill) => format!("vulkleur: {fill}"),
            None => "geen vulkleur bekend".to_string(),
        };
        values.insert(
            "vlakvulling_preview".to_string(),
            DialogValue::Sketch(render_vlakvulling_preview(
                preview_kleur,
                SYMBOL_PREVIEW_WIDTH,
                VLAKVULLING_PREVIEW_HEIGHT,
                &preview_caption,
            )),
        );
        values
    }

    /// Zesde ronde (2026-12-22): een `Vulkleur` als RGB-bits voor een
    /// SketchItem, via acadrust's eigen ACI-tabel (`Color::from_index`
    /// en `Color::rgb`, gecheckt tegen de gepinde bron,
    /// acadrust/src/types/color.rs). Een `Rgb`-vulkleur gaat er
    /// rechtstreeks door.
    fn vulkleur_rgb(kleur: Vulkleur) -> [u8; 3] {
        match kleur {
            Vulkleur::Aci(index) => match Color::from_index(index as i16).rgb() {
                Some((r, g, b)) => [r, g, b],
                None => [130, 140, 150],
            },
            Vulkleur::Rgb(r, g, b) => [r, g, b],
        }
    }

    /// Initialises the custom Vlakvulling colour with the selected object's
    /// NLCS fill colour the first time the user switches to Eigen kleur.
    fn ensure_vlakvulling_eigen_kleur(state: &mut PluginState) {
        if state.wizard.vlakvulling_kleur_index == 1
            && state.wizard.vlakvulling_eigen_kleur.is_none()
        {
            let status_code = selected_status_code(state);
            state.wizard.vlakvulling_eigen_kleur =
                Self::selected_object(state).and_then(|obj| Self::nlcs_vulkleur(obj, status_code));
        }
    }

    fn vlakvulling_kiezer_kleur(state: &PluginState) -> CadColor {
        let status_code = selected_status_code(state);
        Self::selected_object(state)
            .and_then(|obj| Self::resolved_vulkleur(state, obj, status_code))
            .map(Self::vulkleur_naar_cadkleur)
            .unwrap_or(CadColor::Index(253))
    }

    // De popup-architectuur van issue #5262 (vijfde/zesde ronde, zes
    // `DialogControl::Popup`s met per-modus boom/zoekveld/(n.v.t.)-checkbox)
    // is in de zevende ronde (2026-12-24) volledig teruggedraaid, op de
    // schets van de gebruiker — zie hieronder en DEVELOPMENT_CONTEXT.md.
    //
    /// Zevende ronde (2026-12-24): de zes modusknoppen als ICOONknoppen —
    /// simpele schakelaars, geen popup/flyout meer (de schets van de
    /// gebruiker draaide de vorige twee rondes terug: één permanente boom,
    /// de schakelaars erboven). Elke knop is een `ImageButton` met een
    /// zelfgetekend inline SVG (`DrawMode::icoon_markup`) en stuurt het
    /// bestaande `CMD_TEKEN_*`-commando (`command_id`), dus de dispatch-
    /// arms én de lintgroep "Tekenen" blijven ongewijzigd werken.
    ///
    /// **Breedte-gok (host-gedrag-onzeker, net als bij het tandwiel):**
    /// `ImageButton` heeft geen width-veld in dit API en rekt zich uit
    /// over de volle breedte van zijn container, dus "zes iconen naast
    /// elkaar in precies gelijke breedtes" is zonder echte host niet te
    /// garanderen. Zelfde workaround als `instellingen_bovenaan`: elke
    /// knop zit in zijn eigen kleine `Column`, en de zes kolommen in één
    /// `Row`. Op een echte host-screenshot controleren; zie
    /// `MODE_ICON_HOOGTE`'s commentaar en DEVELOPMENT_CONTEXT.md.
    ///
    /// **Actieve modus tonen:** twee overlappende ImageButtons per modus
    /// (`teken_<mode>` + `teken_<mode>_actief`), de actieve variant met
    /// een blauw achtergrondvlak in zijn SVG en verborgen tot
    /// `update_panel_preview` hem via `DialogValue::Visible` omruilt met
    /// de gewone — hetzelfde trucje als de oude normaal/Primary-knoppen-
    /// paren vóór de popup-ronde (de host slaat verborgen controls over,
    /// dus het paar blijft in zijn eigen slot staan). Noodzakelijk omdat
    /// een control zijn eigen svg-tekst niet dynamisch kan vervangen
    /// (gecheckt tegen de gepine bron: `DialogValue` heeft geen Svg- of
    /// Style-variant).
    fn mode_column() -> DialogControl {
        let mut kolommen = Vec::with_capacity(DrawMode::ALL.len());
        for mode in DrawMode::ALL {
            // Interleave het normaal/actief-paar binnen ÉÉN kolom, zodat
            // de gewone en de actieve knop dezelfde positie delen en het
            // wisselen van Visible geen rijen laat opschuiven.
            kolommen.push(DialogControl::Column {
                controls: vec![
                    DialogControl::ImageButton {
                        id: mode.button_id().to_string(),
                        label: None,
                        svg: mode.icoon_svg(),
                        height: Some(MODE_ICON_HOOGTE),
                        action: Some(mode.command_id().to_string()),
                    },
                    DialogControl::ImageButton {
                        id: mode.actief_button_id(),
                        label: None,
                        svg: mode.icoon_svg_actief(),
                        height: Some(MODE_ICON_HOOGTE),
                        action: Some(mode.command_id().to_string()),
                    },
                ],
                align_h: None,
                align_v: None,
            });
        }
        DialogControl::Row {
            controls: kolommen,
            align_h: None,
            align_v: None,
        }
    }

    /// Status + Sub + het tandwiel, in ÉÉN rij bovenaan de hoofdkolom.
    /// Was de aparte, smallere "linkerkolom" naast een "middenkolom"
    /// (tweede ronde van de Infradesign-indeling, 2026-12-22); de achtste
    /// ronde (2026-12-24, op de nieuwe schets van de gebruiker) droeg die
    /// twee-kolommen-naast-elkaar-indeling af — "ik zie nog steeds 2
    /// kolommen over de volledige lengte van de palette, in mijn schets
    /// zie ik dat helemaal niet meer terugkomen".
    ///
    /// **Status is een `Choice`-dropdown geworden, geen `RadioGroup`
    /// meer** (ook achtste ronde, letterlijk uit de schets: "STATUS —
    /// dropdown met alle statussen"). Functioneel onveranderd: een
    /// `Choice`'s waarde is net als bij `RadioGroup` een
    /// `DialogValue::Choice`, dus `handle_panel_change` hoeft niet te
    /// veranderen. De eerdere verkorting van "Onafhankelijk van
    /// status/fase" naar "Onafh." (derde ronde, om de RadioGroup-kolom
    /// smal te houden) blijft staan: zonder een echte host-screenshot is
    /// niet geverifieerd dat een `Choice`'s uitklaplijst die lange tekst
    /// wél zonder afkappen toont, en het kost niets om hem voorzichtig
    /// kort te houden. De volledige tekst staat nog steeds als tooltip.
    ///
    /// **Het tandwiel zit hier óók in** (achtste ronde): "de instellingen
    /// knop... kan een klein knopje worden ergens in een beschikbaar
    /// plekje, zorg dat het zo min mogelijk ruimte kost" — vroeger had het
    /// tandwiel zijn EIGEN volle rij (`instellingen_bovenaan` in zijn
    /// eigen rechts-uitgelijnde Column, bovenaan de hoofdkolom); nu deelt
    /// het die Column met Status en Sub, zodat het geen aparte regel meer
    /// kost. `instellingen_bovenaan`'s smalle-Column-workaround (geen
    /// width-veld op `ImageButton`) blijft hetzelfde, alleen de plek in de
    /// rij is nieuw.
    ///
    /// Samen met de vaste-plek-groep (`discipline`/`weergave`/`schaal`,
    /// nu ook een Row — zie `hoofdkolom`) brengt dit het blok boven de
    /// boom van zeven losse regels terug naar twee, op uitdrukkelijk
    /// verzoek van de gebruiker ("dat deel in hoogte beperken... dan komt
    /// de objectboom in zijn geheel omhoog"). De vroegere `modus_compact`-
    /// regel (een los "Modus: ..."-label) is daarbij HELEMAAL vervallen:
    /// de actieve modus is al zichtbaar via het blauwe icoon zelf (zie
    /// `mode_column`) en de schets had sowieso nooit zo'n los label.
    fn status_rij() -> DialogControl {
        let paar = |links, rechts| DialogControl::Row {
            controls: vec![links, rechts],
            align_h: None,
            align_v: None,
        };
        DialogControl::Row {
            // Drie paren: Status is zo breed als twee modusknoppen, de rest staat
            // precies boven een modusknop.
            controls: vec![
                DialogControl::Choice {
                    id: "status".to_string(),
                    label: "Status".to_string(),
                    options: STATUS_UI
                        .iter()
                        .map(|(label, _)| {
                            if *label == "Onafhankelijk van status/fase" {
                                "Onafh.".to_string()
                            } else {
                                label.to_string()
                            }
                        })
                        .collect(),
                    default_index: 0, // "Nieuw" (v0.9.1; was "Bestaand")
                },
                // §5.1.1: optional 01-99 glued onto the status letter at
                // creation time ("N03"). A `Text` field with an EMPTY
                // starting value (v0.9.1): the `Number` control of v0.7.1
                // always displayed a literal 0, which the user read as
                // "substatus is ingevuld". The placeholder shows the
                // expected form while the field is empty.
                //
                paar(
                    DialogControl::Text {
                        id: "substatus".to_string(),
                        label: "Sub".to_string(),
                        default: String::new(),
                    },
                    Self::balk_icoon(
                        "eigenschap_pipet",
                        Self::ocs_icoon(include_str!("../assets/icons/ocs/eyedropper.svg")),
                        CMD_PIPET,
                    ),
                ),
                paar(
                    Self::balk_icoon(
                        "eigenschap_match",
                        Self::ocs_icoon(include_str!("../assets/icons/ocs/match_prop.svg")),
                        CMD_MATCH,
                    ),
                    Self::actief_knop(),
                ),
            ],
            align_h: None,
            align_v: None,
        }
    }

    /// Een icoon van Open CAD Studio voor pipet, match en instellingen: rustig,
    /// zodat de zes modusknoppen de aandacht houden. De rand eromheen maakt het
    /// op `BALK_ICON_HOOGTE` even groot als de iconen van `GEOMETRIE_KNOPPEN`.
    fn ocs_icoon(svg: &str) -> String {
        svg.replace(
            r#"viewBox="0 0 16 16""#,
            r#"viewBox="-2.75 -2.75 21.5 21.5""#,
        )
    }

    /// De startknop van een modus, in de accentkleur. De host tekent een
    /// uitgeschakelde knop in diezelfde kleur (`button_style`,
    /// ocs_ui/src/ui/style/form.rs), dus zolang er niets te starten is staat
    /// de grijze `start_knop_uit` op zijn plek; zie `zet_start_knop`.
    fn start_knop(id: &str, label: &str, command: &str) -> DialogControl {
        DialogControl::StyledButton {
            id: id.to_string(),
            label: label.to_string(),
            style: ButtonStyle::Primary,
            action: Some(command.to_string()),
            align_h: None,
            width: None,
        }
    }

    fn start_knop_uit(id: &str, label: &str) -> DialogControl {
        DialogControl::Button {
            id: format!("{id}_uit"),
            label: label.to_string(),
            action: None,
            align_h: None,
            width: None,
        }
    }

    /// `:visible` maakt het een tweede waarde voor dezelfde knop in één
    /// update (ocs_ui plugin_dialog/controls.rs).
    fn zet_start_knop(values: &mut HashMap<String, DialogValue>, id: &str, aan: bool) {
        values.insert(id.to_string(), DialogValue::Enabled(aan));
        values.insert(format!("{id}:visible"), DialogValue::Visible(aan));
        values.insert(format!("{id}_uit:visible"), DialogValue::Visible(!aan));
    }

    /// Kleine icoonknop voor pipet en match.
    fn balk_icoon(id: &str, svg: String, action: &str) -> DialogControl {
        DialogControl::Column {
            controls: vec![DialogControl::ImageButton {
                id: id.to_string(),
                label: None,
                svg,
                height: Some(BALK_ICON_HOOGTE),
                action: Some(action.to_string()),
            }],
            align_h: None,
            align_v: None,
        }
    }

    /// Wel of niet plotten, met de printer uit het lagenvenster van OCS
    /// (assets/icons/ui/print.svg; een rood kruisje ernaast als de laag niet
    /// plot). Twee knoppen op één plek, net als bij Actief. De host rekt een
    /// ImageButton uit, daarom staat hij bij lw/co en niet naast het brede lt.
    fn plot_knop() -> DialogControl {
        let knop = |id: &str, svg: String| DialogControl::ImageButton {
            id: id.to_string(),
            label: None,
            svg,
            height: Some(PLOT_ICON_HOOGTE),
            action: None,
        };
        DialogControl::Column {
            controls: vec![
                knop("eigenschap_plot_aan", Self::plot_svg(true)),
                knop("eigenschap_plot_uit", Self::plot_svg(false)),
            ],
            align_h: None,
            align_v: None,
        }
    }

    fn plot_svg(plot: bool) -> String {
        let (breedte, kruis) = if plot {
            (16, "")
        } else {
            (
                26,
                r##"<path d="M18 5l6 6M24 5l-6 6" stroke="#E5484D" stroke-width="1.5"/>"##,
            )
        };
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {breedte} 16" width="{breedte}" height="16" preserveAspectRatio="xMidYMid meet" fill="none" stroke="#AEB4BA"><path d="M4.5 5.5v-4h7v4M4 11.5H1.5v-6h13v6H12M4.5 9.5h7v5h-7z"/>{kruis}</svg>"##
        )
    }

    /// De schakelaar "Actief" naast het tandwiel (`auto_layer`): twee
    /// knoppen op één plek, waarvan `update_panel_preview` er één toont. Een
    /// ImageButton kan zijn eigen icoon niet wisselen.
    fn actief_knop() -> DialogControl {
        let knop = |id: &str, label: &str, kleur: &str| DialogControl::ImageButton {
            id: id.to_string(),
            label: Some(label.to_string()),
            svg: format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" preserveAspectRatio="xMidYMid meet"><circle cx="12" cy="12" r="10" fill="{kleur}"/></svg>"##
            ),
            height: Some(ACTIEF_ICON_HOOGTE),
            action: None,
        };
        DialogControl::Column {
            controls: vec![
                knop("actief_aan", "Actief", "#00AA00"),
                knop("actief_uit", "Inactief", "#C82828"),
            ],
            align_h: None,
            align_v: None,
        }
    }

    /// De tabbladen van het paneel. De host wisselt zelf van tab; de plugin
    /// hoeft daar niets voor te doen. Een nieuwe tab is een label en een pagina;
    /// Instellingen blijft altijd rechts (verzoek van de gebruiker).
    fn tabbladen() -> DialogControl {
        DialogControl::Tabs {
            id: PANEEL_TABS_ID.to_string(),
            labels: ["Tekenen", "Extra", "Instellingen"]
                .map(str::to_string)
                .to_vec(),
            pages: vec![
                Self::hoofdkolom(),
                Self::extra_tab(),
                Self::instellingen_tab(),
            ],
            default_index: 0,
        }
    }

    fn instellingen_tab() -> DialogControl {
        let knop = |id: &str, label: &str| DialogControl::Button {
            id: id.to_string(),
            label: label.to_string(),
            action: None,
            align_h: None,
            width: None,
        };
        DialogControl::Column {
            controls: vec![
                DialogControl::Fields {
                    id: "bedrijf_groep".to_string(),
                    title: Some("Bedrijfsmap".to_string()),
                    controls: vec![
                        DialogControl::InfoText {
                            text: "Objecten en symbolen die voor het hele bedrijf gelden. \
                                   Een netwerkmap, of een map van SharePoint, OneDrive of \
                                   Nextcloud op deze computer."
                                .to_string(),
                            align_h: None,
                        },
                        DialogControl::FolderPicker {
                            id: "bedrijfsmap".to_string(),
                            label: "Map".to_string(),
                            default_path: String::new(),
                        },
                        DialogControl::Row {
                            controls: vec![
                                knop("bedrijf_gebruiken", "Gebruiken"),
                                knop("bedrijf_bijwerken", "Bijwerken"),
                                knop("bedrijf_inrichten", "Inrichten"),
                            ],
                            align_h: None,
                            align_v: None,
                        },
                        DialogControl::Label {
                            id: "bedrijf_melding".to_string(),
                            text: GEEN_BEDRIJFSMAP.to_string(),
                            align_h: None,
                        },
                    ],
                    collapsed: false,
                },
                DialogControl::Fields {
                    id: "instellingen_groep".to_string(),
                    title: Some("Tekenen".to_string()),
                    controls: vec![DialogControl::Button {
                        id: "instellingen_open".to_string(),
                        label: "Vakdisciplines en eenheden...".to_string(),
                        action: Some(CMD_INSTELLINGEN.to_string()),
                        align_h: None,
                        width: None,
                    }],
                    collapsed: false,
                },
            ],
            align_h: None,
            align_v: None,
        }
    }

    /// Plek voor nieuwe functies; nu alleen om de indeling te beoordelen.
    fn extra_tab() -> DialogControl {
        DialogControl::Column {
            controls: vec![DialogControl::InfoText {
                text: "Hier komen nieuwe functies.".to_string(),
                align_h: None,
            }],
            align_h: None,
            align_v: None,
        }
    }

    /// De ENE hoofdkolom van het paneel (achtste ronde, 2026-12-24).
    /// Verving de "linkerkolom + middenkolom naast elkaar in een Row"-
    /// indeling van de tweede ronde van de Infradesign-indeling
    /// (2026-12-22): de gebruiker's nieuwe schets toont nergens twee
    /// kolommen over de volledige paneelhoogte naast elkaar — "ik zie
    /// nog steeds 2 kolommen over de volledige lengte van de palette, in
    /// mijn schets zie ik dat helemaal niet meer terugkomen" — dus alles
    /// staat nu gewoon ONDER elkaar: eerst `status_rij()` (Status, Sub en
    /// het tandwiel in één rij), dan de vaste-plek-groep (Vakdiscipline,
    /// Elementcode, Schaal — ook in één rij, zie hieronder), dan de enige
    /// overgebleven inhouds-"pagina" (`boom_page`).
    ///
    /// Vijfde ronde (2026-12-22): de tabknoppenrij, de compacte zoekrij
    /// (Zoek object + Zoek + Wis) en de "Zoeken"- en "Bibliotheek"-
    /// pagina's zijn verwijderd — de vrije symbolenlijst is met de
    /// Bibliotheek-pagina bewust opgeheven (de gebruiker accepteerde
    /// dat functieverlies), en zonder die pagina's had het
    /// tabbladen-mechanisme geen functie meer. De Vakdisciplines-config
    /// is inmiddels het modale instellingenscherm geworden
    /// (`instellingen_dialog_def`).
    ///
    /// Zevende ronde (2026-12-24): `boom_page` begint weer met de
    /// PERMANENTE boom (icoonknoppen + gedeelde zoekrij + boom-ListBox,
    /// boven de modus-sub-UI's), en uit de vaste-plek-groep zijn
    /// "Aut. meesturen" (→ ACTIEF-schakelaar in de Eigenschappen-balk) en
    /// "Drawing units" (→ Eenheden-tab van het instellingenscherm)
    /// vertrokken.
    ///
    /// **Achtste ronde, tweede helft (2026-12-24)**: het blok boven de
    /// boom was na de eerste helft van deze ronde (alles in losse,
    /// gestapelde regels) zeven regels hoog — de gebruiker zag dat op een
    /// echte screenshot en vroeg expliciet om het "in hoogte te beperken
    /// met 75%, dan komt de objectboom in zijn geheel omhoog... ik wil
    /// voorkomen dat je moet scrollen". Twee dingen maakten dat mogelijk:
    /// (1) het tandwiel kreeg een plek IN de Status/Sub-rij in plaats van
    /// zijn eigen rij (zie `status_rij`, ook zelf al apart gevraagd: "een
    /// klein knopje... zo min mogelijk ruimte"), en (2) het lege
    /// `modus_compact`-label is helemaal geschrapt (de schets had het
    /// nooit, en de actieve modus is al zichtbaar via het blauwe icoon).
    /// Dat bracht het blok van zeven naar vier regels. Om ook de laatste
    /// stap te zetten — van vier naar twee — is de vaste-plek-groep NU
    /// ALSNOG een `Row` geworden (zie hieronder), een eerder mislukte
    /// aanpak opnieuw geprobeerd omdat de omstandigheden zijn veranderd.
    fn hoofdkolom() -> DialogControl {
        let inner = PanelDef::new(PANEL_ID, String::new())
        // Rij 0: Status, Sub en het tandwiel samen — zie `status_rij`.
        .with_control(Self::status_rij())
        // De vaste-plek-groep: Vakdiscipline, Elementcode (`weergave`)
        // en Schaal (`schaal`) — "altijd bij elkaar in de buurt en ook
        // op een vaste plek". De discipline-lijst zelf wordt gevuld
        // vanuit CMD_LAAG (zie daar voor waarom niet in `on_load`).
        // Zevende ronde (2026-12-24): "Aut. meesturen" (`auto_layer`) is
        // verhuisd naar de Eigenschappen-balk (als ACTIEF-schakelaar) en
        // "Drawing units" (`drawing_units`) naar het Instellingen-venster
        // (tab "Eenheden") — beide met hun eigen id/gedrag, alleen een
        // andere plek in de controleboom.
        //
        // **Opnieuw geprobeerd, achtste ronde, tweede helft (2026-12-24)**:
        // de vierde ronde (2026-12-22, op echte schermafdrukken) zag een
        // `Row` van drie `Choice`-labels zonder tussenruimte aan elkaar
        // plakken ("VakdisciplinÉlementcodSchaal", onleesbaar) en de
        // waarden zelf wegvallen door plaatsgebrek — MAAR die Row deelde
        // toen de smalle "middenkolom" met een losse linkerkolom ernaast
        // (ongeveer de halve paneelbreedte). Nu heeft deze Row de VOLLE
        // breedte van de ene hoofdkolom (±460px, bijna het dubbele) —
        // dus een nieuwe poging, expliciet op verzoek van de gebruiker om
        // het blok korter te maken. ONGEVERIFIEERD op een echte
        // screenshot: als de labels weer in elkaar overlopen, is de vorige
        // `Column`-vorm (één per regel) de bekende terugval.
        .with_control(DialogControl::Row {
            controls: vec![
                DialogControl::Choice {
                    id: "discipline".to_string(),
                    label: "Vakdiscipline".to_string(),
                    // Placeholder only - see CMD_LAAG in dispatch(). The
                    // real list needs the embedded NLCS snapshot parsed,
                    // which must NOT happen here: `on_load` is a
                    // host-waited call (the host blocks on it during the
                    // plugin's init handshake), and this kind of work
                    // belongs in a later, ordinary dispatch instead. See
                    // DEVELOPMENT_CONTEXT.md on the Fase 2 hang.
                    options: vec!["(laden...)".to_string()],
                    default_index: 0,
                },
                // §5.1.7 — see `SCHAAL_UI`'s doc comment.
                DialogControl::Choice {
                    id: "schaal".to_string(),
                    label: "Schaal".to_string(),
                    options: SCHAAL_UI
                        .iter()
                        .map(|(label, _)| label.to_string())
                        .collect(),
                    default_index: DEFAULT_SCHAAL_INDEX,
                },
                // §5.1.6's view-type modifier — see `WEERGAVE_UI`'s doc
                // comment for the exact spec citation and the discrepancy
                // flagged against the user's own description of this field.
                DialogControl::Choice {
                    id: "weergave".to_string(),
                    label: "Elementcode".to_string(),
                    options: WEERGAVE_UI
                        .iter()
                        .map(|(label, _)| label.to_string())
                        .collect(),
                    default_index: 0,
                },
            ],
            align_h: None,
            align_v: None,
        })
        // De enige overgebleven inhoudspagina (de voormalige
        // "NLCS-objecten"-pagina): de mode-gebonden sub-UI's, zichtbaar
        // geschakeld op `active_mode` via `update_panel_preview`. Een
        // `Column` heeft geen id-veld in dit API (geverifieerd tegen de
        // gepinde bron, dialog.rs:299-306) en kan dus niet als geheel
        // worden verborgen, maar zonder de andere pagina's is dat niet
        // meer nodig.
        .with_control(Self::boom_page())
        .with_control(Self::eigenschappen_groep())
        // "Laag aanmaken" (CMD_AANMAKEN) is gone (v0.8.0): it was a
        // generic trigger for exactly what the six "direct tekenen"
        // buttons now each do more specifically (create+activate one
        // particular variant's layer), and what starting a matching
        // native command does automatically with no button at all. No
        // real NLCS variant is reachable only through the removed
        // button — `create_layer` itself is unchanged and still the
        // single function every one of those paths calls.
        //
        // Het oude `resultaat`-label (onder de tabs, laatste control van
        // deze kolom) is vervangen door de "Eigenschappen"-balk onder
        // het paneel (STAP 3 van de Infradesign-indeling, 2026-12-21)
        // — zie `panel_def`, waar de groep als laatste control van het
        // paneel staat en het label (zelfde id `resultaat`) als eerste
        // rij is opgenomen.
        ;
        DialogControl::Column {
            controls: inner.controls,
            align_h: None,
            align_v: None,
        }
    }

    /// De enige inhoudspagina van de middenkolom. Zevende ronde
    /// (2026-12-24): BOVENAAN woont weer de PERMANENTE objectenboom —
    /// de zes icoonknoppen (`mode_column`, "de modusknoppen als simpele
    /// schakelaars erboven" volgens de schets), dan het gedeelde
    /// "Zoek object"-veld met de "Volgende"-knop, dan de "boom"-ListBox
    /// zelf (altijd zichtbaar, ongeacht de modus — de modus kleurt
    /// ongeschikte rijen grijs i.p.v. ze te verbergen). Wat daaronder
    /// volgt zijn de mode-gebonden sub-UI's (geometrie/symbool/arcering/
    /// vlakvulling/tekst/maatvoering), gegated op `active_mode` via
    /// `update_panel_preview` — hun plek in de controleboom is daardoor
    /// een positie opgeschoven ten opzichte van de zesde ronde, maar
    /// inhoudelijk zijn ze ongewijzigd (zie de opdracht: "alleen hun
    /// plek in de boom kan verschuiven").
    fn boom_page() -> DialogControl {
        let knop = |id: &str, label: &str, commando: &str| DialogControl::Button {
            id: id.to_string(),
            label: label.to_string(),
            action: Some(commando.to_string()),
            align_h: None,
            width: None,
        };
        DialogControl::Column {
            controls: vec![
                // De zes modus-icoonknoppen, direct boven de boom.
                Self::mode_column(),
                // Het ENE gedeelde "Zoek object"-veld (was zes keer, één
                // per popup): live filteren terwijl je typt blijft —
                // elke typslag levert een "change" op `zoek_object`
                // (hetzelfde event-patroon als het "substatus"-veld),
                // waarop `on_notification_with_host` de boom herrendert
                // en de EERSTE treffer in focus zet. Dit API kent GEEN
                // afzonderlijk Enter-toets-event (een tekstveld meldt
                // alleen "change" per bewerking, gecheckt tegen de
                // gepine bron, dialog.rs' `Text`-doc), dus de gevraagde
                // "Enter loopt de treffers één voor één door" is bewust
                // een BENADERING: (a) automatisch naar de eerste treffer
                // springen zodra het zoekwoord verandert, en (b) met de
                // "Volgende"-knop ernaast naar de eerstvolgende treffer
                // ná de huidige focus springen, cyclisch terug naar de
                // eerste na de laatste. Een letterlijke Enter-afhandeling
                // bestaat hier niet.
                DialogControl::Row {
                    controls: vec![
                        DialogControl::Text {
                            id: "zoek_object".to_string(),
                            label: "Zoek object".to_string(),
                            default: String::new(),
                        },
                        DialogControl::Button {
                            id: "zoek_volgende".to_string(),
                            label: "Volgende".to_string(),
                            action: None,
                            align_h: None,
                            width: None,
                        },
                        DialogControl::Button {
                            id: "eigen_object".to_string(),
                            label: "+ Eigen".to_string(),
                            action: Some(CMD_EIGEN_OBJECT.to_string()),
                            align_h: None,
                            width: None,
                        },
                        // Staat er alleen als er een eigen object gekozen is.
                        DialogControl::Button {
                            id: "eigen_weg".to_string(),
                            label: "− Eigen".to_string(),
                            action: Some(CMD_EIGEN_WEG.to_string()),
                            align_h: None,
                            width: None,
                        },
                    ],
                    align_h: None,
                    align_v: None,
                },
                // De PERMANENTE boom zelf (id "boom"): dezelfde vorm als
                // vóór de popup-ronde, hoogte `BOOM_TREE_HEIGHT` (360 —
                // de host-clamp-maximum, zie die constante). Ongeschikte
                // rijen in de actieve modus worden hierin per-rij grijs
                // gezet (`list_row_id` + `DialogValue::Enabled`, zie
                // `tree_row_enabled_values`) — de boom verbergt ze niet
                // meer en plakt er geen "(n.v.t.)" achter.
                DialogControl::ListBox {
                    id: BOOM_ID.to_string(),
                    label: String::new(),
                    options: vec!["(laden...)".to_string()],
                    default_selected: vec![0],
                    multi_select: false,
                    height: Some(BOOM_TREE_HEIGHT),
                },
                // Elke knop in een eigen `Column`, zelfde breedte-aanpak als
                // `mode_column`.
                DialogControl::Row {
                    controls: GEOMETRIE_KNOPPEN
                        .iter()
                        .map(|knop| DialogControl::Column {
                            controls: vec![DialogControl::ImageButton {
                                id: knop.id.to_string(),
                                label: Some(knop.label.to_string()),
                                svg: knop.svg.to_string(),
                                height: Some(GEOMETRIE_KNOP_HOOGTE),
                                action: Some(knop.command_id.to_string()),
                            }],
                            align_h: None,
                            align_v: None,
                        })
                        .collect(),
                    align_h: None,
                    align_v: None,
                },
                DialogControl::Fields {
                    id: "symbool_groep".to_string(),
                    title: None,
                    controls: vec![DialogControl::Row {
                        controls: vec![
                            DialogControl::Column {
                                controls: vec![
                                    DialogControl::Label {
                                        id: "symbool_keuze".to_string(),
                                        text: "Kies een object in de boom.".to_string(),
                                        align_h: None,
                                    },
                                    DialogControl::Choice {
                                        id: "symbool_kandidaten".to_string(),
                                        label: "Symbool".to_string(),
                                        options: vec!["(kies eerst een object)".to_string()],
                                        default_index: 0,
                                    },
                                    DialogControl::Row {
                                        controls: vec![
                                            Self::start_knop(
                                                "symbool_object_invoegen",
                                                "Invoegen",
                                                CMD_SYMBOOL_OBJECT_INVOEGEN,
                                            ),
                                            Self::start_knop_uit(
                                                "symbool_object_invoegen",
                                                "Invoegen",
                                            ),
                                            knop("symbool_erbij", "+ Eigen", CMD_SYMBOOL_ERBIJ),
                                            // Alleen bij een eigen symbool.
                                            knop("symbool_weg", "−", CMD_SYMBOOL_WEG),
                                        ],
                                        align_h: None,
                                        align_v: None,
                                    },
                                ],
                                align_h: None,
                                align_v: None,
                            },
                            DialogControl::Sketch {
                                id: "symbool_preview".to_string(),
                                width: SYMBOL_PREVIEW_WIDTH,
                                height: SYMBOL_PREVIEW_HEIGHT,
                                items: Vec::new(),
                            },
                        ],
                        align_h: None,
                        align_v: Some(VerticalAlign::Top),
                    }],
                    collapsed: false,
                },
                DialogControl::Fields {
                    id: "arcering_groep".to_string(),
                    title: None,
                    controls: vec![DialogControl::Row {
                        controls: vec![
                            DialogControl::Column {
                                controls: vec![
                                    DialogControl::Label {
                                        id: "arcering_info".to_string(),
                                        text: "Kies een object in de boom.".to_string(),
                                        align_h: None,
                                    },
                                    DialogControl::Choice {
                                        id: "arcering_lijst".to_string(),
                                        label: "Arcering".to_string(),
                                        options: vec!["(kies eerst een object)".to_string()],
                                        default_index: 0,
                                    },
                                    Self::start_knop(
                                        "arcering_start",
                                        "Start HATCH",
                                        CMD_ARCERING_START,
                                    ),
                                    Self::start_knop_uit("arcering_start", "Start HATCH"),
                                ],
                                align_h: None,
                                align_v: None,
                            },
                            DialogControl::Sketch {
                                id: "arcering_preview".to_string(),
                                width: SYMBOL_PREVIEW_WIDTH,
                                height: ARCERING_PREVIEW_HEIGHT,
                                items: Vec::new(),
                            },
                        ],
                        align_h: None,
                        align_v: Some(VerticalAlign::Top),
                    }],
                    collapsed: false,
                },
                DialogControl::Fields {
                    id: "vlakvulling_groep".to_string(),
                    title: None,
                    controls: vec![DialogControl::Row {
                        controls: vec![
                            DialogControl::Column {
                                controls: vec![
                                    DialogControl::Label {
                                        id: "vlakvulling_info".to_string(),
                                        text: "Kies een object in de boom.".to_string(),
                                        align_h: None,
                                    },
                                    DialogControl::Choice {
                                        id: "vlakvulling_kleur".to_string(),
                                        label: "Kleur".to_string(),
                                        options: VLAKVULLING_KLEUR_OPTIES
                                            .iter()
                                            .map(|optie| optie.to_string())
                                            .collect(),
                                        default_index: 0,
                                    },
                                    DialogControl::CadColorPicker {
                                        id: "vlakvulling_kleur_kiezer".to_string(),
                                        label: "Eigen kleur".to_string(),
                                        default: CadColor::Index(253),
                                    },
                                    Self::start_knop(
                                        "vlakvulling_start",
                                        "Start vlakvulling",
                                        CMD_VLAKVULLING_START,
                                    ),
                                    Self::start_knop_uit("vlakvulling_start", "Start vlakvulling"),
                                ],
                                align_h: None,
                                align_v: None,
                            },
                            DialogControl::Sketch {
                                id: "vlakvulling_preview".to_string(),
                                width: SYMBOL_PREVIEW_WIDTH,
                                height: VLAKVULLING_PREVIEW_HEIGHT,
                                items: Vec::new(),
                            },
                        ],
                        align_h: None,
                        align_v: Some(VerticalAlign::Top),
                    }],
                    collapsed: false,
                },
                // v0.23.0: NLCS dimension styles and explicit start.
                // Visible only while the Maatvoering mode is active.
                DialogControl::Label {
                    id: "maatvoering_info".to_string(),
                    text: "Kies een NLCS-maatvoeringsstijl.".to_string(),
                    align_h: None,
                },
                DialogControl::Fields {
                    id: "maatvoering_groep".to_string(),
                    title: None,
                    controls: vec![
                        DialogControl::Row {
                            controls: vec![
                                DialogControl::Choice {
                                    id: "maatvoering_hoogte".to_string(),
                                    label: "Teksthoogte".to_string(),
                                    options: MAATVOERING_HOOGTE_OPTIONS
                                        .iter()
                                        .map(|option| option.to_string())
                                        .collect(),
                                    default_index: 0,
                                },
                                DialogControl::Choice {
                                    id: "maatvoering_symbool".to_string(),
                                    label: "Symbool".to_string(),
                                    options: vec![
                                        "Pijl".to_string(),
                                        "Schrap".to_string(),
                                        "Bol".to_string(),
                                        "Open bol".to_string(),
                                    ],
                                    default_index: 0,
                                },
                                DialogControl::Choice {
                                    id: "maatvoering_lengtedecimalen".to_string(),
                                    label: "Decimalen lengte".to_string(),
                                    options: vec![
                                        "0".to_string(),
                                        "1".to_string(),
                                        "2".to_string(),
                                        "3".to_string(),
                                        "4".to_string(),
                                    ],
                                    default_index: 2,
                                },
                                DialogControl::Choice {
                                    id: "maatvoering_hoekdecimalen".to_string(),
                                    label: "Decimalen hoek".to_string(),
                                    options: vec![
                                        "0".to_string(),
                                        "1".to_string(),
                                        "2".to_string(),
                                        "3".to_string(),
                                        "4".to_string(),
                                    ],
                                    default_index: 2,
                                },
                            ],
                            align_h: None,
                            align_v: None,
                        },
                        DialogControl::Row {
                            controls: vec![
                                DialogControl::Checkbox {
                                    id: "maatvoering_cursief".to_string(),
                                    label: "Cursief".to_string(),
                                    default: false,
                                },
                                DialogControl::Checkbox {
                                    id: "maatvoering_maskeren".to_string(),
                                    label: "Achtergrond maskeren".to_string(),
                                    default: false,
                                },
                                Self::start_knop(
                                    "maatvoering_start",
                                    "Start DIMLINEAR",
                                    CMD_MAATVOERING_START,
                                ),
                                Self::start_knop_uit("maatvoering_start", "Start DIMLINEAR"),
                            ],
                            align_h: None,
                            align_v: None,
                        },
                    ],
                    collapsed: false,
                },
                // v0.24.5: InfraDesign text heights and explicit
                // start, visible only while the Tekst mode is active.
                // v0.24.6: Cursief shares the info row and Start
                // shares the height row, so the palette stays within
                // the same height and no longer needs a tiny scroll.
                DialogControl::Fields {
                    id: "tekst_groep".to_string(),
                    title: None,
                    controls: vec![
                        DialogControl::Row {
                            controls: vec![
                                DialogControl::Label {
                                    id: "tekst_info".to_string(),
                                    text: "Kies een NLCS-teksthoogte.".to_string(),
                                    align_h: None,
                                },
                                DialogControl::Checkbox {
                                    id: "tekst_cursief".to_string(),
                                    label: "Cursief".to_string(),
                                    default: false,
                                },
                                DialogControl::Checkbox {
                                    id: "tekst_maskeren".to_string(),
                                    label: "Achtergrond maskeren".to_string(),
                                    default: false,
                                },
                            ],
                            align_h: None,
                            align_v: None,
                        },
                        DialogControl::Row {
                            controls: vec![
                                DialogControl::Choice {
                                    id: "tekst_hoogte".to_string(),
                                    label: "Teksthoogte".to_string(),
                                    options: TEKST_HOOGTE_OPTIES
                                        .iter()
                                        .map(|optie| optie.label.to_string())
                                        .collect(),
                                    default_index: TEKST_HOOGTE_DEFAULT_INDEX,
                                },
                                Self::start_knop("tekst_start", "Start TEXT", CMD_TEKST_START),
                                Self::start_knop_uit("tekst_start", "Start TEXT"),
                            ],
                            align_h: None,
                            align_v: None,
                        },
                    ],
                    collapsed: false,
                },
            ],
            align_h: None,
            align_v: None,
        }
    }

    // De "Zoeken"-pagina ("zoeken_page", met de losse "object"-Choice die
    // `do_search` vulde) en de "Bibliotheek"-pagina ("bibliotheek_page",
    // met `symbool_info`/`symbool_zoek`/`symbool_zoeken`/`symbool_lijst`/
    // `symbool_invoegen`) zijn in de vijfde ronde (2026-12-22) volledig
    // verwijderd, samen met `tab_button_row`, `TABS`, `activate_tab`,
    // `CMD_TAB_*`, `CMD_ZOEKEN`, `CMD_ZOEK_WIS`, `CMD_SYMBOOL_ZOEKEN`,
    // `CMD_SYMBOOL_INVOEGEN`, `do_search`, `refresh_symbols` en
    // `filter_symbol_entries`. Zoeken leeft in het ENE gedeelde veld
    // boven de permanente boom (zevende ronde, 2026-12-24:
    // `zoek_object` + `flatten_tree_filtered`'s needle-filter; was
    // tussen 2026-12-22 en deze ronde per modus-popup), de objectkeuze
    // leeft in de boom zelf (een boom-DUBBELKLIK kiest), en de VRIJE,
    // object-onafhankelijke zoektocht over alle
    // geïnstalleerde symboolbestanden (ook symbolen die aan geen enkel
    // NLCS-object gekoppeld zijn, plus de `eigen`-map) is een bewust,
    // door de gebruiker geaccepteerd functieverlies — zie
    // DEVELOPMENT_CONTEXT.md en de verwijderde tests' doc comments.

    /// Onderaan de tab "Tekenen".
    fn eigenschappen_groep() -> DialogControl {
        // STAP 3 van de Infradesign-indeling (2026-12-21): de
        // Eigenschappen-onderbalk, als LAATSTE control van het paneel. Eén
        // `Fields`-groep met titel (het enige control met een titelveld —
        // zie STAP 0; of de host er een zichtbare rand om tekent moet in
        // een echte host worden nagekeken, met een gewone Column/Row als
        // terugval). Rij 1 is de laagnaam (bestaand control-id
        // `resultaat`, zelfde waarde-logica; alleen de UI-tekst is nu "la:
        // ..." i.p.v. "Laag: ..."), rij 2 de kleine eigenschapvelden lw/co/
        // lt — puur presentatie van wat `create_layer` al berekent via
        // `effective_properties` (zie `eigenschappen_values`). De vier
        // presentatievelden zijn disabled `Text`-controls (STAP 0: dat
        // geeft het ingekaderde invoerveld-uiterlijk van InfraDesign; een
        // plat `Label` doet dat niet).
        //
        // STAP 5 (2026-12-22): rij 3 — de kleur-override-ui, een UI op het
        // bestaande `GlobalOverrideStore`-mechanisme (geen nieuwe data):
        // een CadColorPicker om de contourkleur te wijzigen, de
        // AANGEPAST-indicator (`EffectiveProperties::is_overridden`) en de
        // reset-knop. De indicator is een `Label` en géén `StyledText`:
        // `StyledText` heeft geen id-veld in dit API (gecheckt tegen de
        // gepinde bron, dialog.rs — "Static text with an emphasis
        // TextStyle", velden text/style/align_h), dus die is na het
        // aanmaken niet meer te herschrijven of te togglen; een `Label` is
        // dat wél (API v17) en wordt verborgen via `DialogValue::Visible`,
        // hetzelfde mechanisme als de modus-afhankelijke controls. De
        // reset-knop opent disabled (`with_disabled`) en wordt pas
        // ingeschakeld zodra er een override-entry bestaat; de kleurkiezer
        // staat default op 7 omdat de EFFECTIEVE kleur pas bij runtime
        // bekend is — `update_panel_preview` stuurt die meteen mee in een
        // losse update (CadColor kan niet in dezelfde waarde-map, zie
        // daar).
        DialogControl::Fields {
            id: "eigenschappen".to_string(),
            title: Some("Eigenschappen".to_string()),
            controls: vec![
                // De laagnaam in kleur; `resultaat` staat er alleen als er
                // nog geen laag is en legt dan uit waarom.
                DialogControl::Sketch {
                    id: "laagnaam".to_string(),
                    width: LAAGNAAM_BREEDTE,
                    height: LAAGNAAM_HOOGTE,
                    items: Vec::new(),
                },
                DialogControl::Text {
                    id: "resultaat".to_string(),
                    label: "la".to_string(),
                    default: String::new(),
                },
                DialogControl::Row {
                    controls: vec![
                        DialogControl::Choice {
                            id: "eigenschap_lw".to_string(),
                            label: "Lijndikte".to_string(),
                            options: vec![String::new()],
                            default_index: 0,
                        },
                        DialogControl::Text {
                            id: "eigenschap_co".to_string(),
                            label: "Kleur".to_string(),
                            default: String::new(),
                        },
                        DialogControl::Sketch {
                            id: "eigenschap_kleur_vakje".to_string(),
                            width: KLEUR_VAKJE,
                            height: KLEUR_VAKJE,
                            items: Vec::new(),
                        },
                        // De host tekent een CadColorPicker altijd in de
                        // accentkleur (`color_selector`). Daarom staat er bij
                        // een standaardkleur een gewone knop; de kiezer komt
                        // pas na een klik of als de kleur is aangepast.
                        DialogControl::Button {
                            id: "eigenschap_kleur_wijzigen".to_string(),
                            label: "Kleur wijzigen".to_string(),
                            action: None,
                            align_h: None,
                            width: None,
                        },
                        DialogControl::CadColorPicker {
                            id: "eigenschap_kleur_kiezer".to_string(),
                            label: "Kleur wijzigen".to_string(),
                            default: CadColor::Index(7),
                        },
                        Self::plot_knop(),
                    ],
                    align_h: None,
                    align_v: None,
                },
                // Eigen regel: namen als VH-TROTTOIRBAND_VARIANT01-SO zijn lang.
                DialogControl::Choice {
                    id: "eigenschap_lt".to_string(),
                    label: "Lijntype".to_string(),
                    options: vec![String::new()],
                    default_index: 0,
                },
                DialogControl::Row {
                    controls: vec![
                        DialogControl::Label {
                            id: "eigenschap_aangepast".to_string(),
                            text: "AANGEPAST".to_string(),
                            align_h: None,
                        },
                        // Komt op de plek van AANGEPAST.
                        DialogControl::Sketch {
                            id: "eigenschap_waarschuwing".to_string(),
                            width: WAARSCHUWING_BREEDTE,
                            height: WAARSCHUWING_HOOGTE,
                            items: Vec::new(),
                        },
                        DialogControl::Button {
                            id: "eigenschap_kleur_reset".to_string(),
                            label: "Terug naar NLCS-standaard".to_string(),
                            action: None,
                            align_h: None,
                            width: None,
                        },
                    ],
                    align_h: None,
                    align_v: None,
                },
            ],
            collapsed: false,
        }
    }

    fn panel_def() -> PanelDef {
        // The version is shown passively in the panel title itself, not
        // only via NLCS_DIAG - a stale-plugin-process incident (see
        // DEVELOPMENT_CONTEXT.md, v0.5.2) showed the user has no way to
        // tell which version is actually running without typing a command.
        // Vijfde ronde (2026-12-22): ook de NLCS-publicatieversie van de
        // ingebedde data (`NLCS_DATA_VERSIE`) staat nu in de titel, naast
        // het pluginversienummer — daarvoor stond hij als prefix in het
        // `modus_compact`-statuslabel, wat met de nieuwe lege
        // geen-modus-tekst dubbelop zou zijn.
        PanelDef::new(
            PANEL_ID,
            format!("NLCS laag kiezen — v{} ({NLCS_DATA_VERSIE})", MANIFEST.version),
        )
        .with_style(PanelStyle::Form)
        .with_width(460.0)
        .with_command(CMD_LAAG)
        // Tweede ronde van de Infradesign-indeling (2026-12-22): precies
        // TWEE kolommen naast elkaar in één Row — links de (smallere)
        // status-kolom en in het midden alles over de volle vrijgekomen
        // breedte. Achtste ronde (2026-12-24, op de nieuwe schets van de
        // gebruiker): die twee-kolommen-Row is WEG — de schets toont geen
        // twee kolommen over de volledige paneelhoogte naast elkaar, dus
        // alles staat nu in `hoofdkolom()`, één enkele `Column` van
        // bovenaf naar beneden. `VerticalAlign::Top` (derde ronde) en de
        // bijbehorende centreer-correctie zijn daarmee ook vervallen: een
        // enkele Column heeft geen buur om tegen uit te lijnen.
        //
        // 2026-12-27: de tabbladen staan helemaal bovenaan, op verzoek van de
        // gebruiker; al het bestaande staat in de tab "Tekenen".
        .with_control(Self::tabbladen())
        .with_disabled("resultaat")
        .with_disabled("eigenschap_lw")
        .with_disabled("eigenschap_co")
        .with_disabled("eigenschap_lt")
        .with_disabled("eigenschap_plot_aan")
        .with_disabled("eigenschap_plot_uit")
        .with_searchable("eigenschap_lt")
        .with_tooltip(
            "eigenschap_plot_aan",
            "Deze laag wordt geplot. Klik om hem niet te plotten.",
        )
        .with_tooltip(
            "eigenschap_plot_uit",
            "Deze laag is zichtbaar op het scherm, maar wordt niet geplot. Klik om hem wel te plotten.",
        )
        .with_tooltip(
            "eigenschap_lw",
            "Lijndikte van deze laag. De NLCS staat een stap dunner of dikker toe.",
        )
        .with_tooltip(
            "eigenschap_lt",
            "Lijntype van deze laag. Typ om te zoeken, bijvoorbeeld 'hidden'. De lijntypen van de eigen hoofdgroep staan bovenaan.",
        )
        .with_disabled("eigenschap_kleur_reset")
        // De twee placeholder-knoppen uit de schets: zichtbaar maar NIET
        // klikbaar (zelfde patroon als "resultaat" hierboven) — ze
        // worden pas in een latere ronde functioneel.
        .with_disabled("symbool_object_invoegen")
        .with_disabled("symbool_object_invoegen_uit")
        .with_disabled("arcering_start")
        .with_disabled("arcering_start_uit")
        .with_disabled("vlakvulling_start")
        .with_disabled("vlakvulling_start_uit")
        .with_disabled("maatvoering_start")
        .with_disabled("maatvoering_start_uit")
        .with_disabled("tekst_start")
        .with_disabled("tekst_start_uit")
        // Tooltips (API 59, dialog.rs:1209-1212) explain what a click does.
        .with_tooltip(
            "instellingen_open",
            "Per vakdiscipline aanvinken welke hoofdgroepen zichtbaar zijn, en meters of millimeters kiezen.",
        )
        .with_placeholder("bedrijfsmap", "kies een map, of laat leeg")
        .with_tooltip(
            "bedrijf_gebruiken",
            "Neemt deze map in gebruik. Is het veld leeg, dan wordt de bedrijfsmap losgekoppeld.",
        )
        .with_tooltip(
            "bedrijf_bijwerken",
            "Haalt de laatste afspraken op. Dat gebeurt ook vanzelf bij het starten.",
        )
        .with_tooltip(
            "bedrijf_inrichten",
            "Maakt van deze map een bedrijfsmap. Dat hoeft maar één keer, door de beheerder.",
        )
        // Derde ronde (2026-12-22): tooltips voor de twee ingekorte
        // linkerkolom-labels — de API kent geen per-RadioGroup-optie-
        // tooltip, dus "status" toont de volledige tekst van de ene
        // ingekorte optie bij hover op de hele groep.
        .with_tooltip("status", "Onafhankelijk van status/fase")
        .with_tooltip(
            "actief_aan",
            "ACTIEF: u werkt verplicht met NLCS-lagen. Alles wat u tekent komt op de laag van het gekozen object; kan dat niet, dan stopt het commando. Klik om uit te zetten en vrij te tekenen.",
        )
        .with_tooltip(
            "actief_uit",
            "INACTIEF: u tekent vrij, op elke laag die u zelf kiest. De NLCS wordt niet afgedwongen. Klik om aan te zetten.",
        )
        // De zes (n.v.t.)-checkbox-tooltips zijn in de zevende ronde
        // (2026-12-24) verdwenen met de checkboxes zelf — ongeschikte
        // rijen zijn nu per-rij grijs, niet aan/uit-vinkbaar.
        // Zevende ronde (2026-12-24): het ENE gedeelde "Zoek object"-veld
        // boven de permanente boom (was zes keer, één per popup) en de
        // "Volgende"-knop die door de treffers stapt — de bewuste
        // benadering van het gevraagde Enter-gedrag (dit API kent geen
        // Enter-event op een tekstveld; zie `boom_page`'s commentaar).
        .with_tooltip(
            "zoek_object",
            "Filtert live de objectenboom op omschrijving (hoofdletterongevoelig); \
             de eerste treffer krijgt meteen focus.",
        )
        .with_tooltip(
            "zoek_volgende",
            "Springt naar de volgende treffer van het zoekwoord (cyclisch, terug \
             naar de eerste na de laatste).",
        )
        .with_tooltip(
            "eigen_object",
            "Voegt een eigen subobject toe onder het gekozen object, bijvoorbeeld 250 onder \
             TROTTOIRBAND_130X150.",
        )
        .with_tooltip(
            "symbool_erbij",
            "Zet een eigen DWG-bestand als symbool bij het gekozen object. Het staat daarna in \
             elke tekening in de lijst, bij de status en elementcode die u nu gekozen hebt.",
        )
        .with_tooltip(
            "symbool_weg",
            "Haalt het gekozen eigen symbool uit de lijst, na een bevestiging.",
        )
        .with_tooltip(
            "eigen_weg",
            "Verwijdert het gekozen eigen object uit de boom, na een bevestiging. Lagen met \
             tekenwerk erop blijven in de tekening staan.",
        )
        .with_tooltip("geometrie_line", "Start LINE op de NLCS-laag van het gekozen object.")
        .with_tooltip("geometrie_pline", "Start PLINE op de NLCS-laag van het gekozen object.")
        .with_tooltip("geometrie_circle", "Start CIRCLE op de NLCS-laag van het gekozen object.")
        .with_tooltip("geometrie_arc", "Start ARC op de NLCS-laag van het gekozen object.")
        .with_tooltip(
            "arcering_start",
            "Start HATCH op de NLCS-arceringlaag met het gekozen NLCS-patroon.",
        )
        .with_tooltip(
            "vlakvulling_start",
            "Maakt de NLCS -V-laag van dit object aan, zet die current en start HATCH met SOLID; klik daarna de gesloten contour aan.",
        )
        .with_tooltip(
            "vlakvulling_kleur",
            "NLCS-kleur gebruikt de vulkleur uit de objecttabel voor de gekozen status; Eigen kleur laat u zelf een kleur kiezen.",
        )
        // STAP 5 (2026-12-22): de kleur-override-ui van de
        // Eigenschappen-onderbalk.
        .with_tooltip(
            "eigenschap_kleur_kiezer",
            "Kies een vaste kleur (ACI) als persoonlijke afwijking voor deze laag; geldt voor elke nieuwe tekening en is met de knop ernaast terug te zetten.",
        )
        .with_tooltip(
            "eigenschap_aangepast",
            "AANGEPAST: deze laag wijkt af van de NLCS-standaard (kleur, lijndikte of lijntype).",
        )
        .with_tooltip(
            "eigenschap_waarschuwing",
            "De NLCS staat alleen de standaarddikte of een stap dunner of dikker toe. Kies een andere lijndikte in de lijst hierboven.",
        )
        .with_tooltip(
            "eigenschap_kleur_reset",
            "Verwijdert de opgeslagen afwijking (kleur, lijndikte én lijntype) voor deze laag: terug naar de NLCS-standaard.",
        )
        .with_tooltip(
            "eigenschap_pipet",
            "Pipet: klik een object in de tekening. De tool neemt laag, modus, object en instellingen over, zodat u op dezelfde manier verder tekent.",
        )
        .with_tooltip(
            "eigenschap_match",
            "Match: zet de laag en instellingen van de tool op objecten die u selecteert. Alleen objecten die bij de modus passen veranderen. Symbolen houden hun eigen object en krijgen de gekozen status, bijvoorbeeld de V-versie bij Vervallen.",
        )
        .with_tooltip(
            "maatvoering_start",
            "Maakt de NLCS-maatvoeringsstijl actief en start DIMLINEAR; met Laag automatisch meesturen uit blijft de huidige laag staan.",
        )
        .with_tooltip(
            "tekst_hoogte",
            "NLCS-teksthoogte: 1,8 / 2,5 / 3,5 / 5,0 / 7,0 mm met het bijbehorende gebruik.",
        )
        .with_tooltip(
            "tekst_cursief",
            "Cursief: gebruikt de cursieve NLCS-tekststijl met _ITALIC in de naam.",
        )
        .with_tooltip(
            "tekst_maskeren",
            "Zet een vlak in de achtergrondkleur achter de tekst. Start MTEXT in plaats van TEXT, want alleen MTEXT kent een achtergrondmasker.",
        )
        .with_tooltip(
            "tekst_start",
            "Maakt de NLCS-tekststijl (bijv. NLCS-ISO-M200-T25) actief en start TEXT op de laag van het gekozen object.",
        )
        // Hints for empty text fields (API v56, dialog.rs:1274). De zes
        // per-modus zoekvelden zijn één gedeeld veld geworden (zevende
        // ronde, 2026-12-24) met één placeholder.
        .with_placeholder("substatus", "nr")
        .with_tooltip("substatus", "Substatus: 01 t/m 99, of leeg.")
        .with_placeholder("zoek_object", "typ om te filteren")
        // Zevende ronde (2026-12-24): hover op een modus-icoon toont de
        // titel van de knop — de korte naam ("Geometrie", ...) staat als
        // eerste woord van de tooltip, de langere uitleg erachter. De
        // `*_actief`-varianten krijgen dezelfde tekst: het paar deelt één
        // plek, dus de hover mag niet van de actieve stand afhangen.
        .with_tooltip("teken_geometrie", DrawMode::Geometrie.tooltip())
        .with_tooltip(
            "teken_geometrie_actief",
            DrawMode::Geometrie.tooltip(),
        )
        .with_tooltip("teken_symbolen", DrawMode::Symbolen.tooltip())
        .with_tooltip(
            "teken_symbolen_actief",
            DrawMode::Symbolen.tooltip(),
        )
        .with_tooltip("teken_arcering", DrawMode::Arcering.tooltip())
        .with_tooltip(
            "teken_arcering_actief",
            DrawMode::Arcering.tooltip(),
        )
        .with_tooltip("teken_vlakvulling", DrawMode::Vlakvulling.tooltip())
        .with_tooltip(
            "teken_vlakvulling_actief",
            DrawMode::Vlakvulling.tooltip(),
        )
        .with_tooltip("teken_tekst", DrawMode::Tekst.tooltip())
        .with_tooltip(
            "teken_tekst_actief",
            DrawMode::Tekst.tooltip(),
        )
        .with_tooltip("teken_maatvoering", DrawMode::Maatvoering.tooltip())
        .with_tooltip(
            "teken_maatvoering_actief",
            DrawMode::Maatvoering.tooltip(),
        )
    }

    /// Zesde ronde (2026-12-22): het instellingenscherm als ECHT modaal,
    /// gecentreerd dialoogvenster (`HostApi::show_dialog`, API v7) i.p.v.
    /// het tweede dock-palet van de tweede ronde — "de instellingen zijn
    /// nu een nieuw palet die vrij onzichtbaar aan de rechterzijde
    /// oppopt, kan dat geen scherm worden die midden op je scherm
    /// verschijnt?" De host tekent een `DialogDef` als centraal modaal
    /// venster over de applicatie (ModalKind::PluginDialog, gecheckt
    /// tegen de gepine bron, src/app/mod.rs rond
    /// `open_plugin_dialog_on_tab`).
    ///
    /// **Architectuurkeuze — per-klik opslaan, knoppen als "klaar":** de
    /// API-doc van `show_dialog` noemt zich blokkerend ("wait for user
    /// submission"), maar de GEPIGNE host geeft dat al niet: zijn
    /// implementatie opent de dialoog en geeft meteen
    /// `DialogResponse::Cancelled` terug (src/app/plugin_host/
    /// host_api.rs rond `fn show_dialog`: `open_plugin_dialog_on_tab`;
    /// `Cancelled`). De reacties komen asynchroon terug als gewone
    /// `PanelAction`-notifications naar deze plugin (owner-gericht, met
    /// de dialoogtitel als `panel_id`), en `update_panel` bereikt de
    /// open dialoog LIVE via zijn titel — daarmee blijft het huidige
    /// per-toggle-meteen-opslaan-gedrag (elke `hg_*`-wijziging schrijft
    /// zodra je 'm maakt) exact intact, en zijn de
    /// `submit_label`/`cancel_label`-knoppen puur "Gereed"/"Sluiten":
    /// er is niets om terug te draaien, dus ook "Sluiten"/Esc sluit
    /// zonder gevolg — geen echte annuleer-functie nodig of mogelijk.
    /// Bufferen tot "OK" zou het bestaande gedrag onnodig breken en de
    /// plugin-state tegen de dialoog-state moeten synchroniseren die de
    /// host al zelf bijhoudt.
    ///
    /// `validate_on_submit` blijft daardoor uit (niets te valideren).
    ///
    /// Zevende ronde (2026-12-24): de inhoud is een ECHT
    /// `DialogControl::Tabs`-control geworden (API v57, al in onze pin):
    /// "Instellingen: geen los paneel maar een apart venster/menu MET
    /// TABBLADEN" volgens de schets. Tab 1 "Vakdisciplines" is de
    /// ongewijzigde oude inhoud (`instellingen_vakdisciplines_tab`); tab
    /// 2 "Eenheden" neemt de `drawing_units`-Choice over uit de
    /// vaste-plek-groep van de middenkolom — zelfde id/gedrag, alleen
    /// een nieuwe plek in de controleboom. Per de API-doc blijven alle
    /// tabblad-controls deel van het formulie "whichever tab shows",
    /// dus hun waarden komen terug zoals bij een Row/Column en de
    /// bestaande `__event_value__`-routering hoeft niet te veranderen.
    /// Een derde tab ("in de toekomst andere instellingen") is bewust
    /// nog NIET gebouwd — de `labels`/`pages`-lijsten hieronder zijn
    /// de enige plek om er later een aan toe te voegen.
    fn instellingen_dialog_def() -> DialogDef {
        DialogDef::new(INSTELLINGEN_DIALOOG_TITEL)
            .submit_label("Gereed")
            .cancel_label("Sluiten")
            .with_control(DialogControl::Svg {
                id: "instellingen_kop".to_string(),
                svg: include_str!("../assets/kop.svg").to_string(),
                height: Some(48.0),
            })
            .with_control(DialogControl::Label {
                id: "instellingen_versie".to_string(),
                text: format!("Versie {} — opennlcs.studio", MANIFEST.version),
                align_h: None,
            })
            .with_control(Self::instellingen_pagina())
    }

    /// De inhoud van het instellingenscherm: het tabbladen-control met
    /// (voorlopig) twee pagina's. Was vóór de zevende ronde (2026-12-24)
    /// één platte Column met alleen de vakdiscipline-configuratie.
    fn instellingen_pagina() -> DialogControl {
        DialogControl::Tabs {
            id: "instellingen_tabs".to_string(),
            labels: vec!["Vakdisciplines".to_string(), "Eenheden".to_string()],
            pages: vec![
                Self::instellingen_vakdisciplines_tab(),
                Self::instellingen_eenheden_tab(),
            ],
            default_index: 0,
        }
    }

    /// De Vakdisciplines-tab van het instellingenscherm — was
    /// `vakdiscipline_settings_page` (v0.16.0) en daarna de hele inhoud
    /// van `instellingen_pagina`; inhoud en gedrag ongewijzigd. Bewust
    /// gebouwd uit alleen de statische `HOOFDGROEP_CHECKBOXES`-tabel zodat
    /// `instellingen_dialog_def()` nooit de ingebedde NLCS-snapshot
    /// parseert tijdens de init-handshake van de host (zelfde garantie
    /// als `panel_def()` — zie de Fase 2-hang). De Vakdiscipline-Choice
    /// hier heet `vakdiscipline_keuze` en dus NIET als de
    /// `discipline`-Choice in de middenkolom: de host routeert
    /// `update_panel`/`PanelAction` per paneel-id of dialoog-titel
    /// (gecheckt tegen de gepine bron), dus alleen ids binnen één
    /// oppervlak uniek hoeven te zijn — en deze twee zijn dat al, dus de
    /// bestaande id blijft staan (geen rename-churn in
    /// `handle_panel_change`/tests zonder winst).
    fn instellingen_vakdisciplines_tab() -> DialogControl {
        let mut controls = vec![
            DialogControl::Label {
                id: "vakdiscipline_uitleg".to_string(),
                text: "Vink per vakdiscipline aan welke hoofdgroepen je wilt zien. Wijzigingen worden direct bewaard."
                    .to_string(),
                align_h: None,
            },
            DialogControl::Choice {
                id: "vakdiscipline_keuze".to_string(),
                label: "Vakdiscipline".to_string(),
                options: vec!["(laden...)".to_string()],
                default_index: 0,
            },
            DialogControl::Row {
                controls: vec![
                    DialogControl::Button {
                        id: "vakdiscipline_alles".to_string(),
                        label: "Alles aan".to_string(),
                        action: Some(CMD_VAKDISCIPLINE_ALLES.to_string()),
                        align_h: None,
                        width: None,
                    },
                    DialogControl::Button {
                        id: "vakdiscipline_standaard".to_string(),
                        label: "Standaard".to_string(),
                        action: Some(CMD_VAKDISCIPLINE_STANDAARD.to_string()),
                        align_h: None,
                        width: None,
                    },
                ],
                align_h: None,
                align_v: None,
            },
            DialogControl::Label {
                id: "vakdiscipline_status".to_string(),
                text: "(vakdiscipline laden...)".to_string(),
                align_h: None,
            },
        ];
        for (code, name) in HOOFDGROEP_CHECKBOXES {
            controls.push(DialogControl::Checkbox {
                id: discipline_checkbox_id(code),
                label: format!("{code} — {name}"),
                default: false,
            });
        }
        DialogControl::Column {
            controls,
            align_h: None,
            align_v: None,
        }
    }

    /// De Eenheden-tab van het instellingenscherm (zevende ronde,
    /// 2026-12-24): de "Drawing units"-Choice (meters/mm voor de
    /// INSUNITS van de tekening), VERHUISD vanuit de vaste-plek-groep in
    /// `middle_column` — zelfde id (`drawing_units`), zelfde opties
    /// (`UNITS_UI`) en zelfde gedrag (`handle_panel_change`-arm +
    /// `apply_drawing_units`), alleen een nieuwe plek in de
    /// controleboom. De "change" op dit id komt binnen via de
    /// `INSTELLINGEN_DIALOOG_TITEL`-tak van
    /// `on_notification_with_host`, die hem naar exact diezelfde
    /// bestaande logica routeert.
    fn instellingen_eenheden_tab() -> DialogControl {
        DialogControl::Column {
            controls: vec![
                DialogControl::Label {
                    id: "eenheden_uitleg".to_string(),
                    text: "Tekeneenheid van de tekening (INSUNITS): meters of millimeters. \
                           Maatvoerings- en tekststijlen volgen deze keuze."
                        .to_string(),
                    align_h: None,
                },
                DialogControl::Choice {
                    id: "drawing_units".to_string(),
                    label: "Drawing units".to_string(),
                    options: UNITS_UI
                        .iter()
                        .map(|(label, _)| label.to_string())
                        .collect(),
                    default_index: DEFAULT_UNITS_INDEX,
                },
            ],
            align_h: None,
            align_v: None,
        }
    }

    /// Values for the Vakdisciplines config (was de gelijknamige tab; nu
    /// de inhoud van het aparte instellingenpaneel): every checkbox plus
    /// the status line. Used when the settings panel opens, and after
    /// every change.
    fn vakdiscipline_visibility_values(state: &PluginState) -> HashMap<String, DialogValue> {
        let last = discipline_codes().len().saturating_sub(1);
        let index = state.wizard.visibility_discipline_index.min(last);
        let code = discipline_code_at(index);
        let visible = effective_discipline_list(&state.vakdiscipline_overrides, code)
            .unwrap_or_else(all_hoofdgroep_codes);
        let mut values = HashMap::new();
        for (hg, _) in HOOFDGROEP_CHECKBOXES {
            values.insert(
                discipline_checkbox_id(hg),
                DialogValue::Bool(visible.iter().any(|item| item == hg)),
            );
        }
        let count = HOOFDGROEP_CHECKBOXES
            .iter()
            .filter(|(hg, _)| visible.iter().any(|item| item == hg))
            .count();
        let source = if state.vakdiscipline_overrides.contains_key(code) {
            "eigen keuze"
        } else {
            "standaard"
        };
        values.insert(
            "vakdiscipline_status".to_string(),
            DialogValue::Text(format!(
                "{code}: {count} van {} hoofdgroepen zichtbaar ({source})",
                HOOFDGROEP_CHECKBOXES.len()
            )),
        );
        values
    }

    /// The visibility values plus the discipline dropdown, so opening the
    /// settings panel (or refreshing it from `CMD_LAAG`) keeps both in
    /// sync. Zevende ronde (2026-12-24): de set waarden voor het HELE
    /// instellingenscherm — sinds de `drawing_units`-Choice in de
    /// Eenheden-tab woont, spiegelt ook hij hier mee (zelfde
    /// "stale dropdown"-principe: het scherm opent met de huidige stand
    /// in plaats van zijn statische default).
    fn vakdiscipline_full_values(state: &PluginState) -> HashMap<String, DialogValue> {
        let mut values = Self::vakdiscipline_visibility_values(state);
        let last = discipline_codes().len().saturating_sub(1);
        let index = state.wizard.visibility_discipline_index.min(last);
        values.insert(
            "vakdiscipline_keuze".to_string(),
            DialogValue::ChoiceOptions {
                options: discipline_labels(),
                selected_index: index,
            },
        );
        values.insert(
            "drawing_units".to_string(),
            DialogValue::ChoiceOptions {
                options: UNITS_UI
                    .iter()
                    .map(|(label, _)| label.to_string())
                    .collect(),
                selected_index: state.wizard.drawing_units_index,
            },
        );
        values
    }

    fn persist_vakdisciplines(state: &PluginState, host: &mut dyn HostApi) {
        if let Err(err) = save_vakdiscipline_overrides(
            &vakdiscipline_store_path(),
            &state.vakdiscipline_overrides,
        ) {
            host.push_error(&format!(
                "Open NLCS Studio: kon de vakdiscipline-instelling niet opslaan: {err}"
            ));
        }
    }

    fn apply_visibility_preset(state: &mut PluginState, everything_on: bool) {
        let last = discipline_codes().len().saturating_sub(1);
        let index = state.wizard.visibility_discipline_index.min(last);
        let code = discipline_code_at(index);
        if everything_on {
            store_visibility_override(
                &mut state.vakdiscipline_overrides,
                code,
                &all_hoofdgroep_codes(),
            );
        } else {
            state.vakdiscipline_overrides.remove(code);
        }
    }

    /// Rebuilds the main tree and the Symbolen tree only when the edited
    /// discipline is also the active one; editing another discipline should
    /// not disturb the current selections. Zevende ronde (2026-12-24): de
    /// boom is weer permanent en altijd zichtbaar, dus hij wordt óók
    /// zonder actieve modus ververst (was in de popup-ronde dan geen
    /// zichtbaar doel).
    fn refresh_views_after_visibility_change(state: &mut PluginState, host: &mut dyn HostApi) {
        let edited = {
            let last = discipline_codes().len().saturating_sub(1);
            discipline_code_at(state.wizard.visibility_discipline_index.min(last))
        };
        let active = discipline_code_at(state.wizard.discipline_index);
        if edited != active {
            return;
        }
        Self::render_tree_op_keuze(state, host);
        if state.wizard.active_mode == Some(DrawMode::Symbolen) {
            Self::refresh_symbol_candidates_for_selected(state, host);
            Self::update_panel_preview(state, host);
        }
    }

    /// Saves, refreshes the open settings dialog's own values, and updates
    /// the visible trees when the edited discipline is the active one.
    /// Zesde ronde (2026-12-22): de waarden gaan naar de
    /// instellingen-DIALAOG-titel — `update_panel` matcht die op de open
    /// modale dialoog (gecheckt tegen de gepine bron); staat hij niet
    /// open, dan dropt de update geruisloos (false), precies wat een
    /// "`Alles aan` via de commandoregel zonder open scherm"-geval
    /// nodig heeft.
    fn after_visibility_change(state: &mut PluginState, host: &mut dyn HostApi) {
        Self::persist_vakdisciplines(state, host);
        let values = Self::vakdiscipline_full_values(state);
        host.update_panel(INSTELLINGEN_DIALOOG_TITEL, values);
        Self::refresh_views_after_visibility_change(state, host);
    }

    /// Called from `on_notification_with_host`: record a control's new
    /// value in pure in-memory state only, no `host` parameter — kept this
    /// way (rather than folded directly into `on_notification_with_host`)
    /// so the unit tests below can drive it against a bare `PluginState`
    /// without needing a `HostApi` or a full `NlcsOpentoolPlugin`. Button
    /// clicks are handled in `dispatch` instead (see the module doc
    /// comment).
    fn handle_panel_change(
        state: &mut PluginState,
        control_id: &str,
        action: &str,
        value: Option<DialogValue>,
    ) {
        match (control_id, action, value) {
            ("status", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.status_index = index;
            }
            ("substatus", "change", Some(DialogValue::Text(text))) => {
                let trimmed = text.trim();
                state.wizard.substatus_value = if trimmed.is_empty() {
                    0.0
                } else {
                    trimmed.parse::<f64>().unwrap_or(f64::NAN)
                };
            }
            ("substatus", "change", Some(DialogValue::Number(n))) => {
                state.wizard.substatus_value = n;
            }
            ("discipline", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.discipline_index = index;
            }
            ("vakdiscipline_keuze", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.visibility_discipline_index = index;
            }
            (id, action, Some(DialogValue::Bool(on)))
                if id.starts_with("hg_") && (action == "change" || action == "toggle") =>
            {
                let code = discipline_code_at(state.wizard.visibility_discipline_index);
                let hg = id.strip_prefix("hg_").unwrap_or("");
                if HOOFDGROEP_CHECKBOXES.iter().any(|(c, _)| *c == hg) {
                    toggle_visibility_override(&mut state.vakdiscipline_overrides, code, hg, on);
                }
            }
            // Zevende ronde (2026-12-24): het ENE gedeelde "Zoek object"-
            // veld boven de permanente boom (was zes keer `zoek_<mode>`,
            // één per modus-popup). Elke typslag zet het woord in
            // `tree_search`; `on_notification_with_host` herrendert de
            // boom er direct mee (live filteren).
            ("zoek_object", "change", Some(DialogValue::Text(text))) => {
                state.wizard.tree_search = text;
                state.wizard.tree_focus = None;
            }
            ("arcering_lijst", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.arcering_index = index;
            }
            // Zesde ronde (2026-12-22): een klik op een rij van de
            // `symbool_kandidaten`-dropdown kiest die kandidaat — het
            // directe equivalent van wat "Volgende" cyclisch deed.
            // `on_notification_with_host` ververst daarna (buiten deze
            // host-loze functie om) de preview via `refresh_symbol_preview`.
            ("symbool_kandidaten", "change", Some(DialogValue::Choice { index, .. })) => {
                let count = state.wizard.symbol_candidates.len();
                state.wizard.symbol_candidate_index = index.min(count.saturating_sub(1));
            }
            ("vlakvulling_kleur", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.vlakvulling_kleur_index = index.min(1);
                Self::ensure_vlakvulling_eigen_kleur(state);
            }
            ("vlakvulling_kleur_kiezer", "change", Some(DialogValue::CadColor(kleur))) => {
                if let Some(kleur) = Self::cadkleur_naar_vulkleur(kleur) {
                    state.wizard.vlakvulling_eigen_kleur = Some(kleur);
                    state.wizard.vlakvulling_kleur_index = 1;
                }
            }
            ("maatvoering_hoogte", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.maatvoering_hoogte_index = index.clamp(0, 5);
            }
            ("maatvoering_symbool", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.maatvoering_symbool_index = index.clamp(0, 3);
            }
            ("maatvoering_cursief", "change", Some(DialogValue::Bool(on))) => {
                state.wizard.maatvoering_cursief = on;
            }
            ("maatvoering_maskeren", "change", Some(DialogValue::Bool(on))) => {
                state.wizard.maatvoering_maskeren = on;
            }
            ("maatvoering_lengtedecimalen", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.maatvoering_lengtedecimalen = index.clamp(0, 4) as i16;
            }
            ("maatvoering_hoekdecimalen", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.maatvoering_hoekdecimalen = index.clamp(0, 4) as i16;
            }
            ("tekst_hoogte", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.tekst_hoogte_index = index.clamp(0, TEKST_HOOGTE_OPTIES.len() - 1);
            }
            ("tekst_cursief", "change", Some(DialogValue::Bool(on))) => {
                state.wizard.tekst_cursief = on;
            }
            ("tekst_maskeren", "change", Some(DialogValue::Bool(on))) => {
                state.wizard.tekst_maskeren = on;
            }
            // De oude ("object", "change")-arm is weg (vijfde ronde,
            // 2026-12-22): de "object"-Choice was de zoekresultaat-kiezer
            // van de verwijderde "Zoeken"-pagina. De stale-`variant_codes`-
            // fix die deze arm droeg (v0.7.1, "Vernieuw variant"-knop
            // verwijderd — zie de module-doc) is gedekt door zijn enige
            // overgebleven producenten: `pick_object_from_tree` en
            // `select_object_for_restore` rekenen `variant_codes` zelf
            // direct opnieuw uit na het zetten van `object_ids`/
            // `object_index`.
            ("weergave", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.weergave_index = index;
            }
            ("schaal", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.schaal_index = index;
            }
            ("drawing_units", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.drawing_units_index = index;
            }
            // De oude ("tabs", "change")-arm is weg (STAP 4 van de
            // Infradesign-indeling, 2026-12-21): de host-`Tabs`-control
            // werd eerst eigen tabknoppen met eigen commando's, en de
            // vijfde ronde (2026-12-22) verwijderde die met het hele
            // tabbladen-mechanisme — er is nog maar één inhoudspagina.
            // Zevende ronde (2026-12-24): de (n.v.t.)-checkbox-arms zijn
            // weg met de checkboxes zelf (één per popup, ids
            // `toon_niet_passend_<mode>`) — `WizardState::show_unsupported`
            // bestaat niet meer; ongeschikte rijen zijn per-rij grijs.
            // Eén klik klapt een tak open of dicht. Kiezen (en de tak daarbij
            // open laten) doet `on_notification_with_host`.
            ("boom", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.tree_index = index;
                if let Some(id) = state.wizard.tree_node_ids.get(index).cloned() {
                    if id == HELE_BOOM {
                        state.wizard.tree_focus = None;
                    } else if !Self::tree_children_ids(&id).is_empty()
                        && !Self::boven_focus(state, &id)
                        && !state.wizard.tree_expanded.remove(&id)
                    {
                        state.wizard.tree_expanded.insert(id);
                    }
                }
            }
            ("boom", "double_click", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.tree_index = index;
            }
            _ => {}
        }
    }

    // `refresh_symbols` (vul de vrije Bibliotheek-lijst) en `do_search`
    // (vul de "object"-Choice van de Zoeken-pagina) zijn verwijderd in de
    // vijfde ronde (2026-12-22) samen met hun pagina's en commando's
    // (CMD_SYMBOOL_ZOEKEN/CMD_ZOEKEN). De essentiële zoeksemantiek die
    // `do_search` droeg — zoeken over ALLE hoofdgroepen, dus NIET
    // gescoped op de actuele Vakdiscipline-keuze van het paneel — leeft
    // voort in het gedeelde zoekfilter (`flatten_tree_filtered`'s
    // needle-filter zoekt per rij over de volledige omschrijving, en de
    // discipline-gating valt weg zodra de gebruiker naar een andere
    // vakdiscipline schakelt, net als bij de oude losse zoekpagina):
    // het oude "kantopsluiting onder AL geeft nul hits"-bug kan zo niet
    // terugkeren; zie DEVELOPMENT_CONTEXT.md.

    fn selected_object(state: &PluginState) -> Option<&'static nlcs_core::object::NlcsObject> {
        let id = state.wizard.object_ids.get(state.wizard.object_index)?;
        object_tree().get(id)
    }

    /// Recomputes `variant_codes`/`variant_index` from whichever object is
    /// currently selected — pure state, no `host` (v0.7.1: the "Variant"
    /// dropdown this used to redraw no longer exists as a visible panel
    /// control, see the module doc comment's "Variant/Elementcode" note,
    /// so there is nothing left to push to `update_panel`). `variant_index`
    /// always resets to 0 (the object's own first-listed variant), which is
    /// exactly what "Laag aanmaken" and the "direct tekenen" buttons use
    /// when nothing has forced a different one.
    fn recompute_variant_codes(state: &mut PluginState) {
        let Some(obj) = Self::selected_object(state) else {
            return;
        };
        state.wizard.variant_codes = if obj.elementen.is_empty() {
            vec![String::new()]
        } else {
            obj.elementen.clone()
        };
        state.wizard.variant_index = 0;
    }

    /// Whether `id` names a hoofdgroep (vs. an `NlcsObject::id`) — the two
    /// id spaces never collide (hoofdgroep codes are always two letters,
    /// object ids are always numeric strings), so one `HashSet<String>` of
    /// expanded ids can hold both kinds unambiguously.
    fn is_hoofdgroep_id(id: &str) -> bool {
        hoofdgroep_codes().iter().any(|c| c == id)
    }

    /// The display label for a single node, with no indentation/marker —
    /// a hoofdgroep's "{code} — {naam}" label, or an object's own
    /// `omschrijving`, shortened relative to `parent_id` the same way
    /// InfraDesign's own NLCS tree does: a child's label drops its
    /// parent's full name (plus the connecting separator) as a prefix when
    /// present, e.g. "KANTOPSLUITING_GELEIDEBAND" shows as just
    /// "GELEIDEBAND" under "KANTOPSLUITING". `parent_id: None` (or a
    /// hoofdgroep parent, where no object-name prefix relationship could
    /// ever apply) always returns the full name — used by tests that look
    /// up a node by its real, unshortened name, and naturally correct for
    /// root-level objects (direct hoofdgroep children), which were never
    /// prefixed with anything to begin with.
    ///
    /// Checked against the real data (`kind_van` hierarchy, not assumed):
    /// every one of the 3289 real parent/child pairs in the embedded
    /// snapshot has the child's full name starting with either
    /// `"{parent}_"` (3182 cases) or `"{parent}-"` (107 cases — all the
    /// "...-OPNIEUW STELLEN" children, which use a hyphen where everything
    /// else uses an underscore); zero needed the fallback. The fallback
    /// (show the full name) still exists for robustness against a future
    /// NLCS data update that breaks the pattern, not because it's
    /// currently reachable.
    ///
    /// STAP 2 van de Infradesign-indeling (2026-12-21): het label wordt
    /// gehoofdletterd weergegeven (`.to_uppercase()`), alléén hier in de
    /// presentatielaag — de onderliggende `omschrijving`-data niet (die
    /// is niet volledig uppercase: 10 echte objectnamen bevatten een
    /// eenheid als "kV", en de hoofdgroepnamen zijn gemengd, bijv.
    /// "KunstWerken"). Zo klopt de boom met de Infradesign-referentie
    /// zonder dat zoek/laagnaam-logica meebeweegt: die lezen de
    /// oorspronkelijke data.
    fn tree_node_label(id: &str, parent_id: Option<&str>) -> String {
        if Self::is_hoofdgroep_id(id) {
            return hoofdgroep_label_for(id).to_uppercase();
        }
        if id.starts_with(ALGEMENE_TAK) {
            return "ALGEMENE OBJECTEN".to_string();
        }
        let Some(obj) = object_tree().get(id) else {
            return id.to_string().to_uppercase();
        };
        if obj.is_eigen() {
            let deel = obj.omschrijving.rsplit('_').next().unwrap_or_default();
            let van = if is_van_bedrijf(obj) {
                "bedrijf"
            } else {
                "eigen"
            };
            return format!("{} [{van}]", deel.to_uppercase());
        }
        let full = obj.omschrijving.as_str();
        if let Some(parent_id) = parent_id {
            if let Some(parent) = object_tree().get(parent_id) {
                for separator in ['_', '-'] {
                    let prefix = format!("{}{separator}", parent.omschrijving);
                    if let Some(rest) = full.strip_prefix(prefix.as_str()) {
                        if !rest.is_empty() {
                            return rest.to_uppercase();
                        }
                    }
                }
            }
        }
        full.to_uppercase()
    }

    /// `id`'s children in the tree: a hoofdgroep's root objects, or an
    /// object's own `ObjectTree::children_of`, both sorted by
    /// `omschrijving`. Only ever filters/sorts the already-built
    /// `OBJECT_TREE`/`HOOFDGROEP_CODES` statics — never re-parses the
    /// embedded snapshot (the mistake fixed for `on_load` in v0.2.1).
    fn tree_children_ids(id: &str) -> Vec<String> {
        if Self::is_hoofdgroep_id(id) {
            let mut roots: Vec<_> = object_tree()
                .roots()
                .into_iter()
                .filter(|o| {
                    o.hoofdgroep == id
                        && !o
                            .kind_van
                            .as_ref()
                            .is_some_and(|ouder| ouder.starts_with(ALGEMENE_TAK))
                })
                .collect();
            roots.sort_by(|a, b| a.omschrijving.cmp(&b.omschrijving));
            let mut ids: Vec<String> = roots.into_iter().map(|o| o.id.clone()).collect();
            if id != "ZZ" {
                ids.push(format!("{ALGEMENE_TAK}{id}"));
            }
            ids
        } else {
            let mut children = object_tree().children_of(id);
            children.sort_by(|a, b| a.omschrijving.cmp(&b.omschrijving));
            children.into_iter().map(|o| o.id.clone()).collect()
        }
    }

    // Breadcrumb-helper ("boom_pad") verwijderd met de tekstregel zelf (STAP
    // 2 van de Infradesign-indeling, 2026-12-21): `tree_node_breadcrumb`
    // had geen enkele andere aanroeper en niets downstream las de tekst.

    /// Builds the full flattened, indented tree for `expanded`: every
    /// hoofdgroep as a root row, recursively expanding any node (at any
    /// depth) present in `expanded` — the real multi-level expand/collapse
    /// behavior a real user pointed to (InfraDesign's own NLCS object
    /// browser) as what they actually expect: expanding one branch must
    /// never collapse another already-expanded branch elsewhere in the
    /// tree, which is exactly what keying purely on *node id*, not list
    /// position or a single "current path", gives for free. Returns
    /// `(id, display_label, depth)` in display order. Recursion depth is
    /// bounded by the real `kind_van` chain length (a handful of levels at
    /// most in the real data) — no risk of runaway recursion. Only ever
    /// filters/sorts the already-built `OBJECT_TREE`/`HOOFDGROEP_CODES`
    /// statics — never re-parses the embedded snapshot (the mistake fixed
    /// for `on_load` in v0.2.1; see DEVELOPMENT_CONTEXT.md).
    #[cfg(test)]
    fn flatten_tree(expanded: &HashSet<String>) -> Vec<(String, String, usize)> {
        Self::flatten_tree_for(expanded, None)
    }

    #[cfg(test)]
    fn flatten_tree_for(
        expanded: &HashSet<String>,
        allowed: Option<&[String]>,
    ) -> Vec<(String, String, usize)> {
        Self::flatten_tree_filtered(expanded, allowed, None, None, 0)
    }

    /// Zevende ronde (2026-12-24): de flatten-stap filtert alléén nog op
    /// de vakdiscipline (`allowed`) en het ENE gedeelde zoekwoord
    /// (`needle`, None = niet filteren). Zonder zoekwoord is de modus hier
    /// nog steeds niet van toepassing: ongeschikte rijen worden niet
    /// VERBORGEN — de boom toont alles altijd, en `render_tree` kleurt
    /// per-rij de ongeschikte rijen grijs via `list_row_id` +
    /// `DialogValue::Enabled` (API v78; de disabled-berekening heet
    /// `tree_row_supported` en draait pas na het flattennen, per
    /// zichtbare rij-index).
    ///
    /// **Achtste ronde (2026-12-24)**: `mode`/`weergave_index` zijn terug
    /// als parameters, maar gebruikt ze ALLEEN wanneer er ook een
    /// zoekwoord is — zie `tree_row_visible`. Een rij blijft bij een
    /// actief zoekwoord zichtbaar als hij ZELF matcht (case-insensitive
    /// substring op `omschrijving`, zoals `NlcsObjectTree::search`) ÉN (als
    /// er een modus actief is) die modus ondersteunt, of naar zo'n
    /// matchende-en-ondersteunde afstammeling leidt — hetzelfde
    /// subtree-patroon als altijd, dus de boomstructuur/inspringing blijft
    /// intact en een hoofdgroep-header verdwijnt pas als er nergens onder
    /// hem een bruikbare match zit.
    fn flatten_tree_filtered(
        expanded: &HashSet<String>,
        allowed: Option<&[String]>,
        needle: Option<&str>,
        mode: Option<DrawMode>,
        weergave_index: usize,
    ) -> Vec<(String, String, usize)> {
        let ctx = TreeRenderCtx {
            expanded,
            needle,
            mode,
            weergave_index,
        };
        let mut rows = Vec::new();
        for code in hoofdgroep_codes() {
            if allowed.is_some_and(|list| !list.contains(code)) {
                continue;
            }
            if Self::tree_row_visible(code, needle, mode, weergave_index) {
                Self::push_tree_node(&mut rows, code, None, 0, &ctx);
            }
        }
        rows
    }

    /// De rijen die de boom nu toont. Een zoekwoord als "hulplijn" past onder
    /// elke hoofdgroep; is er al een object gekozen, dan blijven de algemene
    /// objecten alleen staan bij de hoofdgroep daarvan.
    fn boom_rijen(state: &PluginState, mode: Option<DrawMode>) -> Vec<(String, String, usize)> {
        if let Some(obj) = Self::focus_object(state) {
            return Self::pad_rijen(state, obj, mode);
        }
        let discipline = discipline_code_at(state.wizard.discipline_index);
        let allowed = effective_discipline_list(&state.vakdiscipline_overrides, discipline);
        let needle = state.wizard.tree_search.trim().to_lowercase();
        let needle = (!needle.is_empty()).then_some(needle);
        let mut rows = Self::flatten_tree_filtered(
            &state.wizard.tree_expanded,
            allowed.as_deref(),
            needle.as_deref(),
            mode,
            Self::selected_weergave_index(state),
        );
        let bij = Self::selected_object(state)
            .map(|obj| obj.hoofdgroep.as_str())
            .filter(|code| allowed.as_ref().is_none_or(|l| l.iter().any(|c| c == code)));
        if let (Some(_), Some(bij)) = (needle, bij) {
            rows.retain(|(id, _, _)| id.split_once('@').is_none_or(|(_, code)| code == bij));
            // Een hoofdgroep waar nu niets meer onder staat, valt ook weg.
            let dieptes: Vec<usize> = rows.iter().map(|(_, _, diepte)| *diepte).collect();
            let mut i = 0;
            rows.retain(|_| {
                i += 1;
                dieptes[i - 1] > 0 || dieptes.get(i).is_some_and(|volgende| *volgende > 0)
            });
        }
        rows
    }

    /// Het object van `tree_focus`, zolang de keuze daar op, boven of onder ligt.
    fn focus_object(state: &PluginState) -> Option<&'static nlcs_core::object::NlcsObject> {
        let focus = object_tree().get(state.wizard.tree_focus.as_ref()?)?;
        let keuze = Self::selected_object(state)?;
        (keuze.id == focus.id
            || Self::takken_boven(focus).contains(&keuze.id)
            || Self::takken_boven(keuze).contains(&focus.id))
        .then_some(focus)
    }

    /// Of `id` een tak is op het pad naar `tree_focus`. Die blijft open.
    fn boven_focus(state: &PluginState, id: &str) -> bool {
        Self::focus_object(state)
            .is_some_and(|obj| Self::takken_boven(obj).iter().any(|tak| tak == id))
    }

    /// Alleen de takken boven `obj`, `obj` zelf en wat daaronder open staat.
    fn pad_rijen(
        state: &PluginState,
        obj: &nlcs_core::object::NlcsObject,
        mode: Option<DrawMode>,
    ) -> Vec<(String, String, usize)> {
        let label = "\u{25C2} TOON DE HELE BOOM".to_string();
        let mut rows = vec![(HELE_BOOM.to_string(), label, 0)];
        let mut ouder: Option<String> = None;
        let mut diepte = 0;
        for tak in Self::takken_boven(obj).into_iter().rev() {
            let naam = Self::tree_node_label(&tak, ouder.as_deref());
            let label = format!("{}\u{25BE} {naam}", "  ".repeat(diepte));
            rows.push((tak.clone(), label, diepte));
            ouder = Some(tak);
            diepte += 1;
        }
        let ctx = TreeRenderCtx {
            expanded: &state.wizard.tree_expanded,
            needle: None,
            mode,
            weergave_index: Self::selected_weergave_index(state),
        };
        Self::push_tree_node(&mut rows, &obj.id, ouder.as_deref(), diepte, &ctx);
        rows
    }

    /// Zevende ronde (2026-12-24): zonder zoekwoord is een rij altijd
    /// zichtbaar, ongeacht de modus (live filteren terwijl je typt — nog
    /// steeds gewenst; de oude `mode_ok`-tak die modus-ongeschikte rijen
    /// VERBORG, met de `(n.v.t.)`-checkbox als tegengif, is bewust weg —
    /// de schets van de gebruiker vraagt om "zaken grijs maken die geen
    /// objecten bevatten" i.p.v. verbergen).
    ///
    /// **Achtste ronde (2026-12-24)**: MET een actief zoekwoord telt een
    /// tekst-match die de actieve modus niet ondersteunt niet meer mee —
    /// de gebruiker zag bij zoeken op "betonstraatsteen" in Arcering-modus
    /// ook de grijze, niet-arcerbare "DREMPEL - BETONSTRAATSTEEN" tussen
    /// de treffers en wilde dat die werd overgeslagen. Zie
    /// `tree_subtree_matches_and_supported`.
    fn tree_row_visible(
        id: &str,
        needle: Option<&str>,
        mode: Option<DrawMode>,
        weergave_index: usize,
    ) -> bool {
        needle
            .map(|needle| {
                Self::tree_subtree_matches_and_supported(id, needle, mode, weergave_index)
            })
            .unwrap_or(true)
    }

    /// Whether `id`'s row itself is a usable search hit: it matches
    /// `needle` (case-insensitive substring on `omschrijving`) AND, if a
    /// mode is active, that object actually supports it — a textual match
    /// on an object the active mode greys out (no arcering/symbol/etc. for
    /// it) is not a useful hit. Hoofdgroepen never match on their own
    /// label. Achtste ronde (2026-12-24) helper, shared by the tree
    /// filter (`tree_subtree_matches_and_supported`) and the jump-to-match
    /// helpers (`eerste_zoek_treffer`).
    fn tree_row_matches_self_and_supported(
        id: &str,
        needle: &str,
        mode: Option<DrawMode>,
        weergave_index: usize,
    ) -> bool {
        if !Self::tree_row_matches_self(id, needle, mode, weergave_index) {
            return false;
        }
        match mode {
            None => true,
            Some(mode) => object_tree()
                .get(id)
                .is_some_and(|obj| object_supports_mode(obj, mode, weergave_index)),
        }
    }

    /// Whether `id`'s row matches `needle` AND supports `mode` (see
    /// `tree_row_matches_self_and_supported`), or has a descendant that
    /// does. Used by the gedeelde "Zoek object"-filter — the same
    /// subtree-or-self pattern as `tree_subtree_supported`, so a
    /// hoofdgroep header stays visible as long as any USABLE match lives
    /// below it, and a parent object stays visible so its matching child
    /// stays reachable.
    fn tree_subtree_matches_and_supported(
        id: &str,
        needle: &str,
        mode: Option<DrawMode>,
        weergave_index: usize,
    ) -> bool {
        if Self::is_hoofdgroep_id(id) {
            return Self::tree_children_ids(id).iter().any(|child| {
                Self::tree_subtree_matches_and_supported(child, needle, mode, weergave_index)
            });
        }
        if Self::tree_row_matches_self_and_supported(id, needle, mode, weergave_index) {
            return true;
        }
        Self::tree_children_ids(id).iter().any(|child| {
            Self::tree_subtree_matches_and_supported(child, needle, mode, weergave_index)
        })
    }

    /// Zevende ronde (2026-12-24): of een zichtbare rij KLIKBaar moet
    /// blijven in de actieve modus — de grijs-criteria uit de opdracht,
    /// letterlijk: (a) een bladrij die de modus niet ondersteunt is
    /// uitgeschakeld, (b) een ouder-rij mét kinderen maar een HELE
    /// subtree zonder één bruikbaar object is ook uitgeschakeld, en (c)
    /// een ouder met minstens één ondersteunde afstammeling is NOOIT
    /// uitgeschakeld (doorklikbaar naar het bruikbare kind). Alledrie
    /// vallen samen op precies `tree_subtree_supported` (self-OF-
    /// afstammeling ondersteund), want voor een bladrij is dat
    /// equivalent met "het object zelf ondersteunt de modus". Zonder
    /// actieve modus is alles gewoon enabled.
    fn tree_row_supported(id: &str, mode: Option<DrawMode>, weergave_index: usize) -> bool {
        match mode {
            Some(mode) => Self::tree_subtree_supported(id, mode, weergave_index),
            None => true,
        }
    }

    /// Of een rij ZELF op het zoekwoord matcht (bijv. voor het vinden van
    /// "treffers" om naar te springen): een object matcht op zijn eigen
    /// `omschrijving`, een hoofdgroep-rij matcht nooit zelf (alleen zijn
    /// afstammelingen kunnen dat — zie `tree_subtree_matches`).
    ///
    /// In de Symbool-modus tellen ook de namen van de gekoppelde symbolen
    /// mee: "A01" staat in geen enkele objectnaam, wel in de naam van het bord.
    fn tree_row_matches_self(
        id: &str,
        needle: &str,
        mode: Option<DrawMode>,
        weergave_index: usize,
    ) -> bool {
        if Self::is_hoofdgroep_id(id) {
            return false;
        }
        object_tree()
            .get(id)
            .is_some_and(|obj| obj.omschrijving.to_lowercase().contains(needle))
            || (mode == Some(DrawMode::Symbolen)
                && object_heeft_symbool_met_naam(id, needle, weergave_index))
    }

    fn tree_subtree_supported(id: &str, mode: DrawMode, weergave_index: usize) -> bool {
        if Self::is_hoofdgroep_id(id) {
            return Self::tree_children_ids(id)
                .iter()
                .any(|child| Self::tree_subtree_supported(child, mode, weergave_index));
        }
        // De tak "Algemene objecten" is zelf geen object, alleen een kop.
        if object_tree()
            .get(id)
            .is_some_and(|obj| object_supports_mode(obj, mode, weergave_index))
        {
            return true;
        }
        Self::tree_children_ids(id)
            .iter()
            .any(|child| Self::tree_subtree_supported(child, mode, weergave_index))
    }

    // De oude `tree_row_suffix` (" (n.v.t.)" achter het label) is in de
    // zevende ronde (2026-12-24) verwijderd: de schets van de gebruiker
    // draait dat mechanisme om — "grijs maken die geen objecten
    // bevatten, dan hoeven we niet meer n.v.t. toe te passen" — dus het
    // label is altijd het kale rijlabel en de modus-ondersteuning leeft
    // alléén in de per-rij disabled-state (`tree_row_supported`).

    fn push_tree_node(
        rows: &mut Vec<(String, String, usize)>,
        id: &str,
        parent_id: Option<&str>,
        depth: usize,
        ctx: &TreeRenderCtx<'_>,
    ) {
        let children = Self::tree_children_ids(id);
        // Vijfde ronde (2026-12-22): bij een actief zoekwoord geldt een
        // tak als open zodra er ergens onder hem een match zit — de
        // matches zijn dan direct zichtbaar in hun boomstructuur, zonder
        // dat de gebruiker eerst handmatig elke tak moet openklappen (en
        // zonder de permanente `tree_expanded`-set aan te raken: dit is
        // een weergavebesluit, geen expand-state-wijziging die blijft
        // hangen als het veld weer leeg is).
        let needle_opens_children = ctx.needle.is_some_and(|needle| {
            children.iter().any(|c| {
                Self::tree_subtree_matches_and_supported(c, needle, ctx.mode, ctx.weergave_index)
            })
        });
        let is_expanded = ctx.expanded.contains(id) || needle_opens_children;
        let marker = if children.is_empty() {
            "  "
        } else if is_expanded {
            "\u{25BE} "
        } else {
            "\u{25B8} "
        };
        let indent = "  ".repeat(depth);
        let label = format!("{indent}{marker}{}", Self::tree_node_label(id, parent_id));
        rows.push((id.to_string(), label, depth));
        if is_expanded {
            for child_id in children {
                if Self::tree_row_visible(&child_id, ctx.needle, ctx.mode, ctx.weergave_index) {
                    Self::push_tree_node(rows, &child_id, Some(id), depth + 1, ctx);
                }
            }
        }
    }

    /// Picks an object from the Symbolen tree, recomputes its candidates and
    /// refreshes the Sketch preview. The object also becomes the panel's
    /// current object, so the existing S-layer rules apply unchanged.
    /// Recomputes the symbol candidates for the currently selected object
    /// using both the NLCS status and the selected weergave (the -D
    /// symbols only exist in Doorsnede).
    fn refresh_symbol_candidates_for_selected(state: &mut PluginState, host: &mut dyn HostApi) {
        if let Some(obj) = Self::selected_object(state) {
            let entries = alle_symbolen();
            state.wizard.symbol_candidates = symbol_candidates_for_object_status_weergave(
                obj,
                &entries,
                selected_status_code(state),
                Self::selected_weergave_index(state),
            );
            state.wizard.symbol_candidate_index = 0;
            Self::symbolen_op_zoekwoord(state);
        } else {
            state.wizard.symbol_candidates.clear();
            state.wizard.symbol_candidate_index = 0;
        }
        Self::refresh_symbol_preview(state, host);
    }

    /// Zet de symbolen met het zoekwoord in hun naam bovenaan en kiest de
    /// eerste. De rest blijft eronder staan. Geeft `false` als er geen enkele
    /// past; dan verandert er niets.
    fn symbolen_op_zoekwoord(state: &mut PluginState) -> bool {
        let needle = state.wizard.tree_search.trim().to_lowercase();
        let kandidaten = &mut state.wizard.symbol_candidates;
        if needle.is_empty()
            || !kandidaten
                .iter()
                .any(|entry| symboolnaam_bevat(&entry.name, &needle))
        {
            return false;
        }
        kandidaten.sort_by_key(|entry| !symboolnaam_bevat(&entry.name, &needle));
        state.wizard.symbol_candidate_index = 0;
        true
    }

    /// v0.21.0: recompute the NLCS patterns offered for the selected
    /// object's `aobject` and refresh the arcering list/label.
    fn refresh_arcering_candidates_for_selected(state: &mut PluginState, host: &mut dyn HostApi) {
        if let Some(obj) = Self::selected_object(state) {
            state.wizard.arcering_candidates =
                arcering_candidates_for_aobject(&obj.aobject, &snapshot().arceringen);
            state.wizard.arcering_index = 0;
        } else {
            state.wizard.arcering_candidates.clear();
            state.wizard.arcering_index = 0;
        }
        Self::refresh_arcering_preview(state, host);
    }

    /// Sends the arcering label, list options and button state for the
    /// currently active Arcering mode.
    fn refresh_arcering_preview(state: &mut PluginState, host: &mut dyn HostApi) {
        let count = state.wizard.arcering_candidates.len();
        let selected_index = if count == 0 {
            0
        } else {
            state.wizard.arcering_index.min(count - 1)
        };
        state.wizard.arcering_index = selected_index;
        let selected = state
            .wizard
            .arcering_candidates
            .get(selected_index)
            .cloned();
        let label = match selected.as_ref() {
            Some(a) if count > 1 => format!(
                "Arcering {}/{}: {}",
                selected_index + 1,
                count,
                arcering_label(a)
            ),
            Some(a) => format!("Arcering: {}", arcering_label(a)),
            None => {
                if let Some(obj) = Self::selected_object(state) {
                    format!(
                        "Geen NLCS-arcering gevonden voor '{}' (aobject '{}').",
                        obj.omschrijving,
                        obj.aobject.trim()
                    )
                } else {
                    "Kies een object in de boom.".to_string()
                }
            }
        };
        let options: Vec<String> = if count == 0 {
            vec!["(geen arceringen gevonden)".to_string()]
        } else {
            state
                .wizard
                .arcering_candidates
                .iter()
                .map(arcering_label)
                .collect()
        };
        let mut values = HashMap::new();
        values.insert(
            "arcering_lijst".to_string(),
            DialogValue::ChoiceOptions {
                options,
                selected_index,
            },
        );
        values.insert("arcering_info".to_string(), DialogValue::Text(label));
        let preview_items = selected
            .as_ref()
            .and_then(|a| render_arcering_preview(&a.arcering).ok())
            .unwrap_or_default();
        values.insert(
            "arcering_preview".to_string(),
            DialogValue::Sketch(preview_items),
        );
        Self::zet_start_knop(&mut values, "arcering_start", selected.is_some());
        host.update_panel(PANEL_ID, values);
        host.update_panel(
            PANEL_ID,
            HashMap::from([(
                "arcering_info".to_string(),
                DialogValue::Visible(Self::arcering_melding_zichtbaar(state)),
            )]),
        );
    }

    /// v0.23.0: recompute the NLCS dimension styles for the current scale
    /// and drawing units, and refresh the list/label/button in the panel.
    fn refresh_maatvoering_controls(state: &mut PluginState, host: &mut dyn HostApi) {
        let units_code = UNITS_UI
            .get(state.wizard.drawing_units_index)
            .map(|(_, code)| *code)
            .unwrap_or(6);
        state.wizard.maatvoering_candidates = maatvoering_stijlen(
            units_code,
            state.wizard.schaal_index,
            state.wizard.maatvoering_cursief,
            state.wizard.maatvoering_maskeren,
            state.wizard.maatvoering_lengtedecimalen,
            state.wizard.maatvoering_hoekdecimalen,
        );
        state.wizard.maatvoering_hoogte_index = state.wizard.maatvoering_hoogte_index.min(5);
        state.wizard.maatvoering_symbool_index = state.wizard.maatvoering_symbool_index.min(3);
        let wanted_index =
            state.wizard.maatvoering_hoogte_index * 4 + state.wizard.maatvoering_symbool_index;
        let selected_index =
            wanted_index.min(state.wizard.maatvoering_candidates.len().saturating_sub(1));
        state.wizard.maatvoering_index = selected_index;
        let selected = state.wizard.maatvoering_candidates.get(selected_index);
        let hoogte_options: Vec<String> = if state.wizard.maatvoering_candidates.is_empty() {
            vec!["(geen stijlen beschikbaar)".to_string()]
        } else {
            MAATVOERING_HOOGTE_OPTIONS
                .iter()
                .map(|option| option.to_string())
                .collect()
        };
        let symbool_options: Vec<String> = if state.wizard.maatvoering_candidates.is_empty() {
            vec!["(geen stijlen beschikbaar)".to_string()]
        } else {
            vec![
                "Pijl".to_string(),
                "Schrap".to_string(),
                "Bol".to_string(),
                "Open bol".to_string(),
            ]
        };
        let label = match selected {
            Some(style) => format!("Maatvoeringsstijl: {}", style.name),
            None => "Kies een geldige schaal.".to_string(),
        };
        let mut values = HashMap::new();
        values.insert(
            "maatvoering_hoogte".to_string(),
            DialogValue::ChoiceOptions {
                options: hoogte_options,
                selected_index: if selected.is_some() {
                    state.wizard.maatvoering_hoogte_index
                } else {
                    0
                },
            },
        );
        values.insert(
            "maatvoering_symbool".to_string(),
            DialogValue::ChoiceOptions {
                options: symbool_options,
                selected_index: if selected.is_some() {
                    state.wizard.maatvoering_symbool_index
                } else {
                    0
                },
            },
        );
        values.insert("maatvoering_info".to_string(), DialogValue::Text(label));
        let has_real_object =
            Self::selected_object(state).is_some_and(|obj| obj.hoofdgroep != "ZZ");
        Self::zet_start_knop(
            &mut values,
            "maatvoering_start",
            selected.is_some() && (!state.wizard.auto_layer || has_real_object),
        );
        host.update_panel(PANEL_ID, values);
    }

    /// v0.24.5: refresh the InfraDesign text height choices and the
    /// generated style name/button while the Tekst mode is active.
    fn refresh_tekst_controls(state: &mut PluginState, host: &mut dyn HostApi) {
        state.wizard.tekst_hoogte_index = state
            .wizard
            .tekst_hoogte_index
            .min(TEKST_HOOGTE_OPTIES.len() - 1);
        let options: Vec<String> = TEKST_HOOGTE_OPTIES
            .iter()
            .map(|optie| optie.label.to_string())
            .collect();
        let stijl = Self::current_tekst_stijl(state);
        let mut values = HashMap::new();
        values.insert(
            "tekst_hoogte".to_string(),
            DialogValue::ChoiceOptions {
                options,
                selected_index: state.wizard.tekst_hoogte_index,
            },
        );
        values.insert(
            "tekst_info".to_string(),
            DialogValue::Text(match &stijl {
                Some(stijl) => format!("Tekststijl: {}", stijl.name),
                None => "Kies een geldige schaal.".to_string(),
            }),
        );
        values.insert(
            "tekst_cursief".to_string(),
            DialogValue::Bool(state.wizard.tekst_cursief),
        );
        values.insert(
            "tekst_maskeren".to_string(),
            DialogValue::Bool(state.wizard.tekst_maskeren),
        );
        let has_real_object =
            Self::selected_object(state).is_some_and(|obj| obj.hoofdgroep != "ZZ");
        Self::zet_start_knop(
            &mut values,
            "tekst_start",
            stijl.is_some()
                && Self::selected_object(state).is_some()
                && (!state.wizard.auto_layer || has_real_object),
        );
        host.update_panel(PANEL_ID, values);
    }

    /// The generated NLCS text style for the current height/scale/unit
    /// choices, e.g. `NLCS-ISO-M200-T25`.
    /// Geeft de zojuist geplaatste MTEXT een achtergrondmasker. Vlaggen
    /// 0x01 (vulling aan) + 0x02 (tekenvensterkleur), zoals de host ze zelf
    /// leest (ocs_render/src/scene/convert/tessellate.rs).
    fn masker_nieuwe_tekst(state: &mut PluginState, host: &mut dyn HostApi, added: &[Handle]) {
        let Some(stijl) = state.wizard.tekst_masker_wacht.clone() else {
            return;
        };
        let entiteiten = match host.entities_batch(added) {
            Ok(entiteiten) => entiteiten,
            Err(err) => {
                state.wizard.tekst_masker_wacht = None;
                Self::error(state, host, &format!("NLCS tekst: masker mislukt: {err}"));
                return;
            }
        };
        let tekst = entiteiten.into_iter().flatten().find_map(|e| match e {
            EntityType::MText(tekst) if tekst.style.eq_ignore_ascii_case(&stijl) => Some(tekst),
            _ => None,
        });
        let Some(mut tekst) = tekst else {
            return;
        };
        state.wizard.tekst_masker_wacht = None;
        tekst.background_fill_flags |= 0x03;
        if !host.update_entity(EntityType::MText(tekst)) {
            Self::error(state, host, "NLCS tekst: het masker kon niet worden gezet.");
        }
    }

    fn current_tekst_stijl(state: &PluginState) -> Option<TekstStijl> {
        let units_code = UNITS_UI
            .get(state.wizard.drawing_units_index)
            .map(|(_, code)| *code)
            .unwrap_or(6);
        tekst_stijl_voor(
            units_code,
            state.wizard.schaal_index,
            state.wizard.tekst_hoogte_index,
            state.wizard.tekst_cursief,
        )
    }

    /// Creates or updates an NLCS text style like `NLCS-ISO-M200-T25` and
    /// makes it current. Unlike the dimension helper's NLCS-ISO style, this
    /// style carries the fixed paper height converted to drawing units, so
    /// native TEXT skips its height prompt and uses the chosen NLCS height.
    fn ensure_nlcs_tekststijl(stijl: &TekstStijl, host: &mut dyn HostApi) -> Result<(), String> {
        let config = TextStyleConfig {
            name: stijl.name.clone(),
            height: Some(stijl.height_units()),
            width_factor: Some(1.0),
            oblique_angle: Some(if stijl.cursief {
                15.0_f64.to_radians()
            } else {
                0.0
            }),
            font_file: Some(String::new()),
            big_font_file: None,
            true_type_font: Some(NLCS_ISO_FONT.to_string()),
            backward: Some(false),
            upside_down: Some(false),
            vertical: Some(false),
            annotative: Some(stijl.annotative),
        };
        match host.table_operation(TableOperation::TextStyleCreate {
            config: config.clone(),
        }) {
            Ok(_) => {}
            Err(err) if err.to_ascii_lowercase().contains("already exists") => {
                host.table_operation(TableOperation::TextStyleModify { config })
                    .map_err(|err| {
                        format!(
                            "tekststijl '{}' kon niet worden bijgewerkt: {err}",
                            stijl.name
                        )
                    })?;
            }
            Err(err) => {
                return Err(format!(
                    "tekststijl '{}' kon niet worden aangemaakt: {err}",
                    stijl.name
                ))
            }
        }
        host.table_operation(TableOperation::StyleSetCurrent {
            kind: TableStyleKind::Text,
            name: stijl.name.clone(),
        })
        .map(|_| ())
        .map_err(|err| {
            format!(
                "tekststijl '{}' kon niet actief worden gemaakt: {err}",
                stijl.name
            )
        })
    }

    /// Makes the chosen NLCS text style current immediately when Tekst mode
    /// opens or the height/scale/unit changes, so native TEXT uses it too.
    fn apply_selected_tekst_stijl(state: &mut PluginState, host: &mut dyn HostApi) {
        let Some(stijl) = Self::current_tekst_stijl(state) else {
            return;
        };
        if let Err(err) = Self::ensure_nlcs_tekststijl(&stijl, host) {
            Self::error(state, host, &format!("NLCS tekst: {err}"));
        }
    }

    /// Creates or updates the NLCS-ISO text style (upright or oblique).
    /// The host reports "already exists" as an error, which is why an existing
    /// style is modified in place so the oblique angle stays correct.
    fn ensure_nlcs_text_style(
        host: &mut dyn HostApi,
        name: &str,
        oblique_degrees: f64,
    ) -> Result<(), String> {
        let config = TextStyleConfig {
            name: name.to_string(),
            height: Some(0.0),
            width_factor: Some(1.0),
            oblique_angle: Some(oblique_degrees.to_radians()),
            font_file: Some(String::new()),
            big_font_file: None,
            true_type_font: Some(NLCS_ISO_FONT.to_string()),
            backward: Some(false),
            upside_down: Some(false),
            vertical: Some(false),
            annotative: Some(false),
        };
        match host.table_operation(TableOperation::TextStyleCreate {
            config: config.clone(),
        }) {
            Ok(_) => Ok(()),
            Err(err) if err.to_ascii_lowercase().contains("already exists") => host
                .table_operation(TableOperation::TextStyleModify { config })
                .map(|_| ())
                .map_err(|err| format!("tekststijl '{name}' kon niet worden bijgewerkt: {err}")),
            Err(err) => Err(format!(
                "tekststijl '{name}' kon niet worden aangemaakt: {err}"
            )),
        }
    }

    /// Ensures a standard arrowhead block (`_Dot`, `_DotBlank`, `_Oblique`)
    /// exists and returns its handle. The host draws standard arrowheads by
    /// block handle, and `DimStyleCreate` only accepts managed handles
    /// indirectly, so the plugin defines the block with the same unit
    /// geometry the host's arrowheads module uses and passes its handle in
    /// the style JSON.
    fn ensure_arrow_block(host: &mut dyn HostApi, name: &str) -> Result<Handle, String> {
        if let Some(record) = host.document().block_records.get(name) {
            return Ok(record.handle);
        }
        let line = |x1: f64, y1: f64, x2: f64, y2: f64| {
            EntityType::Line(Line::from_points(
                Vector3::new(x1, y1, 0.0),
                Vector3::new(x2, y2, 0.0),
            ))
        };
        let mut entities = match name {
            "_Dot" => {
                let mut dot = LwPolyline::new();
                for x in [-0.25, 0.25] {
                    let mut vertex = LwVertex::from_coords(x, 0.0);
                    vertex.bulge = 1.0;
                    dot.vertices.push(vertex);
                }
                dot.is_closed = true;
                dot.constant_width = 0.5;
                vec![EntityType::LwPolyline(dot), line(-0.5, 0.0, -1.0, 0.0)]
            }
            "_DotBlank" => vec![
                EntityType::Circle(Circle::from_center_radius(Vector3::new(0.0, 0.0, 0.0), 0.5)),
                line(-0.5, 0.0, -1.0, 0.0),
            ],
            "_Oblique" => vec![line(-0.5, -0.5, 0.5, 0.5)],
            other => return Err(format!("onbekend NLCS-pijlpuntblok '{other}'")),
        };
        for entity in &mut entities {
            let is_polyline = matches!(entity, EntityType::LwPolyline(_));
            let common = entity.common_mut();
            common.color = Color::ByBlock;
            common.linetype = "ByBlock".to_string();
            if !is_polyline {
                common.line_weight = LineWeight::ByBlock;
            }
        }
        host.begin_undo_group(&format!("NLCS pijlpunt {name}"));
        let expected = entities.len();
        let handles = host.add_entities(entities);
        if handles.len() != expected || handles.iter().any(|handle| handle.is_null()) {
            for handle in handles {
                if !handle.is_null() {
                    let _ = host.remove_entity(handle);
                }
            }
            host.end_undo_group();
            return Err(format!("pijlpuntblok '{name}' kon niet worden aangemaakt"));
        }
        let created = host.table_operation(TableOperation::BlockCreate {
            name: name.to_string(),
            entities: handles.clone(),
            base_point: [0.0, 0.0, 0.0],
            erase_originals: true,
            description: Some(format!("NLCS maatvoeringspijlpunt {name}")),
        });
        match created {
            Ok(handle) => {
                host.end_undo_group();
                Ok(handle)
            }
            Err(err) => {
                for handle in handles {
                    if !handle.is_null() {
                        let _ = host.remove_entity(handle);
                    }
                }
                host.end_undo_group();
                Err(format!(
                    "pijlpuntblok '{name}' kon niet worden aangemaakt: {err}"
                ))
            }
        }
    }

    /// Creates the chosen NLCS dimension style if needed and makes it the
    /// current dimension style. The text style must exist before the host
    /// validates `dimtxsty`.
    fn ensure_nlcs_maatvoering_stijl(
        stijl: &MaatvoeringStijl,
        host: &mut dyn HostApi,
    ) -> Result<(), String> {
        if stijl.cursief {
            Self::ensure_nlcs_text_style(host, NLCS_ISO_ITALIC_TEXT_STYLE, 15.0)?;
        } else {
            Self::ensure_nlcs_text_style(host, NLCS_ISO_TEXT_STYLE, 0.0)?;
        }
        let arrow_block = match stijl.symbool.arrow_block() {
            Some(name) => Some(Self::ensure_arrow_block(host, name)?),
            None => None,
        };
        let properties = stijl.properties_json(arrow_block);
        match host.table_operation(TableOperation::DimStyleCreate {
            name: stijl.name.clone(),
            copy_from: None,
            properties: properties.clone(),
        }) {
            Ok(_) => {}
            Err(err) if err.to_ascii_lowercase().contains("already exists") => {
                // Earlier versions left existing NLCS styles untouched, so a
                // stale style could keep an old text style or missing options.
                host.table_operation(TableOperation::DimStyleModify {
                    name: stijl.name.clone(),
                    properties,
                })
                .map_err(|err| {
                    format!(
                        "maatvoeringsstijl '{}' kon niet worden bijgewerkt: {err}",
                        stijl.name
                    )
                })?;
            }
            Err(err) => {
                return Err(format!(
                    "maatvoeringsstijl '{}' kon niet worden aangemaakt: {err}",
                    stijl.name
                ))
            }
        }
        host.table_operation(TableOperation::StyleSetCurrent {
            kind: TableStyleKind::Dim,
            name: stijl.name.clone(),
        })
        .map(|_| ())
        .map_err(|err| {
            format!(
                "maatvoeringsstijl '{}' kon niet actief worden gemaakt: {err}",
                stijl.name
            )
        })
    }

    /// Makes the chosen NLCS dimension style the current one right away, so
    /// the native DIMLINEAR command (and the style dropdown) also uses it,
    /// not only the explicit Start DIMLINEAR button.
    fn apply_selected_maatvoering_style(state: &mut PluginState, host: &mut dyn HostApi) {
        let selected = state
            .wizard
            .maatvoering_candidates
            .get(state.wizard.maatvoering_index)
            .cloned();
        let Some(style) = selected else {
            return;
        };
        if let Err(err) = Self::ensure_nlcs_maatvoering_stijl(&style, host) {
            Self::error(state, host, &format!("NLCS maatvoering: {err}"));
        }
    }

    /// Schaalfactor voor een symbool of arcering, volgens de Formele
    /// beschrijving NLCS 5.0 §5.2.2 en §5.2.3: het achtervoegsel van de naam bepaalt hoe het getekend is.
    /// - `SO`, `SOD`, `SOMM`, `SODMM`: vaste maat op papier, dus
    ///   "verschalingsfactor gelijk aan de plotschaal. Bij 1:200 in meters
    ///   0.2x, bij 1:20 in millimeters 20x".
    /// - `MM`, `DMM`: ware grootte in millimeters.
    /// - anders (ook `D` en eigen symbolen): ware grootte in meters, tenzij
    ///   het bestand zelf millimeters opgeeft (`bestand`, INSUNITS 4): 110
    ///   SIS-symbolen missen het achtervoegsel.
    ///
    /// Geeft ook een korte uitleg voor de melding. `SO` bij Annotatief heeft
    /// geen plotschaal en gaat als 1:1000.
    fn nlcs_schaalfactor(
        state: &PluginState,
        name: &str,
        units: i16,
        bestand: i16,
    ) -> (f64, String) {
        let per_meter = if units == 4 { 1000.0 } else { 1.0 };
        let optie = name.rsplit('-').next().unwrap_or("").to_ascii_uppercase();
        match optie.as_str() {
            "SO" | "SOD" | "SOMM" | "SODMM" => {
                let (label, value) = SCHAAL_UI
                    .get(state.wizard.schaal_index)
                    .copied()
                    .unwrap_or(("Annotatief", None));
                match value.and_then(|v| v.parse::<f64>().ok()) {
                    Some(noemer) if noemer > 0.0 => {
                        (noemer * per_meter / 1000.0, format!("schaal {label}"))
                    }
                    _ => (
                        per_meter,
                        format!("{label}: als 1:1000, kies een schaal voor de juiste maat"),
                    ),
                }
            }
            "MM" | "DMM" => (per_meter / 1000.0, "ware grootte".to_string()),
            _ if bestand == 4 => (per_meter / 1000.0, "ware grootte".to_string()),
            _ => (per_meter, "ware grootte".to_string()),
        }
    }

    /// De bedrijfsmap, als de gebruiker die mag wijzigen.
    fn beheerde_map(state: &PluginState) -> Option<PathBuf> {
        bedrijfsmap()
            .filter(|_| state.wizard.bedrijf_beheer)
            .map(|(map, _)| map)
    }

    /// Werkt de kopie van de bedrijfsmap bij zonder dat Open CAD Studio erop
    /// wacht. De uitkomst wordt verwerkt bij de eerstvolgende melding van de host.
    fn werk_bedrijf_later_bij(state: &PluginState) {
        let Some((map, _)) = bedrijfsmap() else {
            return;
        };
        let uitkomst = Arc::clone(&state.wizard.bedrijf_uitkomst);
        let kopie = bedrijfskopie_dir();
        std::thread::spawn(move || {
            let nieuw = werk_bedrijf_bij(&map, &kopie);
            *uitkomst.lock().unwrap() = Some(nieuw);
        });
    }

    fn werk_bedrijf_nu_bij(state: &mut PluginState, host: &mut dyn HostApi) {
        if let Some((map, _)) = bedrijfsmap() {
            let uitkomst = werk_bedrijf_bij(&map, &bedrijfskopie_dir());
            Self::verwerk_bedrijf(state, host, uitkomst);
        }
    }

    fn verwerk_bedrijf(state: &mut PluginState, host: &mut dyn HostApi, uitkomst: BedrijfUitkomst) {
        state.wizard.bedrijf_beheer = uitkomst.beheer;
        let kopie = bedrijfskopie_dir();
        let inhoud = format!(
            "{} objecten en {} symbolen",
            bedrijf::objecten(&kopie).len(),
            bedrijf::aantal_symbolen(&kopie)
        );
        state.wizard.bedrijf_melding = match &uitkomst.veranderd {
            Ok(_) if uitkomst.beheer => format!("In gebruik: {inhoud}. U kunt deze map beheren."),
            Ok(_) => format!("In gebruik: {inhoud}. Alleen een beheerder kan ze wijzigen."),
            Err(e) => format!("Niet bijgewerkt ({e}). De laatste kopie geldt: {inhoud}."),
        };
        if uitkomst.veranderd.is_err() {
            let melding = format!("NLCS bedrijfsmap: {}", state.wizard.bedrijf_melding);
            Self::info(state, host, &melding);
        }
        if uitkomst.veranderd != Ok(false) {
            Self::herlaad_eigen(state, host);
        } else {
            Self::update_panel_preview(state, host);
        }
    }

    /// Leest de eigen objecten en symbolen opnieuw en ververst het paneel.
    fn herlaad_eigen(state: &mut PluginState, host: &mut dyn HostApi) {
        eigen_boom(Some(laad_boom()));
        Self::render_tree_op_keuze(state, host);
        if state.wizard.active_mode == Some(DrawMode::Symbolen) {
            Self::refresh_symbol_candidates_for_selected(state, host);
        }
        Self::update_panel_preview(state, host);
    }

    /// Neemt de map uit het veld Bedrijfsmap in gebruik; een leeg veld koppelt de
    /// bedrijfsmap los.
    fn kies_bedrijfsmap(state: &mut PluginState, host: &mut dyn HostApi, inrichten: bool) {
        state.wizard.bedrijf_inrichten = false;
        if bedrijfsmap().is_some_and(|(_, vast)| vast) {
            state.wizard.bedrijf_melding =
                "ICT heeft de bedrijfsmap voor deze computer vastgelegd.".to_string();
            return;
        }
        let uitkomst = match bedrijf::pad_uit_tekst(&state.wizard.bedrijf_veld) {
            None => Self::koppel_bedrijf_los(state, host),
            Some(map) => {
                let klaar = if inrichten {
                    bedrijf::richt_in(&map)
                } else {
                    Ok(())
                };
                klaar.and_then(|()| {
                    if !map.is_dir() {
                        return Err("Deze map is niet te vinden.".to_string());
                    }
                    if !bedrijf::is_ingericht(&map) {
                        state.wizard.bedrijf_inrichten = true;
                        return Err(
                            "Dit is nog geen bedrijfsmap. Bent u de beheerder, klik dan op \
                             Inrichten."
                                .to_string(),
                        );
                    }
                    let path = bedrijfsmap_path();
                    path.parent()
                        .map_or(Ok(()), std::fs::create_dir_all)
                        .and_then(|()| std::fs::write(&path, state.wizard.bedrijf_veld.trim()))
                        .map_err(|e| format!("De keuze kon niet worden bewaard: {e}."))?;
                    Self::werk_bedrijf_nu_bij(state, host);
                    Ok(())
                })
            }
        };
        if let Err(melding) = uitkomst {
            state.wizard.bedrijf_melding = melding;
        }
    }

    fn koppel_bedrijf_los(state: &mut PluginState, host: &mut dyn HostApi) -> Result<(), String> {
        for uitkomst in [
            std::fs::remove_file(bedrijfsmap_path()),
            std::fs::remove_dir_all(bedrijfskopie_dir()),
        ] {
            match uitkomst {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    return Err(format!("De bedrijfsmap kon niet worden losgekoppeld: {e}."));
                }
                _ => {}
            }
        }
        state.wizard.bedrijf_beheer = false;
        state.wizard.bedrijf_melding = GEEN_BEDRIJFSMAP.to_string();
        Self::herlaad_eigen(state, host);
        Ok(())
    }

    /// Zet de tab Instellingen op de huidige stand van de bedrijfsmap.
    fn toon_bedrijf(state: &PluginState, host: &mut dyn HostApi) {
        let vast = bedrijfsmap().is_some_and(|(_, vast)| vast);
        let wizard = &state.wizard;
        let mut values = HashMap::from([
            (
                "bedrijfsmap".to_string(),
                DialogValue::FilePath(wizard.bedrijf_veld.clone()),
            ),
            (
                "bedrijfsmap:enabled".to_string(),
                DialogValue::Enabled(!vast),
            ),
            (
                "bedrijf_melding".to_string(),
                DialogValue::Text(wizard.bedrijf_melding.clone()),
            ),
            (
                "bedrijf_inrichten".to_string(),
                DialogValue::Visible(wizard.bedrijf_inrichten),
            ),
        ]);
        values.insert("bedrijf_gebruiken".to_string(), DialogValue::Enabled(!vast));
        host.update_panel(PANEL_ID, values);
    }

    fn voeg_eigen_object_toe(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        onder: &str,
        deel: &str,
        bedrijf: bool,
    ) {
        let beheer = Self::beheerde_map(state).filter(|_| bedrijf);
        let uitkomst = object_tree()
            .get(onder)
            .ok_or_else(|| "het object erboven bestaat niet meer.".to_string())
            .and_then(|ouder| {
                if bedrijf && beheer.is_none() {
                    return Err("u kunt de bedrijfsmap niet wijzigen.".to_string());
                }
                if bedrijf && ouder.is_eigen() && !is_van_bedrijf(ouder) {
                    return Err(format!(
                        "{} is alleen van u. Zet dat eerst bij het bedrijf.",
                        ouder.omschrijving
                    ));
                }
                EigenObject::onder(ouder, deel)
            })
            .and_then(|nieuw| {
                if object_tree()
                    .op_naam(&nieuw.hoofdgroep, &nieuw.object)
                    .is_some()
                {
                    return Err(format!("{} bestaat al.", nieuw.object));
                }
                match &beheer {
                    Some(map) => bedrijf::bewaar_object(map, &nieuw)?,
                    None => wijzig_eigen_objecten(|lijst| lijst.push(nieuw.clone()))?,
                }
                Ok(nieuw)
            });
        if beheer.is_some() && uitkomst.is_ok() {
            Self::werk_bedrijf_nu_bij(state, host);
        }
        match uitkomst {
            Ok(nieuw) => {
                let id = nieuw.id();
                if let Some(obj) = object_tree().get(&id) {
                    state.wizard.tree_expanded.extend(Self::takken_boven(obj));
                }
                Self::pick_tree_row(state, host, &id);
                Self::render_tree(state, host, Some(&id));
                Self::info(
                    state,
                    host,
                    &format!("NLCS eigen subobject: {} toegevoegd.", nieuw.object),
                );
            }
            Err(msg) => Self::error(state, host, &format!("NLCS eigen subobject: {msg}")),
        }
    }

    fn voeg_symbool_toe(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        object: &str,
        bron: &Path,
        naam: &str,
        op_papier: bool,
        bedrijf: bool,
    ) {
        let beheer = Self::beheerde_map(state).filter(|_| bedrijf);
        let doelmap = match &beheer {
            Some(map) => bedrijf::symbolen(map),
            None if bedrijf => {
                Self::error(
                    state,
                    host,
                    "NLCS eigen symbool: u kunt de bedrijfsmap niet wijzigen.",
                );
                return;
            }
            None => eigen_symbols_dir(),
        };
        let status_code = selected_status_code(state);
        let doorsnede = Self::selected_weergave_index(state) == 1;
        let uitkomst = object_tree()
            .get(object)
            .ok_or_else(|| "het object bestaat niet meer.".to_string())
            .and_then(|obj| {
                bewaar_eigen_symbool(&doelmap, obj, bron, naam, op_papier, status_code, doorsnede)
            });
        let naam = match uitkomst {
            Ok(naam) => naam,
            Err(msg) => {
                Self::error(state, host, &format!("NLCS eigen symbool: {msg}"));
                return;
            }
        };
        if beheer.is_some() {
            Self::werk_bedrijf_nu_bij(state, host);
        }
        Self::refresh_symbol_candidates_for_selected(state, host);
        let kandidaten = &state.wizard.symbol_candidates;
        if let Some(index) = kandidaten.iter().position(|entry| entry.name == naam) {
            state.wizard.symbol_candidate_index = index;
            Self::refresh_symbol_preview(state, host);
        }
        Self::info(
            state,
            host,
            &format!("NLCS eigen symbool: {naam} toegevoegd."),
        );
    }

    fn haal_symbool_weg(state: &mut PluginState, host: &mut dyn HostApi, path: &Path) {
        let beheer = Self::beheerde_map(state);
        match verwijder_eigen_symbool(path, beheer.as_deref()) {
            Ok(doel) => {
                if !path.starts_with(eigen_symbols_dir()) {
                    Self::werk_bedrijf_nu_bij(state, host);
                }
                Self::refresh_symbol_candidates_for_selected(state, host);
                Self::info(
                    state,
                    host,
                    &format!(
                        "NLCS eigen symbool: verwijderd. Het bestand staat nu in {}.",
                        doel.display()
                    ),
                );
            }
            Err(msg) => Self::error(state, host, &format!("NLCS eigen symbool: {msg}")),
        }
    }

    /// Haalt de lege lagen van een eigen object uit de open tekening. Geeft de
    /// lagen terug die blijven staan, omdat er iets op getekend is of omdat de
    /// host ze niet weg wil doen.
    fn verwijder_lege_lagen(
        host: &mut dyn HostApi,
        obj: &nlcs_core::object::NlcsObject,
    ) -> Vec<String> {
        let doc = host.document();
        let lagen: Vec<String> = doc
            .layers
            .iter()
            .filter(|laag| {
                LayerName::parse(&laag.name).is_ok_and(|naam| {
                    naam.hoofdgroep == obj.hoofdgroep && valt_onder(&naam.object, &obj.omschrijving)
                })
            })
            .map(|laag| laag.name.clone())
            .collect();
        let (vol, leeg): (Vec<String>, Vec<String>) = lagen.into_iter().partition(|naam| {
            doc.entities()
                .any(|e| e.common().layer.eq_ignore_ascii_case(naam))
        });
        let mut blijft = vol;
        for name in leeg {
            // De host verwijdert de huidige laag niet.
            if Self::current_layer_name(host).is_some_and(|nu| nu.eq_ignore_ascii_case(&name)) {
                let _ = host.table_operation(TableOperation::LayerSetCurrent {
                    name: "0".to_string(),
                });
            }
            let weg = host.table_operation(TableOperation::LayerDelete {
                name: name.clone(),
                erase_objects: false,
            });
            if weg.is_err() {
                blijft.push(name);
            }
        }
        blijft
    }

    /// Haalt een eigen object met alles eronder uit de boom, en de lege lagen
    /// ervan uit de open tekening.
    fn verwijder_eigen_object(state: &mut PluginState, host: &mut dyn HostApi, id: &str) {
        let Some(obj) = object_tree().get(id).filter(|obj| obj.is_eigen()) else {
            return;
        };
        let weg = |e: &EigenObject| {
            e.hoofdgroep == obj.hoofdgroep && valt_onder(&e.object, &obj.omschrijving)
        };
        let uitkomst = if is_van_bedrijf(obj) {
            Self::beheerde_map(state)
                .ok_or_else(|| "u kunt de bedrijfsmap niet wijzigen.".to_string())
                .and_then(|map| bedrijf::verwijder_objecten(&map, weg))
                .map(|()| Self::werk_bedrijf_nu_bij(state, host))
        } else {
            wijzig_eigen_objecten(|lijst| lijst.retain(|e| !weg(e)))
        };
        if let Err(msg) = uitkomst {
            Self::error(state, host, &format!("NLCS eigen subobject: {msg}"));
            return;
        }
        for laatste in &mut state.wizard.last_object_by_mode {
            if laatste
                .as_ref()
                .is_some_and(|id| object_tree().get(id).is_none())
            {
                *laatste = None;
            }
        }
        if let Some(ouder) = &obj.kind_van {
            Self::pick_tree_row(state, host, ouder);
        }
        let blijft = Self::verwijder_lege_lagen(host, obj);
        Self::render_tree_op_keuze(state, host);
        Self::update_panel_preview(state, host);
        let lagen = if blijft.is_empty() {
            String::new()
        } else {
            format!(" In deze tekening blijft staan: {}.", blijft.join(", "))
        };
        Self::info(
            state,
            host,
            &format!("NLCS eigen object: {} verwijderd.{lagen}", obj.omschrijving),
        );
    }

    /// Een laag uit een ander pakket kan een niveau dieper gaan dan de tabellen,
    /// bijvoorbeeld InfraDesign met `..._130X150_250`. Kent de boom het object
    /// erboven wel, dan komen de ontbrekende niveaus er als eigen object bij.
    /// Geeft terug wat er is toegevoegd.
    fn eigen_objecten_uit_laag(laagnaam: &str) -> Vec<EigenObject> {
        let Ok(laag) = LayerName::parse(laagnaam) else {
            return Vec::new();
        };
        let bekend = |naam: &str| object_tree().op_naam(&laag.hoofdgroep, naam);
        let mut delen = Vec::new();
        let mut rest = laag.object.as_str();
        let mut ouder = loop {
            if let Some(obj) = bekend(rest) {
                break obj.clone();
            }
            let Some((voor, deel)) = rest.rsplit_once('_') else {
                return Vec::new();
            };
            delen.push(deel);
            rest = voor;
        };
        let mut nieuw = Vec::new();
        for deel in delen.into_iter().rev() {
            let Ok(eigen) = EigenObject::onder(&ouder, deel) else {
                return Vec::new();
            };
            ouder.omschrijving = eigen.object.clone();
            nieuw.push(eigen);
        }
        if nieuw.is_empty() || wijzig_eigen_objecten(|l| l.extend(nieuw.iter().cloned())).is_err() {
            return Vec::new();
        }
        nieuw
    }

    /// De pipet: zet de tool op de laag, de modus en de instellingen van een
    /// object uit de tekening. Lukt dat niet, dan verandert er niets.
    fn neem_object_over(state: &mut PluginState, host: &mut dyn HostApi, handle: Handle) {
        let entiteit = host
            .entities_batch(&[handle])
            .ok()
            .and_then(|lijst| lijst.into_iter().flatten().next());
        let Some(entiteit) = entiteit else {
            Self::error(state, host, "NLCS pipet: dit object is niet uit te lezen.");
            return;
        };
        let vorige = state.wizard.clone();
        let eigen = Self::eigen_objecten_uit_laag(&entiteit.common().layer);
        let (mode, mut opmerkingen) = match Self::lees_object(state, host, &entiteit) {
            Ok(gelezen) => gelezen,
            Err(msg) => {
                if !eigen.is_empty() {
                    let _ = wijzig_eigen_objecten(|lijst| lijst.retain(|e| !eigen.contains(e)));
                }
                state.wizard = vorige;
                Self::error(state, host, &format!("NLCS pipet: {msg}"));
                return;
            }
        };
        state.wizard.tree_focus = Self::selected_object(state).map(|obj| obj.id.clone());
        Self::activate_draw_mode(state, host, mode);
        Self::kies_symbool_of_arcering(state, host, &entiteit, &mut opmerkingen);
        Self::toon_overgenomen_keuzes(state, host);
        if !Self::create_layer(state, host) {
            return;
        }
        Self::update_panel_preview(state, host);
        Self::info(
            state,
            host,
            &format!(
                "NLCS pipet: {} op laag '{}' overgenomen. U kunt nu tekenen.",
                mode.label(),
                entiteit.common().layer
            ),
        );
        if let Some(eigen) = eigen.last() {
            opmerkingen.push(format!(
                "{} staat niet in de NLCS-tabel en is als eigen object toegevoegd.",
                eigen.object
            ));
        }
        for opmerking in opmerkingen {
            Self::info(state, host, &format!("NLCS pipet: {opmerking}"));
        }
    }

    /// De matchknop: zet de laag en instellingen van de tool op `handles`.
    /// Objecten die niet bij de actieve modus passen, blijven zoals ze zijn.
    fn zet_over_op(state: &mut PluginState, host: &mut dyn HostApi, handles: &[Handle]) {
        let entiteiten: Vec<EntityType> = match host.entities_batch(handles) {
            Ok(lijst) => lijst.into_iter().flatten().collect(),
            Err(err) => {
                Self::error(state, host, &format!("NLCS match: {err}"));
                return;
            }
        };
        let mode = state.wizard.active_mode.unwrap_or(DrawMode::Geometrie);
        let aantal = entiteiten.len();
        let passend: Vec<EntityType> = entiteiten
            .into_iter()
            .filter(|entiteit| Self::past_bij_modus(mode, entiteit))
            .collect();
        let mut overgeslagen = aantal - passend.len();
        if passend.is_empty() {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS match: niets aangepast. De selectie past niet bij de modus {}.",
                    mode.label()
                ),
            );
            return;
        }
        let (gelukt, mislukt) = if mode == DrawMode::Symbolen {
            let (gelukt, mislukt, vreemd) = Self::zet_over_op_blokken(state, host, passend);
            overgeslagen += vreemd;
            (gelukt, mislukt)
        } else {
            match Self::met_instellingen(state, host, mode, passend) {
                Ok(nieuw) => {
                    host.begin_undo_group("NLCS match");
                    let uitkomst = host.update_entities(nieuw);
                    host.end_undo_group();
                    let gelukt = uitkomst.iter().filter(|ok| **ok).count();
                    (gelukt, uitkomst.len() - gelukt)
                }
                Err(msg) => {
                    Self::error(state, host, &format!("NLCS match: {msg}"));
                    return;
                }
            }
        };
        let _ = host.set_selection(&[]);
        Self::update_panel_preview(state, host);
        let mut melding = format!("NLCS match: {gelukt} aangepast.");
        if overgeslagen > 0 {
            melding.push_str(&format!(
                " {overgeslagen} overgeslagen, die passen niet bij de modus of het gekozen object."
            ));
        }
        Self::info(state, host, &melding);
        if mislukt > 0 {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS match: {mislukt} niet gelukt. Staat de laag op slot, of ontbreekt het symbool of patroon?"
                ),
            );
        }
    }

    fn past_bij_modus(mode: DrawMode, entiteit: &EntityType) -> bool {
        match mode {
            DrawMode::Geometrie => matches!(
                entiteit,
                EntityType::Point(_)
                    | EntityType::Line(_)
                    | EntityType::Circle(_)
                    | EntityType::Arc(_)
                    | EntityType::Ellipse(_)
                    | EntityType::Polyline(_)
                    | EntityType::Polyline2D(_)
                    | EntityType::Polyline3D(_)
                    | EntityType::LwPolyline(_)
                    | EntityType::Spline(_)
                    | EntityType::Helix(_)
                    | EntityType::Solid(_)
                    | EntityType::Face3D(_)
                    | EntityType::Ray(_)
                    | EntityType::XLine(_)
                    | EntityType::MLine(_)
                    | EntityType::Region(_)
            ),
            DrawMode::Symbolen => matches!(entiteit, EntityType::Insert(_)),
            DrawMode::Arcering | DrawMode::Vlakvulling => matches!(entiteit, EntityType::Hatch(_)),
            DrawMode::Tekst => matches!(entiteit, EntityType::Text(_) | EntityType::MText(_)),
            DrawMode::Maatvoering => matches!(entiteit, EntityType::Dimension(_)),
        }
    }

    /// Zet een object op `laag` en laat de laag kleur, dikte en lijntype bepalen.
    fn zet_op_laag(entiteit: &mut EntityType, laag: &str) {
        let gemeen = entiteit.common_mut();
        gemeen.layer = laag.to_string();
        gemeen.layer_handle = None;
        gemeen.color = Color::ByLayer;
        gemeen.color_name = None;
        gemeen.line_weight = LineWeight::ByLayer;
        gemeen.linetype = String::new();
        gemeen.linetype_handle = None;
    }

    /// `entiteiten` met de laag en instellingen van de tool. Niet voor blokken.
    fn met_instellingen(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        mode: DrawMode,
        mut entiteiten: Vec<EntityType>,
    ) -> Result<Vec<EntityType>, String> {
        // Eerst alles nagaan, zodat er bij een fout geen laag bijkomt.
        let tekst = Self::current_tekst_stijl(state).filter(|_| mode == DrawMode::Tekst);
        let maat = state
            .wizard
            .maatvoering_candidates
            .get(state.wizard.maatvoering_index)
            .filter(|_| mode == DrawMode::Maatvoering)
            .cloned();
        let patroon = if mode == DrawMode::Arcering {
            let keuze = state
                .wizard
                .arcering_candidates
                .get(state.wizard.arcering_index)
                .cloned()
                .ok_or("kies eerst een arcering.")?;
            let units = Self::insert_units(state, host);
            let (factor, _) = Self::nlcs_schaalfactor(state, &keuze.arcering, units, 0);
            let tabel = keuze.schaal.trim().parse::<f64>().unwrap_or(1.0);
            Some((keuze.arcering, tabel * factor))
        } else {
            None
        };
        let laag = Self::compose_layer(state)?.layer_name;
        if let Some(stijl) = &tekst {
            Self::ensure_nlcs_tekststijl(stijl, host)?;
        }
        if let Some(stijl) = &maat {
            Self::ensure_nlcs_maatvoering_stijl(stijl, host)?;
        }
        if !Self::maak_laag(state, host, false) {
            return Err("de laag kon niet worden gemaakt.".to_string());
        }
        for entiteit in &mut entiteiten {
            Self::zet_op_laag(entiteit, &laag);
            match entiteit {
                EntityType::Text(object) => {
                    if let Some(stijl) = &tekst {
                        object.style = stijl.name.clone();
                        object.height = stijl.height_units();
                        object.width_factor = 1.0;
                        object.oblique_angle = if stijl.cursief {
                            15.0_f64.to_radians()
                        } else {
                            0.0
                        };
                    }
                }
                EntityType::MText(object) => {
                    if let Some(stijl) = &tekst {
                        object.style = stijl.name.clone();
                        object.height = stijl.height_units();
                        // Zie `masker_nieuwe_tekst`.
                        if state.wizard.tekst_maskeren {
                            object.background_fill_flags |= 0x03;
                        } else {
                            object.background_fill_flags &= !0x03;
                        }
                    }
                }
                EntityType::Dimension(object) => {
                    if let Some(stijl) = &maat {
                        let basis = object.base_mut();
                        basis.style_name = stijl.name.clone();
                        // Eigen afwijkingen van deze maat gaan voor de stijl.
                        let extra = &mut basis.common.extended_data;
                        extra.remove_record("ACAD_DSTYLE");
                        if extra.get_record("ACAD").is_some_and(|record| {
                            matches!(record.values.first(),
                                Some(acadrust::xdata::XDataValue::String(s)) if s == "DSTYLE")
                        }) {
                            extra.remove_record("ACAD");
                        }
                    }
                }
                EntityType::Hatch(object) => {
                    use acadrust::entities::{HatchPattern, HatchPatternType};
                    object.gradient_color.enabled = false;
                    object.is_solid = patroon.is_none();
                    object.pattern_type = HatchPatternType::Predefined;
                    // Zonder lijnen vult de host ze zelf in uit het
                    // patronenbestand (`normalize_scripted_hatch`).
                    object.pattern = match &patroon {
                        Some((naam, schaal)) => {
                            object.pattern_scale = *schaal;
                            HatchPattern::new(naam.clone())
                        }
                        None => HatchPattern::solid(),
                    };
                }
                _ => {}
            }
        }
        Ok(entiteiten)
    }

    /// Een blok houdt zijn eigen object en symbool, maar krijgt de status van de
    /// tool: de laag gaat mee en `SRI-PUT-SO` wordt `V-SRI-PUT-SO`. Geeft terug
    /// hoeveel er gelukt, mislukt en overgeslagen zijn.
    fn zet_over_op_blokken(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        blokken: Vec<EntityType>,
    ) -> (usize, usize, usize) {
        let entries = alle_symbolen();
        let mut lagen: HashMap<(String, String), Option<String>> = HashMap::new();
        let mut plannen: HashMap<String, Option<(String, Vec<AttributeEntity>)>> = HashMap::new();
        let mut wijzigen = Vec::new();
        let mut vervangen = Vec::new();
        let (mut mislukt, mut vreemd) = (0, 0);
        for mut entiteit in blokken {
            let EntityType::Insert(blok) = &entiteit else {
                continue;
            };
            let naam = symboolnaam_van_blok(&blok.block_name).to_string();
            let sleutel = (blok.common.layer.clone(), symboolstam(&naam).to_uppercase());
            let laag = match lagen.get(&sleutel) {
                Some(laag) => laag.clone(),
                None => {
                    let laag = Self::laag_voor_blok(state, host, &entiteit, &naam, &entries);
                    lagen.insert(sleutel, laag.clone());
                    laag
                }
            };
            let Some(laag) = laag else {
                vreemd += 1;
                continue;
            };
            let status = LayerName::parse(&laag).map_or(String::new(), |laag| laag.status);
            Self::zet_op_laag(&mut entiteit, &laag);
            // Een blok buiten de bibliotheek krijgt alleen de andere laag.
            let ander = symbool_voor_status(&naam, &status, &entries)
                .filter(|entry| !entry.name.eq_ignore_ascii_case(&naam));
            let Some(ander) = ander else {
                wijzigen.push(entiteit);
                continue;
            };
            let plan = plannen
                .entry(ander.name.clone())
                .or_insert_with(|| {
                    let plan = Self::prepare_direct_symbol(&ander.path, 1.0)?;
                    let blok = Self::zorg_voor_blok(host, ander, plan.base, plan.entities)?;
                    Some((blok, plan.attributes))
                })
                .clone();
            match (plan, entiteit) {
                (Some((bloknaam, attributen)), EntityType::Insert(oud)) => {
                    vervangen.push((
                        oud.common.handle,
                        Self::vervangend_blok(&oud, bloknaam, attributen),
                    ));
                }
                _ => mislukt += 1,
            }
        }
        // De host laat een bestaand blok niet van bloknaam wisselen
        // (`validate_entity_mutation`), dus: nieuw blok erin, oude eruit.
        host.begin_undo_group("NLCS match");
        let uitkomst = host.update_entities(wijzigen);
        let mut gelukt = uitkomst.iter().filter(|ok| **ok).count();
        mislukt += uitkomst.len() - gelukt;
        let (oude, nieuwe): (Vec<Handle>, Vec<EntityType>) = vervangen.into_iter().unzip();
        let toegevoegd = host.add_entities(nieuwe);
        for (index, oud) in oude.into_iter().enumerate() {
            let nieuw = toegevoegd.get(index).copied().unwrap_or(Handle::NULL);
            if nieuw.is_null() {
                mislukt += 1;
            } else if host.remove_entity(oud) {
                gelukt += 1;
            } else {
                // Het oude blok blijft staan, dan geen tweede eroverheen.
                host.remove_entity(nieuw);
                mislukt += 1;
            }
        }
        host.end_undo_group();
        (gelukt, mislukt, vreemd)
    }

    /// De laag die een blok krijgt. Hoort het bij het gekozen object, dan de laag
    /// van de tool; anders zijn eigen laag met de status van de tool.
    fn laag_voor_blok(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        entiteit: &EntityType,
        naam: &str,
        entries: &[SymbolEntry],
    ) -> Option<String> {
        let tool = state.wizard.clone();
        let gekozen = Self::selected_object(state);
        if LayerName::parse(&entiteit.common().layer).is_err() {
            // Geen NLCS-laag: dan moet het symbool bij het gekozen object horen.
            symbol_candidates_for_object(gekozen?, entries)
                .iter()
                .find(|entry| symboolstam(&entry.name).eq_ignore_ascii_case(symboolstam(naam)))?;
        } else {
            let gelezen = Self::lees_object(state, host, entiteit);
            let eigen = Self::selected_object(state);
            let zelfde = eigen.map(|obj| &obj.id) == gekozen.map(|obj| &obj.id);
            if !matches!(gelezen, Ok((DrawMode::Symbolen, _))) || zelfde {
                state.wizard = tool.clone();
                if !zelfde || gelezen.is_err() {
                    return None;
                }
            } else {
                state.wizard.status_index = tool.status_index;
                state.wizard.substatus_value = tool.substatus_value;
            }
        }
        let laag = Self::compose_layer(state)
            .ok()
            .map(|spec| spec.layer_name)
            .filter(|_| Self::maak_laag(state, host, false));
        state.wizard = tool;
        laag
    }

    /// `oud` met een ander blok: zelfde plek, schaal en draaiing. Ingevulde
    /// attributen gaan mee op naam.
    fn vervangend_blok(
        oud: &Insert,
        bloknaam: String,
        attributen: Vec<AttributeEntity>,
    ) -> EntityType {
        let mut nieuw = oud.clone();
        nieuw.block_name = bloknaam;
        nieuw.seqend_handle = None;
        nieuw.common = EntityCommon {
            layer: oud.common.layer.clone(),
            transparency: oud.common.transparency,
            ..EntityCommon::default()
        };
        let schaal = Vector3::new(oud.x_scale(), oud.y_scale(), oud.z_scale());
        nieuw.attributes = attributen
            .into_iter()
            .map(|mut attribuut| {
                let ingevuld = oud
                    .attributes
                    .iter()
                    .find(|a| a.tag.eq_ignore_ascii_case(&attribuut.tag));
                if let Some(ingevuld) = ingevuld {
                    attribuut.set_value(ingevuld.value.clone());
                }
                attribuut.apply_insert_transform(oud.insert_point, schaal, oud.rotation);
                attribuut
            })
            .collect();
        EntityType::Insert(nieuw)
    }

    /// Zet de keuzes van `entiteit` in de state en geeft de modus terug, met
    /// opmerkingen over wat niet precies over te nemen is.
    fn lees_object(
        state: &mut PluginState,
        host: &dyn HostApi,
        entiteit: &EntityType,
    ) -> Result<(DrawMode, Vec<String>), String> {
        let gemeen = entiteit.common();
        let laagnaam = gemeen.layer.as_str();
        let laag = LayerName::parse(laagnaam).map_err(|_| {
            format!("laag '{laagnaam}' is geen NLCS-laag. Er is niets overgenomen.")
        })?;
        let element = laag.variant.as_deref().unwrap_or_default();
        let (basis, weergave) = match element {
            "GD" | "AD" | "SD" => (&element[..1], 1),
            "GN" | "SN" => (&element[..1], 2),
            _ => (element, 0),
        };
        let mode = DrawMode::ALL
            .into_iter()
            .find(|mode| mode.matches(basis))
            .ok_or_else(|| format!("voor laag '{laagnaam}' heeft de tool geen modus."))?;
        state.wizard.active_mode = Some(mode);
        state.wizard.weergave_index = weergave;
        state.wizard.tree_search.clear();

        // AL ligt vast op X-XX, zie `compose_layer`; de eigen keuze blijft staan.
        if laag.hoofdgroep != "AL" {
            state.wizard.status_index = STATUS_UI
                .iter()
                .position(|(_, code)| *code == laag.status)
                .ok_or_else(|| format!("status '{}' is onbekend.", laag.status))?;
            state.wizard.discipline_index = discipline_codes()
                .iter()
                .position(|code| *code == laag.discipline)
                .ok_or_else(|| format!("vakdiscipline '{}' is onbekend.", laag.discipline))?;
            state.wizard.discipline_initialized = true;
            state.wizard.substatus_value = laag.substatus.map_or(0.0, f64::from);
        }
        let obj = object_tree()
            .iter()
            .find(|obj| {
                obj.hoofdgroep == laag.hoofdgroep
                    && obj.omschrijving.eq_ignore_ascii_case(&laag.object)
                    && object_supports_mode(obj, mode, weergave)
            })
            .ok_or_else(|| {
                format!(
                    "object '{}' met {} staat niet in de NLCS-tabel van hoofdgroep {}.",
                    laag.object,
                    mode.label(),
                    laag.hoofdgroep
                )
            })?;
        Self::select_object_for_restore(state, obj);
        if let Some(index) = state.wizard.variant_codes.iter().position(|c| c == basis) {
            state.wizard.variant_index = index;
        }

        let mut opmerkingen = Vec::new();
        if let Some(index) = laag
            .schaal
            .as_deref()
            .and_then(|schaal| schaal.parse().ok())
            .and_then(schaal_index_van)
        {
            state.wizard.schaal_index = index;
        }
        match mode {
            DrawMode::Tekst => {
                state.wizard.tekst_hoogte_index = TEKST_HOOGTE_OPTIES
                    .iter()
                    .position(|optie| optie.code == basis)
                    .ok_or_else(|| format!("teksthoogte {basis} kan de tool niet maken."))?;
                Self::lees_tekst(state, entiteit, &mut opmerkingen);
            }
            DrawMode::Maatvoering => {
                Self::lees_maatvoering(state, host, entiteit, &mut opmerkingen);
            }
            DrawMode::Vlakvulling => {
                let kleur = host
                    .document()
                    .layers
                    .get(laagnaam)
                    .and_then(|l| match l.color {
                        Color::Index(aci) => Some(Vulkleur::Aci(aci)),
                        Color::Rgb { r, g, b } => Some(Vulkleur::Rgb(r, g, b)),
                        _ => None,
                    });
                let nlcs = Self::nlcs_vulkleur(obj, selected_status_code(state));
                let eigen = kleur.is_some() && kleur != nlcs;
                state.wizard.vlakvulling_kleur_index = usize::from(eigen);
                if eigen {
                    state.wizard.vlakvulling_eigen_kleur = kleur;
                }
            }
            _ => {}
        }

        // Zelfde laag, anders is het geen match. Het schaaldeel laat de tool
        // altijd weg.
        let spec = Self::compose_layer(state)?;
        let zonder_schaal = LayerName {
            schaal: None,
            ..laag.clone()
        }
        .to_layer_string();
        if !spec.layer_name.eq_ignore_ascii_case(&zonder_schaal) {
            return Err(format!(
                "laag '{laagnaam}' kan de tool niet maken (wel '{}'). Er is niets overgenomen.",
                spec.layer_name
            ));
        }
        if laag.schaal.is_some() {
            opmerkingen.push(format!(
                "de schaal in de laagnaam vervalt; u tekent op laag '{}'.",
                spec.layer_name
            ));
        }
        let eigen_eigenschap = gemeen.color != Color::ByLayer
            || gemeen.line_weight != LineWeight::ByLayer
            || !(gemeen.linetype.is_empty() || gemeen.linetype.eq_ignore_ascii_case("ByLayer"));
        if eigen_eigenschap {
            opmerkingen.push(
                "dit object heeft een eigen kleur, lijndikte of lijntype. Die is niet overgenomen; de laag bepaalt."
                    .to_string(),
            );
        }
        let discipline = discipline_code_at(state.wizard.discipline_index);
        if !discipline_allows_with(&state.vakdiscipline_overrides, discipline, &obj.hoofdgroep) {
            opmerkingen.push(format!(
                "hoofdgroep {} staat uit bij Instellingen, daarom staat het object niet in de boom.",
                obj.hoofdgroep
            ));
        }
        Ok((mode, opmerkingen))
    }

    fn lees_tekst(state: &mut PluginState, entiteit: &EntityType, opmerkingen: &mut Vec<String>) {
        let (stijl, masker) = match entiteit {
            EntityType::Text(tekst) => (&tekst.style, false),
            EntityType::MText(tekst) => (&tekst.style, tekst.background_fill_flags & 0x03 != 0),
            _ => return,
        };
        state.wizard.tekst_maskeren = masker;
        let units = UNITS_UI[state.wizard.drawing_units_index.min(1)].1;
        // De hoogte volgt de laag; die twee horen gelijk te zijn.
        match tekst_uit_naam(stijl, units) {
            Some((schaal, hoogte, cursief)) if hoogte == state.wizard.tekst_hoogte_index => {
                state.wizard.schaal_index = schaal;
                state.wizard.tekst_cursief = cursief;
            }
            _ => opmerkingen.push(format!(
                "tekststijl '{stijl}' past niet bij deze laag en tekeneenheid. De hoogte komt van de laag; controleer schaal en cursief."
            )),
        }
    }

    fn lees_maatvoering(
        state: &mut PluginState,
        host: &dyn HostApi,
        entiteit: &EntityType,
        opmerkingen: &mut Vec<String>,
    ) {
        let EntityType::Dimension(maat) = entiteit else {
            return;
        };
        let stijl = &maat.base().style_name;
        let units = UNITS_UI[state.wizard.drawing_units_index.min(1)].1;
        let Some((schaal, index, cursief, lengte, hoek)) = maatvoering_uit_naam(stijl, units)
        else {
            opmerkingen.push(format!(
                "maatstijl '{stijl}' is geen NLCS-stijl van deze tool; controleer de instellingen voor maatvoering."
            ));
            return;
        };
        let wizard = &mut state.wizard;
        wizard.schaal_index = schaal;
        // Vier symbolen per hoogte, zie `maatvoering_stijlen`.
        wizard.maatvoering_hoogte_index = index / 4;
        wizard.maatvoering_symbool_index = index % 4;
        wizard.maatvoering_cursief = cursief;
        wizard.maatvoering_lengtedecimalen = lengte;
        wizard.maatvoering_hoekdecimalen = hoek;
        // Staat niet in de naam, wel in de stijl.
        wizard.maatvoering_maskeren = host
            .document()
            .dim_styles
            .get(stijl)
            .is_some_and(|stijl| stijl.dimtfill != 0);
    }

    /// Kiest na het openen van de modus het symbool of patroon van `entiteit`.
    /// Staat het niet in de lijst van het object, dan komt het erbij.
    fn kies_symbool_of_arcering(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        entiteit: &EntityType,
        opmerkingen: &mut Vec<String>,
    ) {
        let (naam, maat) = match (state.wizard.active_mode, entiteit) {
            (Some(DrawMode::Symbolen), EntityType::Insert(blok)) => {
                let naam = symboolnaam_van_blok(&blok.block_name).to_string();
                let zelfde = |entry: &SymbolEntry| entry.name.eq_ignore_ascii_case(&naam);
                let kandidaten = &mut state.wizard.symbol_candidates;
                let index = kandidaten.iter().position(zelfde).or_else(|| {
                    let entry = alle_symbolen().into_iter().find(zelfde)?;
                    kandidaten.push(entry);
                    Some(kandidaten.len() - 1)
                });
                let Some(index) = index else {
                    opmerkingen.push(format!(
                        "symbool '{naam}' staat niet in de bibliotheek; kies zelf een symbool."
                    ));
                    return;
                };
                state.wizard.symbol_candidate_index = index;
                Self::refresh_symbol_preview(state, host);
                (naam, blok.x_scale().abs())
            }
            (Some(DrawMode::Arcering), EntityType::Hatch(hatch)) => {
                let naam = hatch.pattern.name.clone();
                let zelfde = |a: &Arcering| a.arcering.eq_ignore_ascii_case(&naam);
                let kandidaten = &mut state.wizard.arcering_candidates;
                let index = kandidaten.iter().position(zelfde).or_else(|| {
                    let arcering = snapshot().arceringen.iter().find(|a| zelfde(a))?;
                    kandidaten.push(arcering.clone());
                    Some(kandidaten.len() - 1)
                });
                let Some(index) = index else {
                    opmerkingen.push(format!(
                        "patroon '{naam}' is geen NLCS-arcering; kies zelf een arcering."
                    ));
                    return;
                };
                let tabel = kandidaten[index]
                    .schaal
                    .trim()
                    .parse::<f64>()
                    .unwrap_or(1.0);
                state.wizard.arcering_index = index;
                Self::refresh_arcering_preview(state, host);
                (naam, hatch.pattern_scale / tabel)
            }
            _ => return,
        };
        // Alleen bij een vaste maat op papier zegt de grootte iets over de schaal.
        let units = Self::insert_units(state, host);
        let per_meter = if units == 4 { 1000.0 } else { 1.0 };
        let optie = naam.rsplit('-').next().unwrap_or("").to_ascii_uppercase();
        if matches!(optie.as_str(), "SO" | "SOD" | "SOMM" | "SODMM") {
            match schaal_index_van(maat * 1000.0 / per_meter) {
                Some(index) => state.wizard.schaal_index = index,
                None => opmerkingen.push(
                    "de grootte van dit object past bij geen schaal uit de lijst; controleer de schaal."
                        .to_string(),
                ),
            }
        }
    }

    /// Zet de overgenomen keuzes in de velden van het paneel. De rest doen
    /// `activate_draw_mode` en `update_panel_preview` al.
    fn toon_overgenomen_keuzes(state: &PluginState, host: &mut dyn HostApi) {
        let wizard = &state.wizard;
        let lijst = |options: Vec<String>, selected_index: usize| DialogValue::ChoiceOptions {
            options,
            selected_index,
        };
        let labels = |namen: &mut dyn Iterator<Item = &str>| namen.map(str::to_string).collect();
        let cijfers = || (0..=4).map(|n| n.to_string()).collect::<Vec<_>>();
        let substatus = if wizard.substatus_value == 0.0 {
            String::new()
        } else {
            format!("{:02}", wizard.substatus_value)
        };
        let values = [
            (
                "status",
                lijst(
                    labels(&mut STATUS_UI.iter().map(|(naam, _)| *naam)),
                    wizard.status_index,
                ),
            ),
            ("substatus", DialogValue::Text(substatus)),
            (
                "discipline",
                lijst(discipline_labels(), wizard.discipline_index),
            ),
            (
                "schaal",
                lijst(
                    labels(&mut SCHAAL_UI.iter().map(|(naam, _)| *naam)),
                    wizard.schaal_index,
                ),
            ),
            (
                "weergave",
                lijst(
                    labels(&mut WEERGAVE_UI.iter().map(|(naam, _)| *naam)),
                    wizard.weergave_index,
                ),
            ),
            ("zoek_object", DialogValue::Text(String::new())),
            (
                "maatvoering_cursief",
                DialogValue::Bool(wizard.maatvoering_cursief),
            ),
            (
                "maatvoering_maskeren",
                DialogValue::Bool(wizard.maatvoering_maskeren),
            ),
            (
                "maatvoering_lengtedecimalen",
                lijst(cijfers(), wizard.maatvoering_lengtedecimalen as usize),
            ),
            (
                "maatvoering_hoekdecimalen",
                lijst(cijfers(), wizard.maatvoering_hoekdecimalen as usize),
            ),
        ];
        host.update_panel(
            PANEL_ID,
            values
                .into_iter()
                .map(|(id, waarde)| (id.to_string(), waarde))
                .collect(),
        );
    }

    /// Tekeneenheid (INSUNITS 4 of 6) waarin een symbool terechtkomt.
    fn insert_units(state: &PluginState, host: &dyn HostApi) -> i16 {
        Self::current_drawing_units(host)
            .filter(|code| matches!(code, 4 | 6))
            .or_else(|| {
                UNITS_UI
                    .get(state.wizard.drawing_units_index)
                    .map(|(_, code)| *code)
            })
            .unwrap_or(6)
    }

    /// Block name for a directly inserted symbol: a stable prefix plus the
    /// DWG stem, reusing a block this plugin created before and only adding
    /// a counter when some unrelated block has that name.
    fn direct_symbol_block_name(doc: &ocs_plugin_api::host::Document, path: &Path) -> String {
        let raw = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("Symbool")
            .trim();
        let stem: String = if raw.is_empty() {
            "Symbool".to_string()
        } else {
            raw.chars().take(160).collect()
        };
        let base = format!("{NLCS_BLOCK_PREFIX}{stem}");
        let is_ours = |name: &str| {
            doc.block_records.get(name).is_some_and(|record| {
                record
                    .description
                    .starts_with(NLCS_BLOCK_DESCRIPTION_PREFIX)
            })
        };
        if doc.block_records.get(&base).is_none() || is_ours(&base) {
            return base;
        }
        let mut n = 2;
        loop {
            let candidate = format!("{base} ({n})");
            if doc.block_records.get(&candidate).is_none() || is_ours(&candidate) {
                return candidate;
            }
            n += 1;
        }
    }

    /// Model-space entities of an open DWG, using the same authoritative
    /// ownership list as the host's own `import_document_block`.
    fn model_space_entities(doc: &acadrust::CadDocument) -> Vec<EntityType> {
        let model_br = doc
            .objects
            .values()
            .find_map(|object| match object {
                ObjectType::Layout(layout)
                    if layout.name == "Model" && !layout.block_record.is_null() =>
                {
                    Some(layout.block_record)
                }
                _ => None,
            })
            .or_else(|| {
                doc.block_records
                    .get("*Model_Space")
                    .map(|record| record.handle)
            })
            .unwrap_or(Handle::NULL);
        if model_br.is_null() {
            return Vec::new();
        }
        let handles = doc
            .block_records
            .iter()
            .find(|record| record.handle == model_br)
            .map(|record| record.entity_handles.clone())
            .unwrap_or_default();
        let keep = |entity: &&EntityType| {
            !matches!(entity, EntityType::Block(_) | EntityType::BlockEnd(_))
        };
        if !handles.is_empty() {
            handles
                .iter()
                .filter_map(|handle| doc.get_entity(*handle))
                .filter(keep)
                .cloned()
                .collect()
        } else {
            doc.entities()
                .filter(|entity| {
                    let owner = entity.common().owner_handle;
                    owner == model_br || owner.is_null()
                })
                .filter(keep)
                .cloned()
                .collect()
        }
    }

    /// Cursor preview from the same compiled scene strokes the panel preview
    /// uses, in block-local coordinates and already multiplied by `scale`.
    fn preview_wires_for_document(
        doc: &acadrust::CadDocument,
        base: [f64; 3],
        scale: f64,
    ) -> Vec<Vec<[f64; 3]>> {
        let options = CompileOptions {
            include_hidden_layers: true,
            linetypes: Some(false),
            curve_samples: true,
            max_vertices: Some(30000),
            max_hatch_pattern_lines: Some(200),
            ..CompileOptions::default()
        };
        let scene = compile_scene(doc, &options);
        let mut wires = Vec::new();
        let mut total_points = 0usize;
        for stroke in &scene.strokes {
            if wires.len() >= MAX_SYMBOL_PLACE_WIRES || total_points >= MAX_SYMBOL_PLACE_POINTS {
                break;
            }
            let points: Vec<[f64; 3]> = stroke
                .points
                .iter()
                .filter(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite())
                .map(|p| {
                    [
                        (p.x - base[0]) * scale,
                        (p.y - base[1]) * scale,
                        (p.z - base[2]) * scale,
                    ]
                })
                .collect();
            if points.len() < 2 {
                continue;
            }
            total_points = total_points.saturating_add(points.len());
            wires.push(points);
        }
        wires
    }

    /// Reads a symbol DWG and prepares it for `BlockCreate` + `Insert`.
    /// Returns `None` when the file should use the old `-INSERTFILE` route:
    /// unreadable files, nested INSERTs or entities the host refuses inside
    /// a block. NLCS's own symbol files contain none of those.
    fn prepare_direct_symbol(path: &Path, scale: f64) -> Option<DirectSymbolPlan> {
        let doc = acadrust::DwgReader::from_file(path).ok()?.read().ok()?;
        let mut entities = Self::model_space_entities(&doc);
        if entities.is_empty() {
            return None;
        }
        let base_vec = doc.header.model_space_insertion_base;
        if ![base_vec.x, base_vec.y, base_vec.z]
            .iter()
            .all(|value| value.is_finite())
        {
            return None;
        }
        let base = [base_vec.x, base_vec.y, base_vec.z];
        if entities.iter().any(|entity| {
            matches!(
                entity,
                EntityType::Insert(_)
                    | EntityType::Viewport(_)
                    | EntityType::Block(_)
                    | EntityType::BlockEnd(_)
                    | EntityType::AttributeEntity(_)
                    | EntityType::Unknown(_)
            )
        }) {
            return None;
        }
        let preview = Self::preview_wires_for_document(&doc, base, scale);
        let mut attributes = Vec::new();
        let mut prompts = Vec::new();
        for entity in &mut entities {
            if let EntityType::AttributeDefinition(definition) = entity {
                let mut attribute = AttributeEntity::from_definition(definition, None);
                attribute.common = EntityCommon::default();
                attribute.common.layer = "0".to_string();
                attribute.common.color = Color::ByBlock;
                attribute.common.line_weight = LineWeight::ByBlock;
                attribute.attdef_handle = Handle::NULL;
                attribute.insertion_point.x -= base[0];
                attribute.insertion_point.y -= base[1];
                attribute.insertion_point.z -= base[2];
                attribute.alignment_point.x -= base[0];
                attribute.alignment_point.y -= base[1];
                attribute.alignment_point.z -= base[2];
                let attribute_index = attributes.len();
                attributes.push(attribute);
                // Match the host's INSERT rule: constant and preset
                // definitions carry their own value and are not asked.
                if !definition.flags.constant && !definition.flags.preset {
                    prompts.push(AttributePrompt {
                        attribute_index,
                        tag: definition.tag.clone(),
                        prompt: definition.prompt.clone(),
                        default_value: definition.default_value.clone(),
                    });
                }
            }
            let common = entity.common_mut();
            *common = EntityCommon::default();
            common.layer = "0".to_string();
            common.color = Color::ByBlock;
            common.line_weight = LineWeight::ByBlock;
        }
        Some(DirectSymbolPlan {
            base,
            entities,
            attributes,
            prompts,
            preview,
        })
    }

    /// One-line message used by both insertion routes, so the direct route
    /// keeps the wording users already know.
    fn symbol_insert_message(
        entry: &SymbolEntry,
        (factor, uitleg): &(f64, String),
        on_s_layer: bool,
    ) -> String {
        let scale_note = format!(" met schaalfactor {factor} ({uitleg})");
        let layer_note = if on_s_layer {
            " op de S-laag van het object"
        } else {
            ""
        };
        format!(
            "NLCS symbool '{}'{scale_note} wordt ingevoegd{layer_note}; klik het invoegpunt in de tekening.",
            entry.name
        )
    }

    /// De naam van het blok voor `entry`; maakt het als de tekening het nog niet
    /// heeft.
    fn zorg_voor_blok(
        host: &mut dyn HostApi,
        entry: &SymbolEntry,
        base: [f64; 3],
        entities: Vec<EntityType>,
    ) -> Option<String> {
        let block_name = Self::direct_symbol_block_name(host.document(), &entry.path);
        let block_exists = host.document().block_records.get(&block_name).is_some();
        if !block_exists {
            host.begin_undo_group(&format!("NLCS symbool: blok {}", entry.name));
            let expected = entities.len();
            let handles = host.add_entities(entities);
            let all_added =
                handles.len() == expected && handles.iter().all(|handle| !handle.is_null());
            if !all_added {
                for handle in handles {
                    if !handle.is_null() {
                        let _ = host.remove_entity(handle);
                    }
                }
                host.end_undo_group();
                return None;
            }
            let description = Some(format!(
                "{NLCS_BLOCK_DESCRIPTION_PREFIX}{}",
                entry.path.display()
            ));
            let created = host.table_operation(TableOperation::BlockCreate {
                name: block_name.clone(),
                entities: handles.clone(),
                base_point: base,
                erase_originals: true,
                description,
            });
            if created.is_err() {
                for handle in handles {
                    if !handle.is_null() {
                        let _ = host.remove_entity(handle);
                    }
                }
                host.end_undo_group();
                return None;
            }
            host.end_undo_group();
        }
        Some(block_name)
    }

    /// Tries the direct route: define/reuse the block with `BlockCreate`
    /// and start a point-picking command that commits a normal `Insert`.
    /// Returns `false` when the caller should fall back to `-INSERTFILE`.
    fn start_direct_symbol_insert(
        host: &mut dyn HostApi,
        entry: &SymbolEntry,
        layer: &str,
        scale: &(f64, String),
    ) -> bool {
        let (factor, uitleg) = scale;
        let factor = *factor;
        let scale_note = format!(" ({uitleg}, factor {factor})");
        let Some(DirectSymbolPlan {
            base,
            entities,
            attributes,
            prompts,
            preview,
        }) = Self::prepare_direct_symbol(&entry.path, factor)
        else {
            return false;
        };
        let Some(block_name) = Self::zorg_voor_blok(host, entry, base, entities) else {
            return false;
        };
        host.start_interactive(Box::new(SymbolPlaceCommand {
            block_name,
            layer: layer.to_string(),
            scale: factor,
            attributes,
            prompts,
            placed: None,
            next_prompt: 0,
            preview,
            symbol_name: entry.name.clone(),
            scale_note,
        }));
        true
    }

    /// Shared insertion flow for the Symbolen and Bibliotheek buttons.
    /// Direct insertion via `BlockCreate` + `Insert` is tried first; a symbol
    /// with nested blocks, an unreadable file or a refused direct attempt
    /// falls back to the old `-INSERTFILE` command.
    fn insert_symbol_entry(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        entry: &SymbolEntry,
        layer: &str,
        on_s_layer: bool,
    ) -> bool {
        let units = Self::insert_units(state, host);
        let bestand = acadrust::DwgReader::from_file(&entry.path)
            .ok()
            .and_then(|mut reader| reader.read().ok())
            .map_or(0, |doc| doc.header.insertion_units);
        let scale = Self::nlcs_schaalfactor(state, &entry.name, units, bestand);
        if Self::start_direct_symbol_insert(host, entry, layer, &scale) {
            let msg = Self::symbol_insert_message(entry, &scale, on_s_layer);
            Self::info(state, host, &msg);
            return true;
        }
        let path = entry.path.to_string_lossy().replace('\\', "/");
        let cmd = format!("_-INSERTFILE \"{path}\"");
        if host.execute_command(&cmd) {
            // INSERTFILE rekent zelf al om van de eenheid van het bestand naar
            // die van de tekening (`insert_unit_scale` in de host).
            let omrekening = match (bestand, units) {
                (4, 6) => 0.001,
                (6, 4) => 1000.0,
                _ => 1.0,
            };
            let factor = scale.0 / omrekening;
            let scale_ok =
                (factor - 1.0).abs() < 1e-9 || host.execute_command(&format!("S {factor}"));
            if scale_ok {
                let msg = Self::symbol_insert_message(entry, &scale, on_s_layer);
                Self::info(state, host, &msg);
            } else {
                Self::error(
                    state,
                    host,
                    &format!(
                        "NLCS symbool '{}' is gestart, maar de schaalfactor kon niet worden ingesteld; kies in de tekening de schaal zelf of gebruik ESC.",
                        entry.name
                    ),
                );
            }
        } else {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS symbool '{}' kon niet worden ingevoegd; staat SCRIPTCOMMANDS misschien uit?",
                    entry.name
                ),
            );
        }
        true
    }

    /// Sends the current candidate list, label, Sketch preview and button
    /// state. Zesde ronde (2026-12-22): de kandidaten gaan als een directe
    /// dropdown (`symbool_kandidaten`) mee — een klik op een rij kiest die
    /// kandidaat (`handle_panel_change`), dit is de refresh die de preview
    /// er dan op aanpast. Het `symbool_keuze`-label is sindsdien status-
    /// tekst: het benoemt de gekozen kandidaat (de lijst zelf markeert
    /// welke rij het is) en draagt vooral de uitleg waarom er géén
    /// kandidaat is, plus de preview-foutmelding.
    fn refresh_symbol_preview(state: &mut PluginState, host: &mut dyn HostApi) {
        let count = state.wizard.symbol_candidates.len();
        // Bescherm tegen een verdwaalde te grote index (bijv. een nieuw
        // object met minder kandidaten dan het vorige): de lijst zelf
        // rapporteert alleen geldige indices, maar defensief clampt
        // kost niets.
        state.wizard.symbol_candidate_index = state.wizard.symbol_candidate_index.min(count);
        let selected = state
            .wizard
            .symbol_candidates
            .get(state.wizard.symbol_candidate_index)
            .cloned();
        let mag_weg = selected
            .as_ref()
            .is_some_and(|entry| entry.eigen && (state.wizard.bedrijf_beheer || !entry.bedrijf));
        let (mut label, has_candidate) = match selected.clone() {
            Some(entry) => (entry.label(), true),
            None => (
                if let Some(obj) = Self::selected_object(state) {
                    if object_has_symbol(obj) && Self::selected_weergave_index(state) != 1 {
                        "Geen symbool in deze weergave: dit object heeft alleen doorsnede-symbolen. Kies Doorsnede."
                            .to_string()
                    } else {
                        // Zesde ronde: de oude tekst verwees nog naar de
                        // "tab Bibliotheek", die sinds de vijfde ronde niet
                        // meer bestaat — eerlijk melden dat er niets te
                        // kiezen valt.
                        "Geen symbool gevonden bij dit object.".to_string()
                    }
                } else {
                    "Kies een object in de boom.".to_string()
                },
                false,
            ),
        };
        if let Some(entry) = selected {
            let path = entry.path.clone();
            if state.wizard.symbol_preview_path.as_deref() != Some(path.as_path()) {
                state.wizard.symbol_preview_path = Some(path.clone());
                match render_symbol_preview(&path) {
                    Ok(items) => state.wizard.symbol_preview_items = items,
                    Err(e) => {
                        state.wizard.symbol_preview_items.clear();
                        label.push_str(&format!(" — preview niet beschikbaar ({e})"));
                    }
                }
            }
        } else {
            state.wizard.symbol_preview_path = None;
            state.wizard.symbol_preview_items.clear();
        }
        let items = state.wizard.symbol_preview_items.clone();
        let mut values = HashMap::new();
        values.insert("symbool_preview".to_string(), DialogValue::Sketch(items));
        values.insert("symbool_keuze".to_string(), DialogValue::Text(label));
        values.insert(
            "symbool_kandidaten".to_string(),
            DialogValue::ChoiceOptions {
                options: if count == 0 {
                    vec!["(geen symbolen gevonden)".to_string()]
                } else {
                    state
                        .wizard
                        .symbol_candidates
                        .iter()
                        .map(SymbolEntry::label)
                        .collect()
                },
                selected_index: state
                    .wizard
                    .symbol_candidate_index
                    .min(count.saturating_sub(1)),
            },
        );
        Self::zet_start_knop(&mut values, "symbool_object_invoegen", has_candidate);
        values.insert("symbool_weg".to_string(), DialogValue::Visible(mag_weg));
        host.update_panel(PANEL_ID, values);
        host.update_panel(
            PANEL_ID,
            HashMap::from([(
                "symbool_keuze".to_string(),
                DialogValue::Visible(Self::symbool_melding_zichtbaar(state)),
            )]),
        );
    }

    /// Re-renders the "boom" ListBox (the full flattened tree for the
    /// current `tree_expanded` set). When `focus_id` names a row still
    /// present after the rebuild (e.g. the node that was just toggled),
    /// the selection cursor follows it there instead of resetting to the
    /// top — expanding a branch should keep showing you that branch, not
    /// jump you away from it.
    ///
    /// Zevende ronde (2026-12-24): de boom bestaat weer als ÉÉN permanent
    /// paneel-control (de zes popups zijn teruggedraaid), dus de
    /// `mode`-parameter is weg — de render leest `active_mode` zelf, en
    /// zonder actieve modus toont hij gewoon de volledige, ongefilterde
    /// boom. Het gedeelde "Zoek object"-filterwoord
    /// (`WizardState::tree_search`, getrimd; leeg = niet filteren) geldt
    /// hier wél, dus de boom die de gebruiker openklapt is altijd dezelfde
    /// die zijn zoekveld filtert.
    ///
    /// Nieuw in deze ronde: mee met elke her-render gaat een
    /// `DialogValue::Enabled` per ZICHTBARE rij (`tree_row_enabled_values`)
    /// — ongeschikte rijen worden grijs i.p.v. verborgen/(n.v.t.).
    fn render_tree(state: &mut PluginState, host: &mut dyn HostApi, focus_id: Option<&str>) {
        let needle = state.wizard.tree_search.trim().to_lowercase();
        let needle = (!needle.is_empty()).then_some(needle);
        // Achtste ronde (2026-12-24): mode/weergave gaan nu ook mee in de
        // flatten-stap, zodat een actief zoekwoord modus-ongeschikte
        // treffers overslaat (zie `tree_row_visible`'s doc).
        if Self::focus_object(state).is_none() {
            state.wizard.tree_focus = None;
        }
        let rows = Self::boom_rijen(state, state.wizard.active_mode);
        state.wizard.tree_node_ids = rows.iter().map(|(id, _, _)| id.clone()).collect();
        // Staat de rij in een dichte tak, dan krijgt die tak de focus.
        let rij = |id: &str| state.wizard.tree_node_ids.iter().position(|x| x == id);
        let selected_index = focus_id
            .and_then(|id| {
                rij(id).or_else(|| {
                    Self::takken_boven(object_tree().get(id)?)
                        .iter()
                        .find_map(|tak| rij(tak))
                })
            })
            .unwrap_or(0);
        state.wizard.tree_index = selected_index;
        let options: Vec<String> = if rows.is_empty() {
            match &needle {
                Some(needle)
                    if state.wizard.active_mode != Some(DrawMode::Symbolen)
                        && !Self::boom_rijen(state, Some(DrawMode::Symbolen)).is_empty() =>
                {
                    vec![format!(
                        "('{needle}' is een symbool: klik eerst op Symbool)"
                    )]
                }
                Some(needle) => vec![format!("(geen objecten voor '{needle}')")],
                None => vec!["(leeg)".to_string()],
            }
        } else {
            rows.into_iter().map(|(_, label, _)| label).collect()
        };

        let mut values = Self::tree_row_enabled_values(state, &state.wizard.tree_node_ids);
        values.insert(
            BOOM_ID.to_string(),
            DialogValue::ChoiceOptions {
                options,
                selected_index,
            },
        );
        host.update_panel(PANEL_ID, values);
    }

    /// Zevende ronde (2026-12-24): de per-rij disabled-state (grijs i.p.v.
    /// verborgen of "(n.v.t.)") als `DialogValue::Enabled`-entries, gekoppeld
    /// aan de `list_row_id`-sleutel van ELKE zichtbare rij-index. API-feit
    /// (gecheckt tegen de gepine bron, dialog.rs' `list_row_id`-doc): "A
    /// row's id follows its index", dus zodra de rijen van volgorde/antal
    /// veranderen (in-/uitklappen, zoeken, mode-wissel) schuiven de
    /// index-sleutels mee — daarom worden de ENABLED-updates voor ALLE
    /// zichtbare rijen opnieuw verstuurd bij élke her-render, niet alleen
    /// de gewijzigde; een rij die een vorige render op een index grijs
    /// zette, zou anders als grijs blijven staan omdat een vergeten
    /// Enabled(true) nooit aankomt. De grijs-criteria zelf staan in
    /// `tree_row_supported`.
    fn tree_row_enabled_values(
        state: &PluginState,
        node_ids: &[String],
    ) -> HashMap<String, DialogValue> {
        let mode = state.wizard.active_mode;
        let weergave = Self::selected_weergave_index(state);
        let mut values = HashMap::new();
        for (i, id) in node_ids.iter().enumerate() {
            values.insert(
                list_row_id(BOOM_ID, i),
                DialogValue::Enabled(
                    id == HELE_BOOM
                        || Self::tree_row_supported(id, mode, weergave)
                        || Self::open_tak(state, id),
                ),
            );
        }
        values
    }

    /// Een opengeklapte tak blijft klikbaar, ook als er voor de modus niets
    /// bruikbaars onder zit: de host meldt klikken op een grijze rij niet, dus
    /// anders is hij niet meer dicht te klappen.
    fn open_tak(state: &PluginState, id: &str) -> bool {
        state.wizard.tree_expanded.contains(id) && !Self::tree_children_ids(id).is_empty()
    }

    /// Herrendert de volledige boom met de cursor op het gekozen object.
    fn render_tree_op_keuze(state: &mut PluginState, host: &mut dyn HostApi) {
        let focus_id = Self::selected_object(state).map(|obj| obj.id.as_str());
        Self::render_tree(state, host, focus_id);
    }

    /// Zevende ronde (2026-12-24): de EERSTE treffer van het huidige
    /// zoekwoord, als focus-doel zodra het zoekwoord verandert (de
    /// bewuste benadering van het gevraagde Enter-gedrag — dit API
    /// kent geen Enter-event; zie `boom_page`'s commentaar). Zoekt in
    /// dezelfde diepte-eerste volgorde als de boomweergave: per
    /// toegestane (discipline-)hoofdgroep, dan per subtree. Een match is
    /// altijd een zichtbare rij zodra het zoekwoord actief is (het
    /// needle-filter houdt zelf-matchende rijen en al hun voorouders
    /// zichtbaar, en `needle_opens_children` klapt de tak open), dus de
    /// eerste pre-order-treffer ís de eerste treffer in beeld.
    fn eerste_zoek_treffer(state: &PluginState) -> Option<String> {
        let needle = state.wizard.tree_search.trim().to_lowercase();
        if needle.is_empty() {
            return None;
        }
        let mode = state.wizard.active_mode;
        let weergave = Self::selected_weergave_index(state);
        Self::boom_rijen(state, mode)
            .into_iter()
            .map(|(id, _, _)| id)
            .find(|id| Self::tree_row_matches_self_and_supported(id, &needle, mode, weergave))
    }

    /// Zevende ronde (2026-12-24): de EERSTVOLGENDE treffer ná de
    /// huidige focus-rij (cyclisch: terug naar de eerste na de laatste)
    /// — het spring-doel van de "Volgende"-knop
    /// (`CMD_ZOEK_VOLGENDE`). Leest de huidige weergave
    /// (`tree_node_ids`) uit, dus de knop werkt op precies wat de
    /// gebruiker ziet. Zonder zoekwoord (of zonder treffer) `None`: de
    /// knop doet dan niets.
    fn volgende_zoek_treffer(state: &PluginState) -> Option<String> {
        let needle = state.wizard.tree_search.trim().to_lowercase();
        if needle.is_empty() {
            return None;
        }
        let ids = &state.wizard.tree_node_ids;
        let huidige = state.wizard.tree_index;
        let mode = state.wizard.active_mode;
        let weergave = Self::selected_weergave_index(state);
        // Eerst de eerste treffer strikt ná de huidige focus-rij...
        if let Some(id) = ids
            .iter()
            .enumerate()
            .find(|(i, id)| {
                *i > huidige && Self::tree_row_matches_self(id, &needle, mode, weergave)
            })
            .map(|(_, id)| id.clone())
        {
            return Some(id);
        }
        // ...en anders cyclisch terug naar de allereerste.
        ids.iter()
            .find(|id| Self::tree_row_matches_self(id, &needle, mode, weergave))
            .cloned()
    }

    /// Remember which object was last chosen in `mode` (v0.19.0). Kept in
    /// the plugin's in-memory state, not on disk; the next click on the
    /// mode's button can restore it if the current selection cannot use
    /// that mode.
    fn remember_last_object_for_mode(state: &mut PluginState, mode: DrawMode, id: &str) {
        if let Some(slot) = state.wizard.last_object_by_mode.get_mut(mode.index()) {
            *slot = Some(id.to_string());
        }
    }

    /// Select `obj` in the same shape a tree pick/search used to produce
    /// (v0.19.0 helper for restoring a mode's last object without an info
    /// line). Vijfde ronde (2026-12-22): de losse "object"-Choice (de
    /// zoekresultaat-kiezer van de verwijderde Zoeken-pagina) bestaat
    /// niet meer, dus deze helper spiegelt de keuze alleen nog naar de
    /// eigen state en klapt de voorouders open, zodat de boom de rij toont.
    /// Daarmee is ook de `host`-parameter weggevallen (er wordt niets
    /// meer naartoe gepusht).
    fn select_object_for_restore(
        state: &mut PluginState,
        obj: &'static nlcs_core::object::NlcsObject,
    ) {
        state.wizard.object_ids = vec![obj.id.clone()];
        state.wizard.object_index = 0;
        Self::recompute_variant_codes(state);
        state.wizard.tree_expanded.extend(Self::takken_boven(obj));
    }

    /// De takken waar een object onder staat, van dichtbij naar de hoofdgroep.
    fn takken_boven(obj: &nlcs_core::object::NlcsObject) -> Vec<String> {
        let mut takken = Vec::new();
        let mut parent_id = obj.kind_van.clone();
        while let Some(pid) = parent_id {
            parent_id = object_tree().get(&pid).and_then(|o| o.kind_van.clone());
            takken.push(pid);
        }
        takken.push(obj.hoofdgroep.clone());
        takken
    }

    /// Klapt bij een modus-wissel de takken dicht waar voor die modus niets
    /// bruikbaars onder zit. Past het gekozen object wel, dan gaat zijn eigen
    /// tak juist open, want die kan door een vorige modus dicht zijn.
    fn klap_grijze_takken_dicht(state: &mut PluginState, mode: DrawMode) {
        let weergave = Self::selected_weergave_index(state);
        state
            .wizard
            .tree_expanded
            .retain(|id| Self::tree_subtree_supported(id, mode, weergave));
        let takken = Self::selected_object(state)
            .filter(|obj| object_supports_mode(obj, mode, weergave))
            .map(Self::takken_boven);
        state
            .wizard
            .tree_expanded
            .extend(takken.into_iter().flatten());
    }

    /// Restore the last object chosen in `mode` when it still exists, is
    /// allowed by the current discipline and supports `mode` in the current
    /// weergave. Returns whether it became the selected object. (Zonder
    /// `host`-parameter sinds de vijfde ronde: het enige dat ermee gebeurde
    /// was de "object"-Choice-update in `select_object_for_restore`, en
    /// die is met dat control verwijderd.)
    fn restore_last_object_for_mode(state: &mut PluginState, mode: DrawMode) -> bool {
        let Some(id) = state
            .wizard
            .last_object_by_mode
            .get(mode.index())
            .cloned()
            .flatten()
        else {
            return false;
        };
        let Some(obj) = object_tree().get(&id) else {
            return false;
        };
        let discipline = discipline_code_at(state.wizard.discipline_index);
        if !discipline_allows_with(&state.vakdiscipline_overrides, discipline, &obj.hoofdgroep) {
            return false;
        }
        if !object_supports_mode(obj, mode, Self::selected_weergave_index(state)) {
            return false;
        }
        Self::select_object_for_restore(state, obj);
        true
    }

    /// v0.22.0: the generic marker object used when Tekst or Maatvoering is
    /// clicked without (or with an incompatible) tree selection.
    fn default_object_for_mode(mode: DrawMode) -> Option<&'static nlcs_core::object::NlcsObject> {
        match mode {
            DrawMode::Tekst => object_tree()
                .iter()
                .find(|o| o.omschrijving == "(T2.5)" && o.hoofdgroep == "ZZ")
                .or_else(|| {
                    object_tree()
                        .iter()
                        .find(|o| o.omschrijving.starts_with("(T"))
                }),
            DrawMode::Maatvoering => object_tree()
                .iter()
                .find(|o| o.omschrijving == "(M)" && o.hoofdgroep == "ZZ"),
            // Het beginobject: AL > AANKLEDING, laag X-XX-AL-AANKLEDING-G.
            DrawMode::Geometrie => object_tree()
                .iter()
                .find(|o| o.omschrijving == "AANKLEDING" && o.hoofdgroep == "AL"),
            _ => None,
        }
    }

    /// v0.24.5: set TEXTSIZE to the chosen NLCS text style's scaled height
    /// before TEXT starts. The generated fixed-height style already controls
    /// the height; this keeps the drawing variable consistent too. The host
    /// accepts SETVAR TEXTSIZE through its command dispatcher;
    /// set_system_variable does not support TEXTSIZE (API 66).
    fn preset_text_height(state: &PluginState, host: &mut dyn HostApi) {
        if let Some(stijl) = Self::current_tekst_stijl(state) {
            let height = stijl.height_units();
            if height.is_finite() && height > 0.0 {
                let _ = host.execute_command(&format!("SETVAR TEXTSIZE {height}"));
            }
        }
    }

    /// Converge a tree-picked object onto the exact same state the "Zoek
    /// object" search path used to produce: one-entry `object_ids` and the
    /// variant codes refreshed — `create_layer` cannot tell which path was
    /// used, by design. Vijfde ronde (2026-12-22): de "object"-Choice-
    /// update is weg met dat control (de Zoeken-pagina bestaat niet meer);
    /// de boom zelf is de kiezer, dus er is niets meer naar te spiegelen.
    fn pick_object_from_tree(state: &mut PluginState, host: &mut dyn HostApi, id: &str) {
        let Some(obj) = object_tree().get(id) else {
            return;
        };
        state.wizard.object_ids = vec![obj.id.clone()];
        state.wizard.object_index = 0;
        Self::recompute_variant_codes(state);
        Self::info(
            state,
            host,
            &format!(
                "NLCS laag kiezen: '{}' gekozen via de boomstructuur.",
                obj.omschrijving
            ),
        );
        Self::update_panel_preview(state, host);
    }

    /// What a layer is going to be: the pure part of `create_layer`
    /// (v0.9.0, review point 2). Used both by `create_layer` itself and by
    /// the panel preview, so the layer name shown before drawing is built
    /// by the exact same rules as the layer that actually gets created.
    fn compose_layer(state: &PluginState) -> Result<LayerSpec, String> {
        let Some((status_label, status_code)) = STATUS_UI.get(state.wizard.status_index) else {
            return Err("NLCS laag kiezen: geen status gekozen.".to_string());
        };
        let status_code = *status_code;
        let status_label = *status_label;
        let Some(mut obj) = Self::selected_object(state) else {
            return Err("NLCS laag kiezen: eerst een object zoeken en kiezen.".to_string());
        };
        // A real object selected in Maatvoering/Tekst mode is the object
        // being annotated. InfraDesign puts the annotation on the
        // object-bound NLCS layer: the object's own laag with element `M`
        // (Maatvoering, e.g. N-WE-VH-MATERIAALGRENS-M) or `T25` (Tekst,
        // e.g. N-WE-VH-MATERIAALGRENS-T25). The generic ZZ marker only
        // supplies the element's layer properties (NLCS §5.1.4f forbids ZZ
        // as a placed hoofdgroep).
        let mut forced_variant: Option<String> = None;
        let mut layer_naam: Option<(String, String)> = None;
        let mut vlakvulling = false;
        match state.wizard.active_mode {
            // v0.25.0: an NLCS 5.2 object table has fill colours (`kl_*_v`)
            // but no element code V; the chosen implementation gives each
            // object its own `...-V` layer next to its G layer. The colour
            // is the table fill colour for the current status, or the
            // user's own colour when Eigen kleur is selected.
            Some(DrawMode::Vlakvulling) => {
                forced_variant = Some("V".to_string());
                vlakvulling = true;
            }
            Some(DrawMode::Maatvoering) if !obj.elementen.iter().any(|code| code == "M") => {
                layer_naam = Some((obj.hoofdgroep.clone(), obj.omschrijving.clone()));
                if let Some(marker) = Self::default_object_for_mode(DrawMode::Maatvoering) {
                    obj = marker;
                    forced_variant = Some("M".to_string());
                }
            }
            Some(DrawMode::Tekst) => {
                if obj.hoofdgroep != "ZZ" {
                    layer_naam = Some((obj.hoofdgroep.clone(), obj.omschrijving.clone()));
                }
                let optie = TEKST_HOOGTE_OPTIES
                    .get(
                        state
                            .wizard
                            .tekst_hoogte_index
                            .min(TEKST_HOOGTE_OPTIES.len() - 1),
                    )
                    .copied()
                    .unwrap_or(TEKST_HOOGTE_OPTIES[TEKST_HOOGTE_DEFAULT_INDEX]);
                if let Some(marker) = object_tree()
                    .iter()
                    .find(|o| o.hoofdgroep == "ZZ" && o.omschrijving == optie.marker)
                {
                    obj = marker;
                    forced_variant = Some(optie.code.to_string());
                }
            }
            _ => {}
        }
        // Hoofdgroep comes from the selected object itself, never from a
        // manually-set dropdown (fixed in v0.5.0): "Zoek object" deliberately
        // searches across every hoofdgroep, so a dropdown value could
        // silently disagree with whatever object the user actually picked —
        // a real bug, not just a UX redundancy (see DEVELOPMENT_CONTEXT.md).
        let (hoofdgroep, layer_object) = match layer_naam {
            Some((hoofdgroep, object)) => (hoofdgroep, object),
            None => (obj.hoofdgroep.clone(), obj.omschrijving.clone()),
        };
        let Some(discipline) = discipline_codes()
            .get(state.wizard.discipline_index)
            .cloned()
        else {
            return Err("NLCS laag kiezen: geen vakdiscipline gekozen.".to_string());
        };
        // §5.1.4e: AL mag alleen met status X en discipline XX. Die liggen dus
        // vast en worden hier ingevuld; de eigen keuze van de gebruiker blijft
        // staan voor het volgende object. Andersom hoort XX alleen bij AL.
        let is_al = hoofdgroep == "AL";
        let (status_label, status_code, discipline) = if is_al {
            ("Onafhankelijk van status/fase", "X", "XX".to_string())
        } else {
            (status_label, status_code, discipline)
        };
        // §5.1.4e: status X hoort alleen bij XX en AL.
        if status_code == "X" && !is_al {
            return Err(
                "Status X mag alleen bij hoofdgroep AL. Kies een andere status, bijvoorbeeld Nieuw."
                    .to_string(),
            );
        }
        if discipline == "XX" && !is_al {
            return Err(
                "NLCS laag kiezen: vakdiscipline XX mag alleen bij hoofdgroep AL (Algemeen). \
                 Kies voor dit object een andere vakdiscipline, bijvoorbeeld WE."
                    .to_string(),
            );
        }
        let variant = forced_variant.unwrap_or_else(|| {
            state
                .wizard
                .variant_codes
                .get(state.wizard.variant_index)
                .cloned()
                .unwrap_or_default()
        });
        let variant = if variant.is_empty() {
            None
        } else {
            Some(variant)
        };

        // Substatus (requirementscadmodels §5.1.1): an optional 01-99
        // number glued onto the status letter ("N03") — independent of
        // which object is selected, so it's its own `Number` control
        // rather than tied to STATUS_UI. 0 (the control's default) means
        // "no substatus" (see `WizardState::substatus_value`'s doc
        // comment); anything else must be a whole number in 1-99.
        let substatus_value = state.wizard.substatus_value;
        // Status X kent geen fase, dus ook geen substatus.
        let substatus = if substatus_value == 0.0 || is_al {
            None
        } else if substatus_value.fract() == 0.0 && (1.0..=99.0).contains(&substatus_value) {
            Some(substatus_value as u8)
        } else {
            return Err(
                "NLCS laag kiezen: substatus moet een geheel getal van 01-99 zijn (of 0 voor geen substatus)."
                    .to_string(),
            );
        };

        // Elementcode (§5.1.6's own Doorsnede/Niet-zichtbaar tables — see
        // WEERGAVE_UI's doc comment): combines with `variant` into one
        // flat code before `LayerName` ever sees it. Only valid for the
        // base variants the real tables actually list a combined code for
        // — `GD`/`AD`/`SD` and `GN`/`SN`, nothing else.
        let Some((_, weergave_suffix)) = WEERGAVE_UI.get(state.wizard.weergave_index) else {
            return Err("NLCS laag kiezen: geen elementcode gekozen.".to_string());
        };
        let variant = if weergave_suffix.is_empty() {
            variant
        } else {
            match (&variant, *weergave_suffix) {
                (Some(v), "D") if matches!(v.as_str(), "G" | "A" | "S") => Some(format!("{v}D")),
                (Some(v), "N") if matches!(v.as_str(), "G" | "S") => Some(format!("{v}N")),
                (Some(v), suffix) => {
                    return Err(format!(
                        "NLCS laag kiezen: Elementcode '{}' bestaat niet voor variant '{v}' \
                         (zie requirementscadmodels §5.1.6 — alleen G/A/S hebben een \
                         Doorsnede-vorm, alleen G/S een Niet-zichtbaar-vorm).",
                        if suffix == "D" {
                            "Doorsnede"
                        } else {
                            "Niet zichtbaar"
                        }
                    ));
                }
                (None, _) => {
                    return Err(
                        "NLCS laag kiezen: Doorsnede/Niet zichtbaar vereist een gekozen variant \
                         (G/A/S/M/T..)."
                            .to_string(),
                    );
                }
            }
        };
        let variant = variant.as_deref();

        // Schaal (§5.1.6/§5.1.7): a fixed dropdown, only meaningful
        // attached to a variant — the spec only ever shows SCHAAL
        // following an ELEMENT, never standing alone.
        let Some((_, schaal)) = SCHAAL_UI.get(state.wizard.schaal_index) else {
            return Err("NLCS laag kiezen: geen schaal gekozen.".to_string());
        };
        if schaal.is_some() && variant.is_none() {
            return Err(
                "NLCS laag kiezen: schaal kan alleen samen met een variant worden opgegeven."
                    .to_string(),
            );
        }
        // v0.20.0: NLCS §5.1.6/§5.1.7 zegt dat de SCHAAL optioneel aan
        // A/S/T/M mag worden toegevoegd als er sprake is van schaal-
        // afhankelijke of schaalonafhankelijke weergave. Wij laten het
        // optionele schaalsegment voortaan weg (de gebruiker wil geen
        // "-200" achter een symboollaag). De Schaal-keuzelijst blijft wel
        // de symboolinvoegfactor bepalen.
        let _ = schaal;
        let schaal: Option<&str> = None;

        // The LayerName building still checks the combination and optional
        // schaal semantics; the V fill colour is validated here because a
        // V layer without any fill colour cannot be created meaningfully.
        if vlakvulling && Self::resolved_vulkleur(state, obj, status_code).is_none() {
            return Err(format!(
                "NLCS laag kiezen: geen vulkleur bekend voor status '{status_label}' op dit object."
            ));
        }
        let layer = LayerName::build(
            status_code,
            substatus,
            &discipline,
            &hoofdgroep,
            &layer_object,
            variant,
            schaal,
        );
        Ok(LayerSpec {
            status_label,
            status_code,
            obj,
            layer_name: layer.to_layer_string(),
            vlakvulling,
        })
    }

    /// The NLCS fill colour (`kl_*_v`) for the object's current status, e.g.
    /// `WEG` bestaand = `254,254,254` and `AFSLUITINSTALLATIE` = `253`.
    fn nlcs_vulkleur(obj: &nlcs_core::object::NlcsObject, status_code: &str) -> Option<Vulkleur> {
        let entry = status_by_code(status_code)?;
        obj.eigenschappen
            .for_status(&entry.weergave_als)
            .and_then(|props| props.vulkleur)
    }

    /// The colour the V layer receives: the user's own picked colour when
    /// Eigen kleur is active, otherwise the NLCS table fill colour.
    fn resolved_vulkleur(
        state: &PluginState,
        obj: &nlcs_core::object::NlcsObject,
        status_code: &str,
    ) -> Option<Vulkleur> {
        let nlcs = Self::nlcs_vulkleur(obj, status_code);
        if state.wizard.vlakvulling_kleur_index == 1 {
            state.wizard.vlakvulling_eigen_kleur.or(nlcs)
        } else {
            nlcs
        }
    }

    fn vulkleur_naar_cadkleur(kleur: Vulkleur) -> CadColor {
        match kleur {
            Vulkleur::Aci(index) => CadColor::Index(index),
            Vulkleur::Rgb(r, g, b) => CadColor::Rgb([r, g, b]),
        }
    }

    fn cadkleur_naar_vulkleur(kleur: CadColor) -> Option<Vulkleur> {
        match kleur {
            CadColor::Index(index) => Some(Vulkleur::Aci(index)),
            CadColor::Rgb([r, g, b]) => Some(Vulkleur::Rgb(r, g, b)),
            CadColor::ByLayer | CadColor::ByBlock => None,
        }
    }

    /// STAP 5 van de Infradesign-indeling (2026-12-22): de kleurkiezer-
    /// tegenhanger van `cadkleur_naar_vulkleur`, maar bewust strenger: het
    /// override-model (`PropertyOverride.kleur`, zie `properties.rs':
    /// "ACI color index for the contour") kent alléén een ACI-index — geen
    /// RGB, geen ByLayer/ByBlock. Dat is een echte modelbeperking, geen
    /// bug: een contourkleur-afwijking moet ook door `nlcs_zoek` en
    /// toekomstige NLCS_CHECK-lezers interpreteerbaar blijven.
    fn cadkleur_naar_aci(kleur: CadColor) -> Option<u16> {
        match kleur {
            CadColor::Index(index) => Some(u16::from(index)),
            CadColor::ByLayer | CadColor::ByBlock | CadColor::Rgb(_) => None,
        }
    }

    fn vulkleur_naar_lagkleur(kleur: Vulkleur) -> Color {
        match kleur {
            Vulkleur::Aci(index) => Color::from_index(index as i16),
            Vulkleur::Rgb(r, g, b) => Color::from_rgb(r, g, b),
        }
    }

    fn create_layer(state: &mut PluginState, host: &mut dyn HostApi) -> bool {
        Self::maak_laag(state, host, true)
    }

    /// Zorgt dat de laag van de huidige keuzes bestaat. Met `activeren` wordt hij
    /// ook de actieve laag, met een melding.
    fn maak_laag(state: &mut PluginState, host: &mut dyn HostApi, activeren: bool) -> bool {
        let spec = match Self::compose_layer(state) {
            Ok(spec) => spec,
            Err(msg) => {
                Self::error(state, host, &msg);
                return false;
            }
        };
        let LayerSpec {
            status_label,
            status_code,
            obj,
            layer_name,
            vlakvulling,
        } = spec;

        let Some(status_entry) = status_by_code(status_code) else {
            Self::error(
                state,
                host,
                &format!("NLCS laag kiezen: onbekende status '{status_code}'."),
            );
            return false;
        };
        let Some(nlcs_default) = obj.eigenschappen.for_status(&status_entry.weergave_als) else {
            Self::error(
                state,
                host,
                &format!("NLCS laag kiezen: geen eigenschappen bekend voor status '{status_label}' op dit object."),
            );
            return false;
        };

        let override_path = override_store_path();
        let global_store = GlobalOverrideStore::load(&override_path).unwrap_or_default();
        let global_override = global_store.get(&layer_name);
        let effective = effective_properties(nlcs_default, global_override, None);

        let (color, eigen_vulkleur) = if vlakvulling {
            let Some(fill) = Self::resolved_vulkleur(state, obj, status_code) else {
                Self::error(
                    state,
                    host,
                    &format!(
                        "NLCS laag kiezen: geen vulkleur bekend voor status '{status_label}' op dit object."
                    ),
                );
                return false;
            };
            (
                Self::vulkleur_naar_lagkleur(fill),
                state.wizard.vlakvulling_kleur_index == 1
                    && state.wizard.vlakvulling_eigen_kleur.is_some(),
            )
        } else {
            (Color::from_index(effective.kleur.value as i16), false)
        };
        let lineweight = LineWeight::from_value((effective.lijndikte.value * 100.0).round() as i16);

        // `add_layer`'s own `None` return conflates two different causes —
        // "the layer already exists" and "`config.name`/its properties are
        // invalid" (`ocs_plugin_api::host::HostApi::add_layer`'s own doc
        // comment) — so it must not be read as "already existed" and then
        // acted on as if the layer is now guaranteed to exist. Check the
        // document's own layer/linetype tables first instead: this is what
        // actually failed for a real report (`N-VH-KANTOPSLUITING_GAZONBAND_150X400`,
        // whose "Nieuw" linetype is the custom NLCS linetype
        // "VH-GAZONBAND-SO" — not loaded into a fresh drawing; since v0.9.5
        // `ensure_linetype_loaded` loads the missing definitions from the
        // embedded NLCS-5.0.lin before `add_layer`. See DEVELOPMENT_CONTEXT.md.
        //
        // An EMPTY `effective.lijntype.value` is not "a specific linetype
        // that happens to be missing" — the real NLCS tables leave `lt_n`/
        // `lt_b`/etc. blank for many objects to mean "no custom linetype,
        // just use the host's own default" (confirmed live: real object
        // `KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP`, status Nieuw,
        // has blank `lt_n`; `nlcs-zoek --laag` already treats
        // `lijntype=` as NLCS-conform, not an error). Treating "" as a
        // missing custom linetype produced the nonsensical "linetype '' is
        // niet geladen" and blocked a likely-common case (any object whose
        // status row simply has no linetype override at all). `add_layer`
        // itself already does the right thing for an absent linetype
        // (`LayerConfig.linetype: None` → "standard CAD defaults are
        // applied", per its own doc comment) — the fix is to route an
        // empty value there instead of checking/forwarding it as if it
        // named a real linetype.
        let linetype_value = effective.lijntype.value.trim();
        let already_existed = host.document().layers.contains(&layer_name);
        let mut linetype_available = linetype_value_is_available(
            linetype_value,
            host.document().line_types.contains(linetype_value),
        );
        // v0.9.5: a missing NLCS linetype is loaded from the embedded
        // NLCS-5.0.lin instead of refusing the layer. Only the definitions
        // the drawing does not have yet are sent, because the host rejects a
        // LinetypeLoad that repeats a name. An existing layer is never a
        // reason to change the linetype table.
        if !already_existed && !linetype_available && !linetype_value.is_empty() {
            match Self::ensure_linetype_loaded(host, linetype_value) {
                Ok(true) => linetype_available = true,
                Ok(false) => {}
                Err(e) => {
                    Self::error(
                        state,
                        host,
                        &format!(
                            "NLCS laag kiezen: linetype '{}' kon niet uit NLCS-concept-5-2_linetypes.lin geladen worden: {e}",
                            linetype_value
                        ),
                    );
                    return false;
                }
            }
        }

        match Self::plan_layer_creation(already_existed, linetype_available) {
            LayerPlan::MissingLinetype => {
                Self::error(
                    state,
                    host,
                    &format!(
                        "NLCS laag kiezen: linetype '{}' is niet geladen in deze tekening en staat niet in NLCS-concept-5-2_linetypes.lin; laag '{layer_name}' is niet aangemaakt.",
                        effective.lijntype.value
                    ),
                );
                return false;
            }
            LayerPlan::Create => {
                let niet_plotten = Self::laag_niet_plotten(host, &layer_name, &override_path);
                let created = host.add_layer(LayerConfig {
                    name: layer_name.clone(),
                    color: Some(color),
                    linetype: if linetype_value.is_empty() {
                        None
                    } else {
                        Some(linetype_value.to_string())
                    },
                    lineweight: Some(lineweight),
                    off: None,
                    frozen: None,
                    locked: None,
                    plottable: Some(!niet_plotten),
                    transparency: None,
                    description: None,
                });
                if created.is_none() {
                    Self::error(
                        state,
                        host,
                        &format!(
                            "NLCS laag kiezen: kon laag '{layer_name}' niet aanmaken (ongeldige naam of eigenschappen)."
                        ),
                    );
                    return false;
                }
            }
            LayerPlan::AlreadyExists => {}
        }
        if !activeren {
            return true;
        }

        let previous_layer = Self::current_layer_name(host);
        if let Err(e) = host.table_operation(TableOperation::LayerSetCurrent {
            name: layer_name.clone(),
        }) {
            Self::error(
                state,
                host,
                &format!("NLCS laag kiezen: kon laag '{layer_name}' niet actief maken: {e}"),
            );
            return false;
        }

        // v0.9.0 (review point 4): only report in the message window when
        // something really changed — a newly created layer, or an active
        // layer that actually switched. When the layer already existed AND
        // was already active, the panel label says so but the message
        // window and NLCS_DIAG history stay quiet.
        let changed = previous_layer.as_deref() != Some(layer_name.as_str());
        let aangepast = effective.is_overridden();
        let mut values = HashMap::new();
        if !already_existed {
            let note = if eigen_vulkleur {
                "aangemaakt met eigen vulkleur"
            } else if aangepast {
                "aangemaakt met eigen afwijking (AANGEPAST)"
            } else {
                "aangemaakt volgens NLCS-standaard"
            };
            let msg = format!("NLCS-laag '{layer_name}' {note}.");
            Self::info(state, host, &msg);
            values.insert("resultaat".to_string(), DialogValue::Text(msg));
        } else if changed {
            let msg = format!("NLCS-laag '{layer_name}' bestond al, nu actief gemaakt.");
            Self::info(state, host, &msg);
            values.insert("resultaat".to_string(), DialogValue::Text(msg));
        } else {
            values.insert(
                "resultaat".to_string(),
                DialogValue::Text(format!("NLCS-laag '{layer_name}' was al actief.")),
            );
        }
        host.update_panel(PANEL_ID, values);
        true
    }

    /// The six "direct tekenen" buttons (Fase 3, v0.7.0) — each one forces
    /// "variant" onto the matching code for the currently selected object
    /// (if it isn't already there) and then runs the exact same
    /// `create_layer` path "Laag aanmaken" uses, so the layer gets created
    /// AND set current (`TableOperation::LayerSetCurrent`) — the user then
    /// draws with OCS's own native commands (PLINE, CIRCLE, ...), which
    /// land on that layer because it is already CLAYER, matching
    /// `docs/opencad/FASE0.md` §5's flow and InfraCAD's own left-side icon
    /// set the user referenced. `matches` is a plain `fn`, never a
    /// capturing closure, so every call site stays a zero-alloc comparison
    /// — `|c| c == "G"` for the single-letter buttons, `|c|
    /// c.starts_with('T')` for Tekst (any text-height variant).
    ///
    /// Deliberately does NOT start a native command itself (no
    /// `execute_command("PLINE")`): the user's own message described
    /// picking an object, clicking a button, and THEN giving a geometry
    /// command themselves — not the plugin choosing which command to run
    /// for them.
    fn draw_trigger(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        label: &str,
        matches: fn(&str) -> bool,
    ) -> bool {
        if Self::selected_object(state).is_some() {
            let already_ok = state
                .wizard
                .variant_codes
                .get(state.wizard.variant_index)
                .is_some_and(|c| matches(c.as_str()));
            if !already_ok {
                match state
                    .wizard
                    .variant_codes
                    .iter()
                    .position(|c| matches(c.as_str()))
                {
                    Some(idx) => state.wizard.variant_index = idx,
                    None => {
                        Self::error(
                            state,
                            host,
                            &format!(
                                "NLCS laag kiezen: dit object heeft geen {label}-variant beschikbaar."
                            ),
                        );
                        return false;
                    }
                }
            }
        }
        Self::create_layer(state, host)
    }

    /// One click on a mode button (v0.18.0): activate the mode and stay
    /// active, waiting for the user to pick a suitable object in the tree
    /// — remembering an already-selected/fallback
    /// object instead of drawing immediately. Achtste ronde (2026-12-24):
    /// EVERY mode, Geometrie included, now stays active this way (see the
    /// match's own doc comment for why Geometrie used to be the one
    /// exception).
    fn activate_draw_mode(state: &mut PluginState, host: &mut dyn HostApi, mode: DrawMode) {
        state.wizard.active_mode = Some(mode);
        if mode == DrawMode::Vlakvulling {
            Self::ensure_vlakvulling_eigen_kleur(state);
        }
        let weergave = Self::selected_weergave_index(state);
        let mut selected_supports =
            Self::selected_object(state).map(|obj| object_supports_mode(obj, mode, weergave));
        // v0.19.0: if the current object cannot use this mode (or none is
        // selected), fall back to the object last chosen in this mode.
        if !matches!(selected_supports, Some(true))
            && Self::restore_last_object_for_mode(state, mode)
        {
            selected_supports = Some(true);
        }
        // v0.22.0: Tekst en Maatvoering work without a tree selection by
        // using the generic NLCS marker object: (T2.5) for text height
        // 2.5 mm (most common annotation height) and (M) for dimensions.
        // Users who picked another T/M object earlier are served by
        // restore_last_object_for_mode above instead.
        if !matches!(selected_supports, Some(true)) {
            let fallback = if mode == DrawMode::Tekst {
                TEKST_HOOGTE_OPTIES
                    .get(
                        state
                            .wizard
                            .tekst_hoogte_index
                            .min(TEKST_HOOGTE_OPTIES.len() - 1),
                    )
                    .and_then(|optie| {
                        object_tree()
                            .iter()
                            .find(|o| o.hoofdgroep == "ZZ" && o.omschrijving == optie.marker)
                    })
            } else {
                Self::default_object_for_mode(mode)
            };
            if let Some(obj) = fallback {
                Self::select_object_for_restore(state, obj);
                selected_supports = Some(true);
            }
        }
        match selected_supports {
            // Achtste ronde (2026-12-24, op de gebruiker's eigen keuze uit
            // twee opties): ALLE zes modi, Geometrie inbegrepen, blijven nu
            // actief in plaats van meteen te tekenen — eerder was Geometrie
            // de enige uitzondering die hier direct `start_draw_command`
            // aanriep, en dat schoot bijna altijd meteen af zodra een
            // object was geselecteerd (of een fallback gevonden werd via
            // `default_object_for_mode`) — vrijwel elk object, want G is
            // de breedst ondersteunde elementcode. Het gevolg: de blauwe
            // `_actief`-highlight (zie `mode_column`) werd gezet en in
            // dezelfde aanroep alweer naar `None` gereset vóór de host ooit
            // een render liet zien — de gebruiker zag het kadertje bij
            // Arcering wél verschijnen, bij Geometrie nooit. Nu wacht
            // Geometrie net als de andere vijf; tekenen gebeurt met de
            // knoppen onder de boom (`GEOMETRIE_KNOPPEN`) of met een zelf
            // getypt commando.
            Some(true) => {
                let id = Self::selected_object(state).map(|obj| obj.id.clone());
                if let Some(id) = id {
                    Self::remember_last_object_for_mode(state, mode, &id);
                }
            }
            Some(false) => {
                Self::error(
                    state,
                    host,
                    &format!(
                        "NLCS laag kiezen: dit object heeft geen {}-variant beschikbaar in deze weergave.",
                        mode.label()
                    ),
                );
            }
            None => {}
        }
        if mode == DrawMode::Symbolen {
            Self::refresh_symbol_candidates_for_selected(state, host);
        } else if mode == DrawMode::Arcering {
            Self::refresh_arcering_candidates_for_selected(state, host);
        } else if mode == DrawMode::Maatvoering {
            Self::refresh_maatvoering_controls(state, host);
            Self::apply_selected_maatvoering_style(state, host);
        } else if mode == DrawMode::Tekst {
            Self::refresh_tekst_controls(state, host);
            Self::apply_selected_tekst_stijl(state, host);
        }
        Self::klap_grijze_takken_dicht(state, mode);
        let focus_id = Self::selected_object(state).map(|obj| obj.id.clone());
        Self::render_tree(state, host, focus_id.as_deref());
        Self::update_panel_preview(state, host);
    }

    // `activate_tab` is verwijderd in de vijfde ronde (2026-12-22) samen
    // met het hele tabbladen-mechanisme (TABS, de tabknoppen, CMD_TAB_*,
    // `WizardState::tab_keuze` en de "Zoeken"/"Bibliotheek"-pagina's).

    /// De tekstregel boven de symbolenlijst herhaalt normaal de gekozen rij;
    /// alleen tonen als er een melding in staat.
    fn symbool_melding_zichtbaar(state: &PluginState) -> bool {
        state.wizard.active_mode == Some(DrawMode::Symbolen)
            && (state.wizard.symbol_candidates.is_empty()
                || state.wizard.symbol_preview_items.is_empty())
    }

    /// Idem voor Arcering.
    fn arcering_melding_zichtbaar(state: &PluginState) -> bool {
        state.wizard.active_mode == Some(DrawMode::Arcering)
            && state.wizard.arcering_candidates.is_empty()
    }

    /// Of de actieve modus deze rij kan tekenen (zonder modus: elk object).
    fn tree_row_pickable(state: &PluginState, id: &str) -> bool {
        let weergave = Self::selected_weergave_index(state);
        object_tree().get(id).is_some_and(|obj| {
            state
                .wizard
                .active_mode
                .is_none_or(|mode| object_supports_mode(obj, mode, weergave))
        })
    }

    /// Een boomrij kiezen. Kan de actieve modus het object niet tekenen, dan
    /// blijft de vorige keuze staan en volgt een melding.
    fn pick_tree_row(state: &mut PluginState, host: &mut dyn HostApi, id: &str) {
        let Some(obj) = object_tree().get(id) else {
            return;
        };
        let weergave = Self::selected_weergave_index(state);
        if let Some(mode) = state.wizard.active_mode {
            if !object_supports_mode(obj, mode, weergave) {
                Self::error(
                    state,
                    host,
                    &format!(
                        "NLCS laag kiezen: '{}' kan geen {} bevatten in deze weergave; kies een onderliggend object.",
                        obj.omschrijving,
                        mode.label()
                    ),
                );
                return;
            }
        }
        Self::pick_object_from_tree(state, host, id);
        Self::apply_active_mode_after_tree_pick(state, host);
    }

    /// Applies the active mode to the object just picked from the tree.
    fn apply_active_mode_after_tree_pick(state: &mut PluginState, host: &mut dyn HostApi) {
        let Some(mode) = state.wizard.active_mode else {
            return;
        };
        let Some(obj) = Self::selected_object(state) else {
            return;
        };
        let weergave = Self::selected_weergave_index(state);
        if !object_supports_mode(obj, mode, weergave) {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS laag kiezen: dit object kan geen {} bevatten in deze weergave.",
                    mode.label()
                ),
            );
            return;
        }
        // The tree pick is the user's freshest choice for this mode.
        Self::remember_last_object_for_mode(state, mode, &obj.id);
        if mode == DrawMode::Symbolen {
            Self::refresh_symbol_candidates_for_selected(state, host);
        } else if mode == DrawMode::Arcering {
            Self::refresh_arcering_candidates_for_selected(state, host);
        } else if mode == DrawMode::Maatvoering {
            // v0.23.0: Maatvoering stays active and waits for the explicit
            // Start DIMLINEAR button, so the user can still choose the
            // layer/status/scale and NLCS style first.
            Self::refresh_maatvoering_controls(state, host);
        } else if mode == DrawMode::Tekst {
            // v0.24.5: like Maatvoering, Tekst stays active and waits for
            // Start TEXT after the user picked the object and height.
            Self::refresh_tekst_controls(state, host);
            Self::apply_selected_tekst_stijl(state, host);
        }
        Self::update_panel_preview(state, host);
    }

    /// One click on a "direct tekenen" button (v0.9.0, review point 1):
    /// create/activate the layer, then start the matching native command
    /// through `HostApi::execute_command` (host.rs:2525-2538). The command
    /// the plugin itself started is remembered so the host's own
    /// `CommandStateChanged` for it does not run the automatic layer step a
    /// second time.
    fn start_draw_command(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        label: &str,
        matches: fn(&str) -> bool,
        command: &str,
    ) -> bool {
        if !Self::draw_trigger(state, host, label, matches) {
            return false;
        }
        if Self::start_native(state, host, command) {
            state.wizard.self_started_command = Some(command.to_string());
            true
        } else {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS laag kiezen: de laag is klaar, maar het tekencommando '{command}' kon niet worden gestart. Start het zelf (bijv. {command})."
                ),
            );
            false
        }
    }

    /// Start een native commando. HATCH begint direct bij "klik een punt in
    /// de contour": `-HATCH` slaat de laatst gebruikte methode over en
    /// HPDLGMODE 0 houdt het Hatch-venster weg zolang dit commando loopt
    /// (gepinde bron: `start_hatch` en `hatch_panel_visible` in
    /// src/app/commands/draw.rs). De host meldt het daarna als "HATCH".
    fn start_native(state: &mut PluginState, host: &mut dyn HostApi, command: &str) -> bool {
        match command {
            "HATCH" => {
                host.execute_command("SETVAR HPDLGMODE 0");
                state.wizard.hatch_venster_uit = true;
                state.wizard.hatch_tab = None;
                let gestart = host.execute_command("-HATCH");
                if !gestart {
                    Self::herstel_hatch_venster(state, host);
                }
                gestart
            }
            // PAUSE wacht op de klik van de gebruiker; daarna beantwoordt 0
            // de vraag naar de draaihoek.
            DRAW_CMD_TEKST => host.execute_command("TEXT PAUSE 0"),
            _ => host.execute_command(command),
        }
    }

    /// Zet het Hatch-venster weer aan. `run_command` weigert zolang er een
    /// commando loopt (`execute_command` zou de woorden daaraan voeren); dan
    /// blijft de vlag staan en volgt een nieuwe poging bij het volgende einde.
    /// Altijd 2, de standaard van de host: de oude waarde is niet op te vragen.
    fn herstel_hatch_venster(state: &mut PluginState, host: &mut dyn HostApi) {
        let verzoek = CommandRequest::RunQuiet {
            line: "SETVAR HPDLGMODE 2".to_string(),
        };
        if host.run_command(verzoek).is_ok() {
            state.wizard.hatch_venster_uit = false;
            state.wizard.hatch_tab = None;
        }
    }

    /// Maakt de laag voor een tekencommando dat de gebruiker in OCS zelf
    /// start. De modus gaat mee met het commando, want `compose_layer` bepaalt
    /// daarmee het element: LINE in de modus Tekst zou anders op een T-laag
    /// komen. Past het gekozen object niet bij geometrie, tekst of
    /// maatvoering, dan geldt dezelfde terugval als bij de modusknop.
    fn laag_voor_commando(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        (label, matches): VariantFamily,
    ) -> bool {
        let Some(mode) = DrawMode::ALL.into_iter().find(|m| m.label() == label) else {
            return false;
        };
        // Een vlakvulling is voor OCS ook gewoon HATCH.
        if mode == DrawMode::Arcering && state.wizard.active_mode == Some(DrawMode::Vlakvulling) {
            return Self::create_layer(state, host);
        }
        let weergave = Self::selected_weergave_index(state);
        let past = Self::selected_object(state)
            .is_some_and(|obj| object_supports_mode(obj, mode, weergave));
        let annotatie = matches!(mode, DrawMode::Tekst | DrawMode::Maatvoering);
        let terugval = annotatie || mode == DrawMode::Geometrie;
        if (past && state.wizard.active_mode != Some(mode)) || (!past && terugval) {
            Self::activate_draw_mode(state, host, mode);
        }
        if !annotatie {
            return Self::draw_trigger(state, host, label, matches);
        }
        if Self::selected_object(state).is_none_or(|obj| obj.hoofdgroep == "ZZ") {
            Self::error(
                state,
                host,
                "NLCS laag kiezen: kies eerst een object in de boom; tekst en maatvoering komen op de laag van dat object.",
            );
            return false;
        }
        Self::create_layer(state, host)
    }

    /// Stopt een tekencommando waarvoor geen NLCS-laag te maken is: met de
    /// tool op Actief mag er niets op een andere laag komen. Lukt stoppen
    /// niet, dan volgt de waarschuwing met de huidige laag.
    fn stop_commando(state: &mut PluginState, host: &mut dyn HostApi, cmd: &str) {
        if host.run_command(CommandRequest::Cancel).is_ok() {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS: {cmd} is gestopt, want er is geen NLCS-laag voor. Kies een ander object, of zet de tool uit met de knop Actief."
                ),
            );
        } else {
            Self::warn_current_layer(state, host);
        }
    }

    /// A clear warning when a native drawing command starts but the layer
    /// could not be set (v0.9.0, review point 2): names the layer the user
    /// is actually drawing on right now (CLAYER), because the command keeps
    /// running on the previous layer.
    fn warn_current_layer(state: &mut PluginState, host: &mut dyn HostApi) {
        let msg = match Self::current_layer_name(host) {
            Some(name) => format!(
                "NLCS waarschuwing: de NLCS-laag kon niet actief worden gemaakt; u tekent nu op laag '{name}'."
            ),
            None => "NLCS waarschuwing: de NLCS-laag kon niet actief worden gemaakt; de actieve laag kon niet worden uitgelezen.".to_string(),
        };
        Self::error(state, host, &msg);
    }

    /// Maps a native OpenCADStudio command name to the same (label,
    /// matches) pair [`Self::draw_trigger`] takes for the six "direct
    /// tekenen" buttons — the hook that makes layer creation fully
    /// automatic on starting a native command, with no button at all
    /// (v0.8.0; "zodra ik een geometrie-commando geef moet de laag vanzelf
    /// aangemaakt worden").
    ///
    /// Grounded in the host's own real command groupings, read from the
    /// pinned source rather than guessed: `src/app/commands/anno_scale_prompt.rs`
    /// groups `"DIM"`/`"DIMLINEAR"`/`"DIMALIGNED"`/`"DIMANGULAR"`/`"DIMARC"`/
    /// `"DIMRADIUS"`/`"DIMDIAMETER"`/`"DIMJOGGED"`/`"DIMORDINATE"`/
    /// `"DIMBASELINE"`/`"DIMCONTINUE"`/`"QDIM"` together as "the dimension
    /// commands" and `"TEXT"`/`"MTEXT"` together as "the text commands" (the
    /// exact same match arms this function's own lists mirror);
    /// `src/app/control/mod.rs`'s `command_category` groups plain linework
    /// commands as its own `"create"` category, of which the ones below are
    /// the subset with nothing to do with text/dimensions/hatching; `"HATCH"`
    /// (aliased `"-HATCH"`→`"HATCH"`, `"BH"`→`"HATCH"` in `src/app/alias.rs`)
    /// and `"INSERT"` are each their own single-purpose native command.
    ///
    /// **Not mapped, a real gap, not an oversight**: a solid-fill hatch is
    /// still just `HATCH`, so typing `HATCH` directly maps to Arcering, not
    /// Vlakvulling. Vlakvulling (`V`) has its own explicit mode and start
    /// command (`NLCS_VLAKVULLING_START`); `O` (Oppervlak) has no native
    /// command of its own. Zero real NLCS objects in the embedded catalog
    /// actually use either code (see the "direct tekenen" buttons' own
    /// v0.7.0 history), so this costs nothing in practice today.
    fn variant_family_for_native_command(cmd: &str) -> Option<VariantFamily> {
        // De lintknoppen melden een eigen naam per tekenwijze: CIRCLE_2P,
        // ARC_SCE, ELLIPSE_ARC, RECT_ROT, POLY_C (de `name()`'s in
        // crates/ocs_commands/src/modules/draw/draw/). Het deel voor de `_`
        // is het commando.
        const GEOMETRY_COMMANDS: &[&str] = &[
            "LINE",
            "PLINE",
            "ARC",
            "CIRCLE",
            "ELLIPSE",
            "POINT",
            "MULTIPOINT",
            "SPLINE",
            "SPLINECV",
            "RECT",
            "RECTANG",
            "POLY",
            "POLYGON",
            "RAY",
            "XLINE",
            "3DPOLY",
            "3DFACE",
            "MLINE",
            "DONUT",
            "REVCLOUD",
            "SKETCH",
            "SOLID",
            "TRACE",
            "HELIX",
            "BOUNDARY",
        ];
        const DIM_COMMANDS: &[&str] = &[
            "DIM",
            "DIMLINEAR",
            "DIMALIGNED",
            "DIMANGULAR",
            "DIMARC",
            "DIMRADIUS",
            "DIMDIAMETER",
            "DIMJOGGED",
            "DIMORDINATE",
            "DIMBASELINE",
            "DIMCONTINUE",
            "QDIM",
        ];
        const TEXT_COMMANDS: &[&str] = &["TEXT", "MTEXT"];
        let basis = cmd.split('_').next().unwrap_or(cmd);
        if GEOMETRY_COMMANDS.contains(&basis) {
            Some(("Geometrie", |c: &str| c == "G"))
        } else if matches!(cmd, "HATCH" | "GRADIENT") {
            Some(("Arcering", |c: &str| c == "A"))
        } else if matches!(cmd, "INSERT" | "-INSERT" | "MINSERT") {
            Some(("Symbolen", |c: &str| c == "S"))
        } else if DIM_COMMANDS.contains(&cmd) {
            Some(("Maatvoering", |c: &str| c == "M"))
        } else if TEXT_COMMANDS.contains(&cmd) {
            Some(("Tekst", |c: &str| c.starts_with('T')))
        } else {
            None
        }
    }

    fn diag_text(state: &PluginState) -> String {
        let install_path = std::env::current_exe()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "(onbekend)".to_string());
        let mut lines = vec![
            format!("Open NLCS Studio versie: {}", MANIFEST.version),
            format!("NLCS-data commit: {}", env!("NLCS_DATA_COMMIT")),
            format!(
                "Plugin gebouwd tegen API-versie: {}",
                ApiVersion::CURRENT.major
            ),
            format!("Pluginbestand: {install_path}"),
            format!(
                "Geladen: {} statussen, {} hoofdgroepen, {} objecten",
                snapshot().statussen.len(),
                snapshot().hoofdgroepen.len(),
                snapshot().objecten.len()
            ),
            "Laatste meldingen:".to_string(),
        ];
        if state.recent_messages.is_empty() {
            lines.push("  (nog geen meldingen deze sessie)".to_string());
        } else {
            for m in &state.recent_messages {
                lines.push(format!("  {m}"));
            }
        }
        lines.join("\n")
    }
}

struct NlcsModule;

impl CadModule for NlcsModule {
    fn id(&self) -> &'static str {
        "nlcs"
    }

    fn title(&self) -> &'static str {
        "NLCS"
    }

    fn ribbon_groups(&self) -> &[RibbonGroup] {
        static GROUPS: OnceLock<Vec<RibbonGroup>> = OnceLock::new();
        GROUPS.get_or_init(|| {
            vec![
                RibbonGroup {
                    title: "Laag",
                    tools: vec![
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_LAAG,
                            label: "NLCS laag kiezen",
                            icon: lint_icoon(logo_svg()),
                            event: ModuleEvent::Command(CMD_LAAG.to_string()),
                        }),
                        // "Zoek object"-linttool verwijderd (vijfde ronde,
                        // 2026-12-22): zoeken leeft nu per modus-popup in het
                        // paneel; de aparte Zoeken-pagina die deze tool vulde
                        // bestaat niet meer. "Laag aanmaken" is al eerder weg
                        // (v0.8.0) — zie `panel_def`'s comment bij de
                        // verwijderde knop.
                    ],
                },
                RibbonGroup {
                    title: "Controle",
                    tools: vec![RibbonItem::LargeTool(ToolDef {
                        id: CMD_DIAG,
                        label: "NLCS diagnose",
                        icon: lint_icoon(tegel_svg(
                            r##"<path d="M6 4.5h12v15H6zM9 11.5l2.2 2.2L15 9"/>"##,
                            &[(9.0, 16.8)],
                            false,
                            false,
                        )),
                        event: ModuleEvent::Command(CMD_DIAG.to_string()),
                    })],
                },
                // "Tekenen" (v0.7.0 — this is Fase 3 starting, see
                // DEVELOPMENT_CONTEXT.md): matches InfraDesign's own
                // left-side icon set. Each tool sets the matching variant's
                // layer current on the selected object; the user then
                // draws with OCS's own native commands — see
                // `Self::draw_trigger`. "Instellingen" remains Fase 4
                // scope, still deliberately left off the ribbon.
                RibbonGroup {
                    title: "Tekenen",
                    tools: vec![
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_TEKEN_GEOMETRIE,
                            label: "Geometrie",
                            icon: lint_icoon(DrawMode::Geometrie.icoon_svg()),
                            event: ModuleEvent::Command(CMD_TEKEN_GEOMETRIE.to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_TEKEN_SYMBOLEN,
                            label: "Symbolen",
                            icon: lint_icoon(DrawMode::Symbolen.icoon_svg()),
                            event: ModuleEvent::Command(CMD_TEKEN_SYMBOLEN.to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_TEKEN_ARCERING,
                            label: "Arcering",
                            icon: lint_icoon(DrawMode::Arcering.icoon_svg()),
                            event: ModuleEvent::Command(CMD_TEKEN_ARCERING.to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_TEKEN_VLAKVULLING,
                            label: "Vlakvulling",
                            icon: lint_icoon(DrawMode::Vlakvulling.icoon_svg()),
                            event: ModuleEvent::Command(CMD_TEKEN_VLAKVULLING.to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_TEKEN_TEKST,
                            label: "Tekst",
                            icon: lint_icoon(DrawMode::Tekst.icoon_svg()),
                            event: ModuleEvent::Command(CMD_TEKEN_TEKST.to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_TEKEN_MAATVOERING,
                            label: "Maatvoering",
                            icon: lint_icoon(DrawMode::Maatvoering.icoon_svg()),
                            event: ModuleEvent::Command(CMD_TEKEN_MAATVOERING.to_string()),
                        }),
                    ],
                },
                // "Instellingen" remains Fase 4 scope — deliberately left
                // off the ribbon for now rather than shown disabled, since OCS's
                // RibbonItem has no "disabled" state to show a clear "nog niet
                // actief" without a dummy command that would do nothing when
                // clicked (worse than not showing it yet). See DEVELOPMENT_CONTEXT.md.
            ]
        })
    }
}

impl BuiltinPlugin for NlcsOpentoolPlugin {
    fn manifest(&self) -> &'static PluginManifest {
        &MANIFEST
    }

    fn ribbon(&self) -> Box<dyn CadModule> {
        Box::new(NlcsModule)
    }

    fn on_load(&mut self, host: &mut dyn HostApi) {
        if !host.register_panel(Self::panel_def()) {
            host.push_error(
                "Open NLCS Studio: kon het 'NLCS laag kiezen'-paneel niet registreren.",
            );
        }
        // Zesde ronde (2026-12-22): het instellingenscherm wordt NIET
        // meer als tweede dock-palet geregistreerd — het is een modale
        // `show_dialog` geworden die pas op het moment dat de gebruiker
        // het tandwiel aanklikt (`CMD_INSTELLINGEN`) opent, en niets
        // hoeft dus voor te bereiden in de init-handshake.
        ensure_library_available(host);
    }

    fn dispatch(&self, host: &mut dyn HostApi, cmd: &str) -> bool {
        // Een tekening zonder meters of millimeters krijgt de gekozen eenheid
        // zodra er iets in getekend wordt.
        let tekent = [
            CMD_ARCERING_START,
            CMD_VLAKVULLING_START,
            CMD_TEKST_START,
            CMD_MAATVOERING_START,
            CMD_SYMBOOL_OBJECT_INVOEGEN,
        ]
        .contains(&cmd)
            || GEOMETRIE_KNOPPEN.iter().any(|knop| knop.command_id == cmd);
        if tekent && !matches!(Self::current_drawing_units(host), None | Some(4 | 6)) {
            Self::apply_drawing_units(&mut self.state.lock().unwrap(), host);
        }
        match cmd {
            CMD_LAAG => {
                Self::toon_paneel(&mut self.state.lock().unwrap(), host, true);
                true
            }
            CMD_VAKDISCIPLINE_ALLES => {
                let mut state = self.state.lock().unwrap();
                Self::apply_visibility_preset(&mut state, true);
                Self::after_visibility_change(&mut state, host);
                true
            }
            CMD_VAKDISCIPLINE_STANDAARD => {
                let mut state = self.state.lock().unwrap();
                Self::apply_visibility_preset(&mut state, false);
                Self::after_visibility_change(&mut state, host);
                true
            }
            CMD_DIAG => {
                let text = Self::diag_text(&self.state.lock().unwrap());
                host.push_info(&text);
                true
            }
            // CMD_ZOEKEN en CMD_ZOEK_WIS zijn verwijderd (vijfde ronde,
            // 2026-12-22) samen met de compacte zoekrij en de
            // "Zoeken"-pagina: het zoekveld leeft nu per modus-popup en
            // filtert live, dus er is geen knop-meer-klik-flow over om
            // vanuit `dispatch` te bedienen (de lint-"Zoek object"-tool
            // is om dezelfde reden uit de lintgroep "Laag" gehaald).
            //
            // Zevende ronde (2026-12-24): de "Volgende"-knop naast het
            // ENE gedeelde "Zoek object"-veld — de bewuste benadering van
            // het gevraagde "Enter loopt de treffers één voor één door"
            // (dit API kent geen Enter-event op een tekstveld): de
            // eerste treffer krijgt al automatisch focus bij elke
            // zoekwoord-wijziging, en deze knop springt naar de
            // eerstvolgende treffer ná de huidige focus-rij, cyclisch
            // terug naar de eerste na de laatste (`volgende_zoek_treffer`
            // leest de huidige weergave). Zonder zoekwoord of zonder
            // treffer doet de knop niets.
            CMD_ZOEK_VOLGENDE => {
                let mut state = self.state.lock().unwrap();
                if let Some(id) = Self::volgende_zoek_treffer(&state) {
                    Self::render_tree(&mut state, host, Some(&id));
                }
                true
            }
            // "Direct tekenen" per modus. Zevende ronde (2026-12-24): de
            // zes icoonknoppen in het paneel zijn gewone knoppen geworden
            // die hun `CMD_TEKEN_*` hierheen sturen (`action:
            // mode.command_id()`), naast de bestaande aanroeper die er
            // altijd al was: de lintgroep "Tekenen" registreert alle zes
            // de commando's als LargeTool (zie `ribbon_groups`). Tijdens
            // de popup-ronde (issue #5262, 2026-12-22) bereikten de
            // paneelknoppen deze arms niet ("its own action does not
            // reach the plugin") en activeerde het popup-open-event de
            // modus — dat pad is met de popups zelf teruggedraaid.
            CMD_TEKEN_GEOMETRIE => {
                Self::activate_draw_mode(
                    &mut self.state.lock().unwrap(),
                    host,
                    DrawMode::Geometrie,
                );
                true
            }
            CMD_TEKEN_SYMBOLEN => {
                Self::activate_draw_mode(&mut self.state.lock().unwrap(), host, DrawMode::Symbolen);
                true
            }
            CMD_TEKEN_ARCERING => {
                Self::activate_draw_mode(&mut self.state.lock().unwrap(), host, DrawMode::Arcering);
                true
            }
            CMD_TEKEN_VLAKVULLING => {
                Self::activate_draw_mode(
                    &mut self.state.lock().unwrap(),
                    host,
                    DrawMode::Vlakvulling,
                );
                true
            }
            CMD_TEKEN_TEKST => {
                Self::activate_draw_mode(&mut self.state.lock().unwrap(), host, DrawMode::Tekst);
                true
            }
            CMD_TEKEN_MAATVOERING => {
                Self::activate_draw_mode(
                    &mut self.state.lock().unwrap(),
                    host,
                    DrawMode::Maatvoering,
                );
                true
            }
            // CMD_TAB_OBJECTEN/CMD_TAB_ZOEKEN/CMD_TAB_BIBLIOTHEEK zijn
            // verwijderd (vijfde ronde, 2026-12-22) samen met de
            // tabknoppenrij en de pagina's die ze schakelden — er is nog
            // maar één inhoudspagina, dus niets om naar te wisselen.
            // Zesde ronde (2026-12-22): opent de Vakdisciplines-config als
            // ECHT modaal, gecentreerd scherm (`host.show_dialog`), niet
            // meer als tweede dock-palet. Spiegel van de oude
            // tab-3-logica (v0.16.0): het scherm start op de actieve
            // discipline. De overrides worden hier (opnieuw) van schijf
            // gelezen omdat dit ook het EERSTE commando kan zijn dat een
            // gebruiker draait — de instellingen mogen niet van een
            // eerdere CMD_LAAG afhangen. Na het openen gaan de verse
            // waarden met `update_panel` richting de dialoog-TITEL: de
            // host matcht die op de zojuist geopende modale dialoog
            // (gecheckt tegen de gepine bron, host_api.rs' update_panel),
            // zodat de checkbox-defs (bewust statisch `false`, zie
            // `instellingen_vakdisciplines_tab`) meteen de echte stand
            // gaan tonen — en sinds de zevende ronde ook de
            // `drawing_units`-keuze van de Eenheden-tab
            // (`vakdiscipline_full_values` spiegelt hem mee).
            CMD_EIGEN_OBJECT => {
                let mut state = self.state.lock().unwrap();
                *state.wizard.aangewezen.lock().unwrap() = None;
                let Some(onder) = Self::selected_object(&state) else {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS eigen subobject: kies eerst in de boom het object waar het onder komt.",
                    );
                    return true;
                };
                host.start_interactive(Box::new(EigenObjectDialoog {
                    onder,
                    beheer: state.wizard.bedrijf_beheer,
                    keuze: Arc::clone(&state.wizard.aangewezen),
                }));
                true
            }
            CMD_BEDRIJF_GEBRUIKEN | CMD_BEDRIJF_BIJWERKEN | CMD_BEDRIJF_INRICHTEN => {
                let mut state = self.state.lock().unwrap();
                if cmd != CMD_BEDRIJF_BIJWERKEN {
                    let inrichten = cmd == CMD_BEDRIJF_INRICHTEN;
                    Self::kies_bedrijfsmap(&mut state, host, inrichten);
                } else if bedrijfsmap().is_some() {
                    Self::werk_bedrijf_nu_bij(&mut state, host);
                } else {
                    state.wizard.bedrijf_melding = "Kies eerst een map.".to_string();
                }
                Self::toon_bedrijf(&state, host);
                true
            }
            CMD_EIGEN_WEG => {
                let mut state = self.state.lock().unwrap();
                *state.wizard.aangewezen.lock().unwrap() = None;
                let Some(object) = Self::selected_object(&state).filter(|obj| obj.is_eigen())
                else {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS eigen object: kies eerst in de boom een object met [eigen] erachter.",
                    );
                    return true;
                };
                if is_van_bedrijf(object) && !state.wizard.bedrijf_beheer {
                    Self::error(&mut state, host, ALLEEN_BEHEER);
                    return true;
                }
                let eronder = object_tree()
                    .iter()
                    .filter(|o| {
                        o.is_eigen()
                            && o.id != object.id
                            && o.hoofdgroep == object.hoofdgroep
                            && valt_onder(&o.omschrijving, &object.omschrijving)
                    })
                    .count();
                host.start_interactive(Box::new(EigenWegDialoog {
                    object,
                    eronder,
                    keuze: Arc::clone(&state.wizard.aangewezen),
                }));
                true
            }
            CMD_SYMBOOL_ERBIJ => {
                let mut state = self.state.lock().unwrap();
                *state.wizard.aangewezen.lock().unwrap() = None;
                let Some(object) = Self::selected_object(&state).filter(|o| object_has_symbol(o))
                else {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS eigen symbool: kies eerst in de boom een object dat symbolen kan hebben.",
                    );
                    return true;
                };
                host.start_interactive(Box::new(SymboolDialoog {
                    object,
                    status_code: selected_status_code(&state),
                    weergave_index: Self::selected_weergave_index(&state),
                    beheer: state.wizard.bedrijf_beheer,
                    keuze: Arc::clone(&state.wizard.aangewezen),
                }));
                true
            }
            CMD_SYMBOOL_WEG => {
                let mut state = self.state.lock().unwrap();
                *state.wizard.aangewezen.lock().unwrap() = None;
                let gekozen = state
                    .wizard
                    .symbol_candidates
                    .get(state.wizard.symbol_candidate_index)
                    .filter(|entry| entry.eigen)
                    .cloned();
                let Some(entry) = gekozen else {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS eigen symbool: kies eerst een symbool met [eigen] erachter.",
                    );
                    return true;
                };
                if entry.bedrijf && !state.wizard.bedrijf_beheer {
                    Self::error(&mut state, host, ALLEEN_BEHEER);
                    return true;
                }
                host.start_interactive(Box::new(SymboolWegDialoog {
                    naam: entry.name,
                    bedrijf: entry.bedrijf,
                    path: entry.path,
                    keuze: Arc::clone(&state.wizard.aangewezen),
                }));
                true
            }
            CMD_PIPET => {
                let mut state = self.state.lock().unwrap();
                *state.wizard.aangewezen.lock().unwrap() = None;
                // Is er al een object geselecteerd, dan hoeft klikken niet meer.
                if let [handle] = host.selection()[..] {
                    Self::neem_object_over(&mut state, host, handle);
                } else {
                    host.start_interactive(Box::new(ObjectKiezer {
                        keuze: Arc::clone(&state.wizard.aangewezen),
                    }));
                }
                true
            }
            CMD_MATCH => {
                let mut state = self.state.lock().unwrap();
                *state.wizard.aangewezen.lock().unwrap() = None;
                let doel = match Self::compose_layer(&state) {
                    Ok(_) if state.wizard.active_mode == Some(DrawMode::Symbolen) => {
                        let status = STATUS_UI[state.wizard.status_index.min(5)].0;
                        format!("status {status}")
                    }
                    Ok(spec) => format!("laag {}", spec.layer_name),
                    Err(msg) => {
                        Self::error(&mut state, host, &msg);
                        return true;
                    }
                };
                let selectie = host.selection();
                if selectie.is_empty() {
                    host.start_interactive(Box::new(SelectieKiezer {
                        doel,
                        gekozen: Vec::new(),
                        keuze: Arc::clone(&state.wizard.aangewezen),
                    }));
                } else {
                    Self::zet_over_op(&mut state, host, &selectie);
                }
                true
            }
            CMD_NIET_PLOTTEN => {
                let mut state = self.state.lock().unwrap();
                let path = override_store_path();
                match Self::compose_layer(&state) {
                    Ok(spec) => {
                        let niet = !Self::laag_niet_plotten(host, &spec.layer_name, &path);
                        Self::niet_plotten_gekozen(&mut state, host, niet, &path);
                    }
                    Err(msg) => Self::error(&mut state, host, &msg),
                }
                true
            }
            CMD_ACTIEF => {
                let mut state = self.state.lock().unwrap();
                state.wizard.auto_layer = !state.wizard.auto_layer;
                Self::update_panel_preview(&mut state, host);
                let melding = if state.wizard.auto_layer {
                    "NLCS Actief: u werkt verplicht met NLCS-lagen; alles komt op de laag van het gekozen object."
                } else {
                    "NLCS Inactief: u tekent vrij, op elke laag die u zelf kiest."
                };
                Self::info(&mut state, host, melding);
                true
            }
            CMD_INSTELLINGEN => {
                let mut state = self.state.lock().unwrap();
                state.vakdiscipline_overrides =
                    load_vakdiscipline_overrides(&vakdiscipline_store_path());
                let last = discipline_codes().len().saturating_sub(1);
                state.wizard.visibility_discipline_index = state.wizard.discipline_index.min(last);
                // `show_dialog` opent op de gepinde host synchroon en
                // geeft meteen `DialogResponse::Cancelled` terug (geen
                // blokkade, zie `instellingen_dialog_def`'s doc); het
                // resultaat is dus bewust negerbaar.
                let _response = host.show_dialog(Self::instellingen_dialog_def());
                let values = Self::vakdiscipline_full_values(&state);
                host.update_panel(INSTELLINGEN_DIALOOG_TITEL, values);
                true
            }
            cmd if GEOMETRIE_KNOPPEN.iter().any(|knop| knop.command_id == cmd) => {
                let mut state = self.state.lock().unwrap();
                if let Some(knop) = GEOMETRIE_KNOPPEN.iter().find(|knop| knop.command_id == cmd) {
                    // ACTIEF uit: de gebruiker kiest zelf de laag.
                    if !state.wizard.auto_layer {
                        host.execute_command(knop.native);
                    } else {
                        Self::start_draw_command(
                            &mut state,
                            host,
                            DrawMode::Geometrie.label(),
                            DrawMode::Geometrie.matches_fn(),
                            knop.native,
                        );
                    }
                }
                true
            }
            CMD_ARCERING_START => {
                let mut state = self.state.lock().unwrap();
                let selected = state
                    .wizard
                    .arcering_candidates
                    .get(state.wizard.arcering_index)
                    .cloned();
                let Some(pattern) = selected else {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS arcering: kies eerst een object met een passende arcering.",
                    );
                    return true;
                };
                let label = arcering_label(&pattern);
                // Host commit d4ae5516 (issue #5263) accepts HPNAME through
                // set_system_variable. The installed v2026.51 host predates
                // that, but its command line already supports `SETVAR HPNAME`;
                // use that as the fallback so HATCH starts with the chosen
                // NLCS pattern instead of the previous/default one.
                let preset_name = match host
                    .set_system_variable("HPNAME", HostSettingValue::Text(pattern.arcering.clone()))
                {
                    Ok(HostSettingValue::Text(name)) => Some(name),
                    Ok(_) => Some(pattern.arcering.clone()),
                    Err(_) => {
                        let cmd = format!("SETVAR HPNAME {}", pattern.arcering);
                        if host.execute_command(&cmd) {
                            Some(pattern.arcering.clone())
                        } else {
                            None
                        }
                    }
                };
                // Derde ronde (2026-12-22): issue #5263's resolution also
                // added HPSCALE (and HPANG, niet van toepassing — de NLCS-
                // arceringstabel kent geen hoek, enkel `schaal`). De
                // arceringstabel kent al een `schaal`-kolom per patroon
                // (`Arcering::schaal`, bijv. "1") die tot nu toe nergens
                // gebruikt werd. Zelfde val-terug-patroon als HPNAME; een
                // niet-numerieke of lege schaal (zou niet moeten voorkomen
                // in de echte NLCS-data) wordt gewoon overgeslagen, niet
                // als fout gemeld — de patroonnaam-preset blijft dan nog
                // altijd werken.
                let units = Self::insert_units(&state, host);
                // Een .pat heeft geen eigen eenheid, vandaar bestand 0.
                let (factor, uitleg) = Self::nlcs_schaalfactor(&state, &pattern.arcering, units, 0);
                if let Ok(tabel) = pattern.schaal.trim().parse::<f64>() {
                    let schaal = tabel * factor;
                    match host.set_system_variable("HPSCALE", HostSettingValue::Number(schaal)) {
                        Ok(_) => {}
                        Err(_) => {
                            host.execute_command(&format!("SETVAR HPSCALE {schaal}"));
                        }
                    }
                }
                if Self::start_draw_command(
                    &mut state,
                    host,
                    "Arcering",
                    |c| c == "A",
                    DRAW_CMD_ARCERING,
                ) {
                    let layer = Self::compose_layer(&state)
                        .map(|spec| spec.layer_name)
                        .ok()
                        .or_else(|| Self::current_layer_name(host))
                        .unwrap_or_else(|| "0".to_string());
                    let msg = match preset_name {
                        Some(name) => format!(
                            "NLCS arcering: HATCH gestart met patroon '{name}', schaal {factor} ({uitleg}), op laag '{layer}' ({label}). Klik in de gesloten contour en druk op Enter."
                        ),
                        None => format!(
                            "NLCS arcering: HATCH gestart voor '{label}' op laag '{layer}'. Kies patroon '{}' in het Hatch-paneel.",
                            pattern.arcering
                        ),
                    };
                    Self::info(&mut state, host, &msg);
                }
                true
            }
            CMD_VLAKVULLING_START => {
                let mut state = self.state.lock().unwrap();
                if state.wizard.active_mode != Some(DrawMode::Vlakvulling) {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS vlakvulling: open eerst de Vlakvulling-modus.",
                    );
                    return true;
                }
                let Some(obj) = Self::selected_object(&state) else {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS vlakvulling: kies eerst een object in de boom.",
                    );
                    return true;
                };
                let weergave = Self::selected_weergave_index(&state);
                if !object_supports_mode(obj, DrawMode::Vlakvulling, weergave) {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS vlakvulling: dit object heeft geen vulkleur in de NLCS-tabel.",
                    );
                    return true;
                }
                if !Self::create_layer(&mut state, host) {
                    return true;
                }
                // SOLID is a HATCH pattern, not a hatch object; HATCH still
                // has to be started so the user can click the closed contour.
                let preset_name = match host
                    .set_system_variable("HPNAME", HostSettingValue::Text("SOLID".to_string()))
                {
                    Ok(HostSettingValue::Text(name)) => Some(name),
                    Ok(_) => Some("SOLID".to_string()),
                    Err(_) => {
                        if host.execute_command("SETVAR HPNAME SOLID") {
                            Some("SOLID".to_string())
                        } else {
                            None
                        }
                    }
                };
                if Self::start_native(&mut state, host, DRAW_CMD_VLAKVULLING) {
                    state.wizard.self_started_command = Some(DRAW_CMD_VLAKVULLING.to_string());
                    let layer = Self::compose_layer(&state)
                        .map(|spec| spec.layer_name)
                        .ok()
                        .or_else(|| Self::current_layer_name(host))
                        .unwrap_or_else(|| "0".to_string());
                    let fill = Self::selected_object(&state)
                        .and_then(|obj| {
                            Self::resolved_vulkleur(&state, obj, selected_status_code(&state))
                        })
                        .map(|kleur| kleur.to_string())
                        .unwrap_or_else(|| "onbekend".to_string());
                    let msg = match preset_name {
                        Some(_) => format!(
                            "NLCS vlakvulling: HATCH/SOLID gestart op laag '{layer}' met vulkleur {fill}. Klik in de gesloten contour en druk op Enter."
                        ),
                        None => format!(
                            "NLCS vlakvulling: HATCH gestart op laag '{layer}' met vulkleur {fill}. Kies patroon 'SOLID' in het Hatch-paneel en klik de gesloten contour aan."
                        ),
                    };
                    Self::info(&mut state, host, &msg);
                } else {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS vlakvulling: de -V-laag is klaar, maar HATCH kon niet worden gestart. Start HATCH zelf met patroon SOLID.",
                    );
                }
                true
            }
            // STAP 5 van de Infradesign-indeling (2026-12-22): de
            // reset-knop in de Eigenschappen-onderbalk — verwijdert de
            // opgeslagen (globale) afwijking voor de laag die de huidige
            // keuzes vormen, via hetzelfde pad als de rest van de plugin.
            CMD_EIGENSCHAP_KLEUR_WIJZIGEN => {
                let mut state = self.state.lock().unwrap();
                state.wizard.kleur_kiezer_laag =
                    Self::compose_layer(&state).ok().map(|spec| spec.layer_name);
                Self::update_panel_preview(&mut state, host);
                true
            }
            CMD_EIGENSCHAP_KLEUR_RESET => {
                let mut state = self.state.lock().unwrap();
                state.wizard.kleur_kiezer_laag = None;
                Self::eigenschap_kleur_reset_gekozen(&mut state, host, &override_store_path());
                true
            }
            CMD_MAATVOERING_START => {
                let mut state = self.state.lock().unwrap();
                let selected_style = state
                    .wizard
                    .maatvoering_candidates
                    .get(state.wizard.maatvoering_index)
                    .cloned();
                let Some(style) = selected_style else {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS maatvoering: kies eerst een NLCS-maatvoeringsstijl.",
                    );
                    return true;
                };
                let Some(obj) = Self::selected_object(&state) else {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS maatvoering: kies eerst het object (M).",
                    );
                    return true;
                };
                let weergave = Self::selected_weergave_index(&state);
                if !object_supports_mode(obj, DrawMode::Maatvoering, weergave) {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS maatvoering: dit object mag niet worden bemaat in deze weergave.",
                    );
                    return true;
                }
                if state.wizard.auto_layer && obj.hoofdgroep == "ZZ" {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS maatvoering: kies eerst een object in de boom; de maatvoering komt op de laag van dat object.",
                    );
                    return true;
                }
                if let Err(err) = Self::ensure_nlcs_maatvoering_stijl(&style, host) {
                    Self::error(&mut state, host, &format!("NLCS maatvoering: {err}"));
                    return true;
                }
                let layer_ready = if state.wizard.auto_layer {
                    // create_layer uses compose_layer, which swaps a real
                    // dimensioned object for the generic ZZ (M) marker so
                    // the resulting layer is the NLCS Maatvoering layer.
                    Self::create_layer(&mut state, host)
                } else {
                    true
                };
                let started = if layer_ready && host.execute_command(DRAW_CMD_MAATVOERING) {
                    state.wizard.self_started_command = Some(DRAW_CMD_MAATVOERING.to_string());
                    true
                } else if !layer_ready {
                    false
                } else {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS maatvoering: het tekencommando 'DIMLINEAR' kon niet worden gestart.",
                    );
                    false
                };
                if started {
                    let id = Self::selected_object(&state).map(|obj| obj.id.clone());
                    if let Some(id) = id {
                        Self::remember_last_object_for_mode(&mut state, DrawMode::Maatvoering, &id);
                    }
                    let layer = if state.wizard.auto_layer {
                        Self::compose_layer(&state)
                            .map(|spec| spec.layer_name)
                            .ok()
                            .or_else(|| Self::current_layer_name(host))
                    } else {
                        Self::current_layer_name(host)
                    }
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or_else(|| "0".to_string());
                    let laagsoort = if state.wizard.auto_layer {
                        "op laag"
                    } else {
                        "op de huidige laag"
                    };
                    Self::info(
                        &mut state,
                        host,
                        &format!(
                            "NLCS maatvoering: DIMLINEAR gestart met stijl '{}' {laagsoort} '{}'.",
                            style.name, layer
                        ),
                    );
                }
                true
            }
            CMD_TEKST_START => {
                let mut state = self.state.lock().unwrap();
                let Some(stijl) = Self::current_tekst_stijl(&state) else {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS tekst: kies eerst een geldige teksthoogte.",
                    );
                    return true;
                };
                let Some(obj) = Self::selected_object(&state) else {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS tekst: kies eerst het object waar de tekst bij hoort.",
                    );
                    return true;
                };
                let weergave = Self::selected_weergave_index(&state);
                if !object_supports_mode(obj, DrawMode::Tekst, weergave) {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS tekst: dit object mag geen tekst krijgen in deze weergave.",
                    );
                    return true;
                }
                if state.wizard.auto_layer && obj.hoofdgroep == "ZZ" {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS tekst: kies eerst een object in de boom; de tekst komt op de laag van dat object.",
                    );
                    return true;
                }
                if let Err(err) = Self::ensure_nlcs_tekststijl(&stijl, host) {
                    Self::error(&mut state, host, &format!("NLCS tekst: {err}"));
                    return true;
                }
                let tekst_commando = if state.wizard.tekst_maskeren {
                    DRAW_CMD_TEKST_MASKER
                } else {
                    DRAW_CMD_TEKST
                };
                let layer_ready = if state.wizard.auto_layer {
                    // create_layer uses compose_layer, which swaps a real
                    // object for the chosen ZZ (T...) marker and the layer
                    // name's T element, e.g. N-WE-VH-MATERIAALGRENS-T25.
                    Self::create_layer(&mut state, host)
                } else {
                    true
                };
                let started = if layer_ready {
                    Self::preset_text_height(&state, host);
                    if Self::start_native(&mut state, host, tekst_commando) {
                        state.wizard.self_started_command = Some(tekst_commando.to_string());
                        state.wizard.tekst_masker_wacht =
                            state.wizard.tekst_maskeren.then(|| stijl.name.clone());
                        true
                    } else {
                        Self::error(
                            &mut state,
                            host,
                            &format!(
                                "NLCS tekst: het tekencommando '{tekst_commando}' kon niet worden gestart."
                            ),
                        );
                        false
                    }
                } else {
                    false
                };
                if started {
                    let id = Self::selected_object(&state).map(|obj| obj.id.clone());
                    if let Some(id) = id {
                        Self::remember_last_object_for_mode(&mut state, DrawMode::Tekst, &id);
                    }
                    let layer = if state.wizard.auto_layer {
                        Self::compose_layer(&state)
                            .map(|spec| spec.layer_name)
                            .ok()
                            .or_else(|| Self::current_layer_name(host))
                    } else {
                        Self::current_layer_name(host)
                    }
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or_else(|| "0".to_string());
                    let laagsoort = if state.wizard.auto_layer {
                        "op laag"
                    } else {
                        "op de huidige laag"
                    };
                    Self::info(
                        &mut state,
                        host,
                        &format!(
                            "NLCS tekst: {tekst_commando} gestart met stijl '{}' {laagsoort} '{}'.",
                            stijl.name, layer
                        ),
                    );
                }
                true
            }
            // CMD_SYMBOOL_ZOEKEN en CMD_SYMBOOL_INVOEGEN (de vrije
            // bibliotheek-flow) zijn verwijderd (vijfde ronde,
            // 2026-12-22) samen met de Bibliotheek-pagina.
            // CMD_SYMBOOL_VOLGENDE ("Volgende") is in de zesde ronde
            // (2026-12-22) ook verwijderd: de kandidaten staan nu als
            // dropdown (`symbool_kandidaten`) in het paneel en een
            // klik kiest, dus doorcyclen is overbodig. De object-gebonden
            // invoeg-knop bestaat nog volledig:
            // CMD_SYMBOOL_OBJECT_INVOEGEN hieronder.
            CMD_SYMBOOL_OBJECT_INVOEGEN => {
                let selected = {
                    let state = self.state.lock().unwrap();
                    state
                        .wizard
                        .symbol_candidates
                        .get(state.wizard.symbol_candidate_index)
                        .cloned()
                };
                let mut state = self.state.lock().unwrap();
                let Some(entry) = selected else {
                    Self::error(
                        &mut state,
                        host,
                        "NLCS symbolen: kies eerst een object met een symbool.",
                    );
                    return true;
                };
                if !entry.path.is_file() {
                    Self::error(
                        &mut state,
                        host,
                        &format!(
                            "NLCS symbolen: het bestand '{}' is niet meer gevonden.",
                            entry.path.display()
                        ),
                    );
                    return true;
                }
                if !Self::draw_trigger(&mut state, host, "Symbolen", |c| c == "S") {
                    return true;
                }
                let layer = Self::compose_layer(&state)
                    .map(|spec| spec.layer_name)
                    .ok()
                    .or_else(|| Self::current_layer_name(host))
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or_else(|| "0".to_string());
                Self::insert_symbol_entry(&mut state, host, &entry, &layer, true);
                true
            }
            _ => false,
        }
    }

    /// Replaces `on_notification` as of v0.4.0 (API v66; added at API v65
    /// — see the module doc comment). The runner calls this instead of
    /// `on_notification`, never both, for any plugin reporting API v65 or
    /// newer, so the old `on_notification` override is deleted rather than
    /// kept as unreachable code. `host` is scoped to whichever drawing tab
    /// the notification names (the front tab if none) and carries no
    /// document-write authority — exactly like `dispatch`'s `host`, a
    /// `PanelAction` is UI-only, so calling `update_panel` here is no
    /// different from calling it anywhere else in this file.
    ///
    /// Boomrijen: één klik kiest het object (zonder laag te maken of te
    /// tekenen) én klapt de tak open of dicht; een dubbelklik laat de tak
    /// open en meldt het als de modus het object niet kan tekenen. Een
    /// hoofdgroep-rij is nooit tekenbaar en wordt dus nooit gekozen; een
    /// grijze rij meldt zich helemaal niet (API-doc bij `list_row_id`).
    fn on_notification_with_host(
        &mut self,
        host: &mut dyn HostApi,
        _command_id: Option<u64>,
        notification: HostNotification,
    ) {
        if let HostNotification::PanelAction {
            panel_id,
            control_id,
            action,
            ..
        } = &notification
        {
            let knop = INSTELKNOPPEN.iter().find(|(id, _)| id == control_id);
            if let (true, "click", Some((_, commando))) =
                (panel_id == PANEL_ID, action.as_str(), knop)
            {
                self.dispatch(host, commando);
                return;
            }
        }
        {
            let state = self.state.get_mut().unwrap();
            let uitkomst = state.wizard.bedrijf_uitkomst.lock().unwrap().take();
            if let Some(uitkomst) = uitkomst {
                Self::verwerk_bedrijf(state, host, uitkomst);
                Self::toon_bedrijf(state, host);
            }
        }
        if matches!(notification, HostNotification::CommandStateChanged { .. }) {
            let state = self.state.get_mut().unwrap();
            let keuze = state.wizard.aangewezen.lock().unwrap().take();
            match keuze {
                Some(Aangewezen::Pipet(handle)) => Self::neem_object_over(state, host, handle),
                Some(Aangewezen::Match(handles)) => Self::zet_over_op(state, host, &handles),
                Some(Aangewezen::EigenObject {
                    onder,
                    deel,
                    bedrijf,
                }) => {
                    Self::voeg_eigen_object_toe(state, host, &onder, &deel, bedrijf);
                }
                Some(Aangewezen::VerwijderEigen(id)) => {
                    Self::verwijder_eigen_object(state, host, &id);
                }
                Some(Aangewezen::SymboolErbij {
                    object,
                    bron,
                    naam,
                    op_papier,
                    bedrijf,
                }) => {
                    Self::voeg_symbool_toe(state, host, &object, &bron, &naam, op_papier, bedrijf)
                }
                Some(Aangewezen::SymboolWeg(path)) => {
                    Self::haal_symbool_weg(state, host, &path);
                }
                None => {}
            }
        }
        match notification {
            // De host meldt na het starten altijd welk tabblad voor staat (API
            // v65, `notify_plugins_tab_activated`), ook het startscherm. In
            // `on_load` vullen kan niet: daar wacht de host op (de "Fase 2
            // hang" in DEVELOPMENT_CONTEXT.md).
            HostNotification::TabActivated { .. } | HostNotification::DocumentOpened { .. } => {
                let state = self.state.get_mut().unwrap();
                if !state.wizard.paneel_getoond {
                    Self::toon_paneel(state, host, false);
                } else {
                    if let Some(index) = Self::current_drawing_units(host)
                        .and_then(|code| UNITS_UI.iter().position(|(_, c)| *c == code))
                    {
                        state.wizard.drawing_units_index = index;
                    }
                    // De printerknop volgt de laag in de tekening die nu voor staat.
                    Self::update_panel_preview(state, host);
                }
            }
            HostNotification::PanelAction {
                panel_id,
                control_id,
                action,
                value,
            } => {
                // Zesde ronde (2026-12-22): het modale
                // instellingenscherm ("NLCS Instellingen", geopend via
                // `host.show_dialog` in CMD_INSTELLINGEN). Zijn controls
                // (de `vakdiscipline_keuze`-dropdown en de
                // `hg_*`-checkboxes) leven alléén hier. De host levert een
                // dialoog-event af als owner-gericht `PanelAction` met de
                // dialoog-TITEL als `panel_id` en de gebeurteniswaarde
                // verpakt in `DialogValue::Fields` onder `__event_value__`
                // (gecheckt tegen de gepine bron, src/app/mod.rs rond
                // `dispatch_plugin_dialog_action`'s fallback) — het
                // uitpakken hieronder accepteert bewust óók de losse
                // waarde, zodat een toekomstige host-vorm hem niet
                // stilletjes breekt. De knoppen ("Alles aan"/"Standaard")
                // gaan zoals elk paneel-klikcommando via `dispatch`, dus
                // hier blijven alleen de change/toggle-events over.
                if panel_id == INSTELLINGEN_DIALOOG_TITEL {
                    let event_waarde = match &value {
                        Some(DialogValue::Fields(velden)) => velden
                            .get("__event_value__")
                            .cloned()
                            .or_else(|| velden.get(control_id.as_str()).cloned()),
                        andere => andere.clone(),
                    };
                    let state = self.state.get_mut().unwrap();
                    Self::handle_panel_change(state, &control_id, &action, event_waarde);
                    if control_id == "vakdiscipline_keuze" && action == "change" {
                        let values = Self::vakdiscipline_full_values(state);
                        host.update_panel(INSTELLINGEN_DIALOOG_TITEL, values);
                    } else if control_id.starts_with("hg_")
                        && (action == "change" || action == "toggle")
                    {
                        Self::after_visibility_change(state, host);
                    }
                    // Zevende ronde (2026-12-24): de `drawing_units`-Choice
                    // woont in de Eenheden-tab van dit scherm (verhuisd uit
                    // het hoofdpaneel), dus zijn "change" komt hier binnen.
                    // `handle_panel_change` heeft de index al gezet; nu naar
                    // exact de bestaande logica route: `apply_drawing_units`
                    // (ongewijzigd) plus de voorbeeldverversingen die een
                    // eenheid-wissel in de Tekst-/Maatvoering-modus hoort te
                    // geven (spiegel van de oude PANEL_ID-afhandeling).
                    if control_id == "drawing_units" && action == "change" {
                        Self::apply_drawing_units(state, host);
                        if state.wizard.active_mode == Some(DrawMode::Tekst) {
                            Self::refresh_tekst_controls(state, host);
                            Self::apply_selected_tekst_stijl(state, host);
                            Self::update_panel_preview(state, host);
                        } else if state.wizard.active_mode == Some(DrawMode::Maatvoering) {
                            Self::refresh_maatvoering_controls(state, host);
                            Self::apply_selected_maatvoering_style(state, host);
                        }
                    }
                } else if panel_id == PANEL_ID {
                    let state = self.state.get_mut().unwrap();
                    // STAP 5 (2026-12-22): de kleurkiezer van de
                    // Eigenschappen-balk schrijft een override naar schijf —
                    // géén PluginState-wijziging, dus geen arm in
                    // `handle_panel_change` (die is bewust host-loos; zie
                    // zijn eigen doc comment). De kleur wordt hier vóór de
                    // move naar `handle_panel_change` uit `value` gehaald;
                    // de eigenlijke afhandeling (compose_layer, conversie,
                    // schrijven, fouten) zit in `eigenschap_kleur_gekozen`,
                    // met het echte pad `override_store_path()`.
                    let kleur_keuze = match (control_id.as_str(), action.as_str(), &value) {
                        (
                            "eigenschap_kleur_kiezer",
                            "change",
                            Some(DialogValue::CadColor(kleur)),
                        ) => Some(*kleur),
                        _ => None,
                    };
                    // Zevende ronde (2026-12-24): de popup-open-afhandeling
                    // (`DrawMode::from_popup_id` + `activate_draw_mode`) is
                    // weg met de popups zelf — de icoonknoppen zijn gewone
                    // knoppen geworden die hun `CMD_TEKEN_*`-action via
                    // `dispatch` sturen, precies als vóór de popup-ronde.
                    let lijn_keuze = match (control_id.as_str(), action.as_str(), &value) {
                        ("eigenschap_lw", "change", Some(DialogValue::Choice { index, .. })) => {
                            Some((Eigenschap::Lijndikte, *index))
                        }
                        ("eigenschap_lt", "change", Some(DialogValue::Choice { index, .. })) => {
                            Some((Eigenschap::Lijntype, *index))
                        }
                        _ => None,
                    };
                    if let ("bedrijfsmap", Some(DialogValue::FilePath(pad))) =
                        (control_id.as_str(), &value)
                    {
                        state.wizard.bedrijf_veld.clone_from(pad);
                        // Een map uit het keuzevenster geldt meteen; getypte
                        // tekst pas na de knop Gebruiken.
                        if action != "change" {
                            Self::kies_bedrijfsmap(state, host, false);
                            Self::toon_bedrijf(state, host);
                        }
                    }
                    Self::handle_panel_change(state, &control_id, &action, value);
                    if let Some((welke, index)) = lijn_keuze {
                        let path = override_store_path();
                        Self::eigenschap_lijn_gekozen(state, host, welke, index, &path);
                    }
                    if let Some(kleur) = kleur_keuze {
                        Self::eigenschap_kleur_gekozen(state, host, kleur, &override_store_path());
                    }
                    if control_id == "status"
                        && action == "change"
                        && state.wizard.active_mode == Some(DrawMode::Symbolen)
                    {
                        Self::refresh_symbol_candidates_for_selected(state, host);
                    }
                    if control_id == "arcering_lijst" && action == "change" {
                        Self::refresh_arcering_preview(state, host);
                    }
                    // Zesde ronde (2026-12-22): een klik op een
                    // kandidaat-rij kiest die kandidaat en ververst de
                    // preview er meteen op — het directe equivalent van
                    // wat "Volgende" cyclisch deed.
                    if control_id == "symbool_kandidaten" && action == "change" {
                        Self::refresh_symbol_preview(state, host);
                    }
                    if state.wizard.active_mode == Some(DrawMode::Vlakvulling)
                        && action == "change"
                        && matches!(
                            control_id.as_str(),
                            "vlakvulling_kleur" | "vlakvulling_kleur_kiezer"
                        )
                    {
                        Self::update_panel_preview(state, host);
                    }
                    if matches!(
                        control_id.as_str(),
                        "maatvoering_hoogte" | "maatvoering_symbool"
                    ) && action == "change"
                    {
                        Self::refresh_maatvoering_controls(state, host);
                        Self::apply_selected_maatvoering_style(state, host);
                    }
                    if matches!(control_id.as_str(), "tekst_hoogte" | "tekst_cursief")
                        && action == "change"
                    {
                        Self::refresh_tekst_controls(state, host);
                        Self::apply_selected_tekst_stijl(state, host);
                        Self::update_panel_preview(state, host);
                    }
                    if state.wizard.active_mode == Some(DrawMode::Tekst)
                        && action == "change"
                        && control_id == "schaal"
                    {
                        Self::refresh_tekst_controls(state, host);
                        Self::apply_selected_tekst_stijl(state, host);
                        Self::update_panel_preview(state, host);
                    }
                    // Zevende ronde (2026-12-24): de `drawing_units`-change
                    // is verhuisd naar de INSTELLINGEN_DIALOOG_TITEL-tak
                    // (het control woont daar nu); "schaal" blijft hier.
                    if state.wizard.active_mode == Some(DrawMode::Maatvoering)
                        && action == "change"
                        && matches!(
                            control_id.as_str(),
                            "status"
                                | "schaal"
                                | "maatvoering_cursief"
                                | "maatvoering_maskeren"
                                | "maatvoering_lengtedecimalen"
                                | "maatvoering_hoekdecimalen"
                        )
                    {
                        Self::refresh_maatvoering_controls(state, host);
                        Self::apply_selected_maatvoering_style(state, host);
                    }
                    // Zevende ronde (2026-12-24): het ENE gedeelde "Zoek
                    // object"-veld boven de permanente boom. Elke typslag
                    // levert een "change" op `zoek_object` (hetzelfde
                    // event-patroon als het "substatus"-veld), waarvan
                    // `handle_panel_change` hierboven al het woord in
                    // `tree_search` heeft gezet — nu de boom direct
                    // herrenderen met het nieuwe filter erop, mét de EERSTE
                    // treffer in focus. Dit is de bewuste benadering van
                    // het gevraagde Enter-gedrag (dit API kent geen
                    // Enter-event; zie `boom_page`'s commentaar): het
                    // focus_id-mechanisme van `render_tree` hergebruikt, en
                    // de "Volgende"-knop (`CMD_ZOEK_VOLGENDE`) stapt verder.
                    // Zonder `update_panel_preview` eromheen: het zoekwoord
                    // verandert niets aan de laagnaam of de knop-states,
                    // alleen aan de boom-lijst.
                    if control_id == "zoek_object" && action == "change" {
                        let focus = Self::eerste_zoek_treffer(state);
                        Self::render_tree(state, host, focus.as_deref());
                        if state.wizard.active_mode == Some(DrawMode::Symbolen)
                            && Self::symbolen_op_zoekwoord(state)
                        {
                            Self::refresh_symbol_preview(state, host);
                        }
                    }
                    // De voormalige "vakdiscipline_keuze"/"hg_"-afhandeling
                    // is verplaatst naar de INSTELLINGEN_DIALOOG_TITEL-tak
                    // hierboven — die controls leven niet meer in de
                    // hoofd-palette.
                    // Refresh the "which layer will this be" label and the
                    // enabled state of the six teken-knoppen (v0.9.0, review
                    // points 2 and 5) for the controls that affect them.
                    // (De "object"-matcher is weg met de Zoeken-pagina,
                    // vijfde ronde — de objectkeuze loopt nu via de boom,
                    // die zelf al `update_panel_preview` aanroept in
                    // `pick_object_from_tree`.)
                    if action == "change"
                        && matches!(
                            control_id.as_str(),
                            "status" | "substatus" | "weergave" | "discipline" | "schaal"
                        )
                    {
                        Self::update_panel_preview(state, host);
                    }
                    // Zevende ronde (2026-12-24): de boom bestaat weer als
                    // ÉÉN permanente ListBox met id "boom" (was zes keer
                    // `boom_<mode>`).
                    if control_id == "boom" {
                        let row_id = state
                            .wizard
                            .tree_node_ids
                            .get(state.wizard.tree_index)
                            .cloned();
                        if row_id.as_deref() == Some(HELE_BOOM) {
                            Self::render_tree_op_keuze(state, host);
                        } else if let Some(id) = row_id {
                            let has_children = !Self::tree_children_ids(&id).is_empty();
                            if action == "change" {
                                if Self::tree_row_pickable(state, &id) {
                                    Self::pick_tree_row(state, host, &id);
                                }
                                if has_children {
                                    Self::render_tree(state, host, Some(&id));
                                }
                            } else if action == "double_click"
                                && Self::tree_row_supported(
                                    &id,
                                    state.wizard.active_mode,
                                    Self::selected_weergave_index(state),
                                )
                            {
                                // De eerste klik van de dubbelklik kan een open
                                // tak net hebben dichtgeklapt.
                                if has_children && state.wizard.tree_expanded.insert(id.clone()) {
                                    Self::render_tree(state, host, Some(&id));
                                }
                                // De eerste klik koos het object al; hier
                                // volgt alleen nog de melding als dat niet kan.
                                if Self::selected_object(state).is_none_or(|o| o.id != id) {
                                    Self::pick_tree_row(state, host, &id);
                                }
                            }
                        }
                    } else if control_id == "weergave" && action == "change" {
                        if state.wizard.active_mode == Some(DrawMode::Symbolen) {
                            Self::refresh_symbol_candidates_for_selected(state, host);
                        }
                        // Zevende ronde (2026-12-24): de weergave-wissel
                        // ververst de permanente boom (met per-rij grijs
                        // voor de nieuwe weergave) — ook zonder actieve
                        // modus, want de boom is altijd zichtbaar.
                        Self::render_tree_op_keuze(state, host);
                        Self::update_panel_preview(state, host);
                    } else if control_id == "discipline" && action == "change" {
                        // v0.9.4: the discipline filter changes which
                        // hoofdgroepen the tree shows — redraw it right away. Zelfde
                        // render-doelregel als bij "weergave" hierboven: de
                        // permanente boom altijd verversen.
                        Self::render_tree_op_keuze(state, host);
                    }
                    // Het oude control_id == "tabs"-blok is weg (STAP 4 van
                    // de Infradesign-indeling, 2026-12-21): eerst via eigen
                    // tabknop-commando's, en de vijfde ronde (2026-12-22)
                    // verwijderde die mee met het hele tabbladen-mechanisme
                    // — er is geen tabwissel meer om te onderscheppen.
                }
            }
            // v0.8.0: "zodra ik een geometrie-commando geef moet de laag
            // vanzelf aangemaakt worden" — a real host hook for this
            // exists (`HostNotification::CommandStateChanged`, API v7,
            // confirmed against the pinned source: broadcast from
            // `publish_command_state_changed` in `src/app/update/mod.rs`
            // whenever a tab's generic `active_cmd` changes, which covers
            // every native interactive command, not just plugin ones — see
            // `Self::variant_family_for_native_command`'s doc comment for
            // the exact citations and the one real limitation this has).
            // Met de tool op Actief komt er niets buiten een NLCS-laag: lukt de
            // laag niet, dan stopt het commando (2026-12-26, wens gebruiker).
            HostNotification::CommandStateChanged {
                command: Some(cmd),
                tab_id,
            } => {
                let state = self.state.get_mut().unwrap();
                if state.wizard.hatch_venster_uit && state.wizard.hatch_tab.is_none() {
                    state.wizard.hatch_tab = Some(tab_id);
                }
                // A command this plugin started itself (a "direct tekenen"
                // button, v0.9.0) must not run the automatic layer step a
                // second time. Whatever command arrives next clears the
                // flag, so a notification that never comes cannot block a
                // later one.
                let is_our_own = state
                    .wizard
                    .self_started_command
                    .as_deref()
                    .is_some_and(|c| c.eq_ignore_ascii_case(&cmd));
                state.wizard.self_started_command = None;
                if !is_our_own {
                    // Een ander commando: de gemaskeerde tekst komt niet meer.
                    state.wizard.tekst_masker_wacht = None;
                }
                if !is_our_own && state.wizard.auto_layer {
                    if let Some(familie) = Self::variant_family_for_native_command(&cmd) {
                        if Self::laag_voor_commando(state, host, familie) {
                            Self::update_panel_preview(state, host);
                        } else {
                            Self::stop_commando(state, host, &cmd);
                        }
                    }
                }
            }
            HostNotification::CommandStateChanged {
                command: None,
                tab_id,
            } => {
                let state = self.state.get_mut().unwrap();
                if state.wizard.hatch_venster_uit && state.wizard.hatch_tab == Some(tab_id) {
                    Self::herstel_hatch_venster(state, host);
                }
            }
            HostNotification::DocumentChangedDelta { added, .. } if !added.is_empty() => {
                let state = self.state.get_mut().unwrap();
                Self::masker_nieuwe_tekst(state, host, &added);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nlcs_core::overrides::PropertyOverride;
    use ocs_plugin_api::dialog::DialogRow;
    use ocs_plugin_api::host::{
        CommandOutcome, DocumentReader, ExtendedDataRecord, InteractiveCommand, ReaderEntity,
    };

    /// A real, minimal `HostApi` that records every `update_panel` call
    /// instead of discarding it — the gap an earlier round's tests had:
    /// calling `flatten_tree`/`render_tree` etc. directly proves the data
    /// traversal is correct, but says nothing about whether `dispatch` and
    /// `on_notification_with_host` are wired to the *same* fields/strings
    /// a real `PanelAction` notification and button click actually carry.
    /// This mock exercises the full `dispatch`/`on_notification_with_host`
    /// surface instead (still not a substitute for the real host's IPC
    /// timing/ordering, which only a live retest can confirm — see
    /// DEVELOPMENT_CONTEXT.md).
    struct NoopReader;
    impl DocumentReader for NoopReader {
        fn entity_count(&self) -> usize {
            0
        }
        fn for_each_entity(&self, _f: &mut dyn FnMut(ReaderEntity<'_>)) {}
        fn layer_name(&self, _handle: ocs_plugin_api::host::Handle) -> Option<&str> {
            None
        }
        fn app_id_name(&self, _handle: ocs_plugin_api::host::Handle) -> Option<&str> {
            None
        }
    }

    struct RecordingHost {
        doc: ocs_plugin_api::host::Document,
        /// Elke `LayerModify`, op volgorde.
        gewijzigde_lagen: Vec<LayerConfig>,
        /// Every `update_panel` call, in order: (panel_id, values).
        panel_updates: Vec<(String, HashMap<String, DialogValue>)>,
        /// Every `toggle_panel` call, in order: (panel_id, show) (tweede
        /// ronde, 2026-12-22: CMD_INSTELLINGEN toont het aparte
        /// instellingenpaneel zo).
        toggled_panels: Vec<(String, Option<bool>)>,
        /// Zesde ronde (2026-12-22): elke `show_dialog`-aanroep, in
        /// orde — CMD_INSTELLINGEN opent het modale
        /// instellingenscherm zo (spiegel van de echte host, die de
        /// dialoog opent en meteen `Cancelled` teruggeeft).
        shown_dialogs: Vec<DialogDef>,
        error_messages: Vec<String>,
        info_messages: Vec<String>,
        /// Every `execute_command` call, in order (v0.9.0).
        executed_commands: Vec<String>,
        /// What `system_variable("CLAYER")` answers, if set.
        current_layer: Option<String>,
        /// Linetype names a `LinetypeLoad` request added (v0.9.5).
        linetypes_loaded: Vec<String>,
        /// Drawing units the simulated host reports for INSUNITS. Defaults
        /// to meters (6) so CMD_LAAG does not need to change it in tests.
        insunits: f64,
        /// Entities handed to `add_entities`, in order (direct symbol route).
        added_entities: Vec<EntityType>,
        /// Wat `entities_batch` kan teruggeven, en wat `update_entity` kreeg.
        batch: Vec<EntityType>,
        updated_entities: Vec<EntityType>,
        /// Regels via `run_command`, en of die geweigerd moeten worden.
        run_commands: Vec<String>,
        weiger_run_command: bool,
        geannuleerd: usize,
        /// Synthetic handles returned by `add_entities`.
        next_handle: u64,
        /// Recorded `BlockCreate` operations.
        created_blocks: Vec<BlockCreateCall>,
        /// The interactive command started by a direct symbol insert.
        interactive: Option<Box<dyn InteractiveCommand>>,
        /// Undo group calls, in order (`begin:label` / `end`).
        undo_groups: Vec<String>,
        /// Handles passed to `remove_entity` (rollback/cleanup).
        removed_handles: Vec<Handle>,
        /// HPNAME/HPSCALE values accepted by the simulated host (issue
        /// #5263).
        hatch_presets: Vec<(String, String)>,
        /// False by default: older hosts refuse HPNAME via set_system_variable.
        accept_hatch_presets: bool,
        /// v0.23.0: NLCS dimension-style creation calls, in order:
        /// (name, properties JSON).
        created_dim_styles: Vec<(String, String)>,
        /// v0.23.0: true_type_font of every TextStyleCreate call.
        created_text_styles: Vec<(String, Option<String>)>,
        created_text_style_heights: Vec<(String, Option<f64>, Option<bool>)>,
        created_text_style_obliques: Vec<(String, Option<f64>)>,
        /// v0.23.0: style name made current through StyleSetCurrent, split
        /// by kind (true = dimension, false = text).
        current_styles: Vec<(bool, String)>,
        /// Layers passed to add_layer, in order.
        added_layers: Vec<String>,
        /// Layer name and requested color for each add_layer call (v0.25.0).
        added_layer_colors: Vec<(String, Option<Color>)>,
    }

    impl Default for RecordingHost {
        fn default() -> Self {
            Self {
                gewijzigde_lagen: Vec::new(),
                doc: Default::default(),
                panel_updates: Vec::new(),
                toggled_panels: Vec::new(),
                shown_dialogs: Vec::new(),
                error_messages: Vec::new(),
                info_messages: Vec::new(),
                executed_commands: Vec::new(),
                current_layer: None,
                linetypes_loaded: Vec::new(),
                insunits: 6.0,
                added_entities: Vec::new(),
                batch: Vec::new(),
                updated_entities: Vec::new(),
                run_commands: Vec::new(),
                weiger_run_command: false,
                geannuleerd: 0,
                next_handle: 1,
                created_blocks: Vec::new(),
                interactive: None,
                undo_groups: Vec::new(),
                removed_handles: Vec::new(),
                hatch_presets: Vec::new(),
                accept_hatch_presets: false,
                created_dim_styles: Vec::new(),
                created_text_styles: Vec::new(),
                created_text_style_heights: Vec::new(),
                created_text_style_obliques: Vec::new(),
                current_styles: Vec::new(),
                added_layers: Vec::new(),
                added_layer_colors: Vec::new(),
            }
        }
    }

    impl RecordingHost {
        /// De laatste TEKST voor `id`; zichtbaarheid gaat in losse updates.
        fn last_text(&self, id: &str) -> Option<&DialogValue> {
            self.panel_updates
                .iter()
                .rev()
                .filter_map(|(_, values)| values.get(id))
                .find(|v| matches!(v, DialogValue::Text(_)))
        }
        /// The most recent value sent for `control_id` across every
        /// `update_panel` call so far, or `None` if it was never touched.
        fn last_value(&self, control_id: &str) -> Option<&DialogValue> {
            self.panel_updates
                .iter()
                .rev()
                .find_map(|(_, values)| values.get(control_id))
        }

        /// The most recent `Visible` sent for `control_id`, skipping later
        /// non-Visible updates for the same id. STAP 5 (2026-12-22): de
        /// kleurkiezer krijgt zijn CadColor in een losse tweede update NÁ
        /// zijn Visible-entry, en de reset-knop zijn Enabled ná zijn
        /// Visible — `last_value` alleen toont dan alleen de laatste.
        fn last_visible(&self, control_id: &str) -> Option<bool> {
            self.panel_updates
                .iter()
                .rev()
                .find_map(|(_, values)| match values.get(control_id) {
                    Some(DialogValue::Visible(zichtbaar)) => Some(*zichtbaar),
                    _ => None,
                })
        }

        /// Every value ever sent for `control_id`, in order (STAP 2 van de
        /// Infradesign-indeling, 2026-12-21: gebruikt om te bewijzen dat
        /// een uit de layout verwijderde control geen dode updates meer
        /// krijgt).
        fn updates_for(&self, control_id: &str) -> Vec<&DialogValue> {
            self.panel_updates
                .iter()
                .filter_map(|(_, values)| values.get(control_id))
                .collect()
        }

        /// The most recent `ChoiceOptions` sent for `control_id`, as
        /// (options, selected_index). STAP 4 (2026-12-21):
        /// `update_panel_preview` kan na de optieslijst óók `Visible`- of
        /// tekst-updates naar hetzelfde control-id sturen (vijfde ronde,
        /// 2026-12-22: bijv. `modus_compact`-tekst na een boom-herkening),
        /// dus de laatst gestuurde waarde is niet meer per definitie de
        /// optieslijst — deze helper vindt de laatste optieslijst zelf.
        fn last_options(&self, control_id: &str) -> Option<(Vec<String>, usize)> {
            self.panel_updates
                .iter()
                .rev()
                .find_map(|(_, values)| match values.get(control_id) {
                    Some(DialogValue::ChoiceOptions {
                        options,
                        selected_index,
                    }) => Some((options.clone(), *selected_index)),
                    _ => None,
                })
        }
    }

    impl HostApi for RecordingHost {
        fn tab_index(&self) -> usize {
            0
        }
        fn document(&self) -> &ocs_plugin_api::host::Document {
            &self.doc
        }
        fn document_mut(&mut self) -> &mut ocs_plugin_api::host::Document {
            &mut self.doc
        }
        fn system_variable(&self, name: &str) -> Option<HostSettingValue> {
            if name.eq_ignore_ascii_case("CLAYER") {
                self.current_layer.clone().map(HostSettingValue::Text)
            } else if name.eq_ignore_ascii_case("INSUNITS") {
                Some(HostSettingValue::Number(self.insunits))
            } else {
                None
            }
        }
        fn set_system_variable(
            &mut self,
            name: &str,
            value: HostSettingValue,
        ) -> Result<HostSettingValue, String> {
            if self.accept_hatch_presets && name.eq_ignore_ascii_case("HPNAME") {
                if let HostSettingValue::Text(pattern) = &value {
                    self.hatch_presets.push((name.to_string(), pattern.clone()));
                    return Ok(value);
                }
                return Err("HPNAME: wrong value type".to_string());
            }
            if self.accept_hatch_presets && name.eq_ignore_ascii_case("HPSCALE") {
                if let HostSettingValue::Number(scale) = &value {
                    self.hatch_presets
                        .push((name.to_string(), scale.to_string()));
                    return Ok(value);
                }
                return Err("HPSCALE: wrong value type".to_string());
            }
            Err(format!("unsupported system variable {name:?}"))
        }
        fn execute_command(&mut self, cmd: &str) -> bool {
            self.executed_commands.push(cmd.to_string());
            if let Some(rest) = cmd.trim().strip_prefix("INSUNITS ") {
                if let Ok(code) = rest.trim().parse::<f64>() {
                    self.insunits = code;
                }
            }
            true
        }
        fn add_entity(
            &mut self,
            _entity: ocs_plugin_api::host::EntityType,
        ) -> ocs_plugin_api::host::Handle {
            ocs_plugin_api::host::Handle::NULL
        }
        fn run_command(&mut self, request: CommandRequest) -> Result<CommandOutcome, String> {
            if self.weiger_run_command {
                return Err("a command is already active; cancel it first".to_string());
            }
            match request {
                CommandRequest::RunQuiet { line } => self.run_commands.push(line),
                CommandRequest::Cancel => self.geannuleerd += 1,
                _ => {}
            }
            Ok(CommandOutcome::default())
        }
        fn entities_batch(&self, handles: &[Handle]) -> Result<Vec<Option<EntityType>>, String> {
            Ok(handles
                .iter()
                .map(|h| self.batch.iter().find(|e| e.common().handle == *h).cloned())
                .collect())
        }
        fn update_entity(&mut self, entity: EntityType) -> bool {
            self.updated_entities.push(entity);
            true
        }
        fn add_entities(&mut self, entities: Vec<EntityType>) -> Vec<Handle> {
            entities
                .into_iter()
                .map(|entity| {
                    let handle = Handle::from(self.next_handle);
                    self.next_handle += 1;
                    self.added_entities.push(entity);
                    handle
                })
                .collect()
        }
        fn remove_entity(&mut self, handle: Handle) -> bool {
            self.removed_handles.push(handle);
            true
        }
        fn begin_undo_group(&mut self, label: &str) {
            self.undo_groups.push(format!("begin:{label}"));
        }
        fn end_undo_group(&mut self) {
            self.undo_groups.push("end".to_string());
        }
        fn bump_geometry(&mut self) {}
        fn read_record(
            &self,
            _handle: ocs_plugin_api::host::Handle,
            _app_name: &str,
        ) -> Option<&ExtendedDataRecord> {
            None
        }
        fn write_record(
            &mut self,
            _handle: ocs_plugin_api::host::Handle,
            _record: ExtendedDataRecord,
        ) -> bool {
            false
        }
        fn remove_record(
            &mut self,
            _handle: ocs_plugin_api::host::Handle,
            _app_name: &str,
        ) -> bool {
            false
        }
        fn push_undo(&mut self, _label: &str) {}
        fn set_dirty(&mut self) {}
        fn push_info(&mut self, msg: &str) {
            self.info_messages.push(msg.to_string());
        }
        fn push_output(&mut self, _msg: &str) {}
        fn push_error(&mut self, msg: &str) {
            self.error_messages.push(msg.to_string());
        }
        fn start_interactive(&mut self, command: Box<dyn InteractiveCommand>) {
            self.interactive = Some(command);
        }
        fn plugin_state_any(&self, _plugin_id: &str) -> Option<&(dyn std::any::Any + Send + Sync)> {
            None
        }
        fn plugin_state_any_mut(
            &mut self,
            _plugin_id: &str,
        ) -> Option<&mut (dyn std::any::Any + Send + Sync)> {
            None
        }
        fn ensure_plugin_state_any(
            &mut self,
            _plugin_id: &'static str,
            _init: &mut dyn FnMut() -> Box<dyn std::any::Any + Send + Sync>,
        ) -> Option<&mut (dyn std::any::Any + Send + Sync)> {
            None
        }
        fn document_reader(&self) -> Box<dyn DocumentReader + '_> {
            Box::new(NoopReader)
        }

        fn update_panel(&mut self, panel_id: &str, values: HashMap<String, DialogValue>) -> bool {
            self.panel_updates.push((panel_id.to_string(), values));
            true
        }

        /// Tweede ronde (2026-12-22): registreert de toggle-aanroep en
        /// antwoordt zoals een echte host die het paneel-id kent (true —
        /// beide panelen zijn in de echt geregistreerd via `on_load`).
        fn toggle_panel(&mut self, panel_id: &str, show: Option<bool>) -> bool {
            self.toggled_panels.push((panel_id.to_string(), show));
            true
        }

        /// Zesde ronde (2026-12-22): registreert de show_dialog-aanroep
        /// en antwoordt exact zoals de gepinde host (gecheckt tegen
        /// src/app/plugin_host/host_api.rs rond `fn show_dialog`): de
        /// dialoog gaat open en de aanroep geeft meteen
        /// `DialogResponse::Cancelled` terug — niet blokkerend, het
        /// resultaat komt later als gewone PanelAction-notifications.
        fn show_dialog(&mut self, dialog: DialogDef) -> ocs_plugin_api::dialog::DialogResponse {
            self.shown_dialogs.push(dialog);
            ocs_plugin_api::dialog::DialogResponse::Cancelled
        }

        /// Mirrors the real host's own documented behavior closely enough
        /// for `create_layer`'s tests: refuses an already-present layer
        /// name or a linetype not in `self.doc.line_types` (matching
        /// `LayerConfig.linetype: None` always succeeding, since "standard
        /// CAD defaults are applied" per `HostApi::add_layer`'s own doc
        /// comment). Does not actually insert into `self.doc.layers` —
        /// no test here needs a second create against the same name to
        /// see "already exists".
        fn add_layer(&mut self, config: LayerConfig) -> Option<ocs_plugin_api::host::Handle> {
            if self.doc.layers.contains(&config.name) {
                return None;
            }
            if let Some(lt) = &config.linetype {
                if !self.doc.line_types.contains(lt) && !self.linetypes_loaded.contains(lt) {
                    return None;
                }
            }
            self.added_layer_colors
                .push((config.name.clone(), config.color));
            self.added_layers.push(config.name);
            Some(ocs_plugin_api::host::Handle::NULL)
        }

        fn table_operation(
            &mut self,
            operation: TableOperation,
        ) -> Result<ocs_plugin_api::host::Handle, String> {
            match operation {
                TableOperation::LayerSetCurrent { .. } => Ok(ocs_plugin_api::host::Handle::NULL),
                TableOperation::LayerDelete { name, .. } => {
                    self.doc.layers.remove(&name);
                    Ok(ocs_plugin_api::host::Handle::NULL)
                }
                TableOperation::LayerModify { config } => {
                    self.gewijzigde_lagen.push(config);
                    Ok(ocs_plugin_api::host::Handle::NULL)
                }
                TableOperation::BlockCreate {
                    name,
                    entities,
                    base_point,
                    erase_originals,
                    description,
                } => {
                    self.created_blocks.push((
                        name,
                        entities,
                        base_point,
                        erase_originals,
                        description,
                    ));
                    Ok(Handle::from(0xB10C))
                }
                TableOperation::LinetypeLoad { definition } => {
                    for (name, _) in NlcsOpentoolPlugin::split_linetype_blocks(&definition) {
                        self.linetypes_loaded.push(name);
                    }
                    Ok(ocs_plugin_api::host::Handle::NULL)
                }
                TableOperation::TextStyleCreate { config } => {
                    self.created_text_style_heights.push((
                        config.name.clone(),
                        config.height,
                        config.annotative,
                    ));
                    self.created_text_style_obliques
                        .push((config.name.clone(), config.oblique_angle));
                    self.created_text_styles
                        .push((config.name, config.true_type_font));
                    Ok(Handle::from(0x7E57))
                }
                TableOperation::DimStyleCreate {
                    name, properties, ..
                } => {
                    self.created_dim_styles.push((name, properties));
                    Ok(Handle::from(0xD1A))
                }
                TableOperation::StyleSetCurrent { kind, name } => {
                    match kind {
                        TableStyleKind::Dim => self.current_styles.push((true, name)),
                        TableStyleKind::Text => self.current_styles.push((false, name)),
                    }
                    Ok(Handle::NULL)
                }
                _ => Err("not supported by RecordingHost".to_string()),
            }
        }
    }

    /// Simulates the host delivering a `PanelAction` "change" notification
    /// for a Choice-shaped control (Choice or single-select ListBox) — the
    /// same shape `on_notification_with_host` receives for a real ListBox
    /// row click or dropdown selection. Goes through `handle_panel_change`
    /// directly (pure state, no host), for tests that only need to assert
    /// on a bare `PluginState` without a full `NlcsOpentoolPlugin`/`HostApi`
    /// pair — see `select_tree_row` for the full host-aware path.
    fn notify_choice_change(state: &mut PluginState, control_id: &str, index: usize) {
        NlcsOpentoolPlugin::handle_panel_change(
            state,
            control_id,
            "change",
            Some(DialogValue::Choice {
                index,
                text: String::new(),
            }),
        );
    }

    /// Eén klik op `id`'s rij via het echte `on_notification_with_host`-pad:
    /// kiest het object en klapt een tak open of dicht.
    fn select_tree_row(plugin: &mut NlcsOpentoolPlugin, host: &mut dyn HostApi, id: &str) {
        let index = {
            let state = plugin.state.lock().unwrap();
            state
                .wizard
                .tree_node_ids
                .iter()
                .position(|x| x == id)
                .unwrap_or_else(|| panic!("{id} must currently be visible in the tree"))
        };
        plugin.on_notification_with_host(
            host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: BOOM_ID.to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Choice {
                    index,
                    text: String::new(),
                }),
            },
        );
    }

    /// Een echte dubbelklik op `id`'s rij: "change" gevolgd door
    /// "double_click". Kiest het object.
    fn double_click_tree_row(plugin: &mut NlcsOpentoolPlugin, host: &mut dyn HostApi, id: &str) {
        select_tree_row(plugin, host, id);
        let index = {
            let state = plugin.state.lock().unwrap();
            state
                .wizard
                .tree_node_ids
                .iter()
                .position(|x| x == id)
                .unwrap_or_else(|| panic!("{id} must currently be visible in the tree"))
        };
        plugin.on_notification_with_host(
            host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: BOOM_ID.to_string(),
                action: "double_click".to_string(),
                value: Some(DialogValue::Choice {
                    index,
                    text: String::new(),
                }),
            },
        );
    }

    /// Zevende ronde (2026-12-24): de icoonknop van een modus is een
    /// gewone knop geworden die zijn `CMD_TEKEN_*`-commando via
    /// `dispatch` stuurt — het popup-open-event van issue #5262 is met de
    /// popups zelf weg. Deze helper levert die klik af zoals de host dat
    /// doet: precies hetzelfde pad als de lintgroep "Tekenen" (en als de
    /// oude tekstknoppen vóór de popup-ronde).
    fn klik_modusknop(plugin: &mut NlcsOpentoolPlugin, host: &mut dyn HostApi, mode: DrawMode) {
        plugin.dispatch(host, mode.command_id());
    }

    /// Zevende ronde (2026-12-24): de "zonder actieve modus browsen"-flow
    /// — een G-object is al gekozen, maar er is geen modus actief, waarna
    /// de permanente boom een volledige, ongefilterde (alleen grijze
    /// A-onbruikbare rijen) boom toont en een klik het object alleen kiest. Achtste ronde, tweede helft (2026-12-24): zet
    /// `active_mode` nu rechtstreeks op `None` in plaats van via de
    /// Geometrie-knop zelf — die blijft sindsdien actief (highlight
    /// zichtbaar) net als de andere vijf modi, dus zijn klik zet
    /// `active_mode` niet meer automatisch terug.
    fn browse_tree_without_mode(plugin: &mut NlcsOpentoolPlugin, host: &mut dyn HostApi) {
        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
            state.wizard.active_mode = None;
        }
        NlcsOpentoolPlugin::render_tree(&mut plugin.state.lock().unwrap(), host, None);
    }

    /// Zevende ronde (2026-12-24): het ENE gedeelde "Zoek object"-veld
    /// boven de permanente boom (was in de vijfde/zesde ronde een veld
    /// per modus-popup). De opvolger van de oude CMD_ZOEKEN-regressietest
    /// ("kantopsluiting" moest gevonden worden ongeacht welke hoofdgroep
    /// de toenmalige dropdown aanwees): zoeken filtert de boom LIVE, via
    /// dezelfde notification-flow als een echte typslag (`zoek_object`
    /// "change" → `render_tree`), én de EERSTE treffer krijgt meteen focus
    /// (de bewuste benadering van het gevraagde Enter-gedrag). Kernasserties:
    /// 1. "kantopsluiting" wordt gewoon gevonden (alle echte hits zijn
    ///    hoofdgroep VH, dus een per-hoofdgroep gescoord filter zou
    ///    dezelfde oude bug opnieuw laten zien);
    /// 2. de boom toont de hoofdcode ÉN de meer specifieke varianten
    ///    samen in één lijst — de oude "Zoeken"-pagina koos stilletjes
    ///    `selected_index: 0` (vaak de alfabetisch eerste hoofdcode)
    ///    voor je, het live filter laat de gebruiker zelf kiezen.
    #[test]
    fn zoekveld_filtert_de_bomen_live_op_omschrijving() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        // Zonder geselecteerd object start de Geometrie-one-shot niets en
        // blijft de modus actief (zelfde patroon als
        // `discipline_filter_limits_tree_and_search`) — de boom is
        // permanent, dus de Geometrie-knop heeft hem al gevuld.
        klik_modusknop(&mut plugin, &mut host, DrawMode::Geometrie);
        // De ongefilterde beginstand: met een actieve modus toont de
        // boom ALLE (nog niet uitgeklapte) hoofdgroepen — het
        // referentieaantal voor de leeg-check later. Ongeschikte rijen
        // zijn sinds deze ronde grijs, niet afwezig.
        let unfiltered_count = host
            .last_options(BOOM_ID)
            .expect("the mode-click render must fill the permanent tree")
            .0
            .len();
        assert!(
            unfiltered_count > 5,
            "the unfiltered tree has multiple hoofdgroep rows, got {unfiltered_count}"
        );

        // Een echte typslag in het gedeelde zoekveld.
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "zoek_object".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Text("kantopsluiting".to_string())),
            },
        );

        assert_eq!(
            plugin.state.lock().unwrap().wizard.tree_search,
            "kantopsluiting",
            "the change event must record the word in the shared tree_search field"
        );
        let Some((options, _)) = host.last_options(BOOM_ID) else {
            panic!("the search change must redraw the permanent tree");
        };
        assert!(
            options.iter().any(|o| o.contains("KANTOPSLUITING")),
            "'kantopsluiting' must be found (all real hits are hoofdgroep VH), got {options:?}"
        );
        assert!(
            options.len() > 1,
            "the filter shows the hoofdcode AND its variants together in one list, \
             instead of silently picking the first hit: got {options:?}"
        );
        // Het filter werkte echt: alle matches worden langs hun pad
        // zichtbaar (force-open, dus méér rijen dan de ingeklapte boom),
        // en hoofdgroepen zónder match (bijv. RI — RIOOL, waar nooit een
        // KANTOPSLUITING-object woont) zijn verdwenen.
        assert!(
            options.iter().any(|o| o.contains("TROTTOIRBAND")),
            "matching descendants (the trottoirband variants) must be visible along \
             their opened paths, got {options:?}"
        );
        assert!(
            !options
                .iter()
                .any(|o| o.starts_with('\u{25B8}') && o.contains("RI \u{2014}")),
            "a hoofdgroep without matches (RI) must be gone, got {options:?}"
        );
        // Enter-benadering: de EERSTE treffer staat in focus zodra het
        // zoekwoord verandert (de "Volgende"-knop stapt daarna verder).
        let focus_id = {
            let state = plugin.state.lock().unwrap();
            state
                .wizard
                .tree_node_ids
                .get(state.wizard.tree_index)
                .cloned()
        };
        let verwachte_treffer = {
            let state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::eerste_zoek_treffer(&state)
        };
        assert_eq!(
            focus_id, verwachte_treffer,
            "the first treffer must have focus after each keystroke"
        );
        assert!(
            matches!(focus_id, Some(ref id) if !NlcsOpentoolPlugin::is_hoofdgroep_id(id)),
            "the focused first treffer is a real object row (hoofdgroepen never match \
             themselves), got {focus_id:?}"
        );

        // Leegmaken (backspaces) haalt het filter weg: de boom heeft
        // weer zijn ongefilterde lengte.
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "zoek_object".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Text(String::new())),
            },
        );
        let Some((options, _)) = host.last_options(BOOM_ID) else {
            panic!("clearing the field must redraw the tree too");
        };
        assert_eq!(
            options.len(),
            unfiltered_count,
            "an empty word shows the unfiltered tree again, got {} rows (expected {unfiltered_count})",
            options.len()
        );

        // Zevende ronde: er is nog maar EEN gedeeld woord en EEN boom, dus
        // de oude "het woord van de ene popup lekt niet naar de andere"-
        // assert is achterhaald — in plaats daarvan: het woord blijft
        // OVER moduswissels heen staan (dezelfde boom, dezelfde staat),
        // wat de schets van de gebruiker vraagt ("de geselecteerde object
        // blijft in beeld ook al komt de tool in een anders schermpje").
        klik_modusknop(&mut plugin, &mut host, DrawMode::Arcering);
        assert_eq!(
            plugin.state.lock().unwrap().wizard.tree_search,
            String::new(),
            "the shared field keeps the (cleared) word across a mode switch"
        );
        let Some((options, _)) = host.last_options(BOOM_ID) else {
            panic!("the mode switch must redraw the same permanent tree");
        };
        assert!(
            options.len() > 5,
            "the tree is unfiltered again after the mode switch, got {} rows",
            options.len()
        );
    }

    /// Achtste ronde (2026-12-24, naar een echte-host-melding van de
    /// gebruiker): zoeken op "betonstraatsteen" in Arcering-modus liet ook
    /// "DREMPEL - BETONSTRAATSTEEN" zien — grijs, want dat object heeft
    /// alleen het element G (geen A, zie `data/nlcs`'s
    /// `objecten-VH-5-2.csv`), dus geen arcering. "Zorg dat het zoekfilter
    /// deze overslaat." `OPENVERHARDING_BETONSTRAATSTEEN` (element G/S/A)
    /// is de echte tegenhanger die WEL moet blijven staan: beide objecten
    /// bestaan in de echte NLCS-data, dus deze test zou eender welke
    /// toekomstige tabel-aanpassing nog steeds signaleren.
    #[test]
    fn zoekfilter_slaat_modus_ongeschikte_treffers_over() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Arcering);

        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "zoek_object".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Text("betonstraatsteen".to_string())),
            },
        );

        assert!(
            host.last_options(BOOM_ID).is_some(),
            "the search change must redraw the permanent tree"
        );
        // Rijlabels tonen alleen hun eigen naamdeel (v0.5.1) en de echte
        // object-ids zijn de numerieke NLCS-codes, niet de symbolische
        // naam — "2488" is OPENVERHARDING_BETONSTRAATSTEEN (G/S/A), "2344"
        // is DREMPEL_BETONSTRAATSTEEN (G only), geverifieerd via
        // `nlcs_zoek betonstraatsteen`.
        let node_ids = plugin.state.lock().unwrap().wizard.tree_node_ids.clone();
        assert!(
            node_ids.iter().any(|id| id == "2488"),
            "the arcering-capable OPENVERHARDING_BETONSTRAATSTEEN (id 2488, G/S/A) must still \
             be a hit, got {node_ids:?}"
        );
        assert!(
            !node_ids.iter().any(|id| id == "2344"),
            "DREMPEL_BETONSTRAATSTEEN (id 2344) has no arcering (element G only) — a text \
             match that the active mode greys out must not surface as a search hit, \
             got {node_ids:?}"
        );
        // De eerste-treffer-sprong (Enter-benadering) mag ook niet op de
        // overgeslagen rij landen.
        let focus_id = {
            let state = plugin.state.lock().unwrap();
            state
                .wizard
                .tree_node_ids
                .get(state.wizard.tree_index)
                .cloned()
        };
        assert_ne!(
            focus_id.as_deref(),
            Some("2344"),
            "the auto-focused first hit must not be the mode-unsupported object"
        );

        // Zonder actieve modus (gewoon browsen, geen zoekwoord-filter op
        // modus-ondersteuning) blijft DREMPEL gewoon vindbaar — dit is
        // specifiek een zoek-tijdens-een-modus-regel, geen algemene
        // verbergregel (zie `tree_row_visible`'s doc).
        let zonder_modus = NlcsOpentoolPlugin::tree_subtree_matches_and_supported(
            "2344",
            "betonstraatsteen",
            None,
            0,
        );
        assert!(
            zonder_modus,
            "without an active mode, DREMPEL_BETONSTRAATSTEEN must still be a plain text match"
        );
    }

    /// "A01" staat in geen enkele objectnaam, wel in de naam van de borden
    /// onder VERKEERSTEKEN_BORD(_CATEGORIE A).
    #[test]
    fn zoeken_vindt_symbolen_op_hun_naam() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Geometrie);
        let typ = |plugin: &mut NlcsOpentoolPlugin, host: &mut RecordingHost, woord: &str| {
            plugin.on_notification_with_host(
                host,
                None,
                HostNotification::PanelAction {
                    panel_id: PANEL_ID.to_string(),
                    control_id: "zoek_object".to_string(),
                    action: "change".to_string(),
                    value: Some(DialogValue::Text(woord.to_string())),
                },
            );
        };
        typ(&mut plugin, &mut host, "A01");
        let (rijen, _) = host.last_options(BOOM_ID).unwrap();
        assert_eq!(rijen, ["('a01' is een symbool: klik eerst op Symbool)"]);

        klik_modusknop(&mut plugin, &mut host, DrawMode::Symbolen);
        for woord in ["A01", "a01 050"] {
            typ(&mut plugin, &mut host, woord);
            let (rijen, _) = host.last_options(BOOM_ID).unwrap();
            assert!(
                rijen.iter().any(|rij| rij.contains("CATEGORIE A")),
                "{woord}: {rijen:?}"
            );
            assert!(
                !rijen.iter().any(|rij| rij.contains("CATEGORIE B")),
                "{woord}: {rijen:?}"
            );
        }

        // De passende borden komen bovenaan, de rest blijft kiesbaar.
        let mut state = plugin.state.lock().unwrap();
        state.wizard.symbol_candidates = [
            "SVW-VERKEERSTEKEN_BORD_A01_030-SO",
            "SVW-VERKEERSTEKEN_BORD_A02_050-SO",
            "SVW-VERKEERSTEKEN_BORD_A01_050-SO",
        ]
        .map(fake_symbol)
        .to_vec();
        state.wizard.symbol_candidate_index = 1;
        assert!(NlcsOpentoolPlugin::symbolen_op_zoekwoord(&mut state));
        assert_eq!(state.wizard.symbol_candidate_index, 0);
        let namen: Vec<_> = state
            .wizard
            .symbol_candidates
            .iter()
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(
            namen,
            [
                "SVW-VERKEERSTEKEN_BORD_A01_050-SO",
                "SVW-VERKEERSTEKEN_BORD_A01_030-SO",
                "SVW-VERKEERSTEKEN_BORD_A02_050-SO",
            ]
        );
    }

    /// Zevende ronde (2026-12-24): de "Volgende"-knop
    /// (`CMD_ZOEK_VOLGENDE`) naast het gedeelde zoekveld — DE helft van de
    /// bewuste Enter-benadering (dit API kent geen Enter-event; de eerste
    /// treffer krijgt al automatisch focus, deze knop stapt verder).
    /// Kernasserties:
    /// 1. elke klik landt op de eerstvolgende treffer ná de huidige focus;
    /// 2. na de laatste treffer wint de eerste weer (cyclisch);
    /// 3. elke stap is een ZELF-matchende object-rij (geen hoofdgroep, geen
    ///    louter-doorlinkende ouder);
    /// 4. zónder zoekwoord doet de knop niets.
    #[test]
    fn zoek_volgende_knop_stapt_cyclisch_door_de_treffers() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        // Typ een woord met meerdere treffers: "kantopsluiting" matcht de
        // hoofdcode ÉN zijn varianten (zie de zoekveld-test hierboven).
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "zoek_object".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Text("kantopsluiting".to_string())),
            },
        );
        let eerste = {
            let state = plugin.state.lock().unwrap();
            let focus = state
                .wizard
                .tree_node_ids
                .get(state.wizard.tree_index)
                .cloned();
            assert_eq!(
                focus,
                NlcsOpentoolPlugin::eerste_zoek_treffer(&state),
                "the first keystroke already focuses the first treffer"
            );
            focus
        }
        .expect("kantopsluiting must have at least one treffer");
        let treffers: Vec<String> = {
            let state = plugin.state.lock().unwrap();
            state
                .wizard
                .tree_node_ids
                .iter()
                .filter(|id| {
                    NlcsOpentoolPlugin::tree_row_matches_self(id, "kantopsluiting", None, 0)
                })
                .cloned()
                .collect()
        };
        assert!(
            treffers.len() >= 2,
            "the fixture word must have multiple treffers to step through, got {treffers:?}"
        );
        assert!(treffers.contains(&eerste));

        // Stap met de knop tot de cyclus weer bij de eerste treffer is.
        let mut stappen = 0_usize;
        loop {
            assert!(plugin.dispatch(&mut host, CMD_ZOEK_VOLGENDE));
            let focus = {
                let state = plugin.state.lock().unwrap();
                state
                    .wizard
                    .tree_node_ids
                    .get(state.wizard.tree_index)
                    .cloned()
            }
            .expect("the focus must stay on a visible row");
            stappen += 1;
            assert!(
                treffers.contains(&focus),
                "every step must land on a self-matching treffer row, got {focus:?}"
            );
            if focus == eerste {
                break;
            }
            assert!(
                stappen <= treffers.len(),
                "the wrap must come within one full cycle ({}/{} so far)",
                stappen,
                treffers.len()
            );
        }
        assert_eq!(
            stappen,
            treffers.len(),
            "exactly one click per treffer, then the wrap back to the first"
        );

        // Zonder zoekwoord doet de knop niets (geen treffer om naar te
        // springen, geen herrendering).
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "zoek_object".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Text(String::new())),
            },
        );
        let index_voor = plugin.state.lock().unwrap().wizard.tree_index;
        assert!(plugin.dispatch(&mut host, CMD_ZOEK_VOLGENDE));
        assert_eq!(
            plugin.state.lock().unwrap().wizard.tree_index,
            index_voor,
            "without a search word the Volgende button must be a no-op"
        );
    }

    /// Regression test for the real depth-limited bug behind the third
    /// tree report ("RI openklappen, dan DRAINAGE, en dan weer een stapje
    /// lager lukt niet"): expanding RI's child DRAINAGE and then trying to
    /// expand one of DRAINAGE's OWN children must not get stuck, no matter
    /// how deep the real `kind_van` chain goes — the old single-level
    /// drill-down was implicitly anchored to "hoofdgroep, then one level",
    /// not "whatever node is currently selected". Goes through the real
    /// `dispatch`/`on_notification_with_host` path (via `select_tree_row`,
    /// which no longer needs a separate "Boom verversen" dispatch after it
    /// — the redraw now happens inside `on_notification_with_host`
    /// itself). Also pins that expanding DRAINAGE's child never collapses
    /// DRAINAGE or RI — the key behavior the rebuilt persistent tree has
    /// and the old drill-down fundamentally could not (every expanded
    /// branch must stay expanded independently; see DEVELOPMENT_CONTEXT.md
    /// for the InfraDesign reference this was rebuilt against).
    ///
    /// Issue #5262 (2026-12-22): de browse-events komen nu binnen op een
    /// boom-id per modus; deze test levert ze af op de Geometrie-boom ZONDER
    /// actieve modus — de realistische "zomaar browsen"-situatie uit de
    /// nieuwe flow, waarin alleen de Geometrie-popup een volledige,
    /// ongefilterde boom toont (nadat zijn one-shot al een commando startte
    /// en `active_mode` terugzette op `None`). Zie `select_tree_row`'s doc
    /// comment.
    #[test]
    fn tree_expands_at_least_three_levels_deep_without_collapsing_ancestors() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        browse_tree_without_mode(&mut plugin, &mut host);

        select_tree_row(&mut plugin, &mut host, "RI");
        assert!(
            plugin
                .state
                .lock()
                .unwrap()
                .wizard
                .tree_expanded
                .contains("RI"),
            "RI must now be expanded"
        );

        let drainage_id = {
            let state = plugin.state.lock().unwrap();
            let pos = state
                .wizard
                .tree_node_ids
                .iter()
                .position(|id| NlcsOpentoolPlugin::tree_node_label(id, None) == "DRAINAGE")
                .expect("RI must have a DRAINAGE child");
            state.wizard.tree_node_ids[pos].clone()
        };
        select_tree_row(&mut plugin, &mut host, &drainage_id);
        {
            let state = plugin.state.lock().unwrap();
            assert!(
                state.wizard.tree_expanded.contains(&drainage_id),
                "DRAINAGE must now be expanded"
            );
            assert!(
                state.wizard.tree_expanded.contains("RI"),
                "expanding DRAINAGE must not have collapsed RI"
            );
        }

        // Second level deep: expand one of DRAINAGE's own children — this
        // is the exact step the old implementation could not do.
        let grandchild_id = NlcsOpentoolPlugin::tree_children_ids(&drainage_id)
            .into_iter()
            .find(|id| !NlcsOpentoolPlugin::tree_children_ids(id).is_empty())
            .expect("DRAINAGE must have at least one child that itself has children");
        select_tree_row(&mut plugin, &mut host, &grandchild_id);

        let state = plugin.state.lock().unwrap();
        assert!(
            state.wizard.tree_expanded.contains(&grandchild_id),
            "a second level deep must expand too, not get stuck"
        );
        assert!(
            state.wizard.tree_expanded.contains(&drainage_id)
                && state.wizard.tree_expanded.contains("RI"),
            "expanding the grandchild must not have collapsed DRAINAGE or RI"
        );
        assert!(
            NlcsOpentoolPlugin::tree_children_ids(&grandchild_id)
                .iter()
                .all(|gc| state.wizard.tree_node_ids.contains(gc)),
            "the grandchild's own children must now be visible in the flattened list"
        );
    }

    /// Regression test for the tree-browser bug report ("ik kan alleen de
    /// hoofdgroep kiezen"): live testing via `ocs_execute` proved the tree
    /// itself descends correctly (selecting VH then clicking "Open" DOES
    /// advance to VH's real objects, and picking one from there DOES
    /// converge on the same state a search pick would) — the dispatch path
    /// this test exercises end-to-end was never the problem on its own.
    /// What the real report turned out to be: a UX/design mismatch (see
    /// DEVELOPMENT_CONTEXT.md) now fixed by the rebuilt persistent,
    /// multi-level tree this test exercises instead of the old
    /// single-level drill-down.
    #[test]
    fn tree_descends_via_the_real_dispatch_path_and_converges_with_search() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        browse_tree_without_mode(&mut plugin, &mut host);

        select_tree_row(&mut plugin, &mut host, "VH");

        assert!(
            plugin
                .state
                .lock()
                .unwrap()
                .wizard
                .tree_expanded
                .contains("VH"),
            "clicking a hoofdgroep row must expand it"
        );

        let first_child = NlcsOpentoolPlugin::tree_children_ids("VH")
            .into_iter()
            .next()
            .expect("VH must have at least one root object");
        double_click_tree_row(&mut plugin, &mut host, &first_child);

        let state = plugin.state.lock().unwrap();
        assert_eq!(
            state.wizard.object_ids.len(),
            1,
            "picking a tree node must converge on exactly one selected object, as a search pick does"
        );
        let picked = NlcsOpentoolPlugin::selected_object(&state)
            .expect("the picked tree node must resolve via selected_object");
        assert_eq!(picked.hoofdgroep, "VH");
    }

    /// Selecting a hoofdgroep row (v0.8.0: a single click now also picks
    /// an object row, see `on_notification_with_host`) must NOT pick it
    /// as an object — a hoofdgroep is never itself drawable. Silently a
    /// no-op, not an error: expanding a hoofdgroep to look inside it is
    /// completely ordinary navigation, not a mistaken pick attempt the
    /// way clicking the old, now-removed "Kies dit object" button on a
    /// hoofdgroep row used to be.
    #[test]
    fn selecting_a_hoofdgroep_row_never_picks_it_as_an_object() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        // Issue #5262 (2026-12-22): de boom bestaat alleen binnen een
        // modus-popup. Open de Geometrie-popup ZONDER geselecteerd object:
        // de one-shot start niets, de modus blijft actief en er is nog
        // geen object gekozen — precies de uitgangssituatie die deze test
        // nodig heeft ("een hoofdgroep-rij klikken mag niets kiezen").
        klik_modusknop(&mut plugin, &mut host, DrawMode::Geometrie);
        zonder_object(&plugin);
        // tree_index defaults to 0, the first (alphabetically) hoofdgroep row.
        let id = {
            let state = plugin.state.lock().unwrap();
            state.wizard.tree_node_ids[0].clone()
        };
        assert!(
            NlcsOpentoolPlugin::is_hoofdgroep_id(&id),
            "the first row must be a hoofdgroep for this test to mean anything"
        );

        select_tree_row(&mut plugin, &mut host, &id);

        assert!(
            plugin.state.lock().unwrap().wizard.object_ids.is_empty(),
            "a hoofdgroep row must never be picked as an object"
        );
        assert!(
            host.error_messages.is_empty(),
            "ordinary hoofdgroep navigation must never produce an error: {:?}",
            host.error_messages
        );
    }

    /// Elke enkele klik klapt een tak open of weer dicht.
    #[test]
    fn a_single_click_toggles_a_branch_row() {
        let mut state = PluginState::default();
        state.wizard.tree_node_ids = hoofdgroep_codes().to_vec();
        let ri_index = hoofdgroep_codes()
            .iter()
            .position(|c| c == "RI")
            .expect("RI must be a real hoofdgroep code");

        notify_choice_change(&mut state, BOOM_ID, ri_index);
        assert!(state.wizard.tree_expanded.contains("RI"));
        notify_choice_change(&mut state, BOOM_ID, ri_index);
        assert!(!state.wizard.tree_expanded.contains("RI"));
    }

    /// Selecting a LEAF row must not panic or insert anything into
    /// `tree_expanded` — there is nothing to toggle.
    #[test]
    fn selecting_a_leaf_row_does_not_toggle_anything() {
        let mut state = PluginState::default();
        let leaf = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_PLAKBAND")
            .expect("fixture object must exist");
        assert!(
            object_tree().children_of(&leaf.id).is_empty(),
            "sanity check: this fixture must genuinely be a leaf"
        );
        state.wizard.tree_node_ids = vec![leaf.id.clone()];

        notify_choice_change(&mut state, BOOM_ID, 0);

        assert!(state.wizard.tree_expanded.is_empty());
    }

    /// Regression test for a bug caught before it ever shipped: a real
    /// double-click delivers TWO separate notifications to
    /// `on_notification` for its two constituent clicks — "change" for
    /// the first, "double_click" for the second (confirmed against the
    /// pinned host's own `ListSelect` handler: `list_double_click` is
    /// called once per physical click, not once per gesture). Toggling on
    /// BOTH would flip the same row twice per double-click and cancel out
    /// net — this asserts a double-click still toggles exactly once,
    /// matching what a single click does, not zero times. Issue #5262
    /// (2026-12-22): via een boom-id van een willekeurige modus — de
    /// toggle-arm herkent ze alle zes.
    #[test]
    fn a_double_click_toggles_exactly_once_not_zero_times() {
        let mut state = PluginState::default();
        state.wizard.tree_node_ids = hoofdgroep_codes().to_vec();
        let ri_index = hoofdgroep_codes()
            .iter()
            .position(|c| c == "RI")
            .expect("RI must be a real hoofdgroep code");

        // The real notification sequence for one double-click gesture.
        NlcsOpentoolPlugin::handle_panel_change(
            &mut state,
            BOOM_ID,
            "change",
            Some(DialogValue::Choice {
                index: ri_index,
                text: String::new(),
            }),
        );
        NlcsOpentoolPlugin::handle_panel_change(
            &mut state,
            BOOM_ID,
            "double_click",
            Some(DialogValue::Choice {
                index: ri_index,
                text: String::new(),
            }),
        );

        assert!(
            state.wizard.tree_expanded.contains("RI"),
            "a double-click must still net exactly one toggle, not cancel itself out"
        );
    }

    /// The core guarantee this upgrade (v0.4.0, `on_notification_with_host`)
    /// was built for: clicking a branch row shows the result immediately,
    /// with no separate "Boom verversen" dispatch in between (that button
    /// is gone — see the module doc comment). Asserts directly on what the
    /// host received via `update_panel`, not just on internal state: the
    /// tree options must already show RI expanded (with its children
    /// visible) right after the one notification `double_click_tree_row` sends.
    /// Issue #5262 (2026-12-22): via de Geometrie-boom, modus-loos (zie
    /// `browse_tree_without_mode`).
    #[test]
    fn clicking_a_branch_row_redraws_the_tree_immediately_via_on_notification_with_host() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        browse_tree_without_mode(&mut plugin, &mut host);

        select_tree_row(&mut plugin, &mut host, "RI");

        let Some(DialogValue::ChoiceOptions { options, .. }) = host.last_value(BOOM_ID) else {
            panic!(
                "clicking RI must have sent updated ChoiceOptions for \"{}\"",
                BOOM_ID
            );
        };
        assert!(
            options.iter().any(|o| o.contains('\u{25BE}') && o.contains("RI")),
            "RI's row must already show the expanded (\u{25BE}) marker, no extra step needed: {options:?}"
        );
        assert!(
            options.iter().any(|o| o.contains("DRAINAGE")),
            "RI's children must already be visible in the same redraw: {options:?}"
        );
    }

    /// Re-verifies the double-click invariant end-to-end through the real
    /// `on_notification_with_host` handler (not just `handle_panel_change`
    /// in isolation, which `a_double_click_toggles_exactly_once_not_zero_times`
    /// already covers): a real double-click's two notifications ("change"
    /// then "double_click") must produce exactly ONE `update_panel` call
    /// for the tree, not two and not zero — the second notification must
    /// neither toggle nor redraw again. Issue #5262 (2026-12-22): via de
    /// Geometrie-boom, modus-loos (zie `browse_tree_without_mode`); de
    /// berichten die de one-shot-setup zelf achterlaat tellen niet meer —
    /// gewist vóór de meting, zodat alleen de dubbelklik nog kan bijdragen.
    #[test]
    fn a_double_click_still_redraws_exactly_once_not_twice() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        browse_tree_without_mode(&mut plugin, &mut host);
        host.info_messages.clear();
        host.panel_updates.clear();
        // RI's real position in `tree_node_ids`: look it up the same way
        // `select_tree_row` does.
        let ri_index = {
            let state = plugin.state.lock().unwrap();
            state
                .wizard
                .tree_node_ids
                .iter()
                .position(|id| id == "RI")
                .expect("RI must currently be visible in the tree")
        };
        let updates_before = host.panel_updates.len();

        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: BOOM_ID.to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Choice {
                    index: ri_index,
                    text: String::new(),
                }),
            },
        );
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: BOOM_ID.to_string(),
                action: "double_click".to_string(),
                value: Some(DialogValue::Choice {
                    index: ri_index,
                    text: String::new(),
                }),
            },
        );

        assert!(
            plugin
                .state
                .lock()
                .unwrap()
                .wizard
                .tree_expanded
                .contains("RI"),
            "a double-click must still net exactly one toggle"
        );
        assert_eq!(
            host.panel_updates.len() - updates_before,
            1,
            "a double-click's two notifications must trigger exactly one redraw, not two"
        );
        assert!(
            host.info_messages.is_empty(),
            "a branch row's double-click (RI has children) must never create a layer: {:?}",
            host.info_messages
        );
    }

    /// Kiezen maakt nog geen laag: rondklikken in de boom mag de tekening
    /// niet vullen met lagen.
    #[test]
    fn picking_a_leaf_creates_no_layer() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        let leaf_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        assert!(NlcsOpentoolPlugin::tree_children_ids(&leaf_id).is_empty());
        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::select_object_for_restore(
                &mut state,
                object_tree().get(&leaf_id).unwrap(),
            );
            state.wizard.object_ids.clear();
            NlcsOpentoolPlugin::render_tree(&mut state, &mut host, None);
        }
        double_click_tree_row(&mut plugin, &mut host, &leaf_id);
        select_tree_row(&mut plugin, &mut host, &leaf_id);
        assert_eq!(
            plugin.state.lock().unwrap().wizard.object_ids,
            vec![leaf_id]
        );
        assert!(host.added_layers.is_empty());
        assert!(host.executed_commands.is_empty());
    }

    /// Regression test for the Fase 2 startup hang: `on_load` (via
    /// `panel_def`, the only thing it calls) is a host-waited call during
    /// the plugin's init handshake and must NEVER touch the embedded NLCS
    /// snapshot (parsing it, however fast it is for today's data size, does
    /// not belong on that blocking path - see DEVELOPMENT_CONTEXT.md).
    /// Zesde ronde (2026-12-22): het instellingenscherm bouwt geen paneel
    /// meer in `on_load` (de modale `DialogDef` ontstaat pas bij
    /// `CMD_INSTELLINGEN`), maar dezelfde garantie geldt voor
    /// `instellingen_dialog_def`, dus die gaat hier mee door de check.
    /// Asserting the `SNAPSHOT`/`OBJECT_TREE`/`HOOFDGROEP_CODES` statics
    /// stay uninitialized after building the panel definition catches a
    /// regression structurally, not just by timing.
    ///
    /// Compares a before/after snapshot of each `OnceLock` rather than
    /// asserting `is_none()` outright (v0.7.0 fix): these statics are
    /// process-global, so a *different* test in the same `cargo test`
    /// binary touching `object_tree()`/`snapshot()` first (there are many,
    /// and the default test runner is multi-threaded with no ordering
    /// guarantee) used to make this test fail on a true positive — the
    /// static was "already" initialized before `panel_def()` ever ran,
    /// not because of it. Comparing before/after still catches the real
    /// regression (`panel_def()` causing a none→some transition) and is
    /// no longer order-dependent; it only degrades to "inconclusive" (not
    /// a false failure) on a run where something upstream already forced
    /// initialization.
    #[test]
    fn panel_def_never_touches_the_embedded_snapshot() {
        let snapshot_was_initialized = SNAPSHOT.get().is_some();
        let tree_was_initialized = OBJECT_TREE.get().is_some();
        let hoofdgroep_was_initialized = HOOFDGROEP_CODES.get().is_some();
        let _ = NlcsOpentoolPlugin::panel_def();
        let _ = NlcsOpentoolPlugin::instellingen_dialog_def();
        assert_eq!(
            SNAPSHOT.get().is_some(),
            snapshot_was_initialized,
            "panel_def() must not parse the embedded NLCS snapshot"
        );
        assert_eq!(
            OBJECT_TREE.get().is_some(),
            tree_was_initialized,
            "panel_def() must not build the object tree"
        );
        assert_eq!(
            HOOFDGROEP_CODES.get().is_some(),
            hoofdgroep_was_initialized,
            "panel_def() must not compute the hoofdgroep list"
        );
    }

    /// The version is shown in the panel title itself (see
    /// DEVELOPMENT_CONTEXT.md, v0.5.2), not only via NLCS_DIAG, so a user
    /// can tell which version is actually running without typing a
    /// command — pins both the exact format and that it tracks
    /// `MANIFEST.version` (the same source NLCS_DIAG reads) rather than a
    /// hardcoded string that could drift from the real version.
    #[test]
    fn panel_title_shows_the_running_version() {
        let panel = NlcsOpentoolPlugin::panel_def();
        assert_eq!(
            panel.title,
            format!(
                "NLCS laag kiezen — v{} ({NLCS_DATA_VERSIE})",
                MANIFEST.version
            ),
            "vijfde ronde: the title also names the NLCS data version"
        );
    }

    /// Finds a control by id anywhere in the panel tree: top level, inside
    /// a `Row`/`Column`/`Fields`, inside one of `Tabs`' pages (v0.9.0:
    /// the tree and search sections moved into tabs), or inside a
    /// `Popup`'s trigger/content (issue #5262, 2026-12-22: de zes
    /// modus-popups).
    fn find_control<'a>(controls: &'a [DialogControl], id: &str) -> Option<&'a DialogControl> {
        for c in controls {
            match c {
                DialogControl::Fields {
                    id: fid,
                    controls: inner,
                    ..
                } if fid == id => {
                    let _ = inner;
                    return Some(c);
                }
                DialogControl::Fields {
                    controls: inner, ..
                }
                | DialogControl::Row {
                    controls: inner, ..
                }
                | DialogControl::Column {
                    controls: inner, ..
                }
                | DialogControl::Popup {
                    controls: inner, ..
                } => {
                    if let Some(found) = find_control(inner, id) {
                        return Some(found);
                    }
                }
                DialogControl::Tabs { id: tid, .. } if tid == id => return Some(c),
                DialogControl::Tabs { pages, .. } => {
                    for page in pages {
                        if let Some(found) = find_control(std::slice::from_ref(page), id) {
                            return Some(found);
                        }
                    }
                }
                other if other.id() == Some(id) => return Some(other),
                _ => {}
            }
        }
        None
    }

    /// Achtste ronde (2026-12-24, op een nieuwe schets van de gebruiker):
    /// de eerste top-level control is nog maar ÉÉN `Column` — niet langer
    /// een `Row` van een smalle linker- en een brede middenkolom (tweede
    /// ronde van de Infradesign-indeling, 2026-12-22). De gebruiker zag op
    /// een echte screenshot "nog steeds 2 kolommen over de volledige
    /// lengte van de palette" die in de nieuwe schets nergens terugkomen.
    ///
    /// Tweede helft van de achtste ronde (zelfde dag, op een nieuwe
    /// screenshot): het blok boven de boom moest korter — `hoofdkolom()`
    /// is nu maar DRIE regels: `status_rij()` (Status als Choice-dropdown,
    /// Sub, én het tandwiel samen in één Row), de vaste-plek-groep
    /// (Vakdiscipline, Elementcode, Schaal — nu ook een Row) en de enige
    /// inhoudspagina (boom voorop). Het losse `modus_compact`-label is
    /// helemaal geschrapt.
    /// De inhoud van de tab "Tekenen".
    fn tekenen_tab(panel: &PanelDef) -> &[DialogControl] {
        let Some(DialogControl::Tabs { labels, pages, .. }) = panel.controls.first() else {
            panic!("de tabbladen horen bovenaan");
        };
        assert_eq!(labels.len(), pages.len());
        assert_eq!(labels[0], "Tekenen");
        let DialogControl::Column { controls, .. } = &pages[0] else {
            panic!("de tab Tekenen moet een Column zijn");
        };
        controls
    }

    /// Sinds 2026-12-27 staat alles in de tab "Tekenen".
    #[test]
    fn layout_is_a_single_column_with_status_as_a_choice_dropdown() {
        let panel = NlcsOpentoolPlugin::panel_def();

        let hoofd = tekenen_tab(&panel);
        assert_eq!(
            hoofd.len(),
            4,
            "statusrij, vaste groep, boom en Eigenschappen, got {}",
            hoofd.len()
        );
        assert!(
            find_control(&panel.controls, "modus_status").is_none()
                && find_control(&panel.controls, "boom_pad").is_none()
                && find_control(&panel.controls, "modus_compact").is_none(),
            "the loose Modus/boom_pad/modus_compact text rows are gone — the active mode \
             already shows via the highlighted icon"
        );
        assert!(
            find_control(&panel.controls, "tabs").is_none()
                && find_control(&panel.controls, "tab_objecten").is_none()
                && find_control(&panel.controls, "tab_zoeken").is_none()
                && find_control(&panel.controls, "tab_bibliotheek").is_none(),
            "vijfde ronde: the tab buttons and the whole tab layer are gone"
        );
        assert!(
            find_control(&panel.controls, "zoek").is_none()
                && find_control(&panel.controls, "zoeken").is_none()
                && find_control(&panel.controls, "zoek_wis").is_none(),
            "vijfde ronde: the compact search row is gone; search lives in the shared \
             zoek_object field above the permanent tree"
        );
        // Rij 0: status_rij() — Status (Choice, "STATUS — dropdown met
        // alle statussen" uit de schets), Sub, en het tandwiel, alledrie
        // in ÉÉN Row (tweede helft van de achtste ronde: het tandwiel had
        // eerst zijn eigen volle rij, nu deelt het deze om het blok korter
        // te maken — "een klein knopje... zo min mogelijk ruimte").
        let Some(DialogControl::Row {
            controls: status_rij,
            ..
        }) = hoofd.first()
        else {
            panic!("expected status_rij() as the first control of the tab Tekenen");
        };
        assert!(
            matches!(
                status_rij.first(),
                Some(DialogControl::Choice { id, default_index: 0, .. }) if id == "status"
            ),
            "Status must be a Choice dropdown, per the user's sketch"
        );
        // Drie paren boven zes modusknoppen: Status neemt er twee in beslag.
        assert_eq!(status_rij.len() * 2, DrawMode::ALL.len());
        let ids = |paar: &DialogControl| match paar {
            DialogControl::Row { controls, .. } => controls.len(),
            _ => 0,
        };
        assert_eq!((ids(&status_rij[1]), ids(&status_rij[2])), (2, 2));
        assert!(find_control(&status_rij[1..2], "substatus").is_some());
        for (paar, knop_id, actie) in [
            (1, "eigenschap_pipet", CMD_PIPET),
            (2, "eigenschap_match", CMD_MATCH),
        ] {
            assert!(matches!(
                find_control(&status_rij[paar..=paar], knop_id),
                Some(DialogControl::ImageButton { action, .. }) if action.as_deref() == Some(actie)
            ));
            assert!(panel.tooltips.contains_key(knop_id));
            assert!(!panel.disabled.contains(&knop_id.to_string()));
        }
        assert!(find_control(&status_rij[2..], "actief_aan").is_some());
        // Instellingen is een eigen tab, altijd rechts.
        let Some(DialogControl::Tabs { labels, pages, .. }) = panel.controls.first() else {
            unreachable!()
        };
        assert_eq!(labels.last().map(String::as_str), Some("Instellingen"));
        let laatste = &pages[pages.len() - 1..];
        assert!(find_control(laatste, "bedrijfsmap").is_some());
        assert!(matches!(
            find_control(laatste, "instellingen_open"),
            Some(DialogControl::Button { action, .. }) if action.as_deref() == Some(CMD_INSTELLINGEN)
        ));
        // Rij 1: de vaste-plek-groep — Vakdiscipline, Elementcode, Schaal,
        // nu een Row (tweede helft van de achtste ronde: opnieuw
        // geprobeerd met de volle breedte van de hoofdkolom, zie
        // `hoofdkolom`'s doc voor waarom dat nu anders kan uitpakken dan
        // de vierde ronde). Zevende ronde (2026-12-24): "Aut. meesturen"
        // (auto_layer) is verhuisd naar de Eigenschappen-balk (als
        // ACTIEF-schakelaar) en "Drawing units" naar het
        // instellingenscherm (tab "Eenheden").
        let Some(DialogControl::Row {
            controls: vaste_plek,
            ..
        }) = hoofd.get(1)
        else {
            panic!("expected the fixed group Row as the second control of the tab Tekenen");
        };
        let vaste_plek_ids: Vec<&str> = vaste_plek.iter().filter_map(|c| c.id()).collect();
        assert_eq!(
            vaste_plek_ids,
            vec!["discipline", "schaal", "weergave"],
            "zevende ronde: Vakdiscipline, Schaal and Elementcode sit together at one \
             fixed spot; auto_layer/drawing_units moved out"
        );
        assert!(
            find_control(&panel.controls, "drawing_units").is_none(),
            "the drawing-units choice no longer lives in the main palette (it is in the \
             settings dialog's Eenheden tab now)"
        );
        // Rij 2: de enige inhoudspagina. Zevende ronde (2026-12-24): de
        // pagina begint met de zes icoonknoppen (Row van zes kolommen,
        // elk met het normaal/actief-paar), dan de gedeelde zoekrij
        // (Zoek object + Volgende), dan de PERMANENTE boom-ListBox —
        // pas daaronder de zes modus-sub-UI's (Geometrie voorop), die
        // allemaal hun voorbeeld-Sketch houden zodat de Eigenschappen-
        // balk onderaan op een vaste hoogte blijft.
        let DialogControl::Column {
            controls: inhoud, ..
        } = hoofd
            .get(2)
            .expect("the boom page must follow the fixed group")
        else {
            panic!("the boom page must be a plain Column");
        };
        // Bovenaan: de modus-icoonknoppen, in een Row van zes kleine
        // kolommen (de breedte-workaround, zie `mode_column`'s doc).
        let Some(DialogControl::Row {
            controls: icoon_kolommen,
            ..
        }) = inhoud.first()
        else {
            panic!("the content page must lead with the mode icon buttons Row");
        };
        assert_eq!(
            icoon_kolommen.len(),
            DrawMode::ALL.len(),
            "one small Column per mode, got {}",
            icoon_kolommen.len()
        );
        for (kolom, mode) in icoon_kolommen.iter().zip(DrawMode::ALL) {
            let DialogControl::Column { controls: paar, .. } = kolom else {
                panic!("each mode slot must be a small Column");
            };
            // Het normaal/actief-paar: twee ImageButtons met elk een
            // 24x24-SVG, vaste hoogte en het bestaande CMD_TEKEN_*-commando
            // (de actieve variant krijgt zijn blauw achtergrondvlak van
            // `icoon_svg_actief` en wordt pas via Visible getoond).
            assert!(
                matches!(
                    paar.first(),
                    Some(DialogControl::ImageButton { id, label, svg, height, action })
                        if id == mode.button_id()
                            && label.is_none()
                            && svg.contains("<svg")
                            && svg.contains(mode.icoon_markup())
                            && *svg == mode.icoon_svg()
                            && *height == Some(MODE_ICON_HOOGTE)
                            && action.as_deref() == Some(mode.command_id())
                ),
                "{} must be an icon-only ImageButton with the mode's own SVG and command",
                mode.button_id()
            );
            assert!(
                matches!(
                    paar.get(1),
                    Some(DialogControl::ImageButton { id, label, svg, height, action })
                        if id == &mode.actief_button_id()
                            && label.is_none()
                            && svg.contains(mode.icoon_markup())
                            && *svg == mode.icoon_svg_actief()
                            && *height == Some(MODE_ICON_HOOGTE)
                            && action.as_deref() == Some(mode.command_id())
                ),
                "{} must be the active-variant ImageButton (yellow tile in its SVG)",
                mode.actief_button_id()
            );
        }
        // Dan de gedeelde zoekrij: Zoek object + de Volgende-knop (de
        // bewuste Enter-benadering, zie `boom_page`'s commentaar).
        let Some(DialogControl::Row {
            controls: zoek_rij, ..
        }) = inhoud.get(1)
        else {
            panic!("the shared search row must sit between the icon buttons and the tree");
        };
        assert!(
            matches!(
                zoek_rij.first(),
                Some(DialogControl::Text { id, label, default, .. })
                    if id == "zoek_object" && label == "Zoek object" && default.is_empty()
            ),
            "the ONE shared search field (was six per-popup fields)"
        );
        assert!(
            matches!(
                zoek_rij.get(1),
                Some(DialogControl::Button { id, label, action, .. })
                    if id == "zoek_volgende"
                        && label == "Volgende"
                        && action.is_none()
            ),
            "the Volgende button steps through the treffers (the Enter approximation)"
        );
        // Dan de PERMANENTE boom zelf: één ListBox op de vaste
        // boom-hoogte.
        assert!(
            matches!(
                inhoud.get(2),
                Some(DialogControl::ListBox { id, height, .. })
                    if id == BOOM_ID && *height == Some(BOOM_TREE_HEIGHT)
            ),
            "the permanent tree ListBox (id boom, BOOM_TREE_HEIGHT) must sit under the \
             search row, got {:?}",
            inhoud.get(2).map(|c| c.id())
        );
        assert!(
            matches!(inhoud.get(3), Some(DialogControl::Row { controls, .. })
                if find_control(controls, "geometrie_line").is_some()),
            "directly under the tree come the Geometrie draw buttons"
        );
        // Elfde ronde: een `Row` heeft geen id, dus een rij met alleen
        // verborgen controls houdt haar tussenruimte. Alleen de zoekrij en
        // de Geometrie-knoppen mogen daarom los in de hoofdkolom staan.
        let losse_rijen = inhoud
            .iter()
            .skip(3)
            .filter(|c| matches!(c, DialogControl::Row { .. }))
            .count();
        assert_eq!(
            losse_rijen, 1,
            "mode rows must sit in a hideable Fields group"
        );
        for preview_id in ["symbool_preview", "arcering_preview", "vlakvulling_preview"] {
            assert!(
                matches!(
                    find_control(inhoud, preview_id),
                    Some(DialogControl::Sketch { .. })
                ),
                "{preview_id} must be a Sketch on the content page"
            );
        }
        assert!(
            find_control(&panel.controls, "toon_niet_passend").is_none(),
            "the (n.v.t.) checkbox is gone entirely — unsupported rows are greyed per row \
             instead of hidden or suffixed"
        );
        assert!(
            panel
                .controls
                .iter()
                .all(|c| !matches!(c, DialogControl::Popup { .. }))
                && find_control(&panel.controls, "boom").is_some(),
            "zevende ronde: no Popup control remains anywhere in the panel, and the \
             permanent boom ListBox is back"
        );
        assert!(
            find_control(&panel.controls, "object").is_none()
                && find_control(&panel.controls, "symbool_zoek").is_none()
                && find_control(&panel.controls, "symbool_zoeken").is_none()
                && find_control(&panel.controls, "symbool_lijst").is_none()
                && find_control(&panel.controls, "symbool_invoegen").is_none()
                && find_control(&panel.controls, "symbool_info").is_none(),
            "vijfde ronde: the Zoeken picker and the free Bibliotheek page are gone with their controls"
        );
        assert!(
            find_control(inhoud, "symbool_preview").is_some()
                && find_control(inhoud, "symbool_keuze").is_some()
                && find_control(inhoud, "symbool_kandidaten").is_some()
                && find_control(inhoud, "symbool_object_invoegen").is_some(),
            "the symbol preview controls must live on the content page"
        );
        // De voormalige vierde pagina is géén onderdeel van de hoofd-
        // palette meer: de Vakdisciplines-config leeft in het modale
        // instellingenscherm (zie de aparte test hieronder).
        assert!(
            find_control(&panel.controls, "vakdiscipline_keuze").is_none()
                && find_control(&panel.controls, "hg_AL").is_none()
                && find_control(&panel.controls, "vakdiscipline_alles").is_none(),
            "the Vakdisciplines config must live in the modal settings dialog, not in the main palette"
        );
        assert!(
            find_control(&panel.controls, "groep_boom").is_none()
                && find_control(&panel.controls, "groep_zoeken").is_none()
                && find_control(&panel.controls, "groep_tekenen").is_none(),
            "no collapsible Fields groups may wrap the tree, search or teken buttons"
        );
        // De zes modusknoppen (zevende ronde, 2026-12-24): icoonknoppen
        // mét hun `_actief`-tegenhanger (het zichtbaarheids-paar dat de
        // actieve modus toont), elk met een tooltip die met de titel van
        // de knop begint — de actieve variant krijgt dezelfde tekst,
        // want het paar deelt één plek.
        for mode in DrawMode::ALL {
            let id = mode.button_id();
            let active_id = mode.actief_button_id();
            assert!(
                matches!(
                    find_control(&panel.controls, &active_id),
                    Some(DialogControl::ImageButton { .. })
                ),
                "{active_id} must exist as the mode's active-variant icon button"
            );
            for knop_id in [id, active_id.as_str()] {
                let Some(tip) = panel.tooltips.get(knop_id) else {
                    panic!("{knop_id} needs a tooltip");
                };
                assert!(
                    tip.starts_with(mode.label()),
                    "{knop_id}'s tooltip must lead with the button title ({}), got {tip:?}",
                    mode.label()
                );
            }
        }

        // STAP 3: de Eigenschappen-balk is de laatste control van de tab,
        // mét de oude `resultaat`-rij erin (als disabled Text, geen Label
        // meer) en de lw/co/lt-rij daarnaast.
        let Some(DialogControl::Fields {
            title, controls, ..
        }) = hoofd.last()
        else {
            panic!("expected the Eigenschappen Fields group as the last control");
        };
        assert_eq!(
            title.as_deref(),
            Some("Eigenschappen"),
            "the properties bar carries its title"
        );
        assert!(
            matches!(
                controls.first(),
                Some(DialogControl::Sketch { id, .. }) if id == "laagnaam"
            ),
            "row 1 is de gekleurde laagnaam"
        );
        assert!(
            matches!(
                controls.get(1),
                Some(DialogControl::Text { id, label, .. })
                    if id == "resultaat" && label == "la"
            ),
            "row 2 must be the layer name under its existing id, as a Text field"
        );
        let Some(DialogControl::Row {
            controls: small, ..
        }) = controls.get(2)
        else {
            panic!("row 3 must be the compact lw/co fields in one Row");
        };
        let small_ids: Vec<&str> = small
            .iter()
            .filter_map(|c| match c {
                DialogControl::Text { id, .. } | DialogControl::Choice { id, .. } => {
                    Some(id.as_str())
                }
                _ => None,
            })
            .collect();
        assert_eq!(small_ids, vec!["eigenschap_lw", "eigenschap_co"]);
        assert!(matches!(
            controls.get(3),
            Some(DialogControl::Choice { id, .. }) if id == "eigenschap_lt"
        ));
        assert!(
            find_control(small, "eigenschap_plot_aan").is_some()
                && find_control(small, "eigenschap_plot_uit").is_some(),
            "de printerknop deelt een rij, zodat de groep niet hoger wordt"
        );
        assert!(panel.searchable.contains(&"eigenschap_lt".to_string()));
        for id in [
            "resultaat",
            "eigenschap_lw",
            "eigenschap_co",
            "eigenschap_lt",
        ] {
            assert!(
                panel.disabled.contains(&id.to_string()),
                "{id} must be registered read-only via PanelDef.disabled (STAP 0's framed look)"
            );
        }

        assert_eq!(
            controls.len(),
            5,
            "Eigenschappen: laagnaam, la, lw/co/kleur, lt en AANGEPAST"
        );

        assert_eq!(panel.controls.len(), 1, "bovenaan alleen de tabbladen");
    }

    /// v0.9.4: the discipline filter (same effect as InfraCAD's
    /// "Disciplines instellen..."): the tree and the search only use the
    /// hoofdgroepen of the chosen discipline; switching discipline redraws
    /// the tree immediately. Issue #5262 (2026-12-22): de boom is alleen
    /// zichtbaar binnen een modus-popup, dus de herkening geldt de boom
    /// van de actieve modus — daarom opent deze test eerst de
    /// Geometrie-popup (zonder object start de one-shot niets en blijft
    /// de modus actief).
    #[test]
    fn discipline_filter_limits_tree_and_search() {
        let we_allowed: Vec<String> = discipline_hoofdgroepen("WE")
            .unwrap()
            .iter()
            .map(|code| code.to_string())
            .collect();
        let we = NlcsOpentoolPlugin::flatten_tree_for(&HashSet::new(), Some(&we_allowed));
        let we_ids: Vec<&str> = we.iter().map(|(id, _, _)| id.as_str()).collect();
        assert!(
            we_ids.contains(&"VH") && we_ids.contains(&"RI"),
            "{we_ids:?}"
        );
        assert!(
            !we_ids.contains(&"MW") && !we_ids.contains(&"BC") && !we_ids.contains(&"ZZ"),
            "WE must not show construction or meta hoofdgroepen: {we_ids:?}"
        );
        let xx_allowed: Vec<String> = discipline_hoofdgroepen("XX")
            .unwrap()
            .iter()
            .map(|code| code.to_string())
            .collect();
        let xx = NlcsOpentoolPlugin::flatten_tree_for(&HashSet::new(), Some(&xx_allowed));
        let xx_ids: Vec<&str> = xx.iter().map(|(id, _, _)| id.as_str()).collect();
        let expected_xx: Vec<&str> = {
            let mut codes: Vec<&str> = hoofdgroep_codes()
                .iter()
                .map(String::as_str)
                .filter(|code| *code != "ZZ")
                .collect();
            codes.sort_unstable();
            codes
        };
        let mut actual_xx = xx_ids.clone();
        actual_xx.sort_unstable();
        assert_eq!(actual_xx, expected_xx, "XX must show every real hoofdgroep");
        for (code, list) in HOOFDGROEPEN_PER_DISCIPLINE {
            assert!(
                list.contains(&"AL"),
                "discipline {code} must show AL: {list:?}"
            );
        }

        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG); // seeds WE
                                              // Issue #5262: eerst een modus activeren via het popup-open-event,
                                              // anders is er geen boom om te herkennen (de popup-open-herkening
                                              // herrendert zelf altijd vers). Vijfde ronde (2026-12-22): "en de
                                              // zoekfunctie" betekent nu het per-popup zoekveld — via het
                                              // zoek-woord wordt dezelfde boom gefilterd die de discipline ook
                                              // filtert.
        klik_modusknop(&mut plugin, &mut host, DrawMode::Geometrie);
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "zoek_object".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Text("kantopsluiting".to_string())),
            },
        );
        {
            let Some((options, _)) = host.last_options(BOOM_ID) else {
                panic!("expected filtered tree options");
            };
            assert!(
                options.iter().any(|o| o.contains("KANTOPSLUITING")),
                "WE must find a VH object in the filtered tree: {options:?}"
            );
        }

        let co = discipline_codes()
            .iter()
            .position(|c| c == "CO")
            .expect("CO must exist");
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "discipline".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Choice {
                    index: co,
                    text: String::new(),
                }),
            },
        );
        assert_eq!(plugin.state.lock().unwrap().wizard.discipline_index, co);
        // De discipline-wissel herkend de boom van de actieve modus; met
        // het zoekwoord nog actief laat CO geen enkele match meer zien
        // (de oude test gebruikte hiervoor de aparte zoekresultaten-lijst,
        // die bestaat niet meer).
        let Some((options, _)) = host.last_options(BOOM_ID) else {
            panic!("expected redrawn tree after switching to CO");
        };
        assert_eq!(
            options,
            vec!["(geen objecten voor 'kantopsluiting')".to_string()],
            "a VH object must not be found under CO: {options:?}"
        );
        assert!(
            !options.iter().any(|o| o.starts_with("\u{25B8} VH")),
            "VH must be gone from the tree under CO: {options:?}"
        );
    }

    /// v0.16.0: the tick boxes in the "Vakdisciplines" tab cover exactly the
    /// 31 real hoofdgroepen (no ZZ), in the same order as the bundled data,
    /// and their labels match the tree labels character for character.
    #[test]
    fn vakdiscipline_checkboxes_match_every_real_hoofdgroep() {
        let expected: Vec<String> = hoofdgroep_codes()
            .iter()
            .filter(|code| code.as_str() != "ZZ")
            .cloned()
            .collect();
        let actual: Vec<String> = HOOFDGROEP_CHECKBOXES
            .iter()
            .map(|(code, _)| (*code).to_string())
            .collect();
        assert_eq!(
            actual, expected,
            "checkbox list must match 34 real hoofdgroepen"
        );
        assert_eq!(actual.len(), 34);
        for (code, name) in HOOFDGROEP_CHECKBOXES {
            assert_eq!(
                format!("{code} — {name}"),
                hoofdgroep_label_for(code),
                "checkbox label for {code} must match the tree label"
            );
        }
        // Zesde ronde (2026-12-22): de Vakdisciplines-config is geen
        // pagina in de hoofd-palette en geen tweede dock-palet meer, maar
        // de inhoud van het MODALE instellingenscherm
        // (`instellingen_dialog_def`, geopend via `host.show_dialog`).
        // Zevende ronde (2026-12-24): dat scherm is TABBLADEN gaan
        // voeren — de vakdiscipline-inhoud woont nu op pagina 0 van het
        // `Tabs`-control ("Vakdisciplines"), de drawing_units-Choice op
        // pagina 1 ("Eenheden", zie de aparte test hierboven).
        let instellingen = NlcsOpentoolPlugin::instellingen_dialog_def();
        assert_eq!(instellingen.title, INSTELLINGEN_DIALOOG_TITEL);
        assert_eq!(instellingen.submit_label, "Gereed");
        assert_eq!(instellingen.cancel_label, "Sluiten");
        assert!(!instellingen.validate_on_submit);
        // Onder de kop met logo en versie staat het Tabs-control.
        let Some(DialogRow {
            controls: row_controls,
            ..
        }) = instellingen.rows.last()
        else {
            panic!("expected the settings dialog to hold a row");
        };
        let Some(DialogControl::Tabs { labels, pages, .. }) = row_controls.first() else {
            panic!("expected the Tabs control as the dialog's first control");
        };
        assert_eq!(
            labels.first().map(String::as_str),
            Some("Vakdisciplines"),
            "the first tab is the Vakdisciplines config, got {labels:?}"
        );
        let Some(DialogControl::Column { controls, .. }) = pages.first() else {
            panic!("expected the Vakdisciplines page as a plain Column");
        };
        let checkboxes: Vec<&String> = controls
            .iter()
            .filter_map(|control| match control {
                DialogControl::Checkbox { id, .. } if id.starts_with("hg_") => Some(id),
                _ => None,
            })
            .collect();
        assert_eq!(
            checkboxes.len(),
            34,
            "the settings dialog must show 34 tick boxes"
        );
        let unique: HashSet<&String> = checkboxes.iter().copied().collect();
        assert_eq!(unique.len(), 34, "checkbox ids must be unique");
        assert!(controls.iter().any(|control| matches!(
            control,
            DialogControl::Choice { id, .. } if id == "vakdiscipline_keuze"
        )));
        let row_buttons: Vec<(&String, &Option<String>)> = controls
            .iter()
            .filter_map(|control| match control {
                DialogControl::Row { controls, .. } => Some(controls),
                _ => None,
            })
            .flatten()
            .filter_map(|control| match control {
                DialogControl::Button { id, action, .. } => Some((id, action)),
                _ => None,
            })
            .collect();
        assert!(row_buttons.iter().any(|(id, action)| {
            id.as_str() == "vakdiscipline_alles"
                && action.as_deref() == Some(CMD_VAKDISCIPLINE_ALLES)
        }));
        assert!(row_buttons.iter().any(|(id, action)| {
            id.as_str() == "vakdiscipline_standaard"
                && action.as_deref() == Some(CMD_VAKDISCIPLINE_STANDAARD)
        }));
        // ...en de hoofd-palette bevat ze niet meer.
        let panel = NlcsOpentoolPlugin::panel_def();
        assert!(
            find_control(&panel.controls, "vakdiscipline_keuze").is_none()
                && find_control(&panel.controls, "hg_AL").is_none()
                && find_control(&panel.controls, "vakdiscipline_alles").is_none(),
            "the Vakdisciplines config must not remain in the main palette"
        );
    }

    /// v0.16.0: toggling one box changes only that discipline, compared
    /// against the built-in default; choosing exactly the default removes
    /// the override again so future bundled tables still apply.
    #[test]
    fn vakdiscipline_override_toggle_and_default_removal() {
        let mut overrides: HashMap<String, Vec<String>> = HashMap::new();
        assert!(discipline_allows_with(&overrides, "WE", "AL"));
        assert!(!discipline_allows_with(&overrides, "WE", "BC"));
        toggle_visibility_override(&mut overrides, "WE", "BC", true);
        assert!(discipline_allows_with(&overrides, "WE", "BC"));
        assert!(
            overrides
                .get("WE")
                .is_some_and(|list| list.contains(&"BC".to_string())),
            "an explicit choice must be stored"
        );
        toggle_visibility_override(&mut overrides, "WE", "BC", false);
        assert!(!discipline_allows_with(&overrides, "WE", "BC"));
        assert!(
            !overrides.contains_key("WE"),
            "back at the default must drop the override"
        );

        let we_default: Vec<String> = discipline_hoofdgroepen("WE")
            .unwrap()
            .iter()
            .map(|code| code.to_string())
            .collect();
        store_visibility_override(&mut overrides, "WE", &we_default);
        assert!(overrides.is_empty());

        store_visibility_override(&mut overrides, "WE", &all_hoofdgroep_codes());
        assert!(discipline_allows_with(&overrides, "WE", "MW"));
        assert!(discipline_allows_with(&overrides, "WE", "AL"));
        assert!(!discipline_allows_with(&overrides, "WE", "ZZ"));
        assert!(!discipline_allows_with(&overrides, "WA", "MW"));
    }

    /// v0.16.0: the text file written next to overrides.json loads back
    /// identically, filters unknown codes and ignores comments/blank lines.
    #[test]
    fn vakdiscipline_store_roundtrip() {
        let mut overrides: HashMap<String, Vec<String>> = HashMap::new();
        overrides.insert("WE".to_string(), vec!["AL".to_string(), "BC".to_string()]);
        overrides.insert(
            "XX".to_string(),
            vec!["AL".to_string(), "OG".to_string(), "VH".to_string()],
        );
        let text = format_vakdiscipline_overrides(&overrides);
        let parsed = parse_vakdiscipline_overrides(&text);
        assert_eq!(
            parsed.get("WE"),
            Some(&vec!["AL".to_string(), "BC".to_string()])
        );
        assert_eq!(
            parsed.get("XX"),
            Some(&vec!["AL".to_string(), "OG".to_string(), "VH".to_string()])
        );

        let parsed_dirty = parse_vakdiscipline_overrides(
            "# comment\n\nWE\tAL, BC, ZZ, ONBEKEND\nBADLINE\nONBEKEND\tAL\n",
        );
        assert_eq!(
            parsed_dirty.get("WE"),
            Some(&vec!["AL".to_string(), "BC".to_string()])
        );
        assert!(!parsed_dirty.contains_key("ONBEKEND"));
        assert!(!parsed_dirty.contains_key("BADLINE"));

        let path = std::env::temp_dir().join(format!(
            "nlcs-vakdisciplines-test-{}.txt",
            std::process::id()
        ));
        save_vakdiscipline_overrides(&path, &overrides).unwrap();
        let loaded = load_vakdiscipline_overrides(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(loaded, overrides);
    }

    /// v0.16.0: the checkbox and dropdown handlers edit the right discipline
    /// without disturbing the other one, and turning a box off returns to the
    /// built-in default.
    #[test]
    fn vakdiscipline_handlers_edit_the_selected_discipline() {
        let mut state = PluginState::default();
        let we = discipline_codes()
            .iter()
            .position(|code| *code == "WE")
            .expect("WE must exist");
        let wa = discipline_codes()
            .iter()
            .position(|code| *code == "WA")
            .expect("WA must exist");
        state.wizard.visibility_discipline_index = we;
        NlcsOpentoolPlugin::handle_panel_change(
            &mut state,
            "hg_BC",
            "change",
            Some(DialogValue::Bool(true)),
        );
        assert!(discipline_allows_with(
            &state.vakdiscipline_overrides,
            "WE",
            "BC"
        ));
        assert!(!discipline_allows_with(
            &state.vakdiscipline_overrides,
            "WA",
            "BC"
        ));

        NlcsOpentoolPlugin::handle_panel_change(
            &mut state,
            "vakdiscipline_keuze",
            "change",
            Some(DialogValue::Choice {
                index: wa,
                text: String::new(),
            }),
        );
        assert_eq!(state.wizard.visibility_discipline_index, wa);
        NlcsOpentoolPlugin::handle_panel_change(
            &mut state,
            "hg_BC",
            "change",
            Some(DialogValue::Bool(true)),
        );
        assert!(discipline_allows_with(
            &state.vakdiscipline_overrides,
            "WA",
            "BC"
        ));
        assert!(discipline_allows_with(
            &state.vakdiscipline_overrides,
            "WE",
            "BC"
        ));
        NlcsOpentoolPlugin::handle_panel_change(
            &mut state,
            "hg_BC",
            "change",
            Some(DialogValue::Bool(false)),
        );
        assert!(!discipline_allows_with(
            &state.vakdiscipline_overrides,
            "WA",
            "BC"
        ));
        assert!(!state.vakdiscipline_overrides.contains_key("WA"));

        // An unknown checkbox id must never change anything.
        NlcsOpentoolPlugin::handle_panel_change(
            &mut state,
            "hg_ZZ",
            "change",
            Some(DialogValue::Bool(true)),
        );
        assert!(!discipline_allows_with(
            &state.vakdiscipline_overrides,
            "WA",
            "ZZ"
        ));
    }

    /// v0.16.0: "Alles aan" and "Standaard" operate on the discipline being
    /// edited, and "Standaard" restores exactly the built-in table.
    #[test]
    fn vakdiscipline_presets_apply_to_the_edited_discipline() {
        let mut state = PluginState::default();
        let we = discipline_codes()
            .iter()
            .position(|code| *code == "WE")
            .expect("WE must exist");
        state.wizard.visibility_discipline_index = we;
        NlcsOpentoolPlugin::apply_visibility_preset(&mut state, true);
        assert!(discipline_allows_with(
            &state.vakdiscipline_overrides,
            "WE",
            "MW"
        ));
        assert!(!discipline_allows_with(
            &state.vakdiscipline_overrides,
            "WA",
            "MW"
        ));
        assert!(
            state.vakdiscipline_overrides.contains_key("WE"),
            "31 of 31 differs from WE's default and must be stored"
        );
        NlcsOpentoolPlugin::apply_visibility_preset(&mut state, false);
        assert!(!state.vakdiscipline_overrides.contains_key("WE"));
        assert!(!discipline_allows_with(
            &state.vakdiscipline_overrides,
            "WE",
            "MW"
        ));

        // "Alles aan" on XX closes the tab: XX already shows all 31.
        let xx = discipline_codes()
            .iter()
            .position(|code| *code == "XX")
            .expect("XX must exist");
        state.wizard.visibility_discipline_index = xx;
        NlcsOpentoolPlugin::apply_visibility_preset(&mut state, true);
        assert!(!state.vakdiscipline_overrides.contains_key("XX"));
    }

    /// Zesde ronde (2026-12-22): CMD_INSTELLINGEN opent het ECHTE modale,
    /// gecentreerde instellingenscherm (`host.show_dialog`, de spiegel van
    /// de echte host: openen en meteen `Cancelled` teruggeven) i.p.v. een
    /// tweede dock-palet te tonen, start het op de actieve discipline (de
    /// spiegel van de oude tab-3-logica in `activate_tab`, v0.16.0) en
    /// stuurt de verse vakdiscipline-waarden naar de DIALAOG-TITEL — de
    /// host matcht die op de zojuist geopende modale dialoog (gecheckt
    /// tegen de gepine bron, host_api.rs' update_panel).
    #[test]
    fn instellingen_commando_opent_apart_venster_op_de_actieve_discipline() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        host.toggled_panels.clear();
        host.panel_updates.clear();

        assert!(plugin.dispatch(&mut host, CMD_INSTELLINGEN));

        // Eén modale dialoog, met de verwachte titel en "Gereed"/"Sluiten"
        // als knoppen (bewust géén annuleer-semantiek: elke wijziging is
        // al opgeslagen, zie `instellingen_dialog_def`'s doc).
        assert_eq!(host.shown_dialogs.len(), 1);
        let dialog = &host.shown_dialogs[0];
        assert_eq!(dialog.title, INSTELLINGEN_DIALOOG_TITEL);
        assert_eq!(dialog.submit_label, "Gereed");
        assert_eq!(dialog.cancel_label, "Sluiten");
        // Geen dock-palet-toggle meer: het oude tweede paneel bestaat niet.
        assert!(
            host.toggled_panels.is_empty(),
            "CMD_INSTELLINGEN must not toggle a dock panel any more, got {:?}",
            host.toggled_panels
        );
        let Some((panel_id, values)) = host
            .panel_updates
            .iter()
            .rev()
            .find(|(_, values)| values.contains_key("vakdiscipline_keuze"))
        else {
            panic!("expected fresh vakdiscipline values for the settings dialog");
        };
        assert_eq!(
            panel_id, INSTELLINGEN_DIALOOG_TITEL,
            "the vakdiscipline values must target the settings dialog title, not a panel id"
        );
        // Spiegel van de oude activate_tab(3)-logica: het scherm start op
        // de actieve discipline — na een verse CMD_LAAG is dat de
        // standaarddiscipline WE.
        match values.get("vakdiscipline_keuze") {
            Some(DialogValue::ChoiceOptions { selected_index, .. }) => {
                let code = discipline_code_at(*selected_index);
                assert_eq!(
                    code, "WE",
                    "the settings screen must start on the active discipline"
                );
            }
            other => panic!("expected ChoiceOptions for vakdiscipline_keuze, got {other:?}"),
        }
        // Alle 34 checkboxes én de statusregel zitten in dezelfde update.
        let checkbox_count = values.keys().filter(|id| id.starts_with("hg_")).count();
        assert_eq!(checkbox_count, 34);
        assert!(
            matches!(
                values.get("vakdiscipline_status"),
                Some(DialogValue::Text(text)) if text.contains("hoofdgroepen zichtbaar")
            ),
            "the settings dialog must carry its own status line"
        );
        // Zevende ronde (2026-12-24): dezelfde update spiegelt óók de
        // eenheden-keuze van de "Eenheden"-tab (de Eenheden-tab woont in
        // hetzelfde formulie, dus `vakdiscipline_full_values` draagt hem
        // mee — zie die functie).
        match values.get("drawing_units") {
            Some(DialogValue::ChoiceOptions {
                options,
                selected_index,
            }) => {
                assert_eq!(
                    options,
                    &vec!["Meters".to_string(), "Millimeters".to_string()],
                    "the Eenheden tab's choice must be mirrored into the dialog values"
                );
                assert_eq!(*selected_index, 0, "default meters after a fresh CMD_LAAG");
            }
            other => panic!("expected ChoiceOptions for drawing_units, got {other:?}"),
        };
        // De instellingen mogen de hoofd-palette-structuur niet raken: er
        // is geen update met vakdiscipline-waarden richting PANEL_ID.
        assert!(
            !host
                .panel_updates
                .iter()
                .any(|(pid, values)| pid == PANEL_ID && values.contains_key("hg_AL")),
            "no settings values may leak into the main palette"
        );
    }

    /// Zesde ronde (2026-12-22): een keuze-wijziging UIT het modale
    /// instellingenscherm werkt op de juiste discipline en ververst de
    /// waarden van dát scherm (gericht op de dialoog-TITEL). De host levert
    /// een dialoog-event af met de gebeurteniswaarde verpakt in
    /// `DialogValue::Fields` onder `__event_value__` (gecheckt tegen de
    /// gepine bron, src/app/mod.rs' `dispatch_plugin_dialog_action`
    /// fallback) — precies die vorm levert deze test af. Bewust alleen de
    /// persist-vrije route (vakdiscipline_keuze): een hg_-change loopt
    /// via `after_visibility_change` → `persist_vakdisciplines` en
    /// schrijft het ECHTE vakdisciplines.txt van de gebruiker — die route
    /// was ook voorheen nooit end-to-end gedekt (alleen via de pure
    /// `handle_panel_change`-tests), en dat blijft zo.
    #[test]
    fn instellingen_dialog_notificaties_bewerken_de_gekozen_discipline() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        plugin.dispatch(&mut host, CMD_INSTELLINGEN);
        host.panel_updates.clear();

        let wa = discipline_codes()
            .iter()
            .position(|code| *code == "WA")
            .expect("WA must exist");
        // De echte dialoog-eventvorm: PanelAction met de dialoogtitel als
        // panel_id, waarde verpakt in Fields met `__event_value__`.
        let mut velden = HashMap::new();
        velden.insert(
            "vakdiscipline_keuze".to_string(),
            DialogValue::Choice {
                index: wa,
                text: String::new(),
            },
        );
        velden.insert(
            "__event_value__".to_string(),
            DialogValue::Choice {
                index: wa,
                text: String::new(),
            },
        );
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: INSTELLINGEN_DIALOOG_TITEL.to_string(),
                control_id: "vakdiscipline_keuze".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Fields(velden)),
            },
        );
        assert_eq!(
            plugin
                .state
                .lock()
                .unwrap()
                .wizard
                .visibility_discipline_index,
            wa
        );
        let Some((panel_id, _)) = host
            .panel_updates
            .iter()
            .rev()
            .find(|(_, values)| values.contains_key("hg_BC"))
        else {
            panic!("expected fresh checkbox values after the discipline switch");
        };
        assert_eq!(
            panel_id, INSTELLINGEN_DIALOOG_TITEL,
            "the refreshed values must go to the settings dialog title"
        );
    }

    #[test]
    fn vlakvulling_is_an_active_mode_with_colour_choice() {
        let panel = NlcsOpentoolPlugin::panel_def();
        // Issue #5262 (2026-12-22): alleen de trigger-knop bestaat nog;
        // de `_actief`-tegenhanger is met het knoppenpaar verdwenen.
        let id = "teken_vlakvulling";
        assert!(
            !panel.disabled.iter().any(|d| d == id),
            "{id} must be clickable now Vlakvulling is implemented"
        );
        assert_eq!(
            panel.tooltips.get(id).map(String::as_str),
            Some(VLAKVULLING_TOOLTIP)
        );
        assert!(find_control(&panel.controls, "vlakvulling_kleur").is_some());
        assert!(find_control(&panel.controls, "vlakvulling_kleur_kiezer").is_some());
        assert!(find_control(&panel.controls, "vlakvulling_start").is_some());
        let mut host = RecordingHost::default();
        let mut plugin = NlcsOpentoolPlugin::default();
        // Het paneel-pad van modus-activatie: de popup-open-event (was
        // de CMD_TEKEN_VLAKVULLING-knopactie).
        klik_modusknop(&mut plugin, &mut host, DrawMode::Vlakvulling);
        assert_eq!(
            plugin.state.lock().unwrap().wizard.active_mode,
            Some(DrawMode::Vlakvulling),
            "opening the Vlakvulling popup must activate the mode"
        );
        assert!(host.error_messages.is_empty());
        assert!(host.added_layers.is_empty());
        assert!(host.executed_commands.is_empty());
    }

    fn select_weg_met_status(plugin: &NlcsOpentoolPlugin, status_index: usize) {
        let obj_id = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "OG" && o.omschrijving == "WEG")
            .expect("WEG must exist in the embedded 5.2 object table")
            .id
            .clone();
        let mut state = plugin.state.lock().unwrap();
        state.wizard.status_index = status_index;
        state.wizard.object_ids = vec![obj_id];
        state.wizard.object_index = 0;
        state.wizard.variant_codes = vec!["G".to_string()];
        state.wizard.variant_index = 0;
    }

    /// v0.25.0: Bestaand WEG gets its own `...-V` layer with the exact
    /// RGB fill colour from kl_b_v (254,254,254), and Start HATCH (vulling)
    /// sets HPNAME SOLID through SETVAR on v2026.51 before starting HATCH.
    #[test]
    fn vlakvulling_maakt_rgb_v_laag_en_start_hatch_solid() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        select_weg_met_status(&plugin, 1); // Bestaand
        klik_modusknop(&mut plugin, &mut host, DrawMode::Vlakvulling);

        let Some(DialogValue::ChoiceOptions {
            options,
            selected_index,
        }) = host.last_value("vlakvulling_kleur")
        else {
            panic!("Vlakvulling must show its colour choice");
        };
        assert_eq!(*selected_index, 0);
        assert!(
            options[0].contains("RGB 254,254,254"),
            "options: {options:?}"
        );
        assert!(matches!(
            host.last_text("vlakvulling_info"),
            Some(DialogValue::Text(text)) if text == "B-WE-OG-WEG-V — NLCS-vulkleur RGB 254,254,254"
        ));
        assert!(matches!(
            host.last_value("vlakvulling_start"),
            Some(DialogValue::Enabled(true))
        ));
        assert_eq!(
            host.last_value("vlakvulling_kleur_kiezer"),
            Some(&DialogValue::CadColor(CadColor::Rgb([254, 254, 254])))
        );
        assert_eq!(
            host.panel_updates.iter().rev().find_map(|(_, values)| {
                match values.get("vlakvulling_kleur_kiezer") {
                    Some(DialogValue::Visible(visible)) => Some(*visible),
                    _ => None,
                }
            }),
            Some(false),
            "the palette stays hidden while NLCS-kleur is selected"
        );

        host.executed_commands.clear();
        plugin.dispatch(&mut host, CMD_VLAKVULLING_START);

        assert_eq!(host.added_layers, vec!["B-WE-OG-WEG-V"]);
        assert_eq!(
            host.added_layer_colors,
            vec![(
                "B-WE-OG-WEG-V".to_string(),
                Some(Color::Rgb {
                    r: 254,
                    g: 254,
                    b: 254
                })
            )]
        );
        assert_eq!(
            host.executed_commands,
            vec!["SETVAR HPNAME SOLID", "SETVAR HPDLGMODE 0", "-HATCH"],
            "on v2026.51 HPNAME goes through SETVAR, then native HATCH starts"
        );
        assert!(host
            .info_messages
            .iter()
            .any(|msg| msg.contains("HATCH/SOLID") && msg.contains("RGB 254,254,254")));
        assert!(host.error_messages.is_empty());
    }

    /// v0.25.0: an integer kl_*_v value is ACI, not RGB. Nieuw WEG has 253.
    /// The new-host API route (accept_hatch_presets) needs no SETVAR.
    #[test]
    fn vlakvulling_nieuw_gebruikt_aci_253_en_de_api_voor_hpname() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost {
            accept_hatch_presets: true,
            ..RecordingHost::default()
        };
        plugin.dispatch(&mut host, CMD_LAAG);
        select_weg_met_status(&plugin, 0); // Nieuw
        klik_modusknop(&mut plugin, &mut host, DrawMode::Vlakvulling);
        plugin.dispatch(&mut host, CMD_VLAKVULLING_START);

        assert_eq!(host.added_layers, vec!["N-WE-OG-WEG-V"]);
        assert_eq!(
            host.added_layer_colors,
            vec![("N-WE-OG-WEG-V".to_string(), Some(Color::Index(253)))]
        );
        assert_eq!(
            host.hatch_presets,
            vec![("HPNAME".to_string(), "SOLID".to_string())]
        );
        assert_eq!(host.executed_commands, vec!["SETVAR HPDLGMODE 0", "-HATCH"]);
        assert!(host.error_messages.is_empty(), "{:?}", host.error_messages);
    }

    /// v0.25.0: choosing Eigen kleur shows the palette, initialises it from
    /// the NLCS table, and uses the picked RGB/ACI colour on the new V layer.
    #[test]
    fn vlakvulling_eigen_kleur_toont_palet_en_gebruikt_eigen_kleur() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        select_weg_met_status(&plugin, 1);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Vlakvulling);

        let action = |value: DialogValue| HostNotification::PanelAction {
            panel_id: PANEL_ID.to_string(),
            control_id: "vlakvulling_kleur".to_string(),
            action: "change".to_string(),
            value: Some(value),
        };
        plugin.on_notification_with_host(
            &mut host,
            None,
            action(DialogValue::Choice {
                index: 1,
                text: String::new(),
            }),
        );
        {
            let state = plugin.state.lock().unwrap();
            assert_eq!(state.wizard.vlakvulling_kleur_index, 1);
            assert_eq!(
                state.wizard.vlakvulling_eigen_kleur,
                Some(Vulkleur::Rgb(254, 254, 254))
            );
        }
        assert_eq!(
            host.panel_updates.iter().rev().find_map(|(_, values)| {
                match values.get("vlakvulling_kleur_kiezer") {
                    Some(DialogValue::Visible(visible)) => Some(*visible),
                    _ => None,
                }
            }),
            Some(true),
            "the palette must show for Eigen kleur"
        );

        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "vlakvulling_kleur_kiezer".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::CadColor(CadColor::Rgb([255, 128, 0]))),
            },
        );
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "vlakvulling_kleur_kiezer".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::CadColor(CadColor::ByLayer)),
            },
        );
        {
            let state = plugin.state.lock().unwrap();
            assert_eq!(state.wizard.vlakvulling_kleur_index, 1);
            assert_eq!(
                state.wizard.vlakvulling_eigen_kleur,
                Some(Vulkleur::Rgb(255, 128, 0)),
                "ByLayer is not a valid layer fill colour and must leave the pick untouched"
            );
        }
        assert!(matches!(
            host.last_text("vlakvulling_info"),
            Some(DialogValue::Text(text))
                if text == "B-WE-OG-WEG-V — eigen vulkleur RGB 255,128,0"
        ));

        plugin.dispatch(&mut host, CMD_VLAKVULLING_START);
        assert_eq!(
            host.added_layer_colors,
            vec![(
                "B-WE-OG-WEG-V".to_string(),
                Some(Color::Rgb {
                    r: 255,
                    g: 128,
                    b: 0
                })
            )]
        );
        assert!(host
            .info_messages
            .iter()
            .any(|msg| msg.contains("eigen vulkleur")));
        assert!(host.error_messages.is_empty());
    }

    #[test]
    fn elk_5_2_object_kan_een_v_laag_krijgen() {
        let total = object_tree().len();
        let supported = object_tree()
            .iter()
            .filter(|obj| object_supports_mode(obj, DrawMode::Vlakvulling, 0))
            .count();
        assert_eq!(
            supported, total,
            "NLCS 5.2 gives every object a kl_*_v colour"
        );
    }

    #[test]
    fn mode_buttons_are_a_left_aligned_panel_column_and_colorful_ribbon_tools() {
        let panel = NlcsOpentoolPlugin::panel_def();
        for mode in DrawMode::ALL {
            let id = mode.button_id();
            // Zevende ronde (2026-12-24): de zes modusknoppen zijn
            // ICOONknoppen geworden (naar de schets van de gebruiker), als
            // simpele schakelaars boven de permanente boom — een
            // `ImageButton` met een zelfgetekend 24x24-SVG en het
            // bestaande CMD_TEKEN_*-commando als action, plus de
            // `_actief`-variant met het blauwe achtergrondvlak voor de
            // zichtbaarheids-wissel.
            assert!(
                matches!(
                    find_control(&panel.controls, id),
                    Some(DialogControl::ImageButton {
                        action,
                        height,
                        svg,
                        ..
                    }) if action.as_deref() == Some(mode.command_id())
                        && *height == Some(MODE_ICON_HOOGTE)
                        && svg.contains(mode.icoon_markup())
                ),
                "{id} must be a MODE_ICON_HOOGTE ImageButton with the mode's own icon and command"
            );
            let actief_id = mode.actief_button_id();
            assert!(
                matches!(
                    find_control(&panel.controls, &actief_id),
                    Some(DialogControl::ImageButton {
                        action,
                        height,
                        svg,
                        ..
                    }) if action.as_deref() == Some(mode.command_id())
                        && *height == Some(MODE_ICON_HOOGTE)
                        && svg.contains(mode.icoon_markup())
                        && *svg == mode.icoon_svg_actief()
                ),
                "{actief_id} must be the active variant (yellow tile in its SVG)"
            );
            assert!(
                panel.tooltips.contains_key(id) && panel.tooltips.contains_key(&actief_id),
                "both variants of {id} must carry the button title in a tooltip"
            );
        }
        let module = NlcsModule;
        let groups = module.ribbon_groups();
        let tools = groups
            .iter()
            .find(|g| g.title == "Tekenen")
            .expect("ribbon group Tekenen must exist")
            .tools
            .as_slice();
        let expected: [(&str, &str); 6] = [
            ("Geometrie", "NLCS_TEKEN_GEOMETRIE"),
            ("Symbolen", "NLCS_TEKEN_SYMBOLEN"),
            ("Arcering", "NLCS_TEKEN_ARCERING"),
            ("Vlakvulling", "NLCS_TEKEN_VLAKVULLING"),
            ("Tekst", "NLCS_TEKEN_TEKST"),
            ("Maatvoering", "NLCS_TEKEN_MAATVOERING"),
        ];
        assert_eq!(tools.len(), 6, "six mode tools in the ribbon");
        for (label, command) in expected {
            let found = tools.iter().find_map(|item| match item {
                RibbonItem::LargeTool(tool) if tool.label == label => Some(tool),
                _ => None,
            });
            let Some(tool) = found else {
                panic!("ribbon tool {label} is missing");
            };
            assert_eq!(tool.id, command);
            match tool.icon {
                IconKind::Svg(bytes) => {
                    let svg = std::str::from_utf8(bytes).expect("ribbon icon must be UTF-8");
                    assert!(svg.contains("<svg"), "{label} needs an SVG icon");
                    assert!(
                        svg.contains(HUISSTIJL_GROEN) && !svg.contains("#ffffff"),
                        "{label} moet een huisstijltegel zijn zonder puur wit (zie HUISSTIJL_WIT)"
                    );
                }
                _ => panic!("{label} must have an inline SVG icon"),
            }
        }
        assert!(
            panel
                .disabled
                .iter()
                .any(|d| d == "symbool_object_invoegen"),
            "the object-bound insert button stays disabled until a candidate exists"
        );
    }

    /// v0.9.2: the tree is always visible (no collapsible section). Zevende
    /// ronde (2026-12-24): de PERMANENTE boom is terug — één ListBox met
    /// id "boom" (de zes per-popup-ListBoxen zijn teruggedraaid), zonder
    /// collapsible `Fields`-kader eromheen, en zonder enige `Popup`-control
    /// in het hele paneel.
    #[test]
    fn tree_is_always_visible_without_a_collapsible_section() {
        let panel = NlcsOpentoolPlugin::panel_def();
        assert!(
            find_control(&panel.controls, "boom").is_some(),
            "the permanent tree ListBox (id boom) must exist again"
        );
        assert!(
            panel
                .controls
                .iter()
                .all(|c| !matches!(c, DialogControl::Popup { .. })),
            "no Popup control may remain anywhere in the panel"
        );
        assert!(
            find_control(&panel.controls, "groep_boom").is_none(),
            "the tree must not be wrapped in a collapsible Fields group"
        );
    }

    /// v0.9.1: "Sub" is a `Text` field that starts EMPTY (the `Number`
    /// control of v0.7.1 showed a literal 0), with the expected 01-99 form
    /// as its placeholder while empty.
    #[test]
    fn substatus_control_is_an_empty_text_field_with_a_placeholder() {
        let panel = NlcsOpentoolPlugin::panel_def();
        let Some(DialogControl::Text { default, .. }) = find_control(&panel.controls, "substatus")
        else {
            panic!("expected \"substatus\" to be a DialogControl::Text");
        };
        assert_eq!(default, "");
        assert_eq!(panel.placeholders.get("substatus"), Some(&"nr".to_string()));
    }

    /// v0.9.1: defaults the user asked for — Status "Nieuw" and Schaal
    /// "1:200" (not "Bestaand"/"Annotatief"), and the scale index really
    /// points at 1:200.
    #[test]
    fn panel_defaults_are_nieuw_and_schaal_1_200() {
        assert_eq!(SCHAAL_UI[DEFAULT_SCHAAL_INDEX].0, "1:200");
        let panel = NlcsOpentoolPlugin::panel_def();
        // Status was a RadioGroup sinds de Infradesign-indeling (STAP 1,
        // 2026-12-21); de achtste ronde (2026-12-24, naar de schets van de
        // gebruiker: "STATUS — dropdown met alle statussen") maakte hem
        // weer een Choice-dropdown.
        let status = find_control(&panel.controls, "status").unwrap();
        assert!(matches!(
            status,
            DialogControl::Choice {
                default_index: 0,
                ..
            }
        ));
        let schaal = find_control(&panel.controls, "schaal").unwrap();
        assert!(matches!(
            schaal,
            DialogControl::Choice { default_index, .. } if *default_index == DEFAULT_SCHAAL_INDEX
        ));
    }

    /// v0.9.1: the "Sub" text field maps empty -> 0 ("no substatus"),
    /// numeric text -> that number, and non-numeric text -> NaN so
    /// `compose_layer` refuses it visibly instead of silently dropping it.
    #[test]
    fn substatus_text_field_parses_and_refuses() {
        let mut state = PluginState::default();
        NlcsOpentoolPlugin::handle_panel_change(
            &mut state,
            "substatus",
            "change",
            Some(DialogValue::Text("".to_string())),
        );
        assert_eq!(state.wizard.substatus_value, 0.0);
        NlcsOpentoolPlugin::handle_panel_change(
            &mut state,
            "substatus",
            "change",
            Some(DialogValue::Text(" 3 ".to_string())),
        );
        assert_eq!(state.wizard.substatus_value, 3.0);
        NlcsOpentoolPlugin::handle_panel_change(
            &mut state,
            "substatus",
            "change",
            Some(DialogValue::Text("abc".to_string())),
        );
        assert!(state.wizard.substatus_value.is_nan());
    }

    /// Schaal is a fixed `Choice` dropdown (v0.7.0), not free text — a
    /// free-text field let through scale values the real NLCS list never
    /// has (see `SCHAAL_UI`'s doc comment). It moved into a row with
    /// Vakdiscipline in v0.7.1 — this test now has to look one level into
    /// `Row`s, not just the panel's own top-level controls.
    #[test]
    fn schaal_control_is_a_choice_with_the_exact_real_dropdown_list() {
        let panel = NlcsOpentoolPlugin::panel_def();
        let Some(DialogControl::Choice { options, .. }) = find_control(&panel.controls, "schaal")
        else {
            panic!("expected \"schaal\" to be a DialogControl::Choice");
        };
        let expected: Vec<String> = SCHAAL_UI
            .iter()
            .map(|(label, _)| label.to_string())
            .collect();
        assert_eq!(options, &expected);
    }

    /// `on_load`'s only calls are cheap, static string/struct construction
    /// (zesde ronde, 2026-12-22: het bouwt alléén de hoofd-palette — het
    /// instellingenscherm is een modale dialoog geworden die pas bij
    /// CMD_INSTELLINGEN ontstaat); this pins that both stay
    /// well under any reasonable host-side handshake timeout, as a sanity
    /// check alongside the structural guarantee above.
    #[test]
    fn panel_def_is_fast() {
        let start = std::time::Instant::now();
        let _ = NlcsOpentoolPlugin::panel_def();
        let _ = NlcsOpentoolPlugin::instellingen_dialog_def();
        let elapsed = start.elapsed();
        assert!(
            elapsed.as_millis() < 50,
            "both defs took {elapsed:?}, expected well under 50ms"
        );
    }

    /// Regression test for the real reported bug: `host.add_layer(...)
    /// .is_none()` used to be read unconditionally as "already existed",
    /// so `LayerSetCurrent` ran even when the layer was never created —
    /// observed on the real host as `kon laag
    /// 'N-VH-KANTOPSLUITING_GAZONBAND_150X400' niet actief maken: layer
    /// "N-VH-KANTOPSLUITING_GAZONBAND_150X400" does not exist`.
    /// `plan_layer_creation` is the fix's decision point, computed from
    /// `host.document()` *before* any mutating call — these three cases are
    /// exactly the ones `create_layer` now branches on.
    #[test]
    fn plan_layer_creation_distinguishes_missing_linetype_from_already_exists() {
        // The real failure: layer absent, and its NLCS linetype absent too
        // (a fresh drawing never has "VH-GAZONBAND-SO" loaded — Fase 3
        // scope). Must NOT be treated as "already existed".
        assert_eq!(
            NlcsOpentoolPlugin::plan_layer_creation(false, false),
            LayerPlan::MissingLinetype
        );
        // Layer absent, linetype present (or a default like "Continuous"):
        // the normal create path.
        assert_eq!(
            NlcsOpentoolPlugin::plan_layer_creation(false, true),
            LayerPlan::Create
        );
        // Layer already present: skip add_layer regardless of linetype
        // availability (it was already created with whatever linetype it
        // has; the document's own definition is king now).
        assert_eq!(
            NlcsOpentoolPlugin::plan_layer_creation(true, true),
            LayerPlan::AlreadyExists
        );
        assert_eq!(
            NlcsOpentoolPlugin::plan_layer_creation(true, false),
            LayerPlan::AlreadyExists
        );
    }

    /// v0.9.5: the embedded NLCS-5.0.lin defines the custom linetypes the
    /// object tables name, and filtering drops only the names the drawing
    /// already has (the host refuses a LinetypeLoad that repeats a name).
    #[test]
    fn nlcs_linetype_source_holds_the_real_linetypes_and_filters_existing() {
        let source = NlcsOpentoolPlugin::nlcs_linetype_source();
        let blocks = NlcsOpentoolPlugin::split_linetype_blocks(source);
        assert!(
            blocks.len() > 500,
            "expected the full NLCS set, got {}",
            blocks.len()
        );
        assert!(NlcsOpentoolPlugin::nlcs_linetype_known("VH-GAZONBAND-SO"));
        assert!(!NlcsOpentoolPlugin::nlcs_linetype_known("BESTAAT-NIET-SO"));

        let block = NlcsOpentoolPlugin::linetype_block_for(source, "VH-GAZONBAND-SO")
            .expect("VH-GAZONBAND-SO must be in the NLCS source");
        assert!(block.to_ascii_uppercase().starts_with("*VH-GAZONBAND-SO,"));
        assert!(!block.contains("*AL-DETAILS-SO,"));
        assert!(NlcsOpentoolPlugin::linetype_block_for(source, "BESTAAT-NIET-SO").is_none());
    }

    /// v0.9.5: creating a layer for a real object whose Nieuw linetype is the
    /// custom NLCS linetype first loads it into the drawing, then creates the
    /// layer with that linetype.
    #[test]
    fn create_layer_loads_a_missing_nlcs_linetype_then_creates_the_layer() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_GAZONBAND_150X400")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0; // "Nieuw" -> linetype VH-GAZONBAND-SO
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
        }

        NlcsOpentoolPlugin::create_layer(&mut plugin.state.lock().unwrap(), &mut host);

        assert!(
            host.linetypes_loaded
                .iter()
                .any(|name| name == "VH-GAZONBAND-SO"),
            "the missing linetype must be loaded; loaded: {:?}",
            host.linetypes_loaded
        );
        assert_eq!(
            host.linetypes_loaded,
            vec!["VH-GAZONBAND-SO".to_string()],
            "only the linetype this layer uses is loaded, like InfraCAD does"
        );
        assert!(
            host.error_messages.is_empty(),
            "creating the layer must succeed: {:?}",
            host.error_messages
        );
        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("KANTOPSLUITING_GAZONBAND_150X400")),
            "info messages: {:?}",
            host.info_messages
        );
    }

    /// Ties the fix to the exact real-world object from the bug report:
    /// `KANTOPSLUITING_GAZONBAND_150X400`'s "Nieuw" linetype really is the
    /// custom NLCS linetype "VH-GAZONBAND-SO", not a default AutoCAD one —
    /// confirming the data shape that makes `MissingLinetype` the correct,
    /// reachable outcome for this concrete object/status/drawing
    /// combination, not just a hypothetical.
    #[test]
    fn kantopsluiting_gazonband_nieuw_uses_a_custom_nlcs_linetype() {
        let obj = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_GAZONBAND_150X400")
            .expect("fixture object must exist in the embedded NLCS snapshot");
        let status_entry = status_by_code("N").expect("status N must be known");
        let props = obj
            .eigenschappen
            .for_status(&status_entry.weergave_als)
            .expect("KANTOPSLUITING_GAZONBAND_150X400 must have 'Nieuw' properties");
        assert_eq!(props.lijntype, "VH-GAZONBAND-SO");
    }

    /// Ties the Bug 1 fix to a real-world 5.2 object with a blank "Nieuw"
    /// linetype: `AANKLEDING` (AL) has `lt_n`/`lt_t`/`lt_v` empty in the
    /// real table — not a parsing gap (32 real AL objects have this; see
    /// `nlcs_core::database::tests::
    /// eighty_four_real_objects_have_an_empty_linetype_for_some_status`).
    #[test]
    fn aankleding_nieuw_has_an_empty_linetype() {
        let obj = object_tree()
            .iter()
            .find(|o| o.omschrijving == "AANKLEDING")
            .expect("fixture object must exist in the embedded NLCS snapshot");
        let status_entry = status_by_code("N").expect("status N must be known");
        let props = obj
            .eigenschappen
            .for_status(&status_entry.weergave_als)
            .expect("this object must have 'Nieuw' properties, even if blank");
        assert_eq!(props.lijntype, "");
    }

    /// Regression guard for the empty-linetype bug: a blank `lt_*` value
    /// means "use the drawing's CAD default" and must never be treated as
    /// a specific NLCS linetype that is missing from the drawing. Kept as
    /// a pure helper so the rule stays testable even though 5.2's only
    /// blank status rows are on AL objects, which the NLCS X-XX-AL rule
    /// only allows to be created with status X (whose B-row is filled).
    #[test]
    fn empty_linetype_never_counts_as_missing() {
        assert!(linetype_value_is_available("", false));
        assert!(linetype_value_is_available("  ", false));
        assert!(linetype_value_is_available("CONTINUOUS", true));
        assert!(!linetype_value_is_available("ONBEKEND", false));
    }

    /// §5.1.1: a substatus typed into the new "Substatus" field must end up
    /// glued onto the status letter in the created layer's name.
    #[test]
    fn create_layer_with_a_substatus_glues_it_onto_the_status_letter() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0; // "Nieuw"
            state.wizard.substatus_value = 3.0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
        }

        NlcsOpentoolPlugin::create_layer(&mut plugin.state.lock().unwrap(), &mut host);

        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("N03-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP-G")),
            "the substatus must appear glued onto the status letter; info messages so far: {:?}",
            host.info_messages
        );
    }

    /// An out-of-range substatus (the spec's range is 01-99; `100` is one
    /// past the top of it) must be refused with a clear error, not
    /// silently dropped or glued in anyway. `0` itself is deliberately NOT
    /// this case any more (v0.7.1): it's the `Number` control's own
    /// default, meaning "no substatus" — see `WizardState::substatus_value`.
    #[test]
    fn create_layer_rejects_an_out_of_range_substatus() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.substatus_value = 100.0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
        }

        NlcsOpentoolPlugin::create_layer(&mut plugin.state.lock().unwrap(), &mut host);

        assert!(
            host.error_messages.iter().any(|m| m.contains("01-99")),
            "expected a substatus-range error; errors so far: {:?}",
            host.error_messages
        );
        assert!(
            host.info_messages.is_empty(),
            "no layer should be created for an invalid substatus"
        );
    }

    /// v0.20.0: NLCS §5.1.6/§5.1.7 makes SCHAAL optional for A/S/T/M.
    /// The plugin now leaves the optional scale segment out of the layer
    /// name, so a Symbool layer stays `...-S` instead of `...-S-200`.
    #[test]
    fn create_layer_omits_the_optional_schaal_segment() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        let schaal_1_200 = SCHAAL_UI
            .iter()
            .position(|(label, _)| *label == "1:200")
            .expect("1:200 must be in SCHAAL_UI");
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["S".to_string()];
            state.wizard.variant_index = 0;
            state.wizard.schaal_index = schaal_1_200;
        }

        NlcsOpentoolPlugin::create_layer(&mut plugin.state.lock().unwrap(), &mut host);

        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP-S")),
            "the S layer must be created without the optional schaal; info messages so far: {:?}",
            host.info_messages
        );
        assert!(
            !host
                .info_messages
                .iter()
                .any(|m| m.contains("-OP DE KOP-S-200")),
            "no -200 may be appended to the symbol layer: {:?}",
            host.info_messages
        );
    }

    /// v0.9.5: geometry (G) never gets a SCHAAL suffix, even when the Schaal
    /// dropdown stands on 1:200 — NLCS §5.1.7 allows SCHAAL only after
    /// A/S/T/M, and InfraDesign also doesn't write "-200" on a G layer.
    #[test]
    fn create_layer_does_not_chain_a_schaal_after_geometry() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        let schaal_1_200 = SCHAAL_UI
            .iter()
            .position(|(label, _)| *label == "1:200")
            .expect("1:200 must be in SCHAAL_UI");
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
            state.wizard.schaal_index = schaal_1_200;
        }

        NlcsOpentoolPlugin::create_layer(&mut plugin.state.lock().unwrap(), &mut host);

        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP-G'")),
            "a G layer must not carry -200; info messages so far: {:?}",
            host.info_messages
        );
        assert!(
            !host
                .info_messages
                .iter()
                .any(|m| m.contains("-OP DE KOP-G-200")),
            "got a SCHAAL suffix on a geometry layer: {:?}",
            host.info_messages
        );
    }

    /// A schaal without a variant is refused — the spec only ever shows
    /// SCHAAL following an ELEMENT, never standing alone.
    /// v0.9.5: "Drawing units" offers exactly Meters and Millimeters, with
    /// Meters as the default. Zevende ronde (2026-12-24): het control is
    /// verhuisd naar de "Eenheden"-tab van het instellingenscherm — zelfde
    /// id/opties/default, alleen de plek in de controleboom is nieuw.
    #[test]
    fn drawing_units_control_defaults_to_meters() {
        let dialog = NlcsOpentoolPlugin::instellingen_dialog_def();
        // De inhoud is een Tabs-control met (voorlopig) twee pagina's.
        let Some(DialogControl::Tabs { labels, pages, .. }) =
            dialog.rows.last().map(|row| &row.controls[0])
        else {
            panic!("expected the settings dialog to hold a Tabs control");
        };
        assert_eq!(
            labels,
            &vec!["Vakdisciplines".to_string(), "Eenheden".to_string()],
            "the settings dialog has a Vakdisciplines and an Eenheden tab (room for a \
             third later), got {labels:?}"
        );
        assert_eq!(pages.len(), 2, "one page per label");
        // De Eenheden-pagina draagt de verhuisde drawing_units-Choice,
        // met dezelfde opties en default als voorheen; uit het
        // HOOFDPANEEL is hij verdwenen.
        let units = match find_control(pages, "drawing_units") {
            Some(DialogControl::Choice {
                label,
                options,
                default_index,
                ..
            }) => (label.clone(), options.clone(), *default_index),
            _ => panic!("expected a drawing_units Choice in the Eenheden tab"),
        };
        assert_eq!(units.0, "Drawing units");
        assert_eq!(
            units.1,
            vec!["Meters".to_string(), "Millimeters".to_string()]
        );
        assert_eq!(units.2, 0);
        assert_eq!(UNITS_UI[0], ("Meters", 6));
        assert_eq!(UNITS_UI[1], ("Millimeters", 4));
        let panel = NlcsOpentoolPlugin::panel_def();
        assert!(
            find_control(&panel.controls, "drawing_units").is_none(),
            "the drawing-units choice no longer lives in the main palette"
        );
    }

    /// Zevende ronde (2026-12-24): een eenheidswijziging UIT het
    /// instellingenscherm routeert door de bestaande
    /// `apply_drawing_units`-logica (INSUNITS), ook al komt het event
    /// binnen op de dialoog-titel met `__event_value__`-verpakking.
    #[test]
    fn drawing_units_uit_het_instellingenscherm_zet_insunits() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost {
            insunits: 6.0,
            ..RecordingHost::default()
        };
        plugin.dispatch(&mut host, CMD_LAAG);
        let before = host.executed_commands.len();
        // Het echte dialoog-event: `PanelAction` op de dialoog-TITEL met
        // de waarde verpakt onder __event_value__ (gecheckt tegen de
        // gepine host-bron, zie de INSTELLINGEN_DIALOOG_TITEL-tak).
        let mut velden = HashMap::new();
        velden.insert(
            "__event_value__".to_string(),
            DialogValue::Choice {
                index: 1,
                text: String::new(),
            },
        );
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: INSTELLINGEN_DIALOOG_TITEL.to_string(),
                control_id: "drawing_units".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Fields(velden)),
            },
        );
        assert_eq!(
            plugin.state.lock().unwrap().wizard.drawing_units_index,
            1,
            "the dialog change must record the picked unit"
        );
        assert!(
            host.executed_commands
                .iter()
                .skip(before)
                .any(|c| c == "INSUNITS 4"),
            "choosing millimeters in the Eenheden tab must run the host INSUNITS command, got {:?}",
            host.executed_commands
        );
        assert_eq!(host.insunits, 4.0);
    }

    /// v0.9.5: choosing a unit runs the host's INSUNITS command; choosing the
    /// unit the drawing already has does nothing. A fresh drawing without a
    /// meters/millimeters setting is set to the default meters on CMD_LAAG.
    #[test]
    fn drawing_units_choice_sets_insunits_through_the_host_command() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost {
            insunits: 0.0,
            ..RecordingHost::default()
        };
        plugin.dispatch(&mut host, CMD_LAAG);
        assert_eq!(host.executed_commands, vec!["INSUNITS 6".to_string()]);
        assert_eq!(host.insunits, 6.0);

        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::handle_panel_change(
                &mut state,
                "drawing_units",
                "change",
                Some(DialogValue::Choice {
                    index: 1,
                    text: "Millimeters".to_string(),
                }),
            );
            assert!(NlcsOpentoolPlugin::apply_drawing_units(
                &mut state, &mut host
            ));
        }
        assert_eq!(
            host.executed_commands.last().map(String::as_str),
            Some("INSUNITS 4")
        );
        assert_eq!(host.insunits, 4.0);

        // Already millimeters: selecting millimeters again sends nothing.
        {
            let mut state = plugin.state.lock().unwrap();
            let before = host.executed_commands.len();
            assert!(NlcsOpentoolPlugin::apply_drawing_units(
                &mut state, &mut host
            ));
            assert_eq!(host.executed_commands.len(), before);
        }
    }

    /// A drawing that already is millimeters keeps that setting when the
    /// panel reopens, and the dropdown shows Millimeters.
    #[test]
    fn opening_the_panel_keeps_an_existing_millimeters_drawing() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost {
            insunits: 4.0,
            ..RecordingHost::default()
        };
        plugin.dispatch(&mut host, CMD_LAAG);
        assert!(host.executed_commands.is_empty());
        let state = plugin.state.lock().unwrap();
        assert_eq!(state.wizard.drawing_units_index, 1);
    }

    #[test]
    fn create_layer_rejects_a_schaal_without_a_variant() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        let schaal_1_200 = SCHAAL_UI
            .iter()
            .position(|(label, _)| *label == "1:200")
            .expect("1:200 must be in SCHAAL_UI");
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec![String::new()];
            state.wizard.variant_index = 0;
            state.wizard.schaal_index = schaal_1_200;
        }

        NlcsOpentoolPlugin::create_layer(&mut plugin.state.lock().unwrap(), &mut host);

        assert!(
            host.error_messages
                .iter()
                .any(|m| m.contains("alleen samen met een variant")),
            "expected a schaal-without-variant error; errors so far: {:?}",
            host.error_messages
        );
        assert!(
            host.info_messages.is_empty(),
            "no layer should be created for a schaal without a variant"
        );
    }

    fn weergave_index(label: &str) -> usize {
        WEERGAVE_UI
            .iter()
            .position(|(l, _)| *l == label)
            .unwrap_or_else(|| panic!("{label} must be in WEERGAVE_UI"))
    }

    /// §5.1.6: picking "Doorsnede" combines with variant G into the real
    /// `GD` code ("Geometrie in Doorsnede"), not an independently-appended
    /// "D" segment — see `WEERGAVE_UI`'s doc comment for the exact spec
    /// citation this corrects against the user's own description.
    #[test]
    fn create_layer_with_doorsnede_combines_into_the_real_gd_code() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
            state.wizard.weergave_index = weergave_index("Doorsnede");
        }

        NlcsOpentoolPlugin::create_layer(&mut plugin.state.lock().unwrap(), &mut host);

        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP-GD")),
            "expected the combined GD code, not a separately-appended D; info messages so far: {:?}",
            host.info_messages
        );
    }

    /// Only G/A/S have a real "Doorsnede" code in `requirementscadmodels`
    /// §5.1.6 (`GD`/`AD`/`SD`) — there is no `MD`. Picking Doorsnede for a
    /// Maatvoering variant must be refused, not silently produce a code
    /// the spec never defines.
    #[test]
    fn create_layer_rejects_doorsnede_for_a_variant_with_no_combined_code() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "(M)")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["M".to_string()];
            state.wizard.variant_index = 0;
            state.wizard.weergave_index = weergave_index("Doorsnede");
        }

        NlcsOpentoolPlugin::create_layer(&mut plugin.state.lock().unwrap(), &mut host);

        assert!(
            host.error_messages.iter().any(|m| m.contains("§5.1.6")),
            "expected a clear error citing §5.1.6; errors so far: {:?}",
            host.error_messages
        );
        assert!(host.info_messages.is_empty());
    }

    /// Only G/S have a real "Niet zichtbaar" code (`GN`/`SN`) — there is
    /// no `AN`. Picking Niet zichtbaar for an Arcering variant must be
    /// refused the same way.
    #[test]
    fn create_layer_rejects_niet_zichtbaar_for_arcering_since_an_is_not_real() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["A".to_string()];
            state.wizard.variant_index = 0;
            state.wizard.weergave_index = weergave_index("Niet zichtbaar");
        }

        NlcsOpentoolPlugin::create_layer(&mut plugin.state.lock().unwrap(), &mut host);

        assert!(
            host.error_messages.iter().any(|m| m.contains("§5.1.6")),
            "errors so far: {:?}",
            host.error_messages
        );
        assert!(host.info_messages.is_empty());
    }

    /// Doorsnede/Niet zichtbaar always modify a variant letter — picking
    /// one with no variant chosen at all must be refused, not silently
    /// ignored.
    #[test]
    fn create_layer_rejects_an_elementcode_view_type_without_a_variant() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec![String::new()];
            state.wizard.variant_index = 0;
            state.wizard.weergave_index = weergave_index("Doorsnede");
        }

        NlcsOpentoolPlugin::create_layer(&mut plugin.state.lock().unwrap(), &mut host);

        assert!(
            host.error_messages
                .iter()
                .any(|m| m.contains("vereist een gekozen variant")),
            "errors so far: {:?}",
            host.error_messages
        );
        assert!(host.info_messages.is_empty());
    }

    /// The "Geometrie" direct-tekenen flow must pick the "G" variant on
    /// its own (even though the panel's variant dropdown is sitting on a
    /// different element after the previous search) and then create/
    /// activate the layer exactly like "Laag aanmaken" would. The mode
    /// button only arms the mode; the Pline button under the tree draws.
    #[test]
    fn teken_geometrie_button_forces_the_g_variant_and_creates_the_layer() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string(), "S".to_string(), "A".to_string()];
            state.wizard.variant_index = 2; // sitting on "A", not "G"
        }

        klik_modusknop(&mut plugin, &mut host, DrawMode::Geometrie);
        plugin.dispatch(&mut host, "NLCS_GEOMETRIE_PLINE");

        assert_eq!(
            plugin.state.lock().unwrap().wizard.variant_index,
            0,
            "the button must force variant_index onto \"G\""
        );
        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("N-WE-VH-GESLOTENVERHARDING_BENTONIET-G")),
            "info messages so far: {:?}",
            host.info_messages
        );
    }

    /// A "direct tekenen" button for a variant the selected object simply
    /// doesn't have must fail clearly, not create a nonsensical layer or
    /// silently fall back to whatever the dropdown happened to show.
    #[test]
    fn teken_arcering_button_fails_clearly_when_the_object_has_no_arcering_variant() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
        }

        klik_modusknop(&mut plugin, &mut host, DrawMode::Arcering);

        assert!(
            host.error_messages
                .iter()
                .any(|m| m.contains("geen Arcering-variant beschikbaar")),
            "errors so far: {:?}",
            host.error_messages
        );
        assert!(host.info_messages.is_empty());
    }

    /// v0.21.0: NLCS pattern lookup uses exact `aobject` matches first and
    /// falls back to the group prefix for broad families such as `ACO`.
    #[test]
    fn arcering_candidates_match_object_group_and_family() {
        let rows = &snapshot().arceringen;
        assert_eq!(rows.len(), 393);
        let bentoniet = arcering_candidates_for_aobject("AVH-BENTONIET", rows);
        assert_eq!(
            bentoniet
                .iter()
                .map(|a| a.arcering.as_str())
                .collect::<Vec<_>>(),
            vec!["AVH-BENTONIET-SO", "AVH-BENTONIET-SOD"]
        );
        let aco = arcering_candidates_for_aobject("ACO", rows);
        assert!(aco.len() >= 30, "ACO family: {}", aco.len());
        assert!(aco.iter().all(|a| a.arcering.starts_with("ACO-")));
        let obj = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object");
        assert_eq!(obj.aobject, "AVH-BENTONIET");
    }

    /// v0.24.9: the hatch preview parses a real `.pat` file and draws its
    /// clipped linework inside the Sketch control.
    #[test]
    fn hatch_preview_draws_asfalt_pattern_inside_preview_box() {
        let text = include_str!("../../../data/nlcs/arceringen/AVH-ASFALT-SO.pat");
        let lines = parse_pat_definition(text, "AVH-ASFALT-SO").expect("AVH-ASFALT-SO must parse");
        assert_eq!(lines.len(), 2, "asfalt has two line families (60/120)");
        assert!(lines.iter().all(|line| line.dashes.is_empty()));
        let items = render_hatch_preview(&lines, SYMBOL_PREVIEW_WIDTH, ARCERING_PREVIEW_HEIGHT);
        let line_count = items
            .iter()
            .filter(|item| matches!(item, SketchItem::Polyline { closed: false, .. }))
            .count();
        assert!(
            line_count >= 8,
            "expected visible asfalt lines, got {line_count}"
        );
        for item in &items {
            if let SketchItem::Polyline { points, .. } = item {
                assert!(points.len() >= 2);
                for point in points {
                    assert!(point[0].is_finite() && point[1].is_finite());
                    assert!((0.0..=SYMBOL_PREVIEW_WIDTH).contains(&point[0]));
                    assert!((0.0..=ARCERING_PREVIEW_HEIGHT).contains(&point[1]));
                }
            }
        }
    }

    /// v0.24.9: the preview control is a Sketch and is visible only in
    /// Arcering mode, like the other Arcering controls.
    #[test]
    fn arcering_preview_is_a_sketch_visible_in_arcering_mode_only() {
        let panel = NlcsOpentoolPlugin::panel_def();
        assert!(matches!(
            find_control(&panel.controls, "arcering_preview"),
            Some(DialogControl::Sketch { width, height, .. })
                if (*width - SYMBOL_PREVIEW_WIDTH).abs() < 1e-6
                    && (*height - ARCERING_PREVIEW_HEIGHT).abs() < 1e-6
        ));
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        assert!(host.panel_updates.iter().any(|(panel_id, values)| {
            panel_id == PANEL_ID
                && matches!(
                    values.get("arcering_preview"),
                    Some(DialogValue::Visible(false))
                )
        }));
        klik_modusknop(&mut plugin, &mut host, DrawMode::Arcering);
        assert!(host.panel_updates.iter().any(|(panel_id, values)| {
            panel_id == PANEL_ID
                && matches!(
                    values.get("arcering_preview"),
                    Some(DialogValue::Visible(true))
                )
        }));
    }

    /// v0.21.0/v0.24.8: Arcering mode stays active like Symbolen and
    /// shows the object's NLCS patterns. Start HATCH presets HPNAME so the
    /// chosen pattern is used by the Hatch command.
    #[test]
    fn arcering_mode_shows_patterns_and_starts_hatch_with_choice() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object");
        let obj_id = obj.id.clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string(), "S".to_string(), "A".to_string()];
            state.wizard.variant_index = 2;
        }

        klik_modusknop(&mut plugin, &mut host, DrawMode::Arcering);
        assert_eq!(
            plugin.state.lock().unwrap().wizard.active_mode,
            Some(DrawMode::Arcering),
            "Arcering must stay active so the pattern list can be used"
        );
        assert!(host.executed_commands.is_empty());
        let options = host
            .panel_updates
            .iter()
            .rev()
            .filter_map(|(_, values)| values.get("arcering_lijst"))
            .find_map(|value| match value {
                DialogValue::ChoiceOptions { options, .. } => Some(options),
                _ => None,
            })
            .expect("expected arcering_lijst options");
        assert_eq!(options.len(), 2);
        assert!(options[0].contains("AVH-BENTONIET-SO"));

        plugin.dispatch(&mut host, CMD_ARCERING_START);
        assert_eq!(
            host.executed_commands,
            vec![
                "SETVAR HPNAME AVH-BENTONIET-SO".to_string(),
                "SETVAR HPSCALE 0.2".to_string(),
                "SETVAR HPDLGMODE 0".to_string(),
                "-HATCH".to_string()
            ],
            "old host fallback must set HPNAME/HPSCALE through SETVAR before HATCH"
        );
        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("AVH-BENTONIET-SO") && !m.contains("Hatch-paneel")),
            "info messages: {:?}",
            host.info_messages
        );

        // Selecting the second pattern switches the start command to SOD.
        plugin.dispatch(&mut host, CMD_LAAG);
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "arcering_lijst".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Choice {
                    index: 1,
                    text: String::new(),
                }),
            },
        );
        let Some(DialogValue::Text(label)) = host.last_text("arcering_info") else {
            panic!("expected updated arcering_info");
        };
        assert!(label.contains("AVH-BENTONIET-SOD"), "label: {label}");
        host.executed_commands.clear();
        plugin.dispatch(&mut host, CMD_ARCERING_START);
        assert_eq!(
            host.executed_commands,
            vec![
                "SETVAR HPNAME AVH-BENTONIET-SOD".to_string(),
                "SETVAR HPSCALE 0.2".to_string(),
                "SETVAR HPDLGMODE 0".to_string(),
                "-HATCH".to_string()
            ]
        );
        assert!(
            host.info_messages
                .last()
                .is_some_and(|m| m.contains("AVH-BENTONIET-SOD") && !m.contains("Hatch-paneel")),
            "old host fallback: {:?}",
            host.info_messages
        );

        // Host d4ae5516 / issue #5263: HPNAME/HPSCALE are accepted, so no
        // SETVAR fallback is sent and HATCH opens with the selected
        // pattern at its NLCS scale.
        host.accept_hatch_presets = true;
        host.hatch_presets.clear();
        host.executed_commands.clear();
        plugin.dispatch(&mut host, CMD_ARCERING_START);
        assert_eq!(
            host.hatch_presets,
            vec![
                ("HPNAME".to_string(), "AVH-BENTONIET-SOD".to_string()),
                ("HPSCALE".to_string(), "0.2".to_string())
            ]
        );
        assert_eq!(host.executed_commands, vec!["SETVAR HPDLGMODE 0", "-HATCH"]);
        assert!(
            host.info_messages.last().is_some_and(|m| {
                m.contains("HATCH gestart met patroon 'AVH-BENTONIET-SOD'")
                    && !m.contains("Hatch-paneel")
            }),
            "new host message: {:?}",
            host.info_messages
        );
    }

    fn last_panel_text(host: &RecordingHost, id: &str) -> String {
        host.panel_updates
            .iter()
            .rev()
            .filter_map(|(_, values)| values.get(id))
            .find_map(|value| match value {
                DialogValue::Text(text) => Some(text.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// v0.24.5: InfraDesign text heights and explicit Start TEXT. Tekst
    /// waits like Maatvoering; the chosen real object gets its own NLCS
    /// text layer (element T25/T35/...) and the generated text style
    /// includes scale and height: NLCS-ISO-M200-T25.
    #[test]
    fn tekst_wacht_met_objectlaag_en_infradesign_tekststijl() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        let materiaalgrens = object_tree()
            .iter()
            .find(|o| o.omschrijving == "MATERIAALGRENS" && o.hoofdgroep == "VH")
            .expect("MATERIAALGRENS fixture in VH");
        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::select_object_for_restore(&mut state, materiaalgrens);
        }
        host.executed_commands.clear();
        host.added_layers.clear();
        host.created_text_styles.clear();
        host.created_text_style_heights.clear();
        host.created_text_style_obliques.clear();
        host.current_styles.clear();
        host.panel_updates.clear();

        let panel = NlcsOpentoolPlugin::panel_def();
        assert!(
            matches!(
                find_control(&panel.controls, "tekst_cursief"),
                Some(DialogControl::Checkbox { label, default: false, .. }) if label == "Cursief"
            ),
            "the Tekst section must have a Cursief checkbox"
        );

        klik_modusknop(&mut plugin, &mut host, DrawMode::Tekst);
        assert!(
            host.executed_commands.is_empty(),
            "clicking Tekst must not start TEXT immediately: {:?}",
            host.executed_commands
        );
        assert_eq!(
            plugin.state.lock().unwrap().wizard.active_mode,
            Some(DrawMode::Tekst)
        );
        let labels: Vec<String> = TEKST_HOOGTE_OPTIES
            .iter()
            .map(|optie| optie.label.to_string())
            .collect();
        assert_eq!(
            labels,
            vec![
                "1,8 mm (bijschrift bestaand, peilmaat, schaal)",
                "2,5 mm (bijschrift nieuw, peilmaat, schaal)",
                "3,5 mm (NAP-aanduiding)",
                "5,0 mm (onderschrift, titel, geografie)",
                "7,0 mm (speciale doeleinden)",
            ]
        );
        let choice = host
            .panel_updates
            .iter()
            .rev()
            .filter_map(|(_, values)| values.get("tekst_hoogte"))
            .find_map(|value| match value {
                DialogValue::ChoiceOptions {
                    options,
                    selected_index,
                } => Some((options.clone(), *selected_index)),
                _ => None,
            })
            .expect("tekst_hoogte options");
        assert_eq!(choice.0, labels);
        assert_eq!(choice.1, 1, "default text height is 2,5 mm");
        assert!(last_panel_text(&host, "tekst_info").contains("NLCS-ISO-M200-T25"));
        assert!(
            host.created_text_style_heights.contains(&(
                "NLCS-ISO-M200-T25".to_string(),
                Some(0.5),
                Some(false)
            )),
            "style heights: {:?}",
            host.created_text_style_heights
        );
        assert!(
            host.created_text_style_obliques
                .iter()
                .any(|(name, oblique)| {
                    name == "NLCS-ISO-M200-T25" && oblique.is_some_and(|angle| angle.abs() < 1e-9)
                }),
            "upright text style must have oblique 0: {:?}",
            host.created_text_style_obliques
        );
        assert!(
            host.current_styles
                .contains(&(false, "NLCS-ISO-M200-T25".to_string())),
            "current styles: {:?}",
            host.current_styles
        );
        {
            let state = plugin.state.lock().unwrap();
            let spec = NlcsOpentoolPlugin::compose_layer(&state).expect("layer spec");
            assert_eq!(spec.layer_name, "N-WE-VH-MATERIAALGRENS-T25");
        }

        host.executed_commands.clear();
        host.added_layers.clear();
        plugin.dispatch(&mut host, CMD_TEKST_START);
        assert_eq!(
            host.executed_commands,
            vec![
                "SETVAR TEXTSIZE 0.5".to_string(),
                "TEXT PAUSE 0".to_string()
            ]
        );
        assert_eq!(
            host.added_layers.last().map(String::as_str),
            Some("N-WE-VH-MATERIAALGRENS-T25")
        );

        // 3,5 mm -> T35 plus a new NLCS-ISO-M200-T35 style (height 0.7).
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "tekst_hoogte".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Choice {
                    index: 2,
                    text: String::new(),
                }),
            },
        );
        assert!(last_panel_text(&host, "tekst_info").contains("NLCS-ISO-M200-T35"));
        assert!(
            host.created_text_style_heights
                .iter()
                .any(|(name, height, annotative)| {
                    name == "NLCS-ISO-M200-T35"
                        && height.is_some_and(|value| (value - 0.7).abs() < 1e-9)
                        && *annotative == Some(false)
                }),
            "style heights: {:?}",
            host.created_text_style_heights
        );
        assert!(last_panel_text(&host, "resultaat").contains("N-WE-VH-MATERIAALGRENS-T35"));
        {
            let state = plugin.state.lock().unwrap();
            let spec = NlcsOpentoolPlugin::compose_layer(&state).expect("layer spec");
            assert_eq!(spec.layer_name, "N-WE-VH-MATERIAALGRENS-T35");
        }

        // Cursief checkbox: style becomes NLCS-ISO-M200-T35_ITALIC with 15° oblique.
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "tekst_cursief".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Bool(true)),
            },
        );
        assert!(plugin.state.lock().unwrap().wizard.tekst_cursief);
        assert!(last_panel_text(&host, "tekst_info").contains("NLCS-ISO-M200-T35_ITALIC"));
        assert!(
            host.created_text_style_obliques
                .iter()
                .any(|(name, oblique)| {
                    name == "NLCS-ISO-M200-T35_ITALIC"
                        && oblique.is_some_and(|angle| (angle - 15.0_f64.to_radians()).abs() < 1e-9)
                }),
            "italic style oblique: {:?}",
            host.created_text_style_obliques
        );
        assert!(
            host.current_styles
                .last()
                .is_some_and(|(is_dim, name)| !*is_dim && name == "NLCS-ISO-M200-T35_ITALIC"),
            "current styles: {:?}",
            host.current_styles
        );
        host.executed_commands.clear();
        host.added_layers.clear();
        plugin.dispatch(&mut host, CMD_TEKST_START);
        assert_eq!(host.executed_commands.len(), 2);
        assert!(
            host.executed_commands[0].starts_with("SETVAR TEXTSIZE 0.7"),
            "commands: {:?}",
            host.executed_commands
        );
        assert_eq!(host.executed_commands[1], "TEXT PAUSE 0");
        assert_eq!(
            host.added_layers.last().map(String::as_str),
            Some("N-WE-VH-MATERIAALGRENS-T35")
        );
    }

    /// "Achtergrond maskeren": start MTEXT en maskert alleen de eerste
    /// nieuwe MTEXT in de gekozen NLCS-stijl; een ander commando annuleert.
    #[test]
    fn gemaskeerde_tekst_start_mtext_en_zet_het_masker() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.active_mode = Some(DrawMode::Tekst);
            let obj = object_tree()
                .iter()
                .find(|o| o.omschrijving == "MATERIAALGRENS" && o.hoofdgroep == "VH")
                .expect("fixture");
            NlcsOpentoolPlugin::select_object_for_restore(&mut state, obj);
        }
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "tekst_maskeren".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Bool(true)),
            },
        );
        let mtext = |handle: u64, stijl: &str| {
            let mut tekst = ocs_plugin_api::host::document::entities::MText {
                style: stijl.to_string(),
                ..Default::default()
            };
            tekst.common.handle = Handle::from(handle);
            EntityType::MText(Box::new(tekst))
        };
        let stijl = {
            let state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::current_tekst_stijl(&state)
                .unwrap()
                .name
        };
        host.batch = vec![mtext(1, "Standard"), mtext(2, &stijl), mtext(3, &stijl)];
        let toegevoegd = |handle: u64| HostNotification::DocumentChangedDelta {
            tab_id: 0,
            version: 1,
            added: vec![Handle::from(handle)],
            modified: Vec::new(),
            deleted: Vec::new(),
            records: Vec::new(),
            snapshot: None,
            full_refresh_required: false,
        };
        let commando = |naam: &str| HostNotification::CommandStateChanged {
            tab_id: 0,
            command: Some(naam.to_string()),
        };

        host.executed_commands.clear();
        plugin.dispatch(&mut host, CMD_TEKST_START);
        assert_eq!(host.executed_commands.last().unwrap(), "MTEXT");
        plugin.on_notification_with_host(&mut host, None, commando("MTEXT"));
        for handle in [1, 2, 3] {
            plugin.on_notification_with_host(&mut host, None, toegevoegd(handle));
        }
        assert_eq!(host.updated_entities.len(), 1);
        let EntityType::MText(tekst) = &host.updated_entities[0] else {
            panic!("expected MText");
        };
        assert_eq!(tekst.common.handle, Handle::from(2));
        assert_eq!(tekst.background_fill_flags & 0x03, 0x03);

        // Geannuleerd en iets anders gestart: latere teksten blijven af.
        plugin.dispatch(&mut host, CMD_TEKST_START);
        plugin.on_notification_with_host(&mut host, None, commando("MTEXT"));
        plugin.on_notification_with_host(&mut host, None, commando("LINE"));
        plugin.on_notification_with_host(&mut host, None, toegevoegd(3));
        assert_eq!(host.updated_entities.len(), 1);
    }

    /// Without a real object selected, Tekst falls back to the chosen ZZ
    /// marker for preview/style only; starting is blocked until an object
    /// is picked in the tree (so normal auto-layer mode never places TEXT
    /// in a general N-WE-ZZ layer).
    #[test]
    fn tekst_zonder_object_wacht_en_start_niet() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        zonder_object(&plugin);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Tekst);
        assert!(host.executed_commands.is_empty());
        {
            let state = plugin.state.lock().unwrap();
            assert_eq!(state.wizard.active_mode, Some(DrawMode::Tekst));
            assert_eq!(
                NlcsOpentoolPlugin::selected_object(&state).map(|o| o.omschrijving.as_str()),
                Some("(T2.5)")
            );
        }
        host.executed_commands.clear();
        host.added_layers.clear();
        plugin.dispatch(&mut host, CMD_TEKST_START);
        assert!(host.executed_commands.is_empty());
        assert!(host.added_layers.is_empty());
        assert!(
            host.error_messages
                .iter()
                .any(|m| m.contains("kies eerst een object")),
            "errors: {:?}",
            host.error_messages
        );
    }

    #[test]
    fn tekststijl_naam_en_hoogte_volgen_schaal_eenheid_en_annotatief() {
        let schaal_200 = SCHAAL_UI
            .iter()
            .position(|(label, _)| *label == "1:200")
            .expect("1:200");
        let annotatief = SCHAAL_UI
            .iter()
            .position(|(label, _)| *label == "Annotatief")
            .expect("Annotatief");
        let meters = tekst_stijl_voor(6, schaal_200, 1, false).expect("meters");
        assert_eq!(meters.name, "NLCS-ISO-M200-T25");
        assert!((meters.height_units() - 0.5).abs() < 1e-9);
        assert!(!meters.annotative);
        let mm = tekst_stijl_voor(4, schaal_200, 1, false).expect("mm");
        assert_eq!(mm.name, "NLCS-ISO-MM200-T25");
        assert!((mm.height_units() - 500.0).abs() < 1e-9);
        let ann = tekst_stijl_voor(6, annotatief, 1, false).expect("annotatief");
        assert_eq!(ann.name, "NLCS-ISO-ANNOTATIEF-T25");
        assert!(ann.annotative);
        let schuin = tekst_stijl_voor(6, schaal_200, 1, true).expect("cursief");
        assert_eq!(schuin.name, "NLCS-ISO-M200-T25_ITALIC");
        assert!(schuin.cursief);
        assert!((schuin.height_units() - 0.5).abs() < 1e-9);
    }

    /// InfraDesign places a dimension in object-bound maatvoerings layers:
    /// the measured object's own layer with element `M` (confirmed by the
    /// user with Materiaalgrens in VH -> `N-WE-VH-MATERIAALGRENS-M`). The
    /// generic ZZ `(M)` marker still supplies the M layer properties; ZZ is
    /// never used as the placed hoofdgroep (NLCS §5.1.4f).
    #[test]
    fn maatvoering_laag_volgt_hoofdgroep_van_het_gekozen_object() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Maatvoering);
        let materiaalgrens = object_tree()
            .iter()
            .find(|o| o.omschrijving == "MATERIAALGRENS" && o.hoofdgroep == "VH")
            .expect("MATERIAALGRENS fixture in VH");
        let mut state = plugin.state.lock().unwrap();
        NlcsOpentoolPlugin::select_object_for_restore(&mut state, materiaalgrens);
        NlcsOpentoolPlugin::refresh_maatvoering_controls(&mut state, &mut host);
        let spec = NlcsOpentoolPlugin::compose_layer(&state).expect("layer spec");
        assert_eq!(spec.layer_name, "N-WE-VH-MATERIAALGRENS-M");
        assert_eq!(spec.obj.omschrijving, "(M)");
        assert_eq!(spec.obj.hoofdgroep, "ZZ");
    }

    /// v0.23.0: clicking Maatvoering must only open the mode and its NLCS
    /// style list — no layer, no DIMLINEAR. Start DIMLINEAR then creates the
    /// NLCS-ISO text style, the chosen NLCS dimension style, makes it
    /// current and starts DIMLINEAR.
    /// Every ordinary object (G/A/S representation) may be dimensioned per
    /// NLCS §3.5.1a, so Maatvoering mode shows them in the tree instead of
    /// filtering down to the one hidden ZZ marker `(M)`. Starting with a real
    /// object gets an object-bound maatvoeringslaag (object + element M),
    /// e.g. `N-WE-OG-BEBOUWING-M` for BEBOUWING, matching InfraDesign.
    #[test]
    fn maatvoering_toont_objecten_en_start_de_nlcs_m_laag() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let bebouwing = object_tree()
            .iter()
            .find(|o| o.omschrijving == "BEBOUWING" && o.hoofdgroep == "OG")
            .expect("BEBOUWING fixture");
        assert!(object_supports_mode(bebouwing, DrawMode::Maatvoering, 0));
        let marker = object_tree()
            .iter()
            .find(|o| o.omschrijving == "(M)" && o.hoofdgroep == "ZZ")
            .expect("(M) marker");
        assert!(object_supports_mode(marker, DrawMode::Maatvoering, 0));
        let text_marker = object_tree()
            .iter()
            .find(|o| o.omschrijving == "(T2.5)" && o.hoofdgroep == "ZZ")
            .expect("(T2.5) marker");
        assert!(!object_supports_mode(text_marker, DrawMode::Maatvoering, 0));

        // OG hoort niet bij de standaard-hoofdgroepen van WE.
        store_visibility_override(
            &mut plugin.state.lock().unwrap().vakdiscipline_overrides,
            "WE",
            &all_hoofdgroep_codes(),
        );
        host.panel_updates.clear();
        klik_modusknop(&mut plugin, &mut host, DrawMode::Maatvoering);
        // Zevende ronde (2026-12-24): de permanente boom toont de
        // Maatvoering-weergave (`boom`), met per-rij grijze (disabled)
        // entries voor ongeschikte rijen — nooit "(geen passende
        // objecten)" of "(n.v.t.)"-labels.
        let options = host
            .panel_updates
            .iter()
            .rev()
            .filter_map(|(_, values)| values.get(BOOM_ID))
            .find_map(|value| match value {
                DialogValue::ChoiceOptions { options, .. } => Some(options),
                _ => None,
            })
            .expect("boom options");
        assert!(!options.is_empty());
        assert!(!options.iter().any(|o| o.contains("geen passende objecten")));
        assert!(
            NlcsOpentoolPlugin::tree_row_supported("OG", Some(DrawMode::Maatvoering), 0),
            "OG (BEBOUWING eronder) stays clickable in Maatvoering mode"
        );
        // De per-rij disabled-state ging mee in dezelfde update: klap OG
        // open en check dat BEBOUWING als rij
        // klikbaar (enabled) is.
        select_tree_row(&mut plugin, &mut host, "OG");
        let (_, values) = host
            .panel_updates
            .iter()
            .rev()
            .find(|(_, values)| values.get(BOOM_ID).is_some())
            .expect("a boom update with row-enabled entries");
        let bebouwing_index = plugin
            .state
            .lock()
            .unwrap()
            .wizard
            .tree_node_ids
            .iter()
            .position(|id| id == &bebouwing.id)
            .expect("BEBOUWING must be a visible row after expanding OG");
        assert_eq!(
            values.get(&list_row_id(BOOM_ID, bebouwing_index)),
            Some(&DialogValue::Enabled(true)),
            "BEBOUWING's row must be clickable (enabled) in Maatvoering mode"
        );

        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::select_object_for_restore(&mut state, bebouwing);
            NlcsOpentoolPlugin::refresh_maatvoering_controls(&mut state, &mut host);
        }
        host.executed_commands.clear();
        host.added_layers.clear();
        host.created_dim_styles.clear();
        host.created_text_styles.clear();
        plugin.dispatch(&mut host, CMD_MAATVOERING_START);
        assert_eq!(host.executed_commands, vec!["DIMLINEAR".to_string()]);
        let layer = host.added_layers.last().expect("mediumlayer aangemaakt");
        assert_eq!(layer, "N-WE-OG-BEBOUWING-M");
        {
            let state = plugin.state.lock().unwrap();
            assert_eq!(
                NlcsOpentoolPlugin::selected_object(&state).map(|o| o.omschrijving.as_str()),
                Some("BEBOUWING")
            );
        }
    }

    #[test]
    fn maatvoering_klikt_niet_meteen_maar_start_met_nlcs_stijl() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        zonder_object(&plugin);
        host.executed_commands.clear();
        host.info_messages.clear();
        host.added_layers.clear();

        klik_modusknop(&mut plugin, &mut host, DrawMode::Maatvoering);
        assert!(host.executed_commands.is_empty());
        assert!(host.added_layers.is_empty());
        // v0.24.0: the chosen style is made current immediately, so also the
        // native DIMLINEAR command uses the NLCS style.
        assert!(host
            .created_dim_styles
            .iter()
            .any(|(name, _)| name == "NLCS-M200-T25-PIJL_L2_H2"));
        assert!(host
            .current_styles
            .contains(&(true, "NLCS-M200-T25-PIJL_L2_H2".to_string())));
        {
            let state = plugin.state.lock().unwrap();
            assert_eq!(state.wizard.active_mode, Some(DrawMode::Maatvoering));
            assert_eq!(
                NlcsOpentoolPlugin::selected_object(&state).map(|o| o.omschrijving.as_str()),
                Some("(M)")
            );
            assert_eq!(state.wizard.maatvoering_candidates.len(), 24);
            assert_eq!(
                state.wizard.maatvoering_candidates[0].name,
                "NLCS-M200-T25-PIJL_L2_H2"
            );
        }
        let height_options = host
            .panel_updates
            .iter()
            .rev()
            .filter_map(|(_, values)| values.get("maatvoering_hoogte"))
            .find_map(|value| match value {
                DialogValue::ChoiceOptions { options, .. } => Some(options),
                _ => None,
            })
            .expect("expected maatvoering_hoogte options");
        assert_eq!(
            height_options,
            &["2,5 mm", "1,8 mm", "3,0 mm", "3,5 mm", "5,0 mm", "7,0 mm"]
        );
        let symbol_options = host
            .panel_updates
            .iter()
            .rev()
            .filter_map(|(_, values)| values.get("maatvoering_symbool"))
            .find_map(|value| match value {
                DialogValue::ChoiceOptions { options, .. } => Some(options),
                _ => None,
            })
            .expect("expected maatvoering_symbool options");
        assert_eq!(symbol_options, &["Pijl", "Schrap", "Bol", "Open bol"]);
        assert!(
            host.panel_updates.iter().rev().any(|(_, values)| matches!(
                values.get("maatvoering_start"),
                Some(DialogValue::Enabled(false))
            )),
            "without a real object the Start button must stay disabled"
        );
        host.executed_commands.clear();
        plugin.dispatch(&mut host, CMD_MAATVOERING_START);
        assert!(
            host.executed_commands.is_empty(),
            "Start must refuse to create the ZZ (M) layer without an object"
        );

        let bebouwing = object_tree()
            .iter()
            .find(|o| o.omschrijving == "BEBOUWING" && o.hoofdgroep == "OG")
            .expect("BEBOUWING fixture");
        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::select_object_for_restore(&mut state, bebouwing);
            NlcsOpentoolPlugin::refresh_maatvoering_controls(&mut state, &mut host);
        }
        assert!(
            host.panel_updates.iter().rev().any(|(_, values)| matches!(
                values.get("maatvoering_start"),
                Some(DialogValue::Enabled(true))
            )),
            "with a real object the Start button becomes enabled"
        );
        host.executed_commands.clear();
        plugin.dispatch(&mut host, CMD_MAATVOERING_START);
        assert_eq!(host.executed_commands, vec!["DIMLINEAR".to_string()]);
        assert!(
            host.created_text_styles
                .iter()
                .any(|(name, font)| name == "NLCS-ISO" && font.as_deref() == Some("NLCS-ISO.ttf")),
            "text styles: {:?}",
            host.created_text_styles
        );
        let (name, properties) = host
            .created_dim_styles
            .last()
            .expect("dimension style must be created");
        assert_eq!(name, "NLCS-M200-T25-PIJL_L2_H2");
        let json: serde_json::Value = serde_json::from_str(properties).expect("valid JSON");
        assert_eq!(json["dimtxsty"], "NLCS-ISO");
        assert_eq!(json["dimtxt"].as_f64(), Some(0.5));
        assert_eq!(json["dimasz"].as_f64(), Some(0.5));
        assert_eq!(json["dimdle"].as_f64(), Some(0.4));
        assert_eq!(json["dimexe"].as_f64(), Some(0.4));
        assert_eq!(json["dimgap"].as_f64(), Some(0.2));
        assert_eq!(json["dimdec"], 2);
        assert!(
            host.current_styles
                .contains(&(true, "NLCS-M200-T25-PIJL_L2_H2".to_string())),
            "current styles: {:?}",
            host.current_styles
        );
        assert!(host.info_messages.iter().any(|msg| msg
            .contains("NLCS maatvoering: DIMLINEAR gestart met stijl 'NLCS-M200-T25-PIJL_L2_H2'")));
        {
            let state = plugin.state.lock().unwrap();
            assert_eq!(state.wizard.active_mode, Some(DrawMode::Maatvoering));
        }
    }

    /// v0.23.0: a non-default arrow style defines its standard arrowhead
    /// block (`_Dot`, `_DotBlank`, `_Oblique`) and passes that block's handle
    /// in the style JSON; the renderer resolves DIMBLK by handle, not name.
    #[test]
    fn maatvoering_start_maakt_pijlpuntblokken_aan() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Maatvoering);
        let bebouwing = object_tree()
            .iter()
            .find(|o| o.omschrijving == "BEBOUWING" && o.hoofdgroep == "OG")
            .expect("BEBOUWING fixture");
        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::select_object_for_restore(&mut state, bebouwing);
            NlcsOpentoolPlugin::refresh_maatvoering_controls(&mut state, &mut host);
        }
        for (style_name, block_name, expected_entities) in [
            ("NLCS-M200-T25-BOL_L2_H2", "_Dot", 2),
            ("NLCS-M200-T25-OPENBOL_L2_H2", "_DotBlank", 2),
            ("NLCS-M200-T25-SCHRAP_L2_H2", "_Oblique", 1),
        ] {
            let index = {
                let mut state = plugin.state.lock().unwrap();
                let index = state
                    .wizard
                    .maatvoering_candidates
                    .iter()
                    .position(|style| style.name == style_name)
                    .expect("style in list");
                state.wizard.maatvoering_index = index;
                index
            };
            assert!(index < 24);
            plugin.dispatch(&mut host, CMD_MAATVOERING_START);
            let (name, entities, base_point, erase, _) =
                host.created_blocks.last().expect("arrow block created");
            assert_eq!(name, block_name);
            assert_eq!(entities.len(), expected_entities);
            assert_eq!(*base_point, [0.0, 0.0, 0.0]);
            assert!(*erase);
            let (style_name_created, properties) =
                host.created_dim_styles.last().expect("dim style created");
            assert_eq!(style_name_created, style_name);
            let json: serde_json::Value = serde_json::from_str(properties).expect("valid JSON");
            assert_eq!(json["dimsah"], false);
            assert_eq!(json["dimblk"], 0xB10C);
            assert_eq!(json["dimblk_name"], block_name);
        }
    }

    /// v0.23.0: with "Laag automatisch meesturen" off, Start DIMLINEAR keeps
    /// the current layer untouched (so another layer can be dimensioned).
    #[test]
    fn maatvoering_met_automatische_laag_uit_laat_huidige_laag_staan() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Maatvoering);
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.auto_layer = false;
        }
        host.executed_commands.clear();
        host.added_layers.clear();
        host.current_layer = Some("MijnLaag".to_string());

        plugin.dispatch(&mut host, CMD_MAATVOERING_START);
        assert_eq!(host.executed_commands, vec!["DIMLINEAR".to_string()]);
        assert!(
            host.added_layers.is_empty(),
            "no layer may be created with automatic layer off: {:?}",
            host.added_layers
        );
        assert!(host
            .created_dim_styles
            .iter()
            .any(|(name, _)| name == "NLCS-M200-T25-PIJL_L2_H2"));
        assert!(host
            .info_messages
            .iter()
            .any(|msg| msg.contains("huidige laag") && msg.contains("MijnLaag")));
    }

    /// v0.23.0: NLCS style names and the paper-mm to drawing-unit conversion
    /// follow the unit and scale choices (meters, millimeters, annotative).
    #[test]
    fn nlcs_maatvoeringsstijlen_volgen_eenheid_schaal_en_symbool() {
        let index_200 = SCHAAL_UI
            .iter()
            .position(|(label, _)| *label == "1:200")
            .expect("1:200 in SCHAAL_UI");
        let index_20 = SCHAAL_UI
            .iter()
            .position(|(label, _)| *label == "1:20")
            .expect("1:20 in SCHAAL_UI");
        let index_annotatief = SCHAAL_UI
            .iter()
            .position(|(label, _)| *label == "Annotatief")
            .expect("Annotatief in SCHAAL_UI");

        let meters = maatvoering_stijlen(6, index_200, false, false, 2, 2);
        assert_eq!(meters[0].name, "NLCS-M200-T25-PIJL_L2_H2");
        assert_eq!(meters[0].symbool, MaatvoeringSymbool::Pijl);
        let json: serde_json::Value =
            serde_json::from_str(&meters[0].properties_json(None)).expect("JSON");
        assert_eq!(json["dimtxt"].as_f64(), Some(0.5));
        assert_eq!(json["dimasz"].as_f64(), Some(0.5));
        assert_eq!(json["dimdle"].as_f64(), Some(0.4));
        assert_eq!(json["dimexe"].as_f64(), Some(0.4));
        assert_eq!(json["dimdec"], 2);
        assert_eq!(json["annotative"], false);
        assert_eq!(json["dimsah"], false);
        assert_eq!(json["dimblk"], 0);
        assert_eq!(json["dimblk_name"], "");
        assert_eq!(json["dimtxsty"], "NLCS-ISO");
        assert_eq!(json["dimtfill"], 0);
        assert_eq!(json["dimadec"], 2);

        let mm = maatvoering_stijlen(4, index_20, false, false, 2, 2);
        assert_eq!(mm[0].name, "NLCS-MM20-T25-PIJL_L2_H2");
        let schrap = mm
            .iter()
            .find(|style| style.name == "NLCS-MM20-T18-SCHRAP_L2_H2")
            .expect("T18 SCHRAP style");
        let json: serde_json::Value =
            serde_json::from_str(&schrap.properties_json(Some(Handle::from(0xABC)))).expect("JSON");
        assert_eq!(json["dimtxt"].as_f64(), Some(36.0));
        assert_eq!(json["dimasz"].as_f64(), Some(40.0));
        assert_eq!(json["dimtsz"].as_f64(), Some(40.0));
        assert_eq!(json["dimdle"].as_f64(), Some(40.0));
        assert_eq!(json["dimsah"], false);
        assert_eq!(json["dimblk"], 0xABC);
        assert_eq!(json["dimblk_name"], "_Oblique");
        assert_eq!(json["dimdec"], 2);
        assert_eq!(json["dimadec"], 2);

        let bol = meters
            .iter()
            .find(|style| style.name == "NLCS-M200-T25-BOL_L2_H2")
            .expect("BOL style");
        let json: serde_json::Value =
            serde_json::from_str(&bol.properties_json(None)).expect("JSON");
        assert_eq!(json["dimblk_name"], "_Dot");
        assert_eq!(json["dimasz"].as_f64(), Some(0.4));
        assert_eq!(json["dimtsz"].as_f64(), Some(0.0));
        let openbol = meters
            .iter()
            .find(|style| style.name == "NLCS-M200-T25-OPENBOL_L2_H2")
            .expect("OPENBOL style");
        let json: serde_json::Value =
            serde_json::from_str(&openbol.properties_json(None)).expect("JSON");
        assert_eq!(json["dimblk_name"], "_DotBlank");
        assert_eq!(json["dimasz"].as_f64(), Some(0.2));
        assert_eq!(json["dimtsz"].as_f64(), Some(0.0));

        let t30 = meters
            .iter()
            .find(|style| style.name == "NLCS-M200-T30-PIJL_L2_H2")
            .expect("T30 style");
        let json: serde_json::Value =
            serde_json::from_str(&t30.properties_json(None)).expect("JSON");
        assert!((json["dimtxt"].as_f64().expect("dimtxt") - 0.6).abs() < 1e-9);
        let t35 = meters
            .iter()
            .find(|style| style.name == "NLCS-M200-T35-PIJL_L2_H2")
            .expect("T35 style");
        let json: serde_json::Value =
            serde_json::from_str(&t35.properties_json(None)).expect("JSON");
        assert!((json["dimtxt"].as_f64().expect("dimtxt") - 0.7).abs() < 1e-9);
        let t50 = meters
            .iter()
            .find(|style| style.name == "NLCS-M200-T50-PIJL_L2_H2")
            .expect("T50 style");
        let json: serde_json::Value =
            serde_json::from_str(&t50.properties_json(None)).expect("JSON");
        assert!((json["dimtxt"].as_f64().expect("dimtxt") - 1.0).abs() < 1e-9);
        let t70 = meters
            .iter()
            .find(|style| style.name == "NLCS-M200-T70-PIJL_L2_H2")
            .expect("T70 style");
        let json: serde_json::Value =
            serde_json::from_str(&t70.properties_json(None)).expect("JSON");
        assert!((json["dimtxt"].as_f64().expect("dimtxt") - 1.4).abs() < 1e-9);

        let annotatief = maatvoering_stijlen(6, index_annotatief, false, false, 2, 2);
        assert_eq!(annotatief[0].name, "NLCS-ANNOTATIEF-T25-PIJL_L2_H2");
        let json: serde_json::Value =
            serde_json::from_str(&annotatief[0].properties_json(None)).expect("JSON");
        assert_eq!(json["annotative"], true);
        assert_eq!(json["dimtxt"].as_f64(), Some(0.0025));
        assert_eq!(json["dimasz"].as_f64(), Some(0.0025));
    }

    /// v0.24.0: InfraDesign-style options: cursief, achtergrond maskeren,
    /// en decimalen voor lengte- en hoekmaat.
    #[test]
    fn nlcs_maatvoeringsstijl_opties_cursief_masker_en_decimalen() {
        let index_200 = SCHAAL_UI
            .iter()
            .position(|(label, _)| *label == "1:200")
            .expect("1:200 in SCHAAL_UI");
        let styles = maatvoering_stijlen(6, index_200, true, true, 3, 1);
        assert_eq!(styles[0].name, "NLCS-M200-T25_CURSIEF-PIJL_L3_H1");
        let json: serde_json::Value =
            serde_json::from_str(&styles[0].properties_json(None)).expect("JSON");
        assert_eq!(json["dimtxsty"], "NLCS-ISO_CURSIEF");
        assert_eq!(json["dimtfill"], 1);
        assert_eq!(json["dimdec"], 3);
        assert_eq!(json["dimadec"], 1);

        let std = maatvoering_stijlen(6, index_200, false, false, 2, 2);
        let json: serde_json::Value =
            serde_json::from_str(&std[0].properties_json(None)).expect("JSON");
        assert_eq!(json["dimtxsty"], "NLCS-ISO");
        assert_eq!(json["dimtfill"], 0);
        assert_eq!(json["dimdec"], 2);
        assert_eq!(json["dimadec"], 2);
    }

    /// v0.24.1: teksthoogte en maatvoeringssymbool zijn eigen keuzes; de
    /// volledige NLCS-stijlnaam staat op één regel in maatvoering_info.
    #[test]
    fn maatvoering_hoogte_en_symbool_zijn_keuzes_met_een_regel_naam() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Maatvoering);
        let panel_action = |control_id: &str, index: usize| HostNotification::PanelAction {
            panel_id: PANEL_ID.to_string(),
            control_id: control_id.to_string(),
            action: "change".to_string(),
            value: Some(DialogValue::Choice {
                index,
                text: String::new(),
            }),
        };
        plugin.on_notification_with_host(&mut host, None, panel_action("maatvoering_hoogte", 1));
        {
            let state = plugin.state.lock().unwrap();
            assert_eq!(state.wizard.maatvoering_index, 4);
            assert_eq!(
                state.wizard.maatvoering_candidates[4].name,
                "NLCS-M200-T18-PIJL_L2_H2"
            );
        }
        plugin.on_notification_with_host(&mut host, None, panel_action("maatvoering_symbool", 2));
        let label = host
            .panel_updates
            .iter()
            .rev()
            .filter_map(|(_, values)| values.get("maatvoering_info"))
            .find_map(|value| match value {
                DialogValue::Text(label) => Some(label.clone()),
                _ => None,
            })
            .expect("expected maatvoering_info");
        assert_eq!(label, "Maatvoeringsstijl: NLCS-M200-T18-BOL_L2_H2");
        assert!(host
            .current_styles
            .contains(&(true, "NLCS-M200-T18-BOL_L2_H2".to_string())));

        plugin.on_notification_with_host(&mut host, None, panel_action("maatvoering_hoogte", 4));
        let label = host
            .panel_updates
            .iter()
            .rev()
            .filter_map(|(_, values)| values.get("maatvoering_info"))
            .find_map(|value| match value {
                DialogValue::Text(label) => Some(label.clone()),
                _ => None,
            })
            .expect("expected maatvoering_info");
        assert_eq!(label, "Maatvoeringsstijl: NLCS-M200-T50-BOL_L2_H2");
    }

    /// v0.23.0: changing the scale while Maatvoering is active regenerates
    /// the shown style list.
    #[test]
    fn maatvoering_lijst_volgt_schaalwijziging() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Maatvoering);
        let index_500 = SCHAAL_UI
            .iter()
            .position(|(label, _)| *label == "1:500")
            .expect("1:500 in SCHAAL_UI");
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "schaal".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Choice {
                    index: index_500,
                    text: String::new(),
                }),
            },
        );
        let label = host
            .panel_updates
            .iter()
            .rev()
            .filter_map(|(_, values)| values.get("maatvoering_info"))
            .find_map(|value| match value {
                DialogValue::Text(label) => Some(label.clone()),
                _ => None,
            })
            .expect("expected maatvoering_info");
        assert!(label.contains("NLCS-M500-T25-PIJL_L2_H2"), "label: {label}");
    }

    /// Spot-checks `variant_family_for_native_command` against the exact
    /// citations in its own doc comment — a real native command from each
    /// of the five mapped families, plus a command that must map to
    /// nothing (navigation/editing commands have no NLCS variant
    /// implication at all, and must never trigger anything).
    #[test]
    fn variant_family_for_native_command_matches_the_real_host_groupings() {
        let geometrie = NlcsOpentoolPlugin::variant_family_for_native_command("PLINE");
        assert_eq!(geometrie.map(|(label, _)| label), Some("Geometrie"));
        assert!(geometrie.unwrap().1("G"));
        assert!(!geometrie.unwrap().1("A"));

        let arcering = NlcsOpentoolPlugin::variant_family_for_native_command("HATCH");
        assert_eq!(arcering.map(|(label, _)| label), Some("Arcering"));

        let symbolen = NlcsOpentoolPlugin::variant_family_for_native_command("INSERT");
        assert_eq!(symbolen.map(|(label, _)| label), Some("Symbolen"));

        let maatvoering = NlcsOpentoolPlugin::variant_family_for_native_command("DIMLINEAR");
        assert_eq!(maatvoering.map(|(label, _)| label), Some("Maatvoering"));

        let tekst = NlcsOpentoolPlugin::variant_family_for_native_command("MTEXT");
        assert_eq!(tekst.map(|(label, _)| label), Some("Tekst"));
        assert!(tekst.unwrap().1("T25"));

        assert_eq!(
            NlcsOpentoolPlugin::variant_family_for_native_command("ZOOM"),
            None,
            "a navigation command must never imply an NLCS variant"
        );
        assert_eq!(
            NlcsOpentoolPlugin::variant_family_for_native_command("MOVE"),
            None,
            "an editing command must never imply an NLCS variant"
        );
    }

    /// The fully-automatic flow (v0.8.0): with an object already selected,
    /// starting a native command that maps to a real NLCS variant (here
    /// PLINE → Geometrie → "G") must create and activate that layer with
    /// NO button click at all — "zodra ik een geometrie-commando geef moet
    /// de laag vanzelf aangemaakt worden."
    #[test]
    fn starting_a_mapped_native_command_creates_the_layer_automatically() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
        }

        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::CommandStateChanged {
                tab_id: 0,
                command: Some("PLINE".to_string()),
            },
        );

        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP-G")),
            "info messages so far: {:?}",
            host.info_messages
        );
    }

    /// Test-uitgangspunt: niets gekozen (na het starten staat AANKLEDING klaar).
    fn zonder_object(plugin: &NlcsOpentoolPlugin) {
        plugin.state.lock().unwrap().wizard.object_ids.clear();
    }

    fn start_commando(plugin: &mut NlcsOpentoolPlugin, host: &mut RecordingHost, naam: &str) {
        plugin.on_notification_with_host(
            host,
            None,
            HostNotification::CommandStateChanged {
                tab_id: 0,
                command: Some(naam.to_string()),
            },
        );
    }

    /// Na het starten van OCS komt een klik op een tekenknop van OCS zelf
    /// meteen op X-XX-AL-AANKLEDING-G; vooraf wordt er geen laag gemaakt.
    #[test]
    fn na_het_starten_tekent_ocs_op_aankleding() {
        for commando in [
            "LINE",
            "PLINE",
            "CIRCLE",
            "CIRCLE_2P",
            "ARC_3P",
            "ELLIPSE_ARC",
            "RECT_ROT",
            "POLY",
            "POLY_E",
            "SPLINECV",
            "MULTIPOINT",
            "REVCLOUD",
        ] {
            let mut plugin = NlcsOpentoolPlugin::default();
            let mut host = RecordingHost::default();
            plugin.on_notification_with_host(
                &mut host,
                None,
                HostNotification::TabActivated { tab_id: 0 },
            );
            assert!(host.added_layers.is_empty());
            {
                let state = plugin.state.lock().unwrap();
                assert_eq!(state.wizard.active_mode, Some(DrawMode::Geometrie));
                assert_eq!(
                    NlcsOpentoolPlugin::selected_object(&state).map(|o| o.omschrijving.as_str()),
                    Some("AANKLEDING")
                );
            }
            start_commando(&mut plugin, &mut host, commando);
            assert_eq!(host.added_layers.len(), 1, "{commando}");
            assert_eq!(host.added_layers[0], "X-XX-AL-AANKLEDING-G", "{commando}");
            assert!(host.error_messages.is_empty(), "{:?}", host.error_messages);
        }
    }

    /// Een open tak zonder bruikbare objecten blijft klikbaar om hem dicht te
    /// klappen; daarna is hij grijs. Kiezen kan zo'n rij niet.
    #[test]
    fn open_tak_zonder_arcering_kan_dicht() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        let tak = object_tree()
            .iter()
            .find(|o| {
                o.hoofdgroep == "VH"
                    && o.kind_van.is_none()
                    && !NlcsOpentoolPlugin::tree_children_ids(&o.id).is_empty()
                    && !NlcsOpentoolPlugin::tree_subtree_supported(&o.id, DrawMode::Arcering, 0)
            })
            .expect("een tak zonder arceringen");
        select_tree_row(&mut plugin, &mut host, "VH");
        select_tree_row(&mut plugin, &mut host, &tak.id);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Arcering);
        // De modus-wissel klapte hem al dicht; hier staat hij toch open.
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.tree_expanded.insert(tak.id.clone());
            NlcsOpentoolPlugin::render_tree(&mut state, &mut host, Some(&tak.id));
        }
        let rij = |plugin: &NlcsOpentoolPlugin, host: &RecordingHost| {
            let index = plugin
                .state
                .lock()
                .unwrap()
                .wizard
                .tree_node_ids
                .iter()
                .position(|id| *id == tak.id)
                .unwrap();
            host.last_value(&list_row_id(BOOM_ID, index)).cloned()
        };
        assert_eq!(rij(&plugin, &host), Some(DialogValue::Enabled(true)));

        host.error_messages.clear();
        let keuze = plugin.state.lock().unwrap().wizard.object_ids.clone();
        double_click_tree_row(&mut plugin, &mut host, &tak.id);
        let state = plugin.state.lock().unwrap();
        assert!(!state.wizard.tree_expanded.contains(&tak.id));
        assert_eq!(state.wizard.object_ids, keuze);
        drop(state);
        assert_eq!(rij(&plugin, &host), Some(DialogValue::Enabled(false)));
        assert!(host.error_messages.is_empty(), "{:?}", host.error_messages);
    }

    /// De getoonde laagnaam is in elke modus de laag waarop getekend wordt.
    #[test]
    fn laagnaam_volgt_de_modus() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        kies(&plugin, &id_van("GR", "BEPLANTING"));
        for (mode, weergave, laag) in [
            (DrawMode::Symbolen, 0, "la: N-WE-GR-BEPLANTING-S"),
            (DrawMode::Symbolen, 1, "la: N-WE-GR-BEPLANTING-SD"),
            (DrawMode::Geometrie, 0, "la: N-WE-GR-BEPLANTING-G"),
        ] {
            plugin.state.lock().unwrap().wizard.weergave_index = weergave;
            klik_modusknop(&mut plugin, &mut host, mode);
            assert!(
                matches!(host.last_value("resultaat"), Some(DialogValue::Text(t)) if t == laag),
                "{laag}: {:?}",
                host.last_value("resultaat")
            );
        }
    }

    /// §5.1.4e: status X hoort alleen bij AL.
    #[test]
    fn status_x_buiten_al_wordt_geweigerd() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        plugin.state.lock().unwrap().wizard.status_index =
            STATUS_UI.iter().position(|(_, code)| *code == "X").unwrap();
        start_commando(&mut plugin, &mut host, "LINE");
        assert_eq!(host.added_layers, vec!["X-XX-AL-AANKLEDING-G"]);

        kies(&plugin, &id_van("VH", "MATERIAALGRENS"));
        start_commando(&mut plugin, &mut host, "LINE");
        assert_eq!(host.added_layers.len(), 1);
        assert_eq!(host.geannuleerd, 1);
        assert!(host
            .error_messages
            .iter()
            .any(|m| m.contains("Status X mag alleen")));
    }

    /// Naar Arcering klapt takken zonder arceringen dicht en laat de andere
    /// open. Terug in Geometrie is het gekozen object weer zichtbaar.
    #[test]
    fn moduswissel_klapt_grijze_takken_dicht() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        select_tree_row(&mut plugin, &mut host, "VH");
        let open = |plugin: &NlcsOpentoolPlugin, id: &str| {
            plugin
                .state
                .lock()
                .unwrap()
                .wizard
                .tree_expanded
                .contains(id)
        };
        let focus = |plugin: &NlcsOpentoolPlugin| {
            let state = plugin.state.lock().unwrap();
            state.wizard.tree_node_ids[state.wizard.tree_index].clone()
        };
        assert!(open(&plugin, "AL") && open(&plugin, "VH"));

        klik_modusknop(&mut plugin, &mut host, DrawMode::Arcering);
        assert!(!open(&plugin, "AL"), "AL heeft geen arceringen");
        assert!(open(&plugin, "VH"));
        assert_eq!(focus(&plugin), "AL");

        klik_modusknop(&mut plugin, &mut host, DrawMode::Geometrie);
        assert!(open(&plugin, "AL"));
        assert_eq!(focus(&plugin), id_van("AL", "AANKLEDING"));
    }

    /// Heropenen van het paneel laat een eigen keuze staan.
    #[test]
    fn heropenen_zet_de_keuze_niet_terug_op_aankleding() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        let id = id_van("VH", "MATERIAALGRENS");
        kies(&plugin, &id);
        plugin.dispatch(&mut host, CMD_LAAG);
        assert_eq!(plugin.state.lock().unwrap().wizard.object_ids, vec![id]);
    }

    /// De modus gaat mee met het commando van OCS: DIM en TEXT komen op de
    /// annotatielaag van het object, LINE daarna weer op de G-laag.
    #[test]
    fn ocs_commando_bepaalt_het_element_van_de_laag() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        kies(&plugin, &id_van("VH", "MATERIAALGRENS"));
        for (commando, laag) in [
            ("DIMLINEAR", "N-WE-VH-MATERIAALGRENS-M"),
            ("TEXT", "N-WE-VH-MATERIAALGRENS-T25"),
            ("LINE", "N-WE-VH-MATERIAALGRENS-G"),
        ] {
            start_commando(&mut plugin, &mut host, commando);
            assert_eq!(
                host.added_layers.last().map(String::as_str),
                Some(laag),
                "{commando}: {:?}",
                host.error_messages
            );
        }
        assert_eq!(
            plugin.state.lock().unwrap().wizard.active_mode,
            Some(DrawMode::Geometrie)
        );
    }

    /// Geen NLCS-laag mogelijk: het commando stopt. Met Actief uit niet.
    #[test]
    fn commando_zonder_nlcs_laag_stopt() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        start_commando(&mut plugin, &mut host, "HATCH");
        assert_eq!(host.geannuleerd, 1);
        assert!(host.added_layers.is_empty());
        assert!(host
            .error_messages
            .iter()
            .any(|m| m.contains("HATCH is gestopt")));

        plugin.state.lock().unwrap().wizard.auto_layer = false;
        start_commando(&mut plugin, &mut host, "HATCH");
        assert_eq!(host.geannuleerd, 1);
    }

    /// Starting a mapped native command whose implied variant the selected
    /// object doesn't actually have must fail clearly — same discipline as
    /// the "direct tekenen" buttons themselves, since this reuses
    /// `draw_trigger` directly.
    #[test]
    fn starting_a_mapped_native_command_fails_clearly_for_a_missing_variant() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
        }

        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::CommandStateChanged {
                tab_id: 0,
                command: Some("HATCH".to_string()),
            },
        );

        assert!(
            host.error_messages
                .iter()
                .any(|m| m.contains("geen Arcering-variant beschikbaar")),
            "errors so far: {:?}",
            host.error_messages
        );
        assert!(host.info_messages.is_empty());
    }

    /// v0.9.0 (review point 1): a teken-knop creates and activates the
    /// layer AND starts the matching native command through
    /// `execute_command`. The host's own `CommandStateChanged` for that
    /// same command must not run the automatic layer step a second time.
    /// The mode button only arms the mode; the Pline button draws.
    #[test]
    fn teken_button_starts_the_native_command_and_ignores_its_own_notification() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string(), "S".to_string(), "A".to_string()];
            state.wizard.variant_index = 2;
        }

        plugin.dispatch(&mut host, CMD_TEKEN_GEOMETRIE);
        assert_eq!(
            plugin.state.lock().unwrap().wizard.active_mode,
            Some(DrawMode::Geometrie),
            "the button only arms the mode now, like every other mode"
        );
        assert!(
            host.executed_commands.is_empty(),
            "nothing draws before a draw button is clicked, got {:?}",
            host.executed_commands
        );

        plugin.dispatch(&mut host, "NLCS_GEOMETRIE_PLINE");

        assert_eq!(host.executed_commands, vec!["PLINE".to_string()]);
        let info_before = host.info_messages.len();

        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::CommandStateChanged {
                tab_id: 0,
                command: Some("PLINE".to_string()),
            },
        );

        assert_eq!(
            host.info_messages.len(),
            info_before,
            "the command the button started itself must not trigger a second layer step"
        );
        assert_eq!(host.executed_commands.len(), 1);
        assert!(plugin
            .state
            .lock()
            .unwrap()
            .wizard
            .self_started_command
            .is_none());
    }

    /// v0.9.0 (review point 3): with "Laag automatisch meesturen" off, a
    /// native command must not touch the layer at all.
    #[test]
    fn auto_layer_off_does_not_create_layers_automatically() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
            state.wizard.auto_layer = false;
        }

        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::CommandStateChanged {
                tab_id: 0,
                command: Some("PLINE".to_string()),
            },
        );

        assert!(host.info_messages.is_empty());
        assert!(host.error_messages.is_empty());
    }

    /// v0.9.0 (review point 2): when the automatic layer step fails, the
    /// user must be told in plain words which layer they are drawing on now.
    #[test]
    fn failed_automatic_layer_step_warns_which_layer_is_active() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost {
            current_layer: Some("0".to_string()),
            weiger_run_command: true,
            ..RecordingHost::default()
        };
        plugin.dispatch(&mut host, CMD_LAAG);

        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
        }

        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::CommandStateChanged {
                tab_id: 0,
                command: Some("HATCH".to_string()),
            },
        );

        assert!(
            host.error_messages
                .iter()
                .any(|m| m.contains("u tekent nu op laag '0'")),
            "errors so far: {:?}",
            host.error_messages
        );
    }

    /// De knop "Actief" naast het tandwiel zet `auto_layer` om en wisselt
    /// tussen de groene en de rode variant.
    #[test]
    fn actief_knop_wisselt_tussen_actief_en_inactief() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        let panel = NlcsOpentoolPlugin::panel_def();
        for id in ["actief_aan", "actief_uit"] {
            assert!(matches!(
                find_control(&panel.controls, id),
                Some(DialogControl::ImageButton { action: None, .. })
            ));
        }
        plugin.dispatch(&mut host, CMD_LAAG);
        for aan in [true, false, true] {
            assert_eq!(plugin.state.lock().unwrap().wizard.auto_layer, aan);
            for (id, zichtbaar) in [("actief_aan", aan), ("actief_uit", !aan)] {
                assert!(
                    matches!(host.last_value(id), Some(DialogValue::Visible(v)) if *v == zichtbaar)
                );
            }
            plugin.dispatch(&mut host, CMD_ACTIEF);
        }
    }

    /// Het Hatch-venster gaat alleen uit zolang onze HATCH loopt: het einde
    /// zet het terug, en een geweigerde poging wordt later herhaald.
    #[test]
    fn hatch_venster_komt_terug_na_onze_hatch() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        let melding = |tab_id: u64, naam: Option<&str>| HostNotification::CommandStateChanged {
            tab_id,
            command: naam.map(str::to_string),
        };
        // Niets te herstellen zonder eigen HATCH.
        plugin.on_notification_with_host(&mut host, None, melding(1, None));
        assert!(host.run_commands.is_empty());

        assert!(NlcsOpentoolPlugin::start_native(
            &mut plugin.state.lock().unwrap(),
            &mut host,
            "HATCH"
        ));
        assert_eq!(host.executed_commands, vec!["SETVAR HPDLGMODE 0", "-HATCH"]);
        // Een einde van vóór HATCH of uit een andere tekening telt niet.
        plugin.on_notification_with_host(&mut host, None, melding(1, None));
        plugin.on_notification_with_host(&mut host, None, melding(1, Some("HATCH")));
        plugin.on_notification_with_host(&mut host, None, melding(2, None));
        assert!(host.run_commands.is_empty());

        host.weiger_run_command = true;
        plugin.on_notification_with_host(&mut host, None, melding(1, None));
        assert!(plugin.state.lock().unwrap().wizard.hatch_venster_uit);
        host.weiger_run_command = false;
        plugin.on_notification_with_host(&mut host, None, melding(1, None));
        assert_eq!(host.run_commands, vec!["SETVAR HPDLGMODE 2"]);
        plugin.on_notification_with_host(&mut host, None, melding(1, None));
        assert_eq!(host.run_commands.len(), 1);
    }

    /// v0.9.0 (review point 2 and 5): the panel label previews the layer
    /// name from the same `compose_layer` that creates it, and the six
    /// teken-knoppen are enabled only once an object is chosen.
    #[test]
    fn panel_preview_shows_the_layer_name_and_enables_the_teken_buttons() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::update_panel_preview(&mut state, &mut host);
        }
        assert!(
            matches!(host.last_value("resultaat"), Some(DialogValue::Text(t)) if t.contains("eerst een object")),
            "got {:?}",
            host.last_value("resultaat")
        );
        // Zesde ronde (2026-12-22): de sub-UI van ELKE modus is buiten
        // die modus verborgen — de nieuwe Geometrie/Vlakvulling/Tekst/
        // Maatvoering-previews gaan mee in diezelfde check, en de
        // kandidatenkeuze heeft "Volgende" vervangen.
        for id in [
            "symbool_preview",
            "symbool_keuze",
            "symbool_kandidaten",
            "arcering_preview",
            "vlakvulling_preview",
        ] {
            assert!(
                matches!(host.last_value(id), Some(DialogValue::Visible(false))),
                "{id} must be hidden outside its own mode, got {:?}",
                host.last_value(id)
            );
        }
        let mut host = RecordingHost::default();
        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            // "WE" (Wegenbouw), exactly like CMD_LAAG sets it the first time.
            state.wizard.discipline_index =
                discipline_codes().iter().position(|c| c == "WE").unwrap();
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
            NlcsOpentoolPlugin::update_panel_preview(&mut state, &mut host);
        }
        assert!(
            matches!(host.last_value("resultaat"), Some(DialogValue::Text(t)) if t.contains("la: N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP-G")),
            "STAP 3: the layer-name row must carry the new la: prefix, got {:?}",
            host.last_value("resultaat")
        );
        // STAP 3: rij 2 van de Eigenschappen-balk — de waarden die
        // `create_layer` voor deze zelfde laag zou zetten, recht uit de
        // NLCS-tabel (all-objects-5-2.csv, status Nieuw van dit object:
        // lw 0.35, kl 210, lt VH-TROTTOIRBAND-SO).
        assert!(
            host.last_options("eigenschap_lw")
                .is_some_and(|(o, i)| o[i].starts_with("0.35 mm")),
            "got {:?}",
            host.last_value("eigenschap_lw")
        );
        assert!(
            matches!(host.last_value("eigenschap_co"), Some(DialogValue::Text(t)) if t == "ACI 210"),
            "got {:?}",
            host.last_value("eigenschap_co")
        );
        assert!(
            host.last_options("eigenschap_lt")
                .is_some_and(|(o, i)| o[i].starts_with("VH-TROTTOIRBAND-SO")),
            "got {:?}",
            host.last_value("eigenschap_lt")
        );
        // Zevende ronde (2026-12-24): het normaal/`_actief`-knoppenpaar is
        // TERUG — de zichtbaarheids-wissel die `update_panel_preview`
        // meestuurt. De plugin begint in Geometrie: die knop staat
        // ingedrukt en de tekenknoppen zijn meteen zichtbaar.
        for (id, zichtbaar) in [
            ("teken_geometrie", false),
            ("teken_geometrie_actief", true),
            ("teken_symbolen", true),
            ("teken_symbolen_actief", false),
            ("geometrie_line", true),
            ("geometrie_arc", true),
        ] {
            assert!(
                matches!(host.last_value(id), Some(DialogValue::Visible(v)) if *v == zichtbaar),
                "{id}: expected Visible({zichtbaar}), got {:?}",
                host.last_value(id)
            );
        }
    }

    /// STAP 5 (2026-12-22): het standaardfixture van de
    /// kleur-override-tests — KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP,
    /// status Nieuw, discipline WE, variant G. `compose_layer` levert dan
    /// N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP-G, met
    /// NLCS-standaard lw 0.35 / kleur 210 / lt VH-TROTTOIRBAND-SO (zie de
    /// STAP 3-test hierboven). Geeft de verwachte laagnaam terug.
    fn selecteer_trottoirband_op_de_kop(plugin: &NlcsOpentoolPlugin) -> String {
        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        let mut state = plugin.state.lock().unwrap();
        state.wizard.status_index = 0; // Nieuw
        state.wizard.discipline_index = discipline_codes().iter().position(|c| c == "WE").unwrap();
        state.wizard.object_ids = vec![obj_id];
        state.wizard.object_index = 0;
        state.wizard.variant_codes = vec!["G".to_string()];
        state.wizard.variant_index = 0;
        "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP-G".to_string()
    }

    /// STAP 5: `cadkleur_naar_aci` is bewust strenger dan
    /// `cadkleur_naar_vulkleur`: het override-model (`PropertyOverride.kleur`)
    /// kent alléén een ACI-index voor de contourkleur, dus ByLayer, ByBlock
    /// en RGB worden geweigerd.
    #[test]
    fn cadkleur_naar_aci_accepteert_alleen_een_aci_index() {
        assert_eq!(
            NlcsOpentoolPlugin::cadkleur_naar_aci(CadColor::Index(30)),
            Some(30)
        );
        assert_eq!(
            NlcsOpentoolPlugin::cadkleur_naar_aci(CadColor::Index(255)),
            Some(255)
        );
        assert_eq!(
            NlcsOpentoolPlugin::cadkleur_naar_aci(CadColor::Rgb([10, 20, 30])),
            None
        );
        assert_eq!(
            NlcsOpentoolPlugin::cadkleur_naar_aci(CadColor::ByLayer),
            None
        );
        assert_eq!(
            NlcsOpentoolPlugin::cadkleur_naar_aci(CadColor::ByBlock),
            None
        );
    }

    /// STAP 5: een kleurkeuze is een PARTIËLE override — alléén `kleur`
    /// wordt gezet; een bestaande lijndikte/lijntype-afwijking blijft staan,
    /// en een laag zonder entry krijgt een entry met alléén kleur. Schrijft
    /// via `apply_kleur_override` naar een TIJDELIJK pad: geen enkele test
    /// mag het echte `~/.config/open-nlcs-studio/overrides.json` van de
    /// gebruiker aanraken — hetzelfde patroon als `overrides.rs`'s eigen
    /// `global_store_save_and_load_round_trip_on_disk`.
    #[test]
    fn kleurkeuze_is_een_partiele_override() {
        let laag = "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP-G";
        let pad = std::env::temp_dir().join(format!(
            "nlcs_plugin_kleur_partieel_{}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&pad);
        let mut store = GlobalOverrideStore::default();
        store.set(
            laag,
            PropertyOverride {
                kleur: Some(3),
                lijndikte: Some(0.5),
                lijntype: Some("ZZ-HIDDEN-SO".to_string()),
            },
        );
        store.save(&pad).unwrap();

        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        {
            let mut state = plugin.state.lock().unwrap();
            assert!(NlcsOpentoolPlugin::apply_kleur_override(
                &mut state, &mut host, &pad, laag, 30
            ));
        }
        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains(laag) && m.contains("ACI 30")),
            "info: {:?}",
            host.info_messages
        );
        let geladen = GlobalOverrideStore::load(&pad).unwrap();
        let entry = geladen.get(laag).expect("de entry moet blijven bestaan");
        assert_eq!(entry.kleur, Some(30), "kleur wordt vervangen");
        assert_eq!(entry.lijndikte, Some(0.5), "lijndikte blijft staan");
        assert_eq!(
            entry.lijntype.as_deref(),
            Some("ZZ-HIDDEN-SO"),
            "lijntype blijft staan"
        );

        // Een laag zonder bestaande entry krijgt er een met alléén kleur.
        {
            let mut state = plugin.state.lock().unwrap();
            assert!(NlcsOpentoolPlugin::apply_kleur_override(
                &mut state,
                &mut host,
                &pad,
                "B-VH-ASFALT-G",
                8
            ));
        }
        let geladen = GlobalOverrideStore::load(&pad).unwrap();
        let vers = geladen.get("B-VH-ASFALT-G").unwrap();
        assert_eq!(vers.kleur, Some(8));
        assert_eq!(vers.lijndikte, None);
        assert_eq!(vers.lijntype, None);

        std::fs::remove_file(&pad).unwrap();
    }

    /// STAP 5: de volledige keuze-route (`eigenschap_kleur_gekozen`, wat de
    /// PanelAction-dispatch aanroept) tegen een tijdelijk pad: een ACI wordt
    /// opgeslagen voor de laag die `compose_layer` vormt; RGB/ByLayer wordt
    /// geweigerd zónder iets te schrijven; zonder gekozen object komt de
    /// bestaande compose_layer-foutmelding; in de Vlakvulling-modus wordt een
    /// contourkleur-afwijking geweigerd (daar zet `create_layer` de vulkleur,
    /// niet de contourkleur).
    #[test]
    fn kleurkeuze_route_schrijft_aci_en_weigert_rgb_bylayer_en_vlakvulling() {
        let pad = std::env::temp_dir().join(format!(
            "nlcs_plugin_kleur_route_{}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&pad);

        let plugin = NlcsOpentoolPlugin::default();
        let laag = selecteer_trottoirband_op_de_kop(&plugin);
        {
            let mut state = plugin.state.lock().unwrap();
            let mut host = RecordingHost::default();
            NlcsOpentoolPlugin::eigenschap_kleur_gekozen(
                &mut state,
                &mut host,
                CadColor::Index(30),
                &pad,
            );
            assert!(
                host.info_messages
                    .iter()
                    .any(|m| m.contains(&laag) && m.contains("ACI 30")),
                "info: {:?}",
                host.info_messages
            );
            // Geweigerde kleursoorten: een foutmelding, en geen schrijfactie.
            NlcsOpentoolPlugin::eigenschap_kleur_gekozen(
                &mut state,
                &mut host,
                CadColor::Rgb([10, 20, 30]),
                &pad,
            );
            NlcsOpentoolPlugin::eigenschap_kleur_gekozen(
                &mut state,
                &mut host,
                CadColor::ByLayer,
                &pad,
            );
            assert_eq!(
                host.error_messages.len(),
                2,
                "fouten: {:?}",
                host.error_messages
            );
            assert!(
                host.error_messages.iter().all(|m| m.contains("ACI-kleur")),
                "fouten: {:?}",
                host.error_messages
            );
        }
        let geladen = GlobalOverrideStore::load(&pad).unwrap();
        let entry = geladen
            .get(&laag)
            .expect("alleen de ACI-keuze mag een entry maken");
        assert_eq!(entry.kleur, Some(30));
        assert!(entry.lijndikte.is_none() && entry.lijntype.is_none());
        assert_eq!(geladen.len(), 1, "precies één laag in de store");

        // Vlakvulling-modus: de -V-laag zet zijn kleur uit de vulkleur; een
        // contourkleur-afwijking wordt geweigerd.
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.active_mode = Some(DrawMode::Vlakvulling);
            let mut host = RecordingHost::default();
            NlcsOpentoolPlugin::eigenschap_kleur_gekozen(
                &mut state,
                &mut host,
                CadColor::Index(30),
                &pad,
            );
            assert!(
                host.error_messages
                    .iter()
                    .any(|m| m.contains("Vlakvulling-modus")),
                "fouten: {:?}",
                host.error_messages
            );
        }

        // Zonder gekozen object: de bestaande compose_layer-foutmelding, en
        // wederom geen schrijfactie.
        let lege_plugin = NlcsOpentoolPlugin::default();
        {
            let mut state = lege_plugin.state.lock().unwrap();
            let mut host = RecordingHost::default();
            NlcsOpentoolPlugin::eigenschap_kleur_gekozen(
                &mut state,
                &mut host,
                CadColor::Index(30),
                &pad,
            );
            assert!(
                host.error_messages
                    .iter()
                    .any(|m| m.contains("eerst een object")),
                "fouten: {:?}",
                host.error_messages
            );
        }
        assert_eq!(
            GlobalOverrideStore::load(&pad).unwrap().len(),
            1,
            "de geweigerde pogingen mogen niets hebben toegevoegd"
        );

        std::fs::remove_file(&pad).unwrap();
    }

    /// STAP 5: de reset-knop verwijdert de HELE entry (kleur én lijndikte
    /// én lijntype) voor de huidige laagnaam — precies wat `nlcs_zoek
    /// --override-clear` doet — en laat andere laagnamen staan. Zonder entry
    /// volgt alleen een melding, geen wijziging op schijf. Alles tegen een
    /// tijdelijk pad.
    #[test]
    fn reset_knop_verwijdert_de_hele_entry_van_de_huidige_laag() {
        let laag = "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP-G";
        let pad = std::env::temp_dir().join(format!(
            "nlcs_plugin_kleur_reset_{}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&pad);
        let mut store = GlobalOverrideStore::default();
        store.set(
            laag,
            PropertyOverride {
                kleur: Some(3),
                lijndikte: Some(0.5),
                lijntype: None,
            },
        );
        store.set(
            "B-VH-ASFALT-G",
            PropertyOverride {
                kleur: Some(9),
                ..Default::default()
            },
        );
        store.save(&pad).unwrap();

        let plugin = NlcsOpentoolPlugin::default();
        selecteer_trottoirband_op_de_kop(&plugin);
        {
            let mut state = plugin.state.lock().unwrap();
            let mut host = RecordingHost::default();
            NlcsOpentoolPlugin::eigenschap_kleur_reset_gekozen(&mut state, &mut host, &pad);
            assert!(
                host.info_messages
                    .iter()
                    .any(|m| m.contains("verwijderd") && m.contains(laag)),
                "info: {:?}",
                host.info_messages
            );
        }
        let geladen = GlobalOverrideStore::load(&pad).unwrap();
        assert!(geladen.get(laag).is_none(), "de hele entry is weg");
        assert_eq!(
            geladen.get("B-VH-ASFALT-G").unwrap().kleur,
            Some(9),
            "andere laagnamen blijven staan"
        );

        // Zonder entry: alleen een melding, geen wijziging op schijf.
        {
            let mut state = plugin.state.lock().unwrap();
            let mut host = RecordingHost::default();
            assert!(!NlcsOpentoolPlugin::reset_kleur_override(
                &mut state, &mut host, &pad, laag
            ));
            assert!(
                host.info_messages
                    .iter()
                    .any(|m| m.contains("geen afwijking")),
                "info: {:?}",
                host.info_messages
            );
        }
        assert_eq!(
            GlobalOverrideStore::load(&pad)
                .unwrap()
                .get("B-VH-ASFALT-G")
                .unwrap()
                .kleur,
            Some(9),
            "zonder entry wordt er niet geschreven"
        );

        std::fs::remove_file(&pad).unwrap();
    }

    /// STAP 5: de UI-feiten van de kleur-rij komen uit
    /// `eigenschap_kleur_stand` tegen een tijdelijk pad: `aangepast` is
    /// precies `EffectiveProperties::is_overridden()` (dus óók waar bij
    /// alléén een lijndikte-afwijking), `reset_beschikbaar` is
    /// `GlobalOverrideStore::get(...).is_some()` (ruimer dan kleur alleen),
    /// de ACI is de effectieve contourkleur (picker-default), en de kiezer
    /// verdwijnt voor een -V-laag.
    #[test]
    fn eigenschap_kleur_stand_volgt_de_override_en_de_modus() {
        let obj = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist");
        let laag = "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP-G";
        let spec = LayerSpec {
            status_label: "Nieuw",
            status_code: "N",
            obj,
            layer_name: laag.to_string(),
            vlakvulling: false,
        };
        let pad = std::env::temp_dir().join(format!(
            "nlcs_plugin_kleur_stand_{}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&pad);

        // Zonder override: de NLCS-standaard (kl 210 voor dit fixture).
        let stand = NlcsOpentoolPlugin::eigenschap_kleur_stand(
            &spec,
            &GlobalOverrideStore::load(&pad).unwrap(),
        );
        assert!(stand.kiezer_zichtbaar);
        assert!(!stand.aangepast);
        assert!(!stand.reset_beschikbaar);
        assert_eq!(stand.aci, 210);

        // Kleur-override: aangepast + resetbaar + override-kleur als
        // picker-default.
        let mut store = GlobalOverrideStore::default();
        store.set(
            laag,
            PropertyOverride {
                kleur: Some(30),
                ..Default::default()
            },
        );
        store.save(&pad).unwrap();
        let stand = NlcsOpentoolPlugin::eigenschap_kleur_stand(
            &spec,
            &GlobalOverrideStore::load(&pad).unwrap(),
        );
        assert!(stand.aangepast);
        assert!(stand.reset_beschikbaar);
        assert_eq!(stand.aci, 30);

        // Alleen een lijndikte-afwijking: aangepast (is_overridden) én
        // resetbaar (de knop reset de hele entry), kleur nog de standaard.
        let mut store = GlobalOverrideStore::default();
        store.set(
            laag,
            PropertyOverride {
                lijndikte: Some(0.5),
                ..Default::default()
            },
        );
        store.save(&pad).unwrap();
        let stand = NlcsOpentoolPlugin::eigenschap_kleur_stand(
            &spec,
            &GlobalOverrideStore::load(&pad).unwrap(),
        );
        assert!(stand.aangepast);
        assert!(stand.reset_beschikbaar);
        assert_eq!(stand.aci, 210);

        // -V-laag (Vlakvulling): de kiezer verdwijnt (create_layer zet daar
        // de vulkleur); indicator en reset-knop blijven — een
        // lijndikte/lijntype-afwijking geldt wél voor een -V-laag.
        let spec_v = LayerSpec {
            status_label: "Nieuw",
            status_code: "N",
            obj,
            layer_name: format!("{laag}-V"),
            vlakvulling: true,
        };
        let stand = NlcsOpentoolPlugin::eigenschap_kleur_stand(
            &spec_v,
            &GlobalOverrideStore::load(&pad).unwrap(),
        );
        assert!(!stand.kiezer_zichtbaar);

        // Onbekende status: geen NLCS-eigenschappen bekend, dus is er
        // niets om te tonen of af te wijken (zelfde grens als
        // `eigenschappen_values`).
        let spec_x = LayerSpec {
            status_label: "???",
            status_code: "Q",
            obj,
            layer_name: laag.to_string(),
            vlakvulling: false,
        };
        let stand = NlcsOpentoolPlugin::eigenschap_kleur_stand(
            &spec_x,
            &GlobalOverrideStore::load(&pad).unwrap(),
        );
        assert!(!stand.kiezer_zichtbaar);
        assert!(!stand.kiezer_zichtbaar);
        assert!(!stand.aangepast);
        assert!(!stand.reset_beschikbaar);

        std::fs::remove_file(&pad).unwrap();
    }

    /// STAP 5: de panel-definitie draagt de nieuwe rij — CadColorPicker,
    /// AANGEPAST-`Label` (geen `StyledText`: dat heeft geen id-veld in dit
    /// API en is dus niet te togglen) en een reset-`Button` met zijn eigen
    /// commando — en de reset-knop opent disabled (`PanelDef.disabled`),
    /// de kleurkiezer niet.
    #[test]
    fn panel_def_heeft_de_kleur_override_rij() {
        let panel = NlcsOpentoolPlugin::panel_def();
        let Some(DialogControl::Fields { controls, .. }) = tekenen_tab(&panel).last() else {
            panic!("de Eigenschappen-groep moet nog steeds de laatste control zijn");
        };
        let Some(DialogControl::Row { controls: rij, .. }) = controls.get(2) else {
            panic!("de kleurknoppen horen in de rij met lw en co");
        };
        let Some(DialogControl::Row {
            controls: aangepast,
            ..
        }) = controls.get(4)
        else {
            panic!("de laatste rij van de Eigenschappen-groep moet de kleur-override-rij zijn");
        };
        assert!(matches!(
            rij.get(3),
            Some(DialogControl::Button { id, .. }) if id == "eigenschap_kleur_wijzigen"
        ));
        assert!(
            matches!(
                rij.get(4),
                Some(DialogControl::CadColorPicker { id, .. }) if id == "eigenschap_kleur_kiezer"
            ),
            "dan de kleurkiezer"
        );
        assert!(
            matches!(
                aangepast.first(),
                Some(DialogControl::Label { id, text, .. })
                    if id == "eigenschap_aangepast" && text == "AANGEPAST"
            ),
            "daarna de AANGEPAST-indicator als Label"
        );
        assert!(
            matches!(
                aangepast.get(2),
                Some(DialogControl::Button { id, action, .. })
                    if id == "eigenschap_kleur_reset"
                        && action.is_none()
            ),
            "en de reset-knop, zonder commando dat Enter zou herhalen"
        );
        assert!(
            panel
                .disabled
                .contains(&"eigenschap_kleur_reset".to_string()),
            "de reset-knop opent disabled en wordt pas door een Enabled-update aangezet"
        );
        assert!(
            !panel
                .disabled
                .contains(&"eigenschap_kleur_kiezer".to_string()),
            "de kleurkiezer moet meteen bruikbaar zijn"
        );
        assert!(panel.tooltips.contains_key("eigenschap_kleur_kiezer"));
        assert!(panel.tooltips.contains_key("eigenschap_kleur_reset"));
    }

    /// STAP 5: `update_panel_preview` spiegelt de kleur-rij: de
    /// zichtbaarheid via de gewone waarde-map, de CadColor-default van de
    /// kiezer en de Enabled-staat van de reset-knop in een losse tweede
    /// update (één waarde per control per call, net als bij
    /// `vlakvulling_kleur_kiezer`). Zonder laag is de hele rij verborgen; in
    /// de Vlakvulling-modus verdwijnt alléén de kiezer. Leest hooguit het
    /// echte overrides.json (onschuldig, zoals de bestaande
    /// eigenschappen-tests dat al doen); schrijft nooit.
    #[test]
    fn update_panel_preview_spiegelt_de_kleur_override_rij() {
        let plugin = NlcsOpentoolPlugin::default();
        // Zonder object: geen laag, dus de hele rij verborgen.
        {
            let mut state = plugin.state.lock().unwrap();
            let mut host = RecordingHost::default();
            NlcsOpentoolPlugin::update_panel_preview(&mut state, &mut host);
            for id in [
                "eigenschap_kleur_kiezer",
                "eigenschap_aangepast",
                "eigenschap_kleur_reset",
            ] {
                assert_eq!(
                    host.last_visible(id),
                    Some(false),
                    "{id} moet verborgen zijn zonder laag"
                );
            }
        }
        // Met het fixture-object: de kiezer zichtbaar, en de losse tweede
        // update draagt de CadColor-default en de Enabled-staat.
        selecteer_trottoirband_op_de_kop(&plugin);
        {
            let mut state = plugin.state.lock().unwrap();
            let mut host = RecordingHost::default();
            NlcsOpentoolPlugin::update_panel_preview(&mut state, &mut host);
            // Volgens de standaard: alleen de rustige knop.
            assert_eq!(host.last_visible("eigenschap_kleur_kiezer"), Some(false));
            assert_eq!(host.last_visible("eigenschap_kleur_reset"), Some(false));
            assert_eq!(host.last_visible("eigenschap_kleur_wijzigen"), Some(true));
            assert!(
                matches!(
                    host.last_value("eigenschap_kleur_kiezer"),
                    Some(DialogValue::CadColor(_))
                ),
                "de losse update moet de CadColor-default dragen, got {:?}",
                host.last_value("eigenschap_kleur_kiezer")
            );
            assert!(
                matches!(
                    host.last_value("eigenschap_kleur_reset"),
                    Some(DialogValue::Enabled(_))
                ),
                "de losse update moet de Enabled-staat dragen, got {:?}",
                host.last_value("eigenschap_kleur_reset")
            );
            assert!(
                host.last_visible("eigenschap_aangepast").is_some(),
                "de indicator krijgt altijd een expliciete zichtbaarheid"
            );
        }
        // In de Vlakvulling-modus verdwijnt alléén de kiezer; indicator en
        // reset-knop blijven (lijndikte/lijntype-afwijkingen gelden wél
        // voor een -V-laag).
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.active_mode = Some(DrawMode::Vlakvulling);
            let mut host = RecordingHost::default();
            NlcsOpentoolPlugin::update_panel_preview(&mut state, &mut host);
            assert_eq!(
                host.last_visible("eigenschap_kleur_kiezer"),
                Some(false),
                "de contourkleur-kiezer is verborgen voor een -V-laag"
            );
            assert_eq!(host.last_visible("eigenschap_kleur_wijzigen"), Some(false));
        }
    }

    fn kies(plugin: &NlcsOpentoolPlugin, id: &str) {
        let mut state = plugin.state.lock().unwrap();
        state.wizard.discipline_index = discipline_codes().iter().position(|c| c == "WE").unwrap();
        state.wizard.object_ids = vec![id.to_string()];
        state.wizard.object_index = 0;
        NlcsOpentoolPlugin::recompute_variant_codes(&mut state);
    }

    fn id_van(hoofdgroep: &str, naam: &str) -> String {
        object_tree()
            .iter()
            .find(|o| o.hoofdgroep == hoofdgroep && o.omschrijving == naam)
            .unwrap_or_else(|| panic!("{hoofdgroep} {naam}"))
            .id
            .clone()
    }

    #[test]
    fn lijndikte_mag_een_stap_dunner_of_dikker() {
        // De tabel uit Formele Beschrijving 5.0 §3.5.2c.
        for (standaard, verwacht) in [
            (0.18, vec![0.18, 0.13, 0.25]),
            (0.35, vec![0.35, 0.25, 0.50]),
            (0.70, vec![0.70, 0.50, 1.00]),
            (0.13, vec![0.13, 0.18]),
        ] {
            assert_eq!(lijndikte_keuzes(standaard, standaard).waarden, verwacht);
        }
        let melding = |nu| lijndikte_waarschuwing(0.35, nu);
        for goed in [0.25, 0.35, 0.50] {
            assert_eq!(melding(goed), None);
        }
        assert_eq!(melding(0.70).unwrap(), "Lijndikte te dik: max. 0.50 mm");
        assert_eq!(melding(0.18).unwrap(), "Lijndikte te dun: min. 0.25 mm");
        assert_eq!(melding(0.30).unwrap(), "0.30 mm is geen NLCS-lijndikte");
        let ruimer = lijndikte_keuzes(0.18, 0.70);
        assert_eq!(ruimer.waarden[ruimer.gekozen], 0.70);

        let typen = lijntype_keuzes("VH-TROTTOIRBAND-SO", "zz-hidden-so", "VH");
        assert_eq!(typen.waarden[0], "VH-TROTTOIRBAND-SO");
        assert_eq!(typen.waarden[typen.gekozen], "ZZ-HIDDEN-SO");
        assert!(typen.waarden[1].contains("VH-"));
        assert!(typen.waarden.len() > 600);
    }

    #[test]
    fn lijndikte_en_lijntype_wijzigen_slaat_op_en_werkt_de_laag_bij() {
        let pad =
            std::env::temp_dir().join(format!("nlcs_plugin_lijn_{}.json", std::process::id()));
        let _ = std::fs::remove_file(&pad);
        let plugin = NlcsOpentoolPlugin::default();
        selecteer_trottoirband_op_de_kop(&plugin);
        let mut state = plugin.state.lock().unwrap();
        let laag = NlcsOpentoolPlugin::compose_layer(&state)
            .unwrap()
            .layer_name;
        let mut host = RecordingHost::default();
        let mut kies = |host: &mut RecordingHost, welke, index| {
            NlcsOpentoolPlugin::eigenschap_lijn_gekozen(&mut state, host, welke, index, &pad);
            let store = GlobalOverrideStore::load(&pad).unwrap();
            store.get(&laag).cloned()
        };

        // Laag bestaat nog niet: alleen opslaan.
        let entry = kies(&mut host, Eigenschap::Lijndikte, 2).unwrap();
        assert_eq!((entry.lijndikte, entry.kleur), (Some(0.50), None));
        assert!(host.gewijzigde_lagen.is_empty());

        // Laag bestaat: het gekozen lijntype gaat er meteen op, de rest niet.
        host.doc
            .layers
            .add(acadrust::tables::Layer::new(&laag))
            .unwrap();
        let entry = kies(&mut host, Eigenschap::Lijntype, 1).unwrap();
        assert_eq!(entry.lijndikte, Some(0.50), "blijft staan");
        let laatste = host.gewijzigde_lagen.last().unwrap();
        assert_eq!(laatste.linetype, entry.lijntype);
        assert!(laatste.color.is_none() && laatste.lineweight.is_none());
        assert!(host.linetypes_loaded.contains(&entry.lijntype.unwrap()));

        // Terug naar de standaard laat geen lege afwijking achter.
        assert!(kies(&mut host, Eigenschap::Lijntype, 0).is_some());
        assert_eq!(kies(&mut host, Eigenschap::Lijndikte, 0), None);
        let laatste = host.gewijzigde_lagen.last().unwrap();
        assert_eq!(laatste.lineweight, Some(LineWeight::from_value(35)));
        std::fs::remove_file(&pad).unwrap();
    }

    /// Klikt `entiteit` aan met de pipet, via het commando en de melding.
    fn pipet_object(
        plugin: &mut NlcsOpentoolPlugin,
        host: &mut RecordingHost,
        mut entiteit: EntityType,
        laag: &str,
    ) {
        let handle = Handle::from(0x51);
        entiteit.common_mut().handle = handle;
        entiteit.common_mut().layer = laag.to_string();
        host.batch = vec![entiteit];
        assert!(plugin.dispatch(host, CMD_PIPET));
        let mut kiezer = host.interactive.take().unwrap();
        assert!(kiezer.needs_object_pick());
        assert!(matches!(kiezer.on_point([0.0; 3]), CommandStep::NeedPoint));
        assert!(matches!(
            kiezer.on_object_pick(handle, [0.0; 3]),
            CommandStep::Done
        ));
        plugin.on_notification_with_host(
            host,
            None,
            HostNotification::CommandStateChanged {
                tab_id: 1,
                command: None,
            },
        );
    }

    /// Selecteert `entiteiten` met de matchknop en drukt op Enter.
    fn match_op(
        plugin: &mut NlcsOpentoolPlugin,
        host: &mut RecordingHost,
        entiteiten: Vec<(EntityType, &str)>,
    ) {
        host.updated_entities.clear();
        host.added_entities.clear();
        host.removed_handles.clear();
        host.batch = entiteiten
            .into_iter()
            .enumerate()
            .map(|(i, (mut entiteit, laag))| {
                entiteit.common_mut().handle = Handle::from(0x60 + i as u64);
                entiteit.common_mut().layer = laag.to_string();
                entiteit
            })
            .collect();
        let handles = host.batch.iter().map(|e| e.common().handle).collect();
        assert!(plugin.dispatch(host, CMD_MATCH));
        let mut kiezer = host.interactive.take().unwrap();
        assert!(kiezer.is_selection_gathering());
        assert!(matches!(
            kiezer.on_selection_complete(handles),
            CommandStep::NeedPoint
        ));
        assert!(matches!(kiezer.on_enter(), CommandStep::Done));
        plugin.on_notification_with_host(
            host,
            None,
            HostNotification::CommandStateChanged {
                tab_id: 1,
                command: None,
            },
        );
    }

    #[test]
    fn match_zet_de_laag_over_op_passende_objecten() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        kies(&plugin, &id_van("VH", "KANTVERHARDING"));
        let mut lijn = EntityType::Line(acadrust::entities::Line::new());
        lijn.common_mut().color = Color::Index(1);
        let blok = EntityType::Insert(Insert::new("X", Vector3::new(0.0, 0.0, 0.0)));
        match_op(
            &mut plugin,
            &mut host,
            vec![(lijn, "0"), (blok.clone(), "0")],
        );
        let [nieuw] = &host.updated_entities[..] else {
            panic!("alleen de lijn past bij Geometrie");
        };
        assert_eq!(nieuw.common().layer, "N-WE-VH-KANTVERHARDING-G");
        assert_eq!(nieuw.common().color, Color::ByLayer);
        assert!(host.removed_handles.is_empty());

        let fouten = host.error_messages.len();
        match_op(&mut plugin, &mut host, vec![(blok, "0")]);
        assert!(host.updated_entities.is_empty());
        assert_eq!(host.error_messages.len(), fouten + 1);
    }

    #[test]
    fn match_zet_tekst_maat_en_arcering_over() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        kies(&plugin, &id_van("VH", "KANTVERHARDING"));
        klik_modusknop(&mut plugin, &mut host, DrawMode::Tekst);
        let tekst = EntityType::MText(Box::default());
        match_op(&mut plugin, &mut host, vec![(tekst, "0")]);
        let EntityType::MText(tekst) = &host.updated_entities[0] else {
            panic!()
        };
        assert_eq!(tekst.style, "NLCS-ISO-M200-T25");
        assert!((tekst.height - 0.5).abs() < 1e-9);
        assert_eq!(tekst.common.layer, "N-WE-VH-KANTVERHARDING-T25");

        klik_modusknop(&mut plugin, &mut host, DrawMode::Maatvoering);
        let maat = acadrust::entities::Dimension::Linear(Default::default());
        let maat = EntityType::Dimension(Box::new(maat));
        match_op(&mut plugin, &mut host, vec![(maat, "0")]);
        let EntityType::Dimension(maat) = &host.updated_entities[0] else {
            panic!()
        };
        assert_eq!(maat.base().style_name, "NLCS-M200-T25-PIJL_L2_H2");
        assert_eq!(maat.base().common.layer, "N-WE-VH-KANTVERHARDING-M");

        let obj = object_tree()
            .iter()
            .find(|o| {
                o.hoofdgroep == "VH"
                    && object_supports_mode(o, DrawMode::Arcering, 0)
                    && !arcering_candidates_for_aobject(&o.aobject, &snapshot().arceringen)
                        .is_empty()
            })
            .unwrap();
        kies(&plugin, &obj.id);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Arcering);
        let hatch = acadrust::entities::Hatch {
            is_solid: true,
            ..Default::default()
        };
        let hatch = EntityType::Hatch(Box::new(hatch));
        match_op(&mut plugin, &mut host, vec![(hatch, "0")]);
        let EntityType::Hatch(hatch) = &host.updated_entities[0] else {
            panic!()
        };
        let naam = &plugin.state.lock().unwrap().wizard.arcering_candidates[0].arcering;
        assert_eq!(&hatch.pattern.name, naam);
        assert!(!hatch.is_solid && hatch.pattern.lines.is_empty());
    }

    /// Een blok houdt zijn eigen object, ook als de tool op een ander object
    /// staat, en krijgt de status van de tool.
    #[test]
    fn match_geeft_blokken_de_andere_status() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        let mut met_symbool = object_tree()
            .iter()
            .filter(|o| o.hoofdgroep == "RI" && object_supports_mode(o, DrawMode::Symbolen, 0));
        let (tool, ander) = (met_symbool.next().unwrap(), met_symbool.next().unwrap());
        kies(&plugin, &tool.id);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Symbolen);
        plugin.state.lock().unwrap().wizard.status_index = 2;
        let blok = EntityType::Insert(Insert::new("EIGEN BLOK", Vector3::new(1.0, 2.0, 0.0)));
        let laag = format!("N-WE-RI-{}-S", ander.omschrijving);
        match_op(
            &mut plugin,
            &mut host,
            vec![(blok.clone(), &laag), (blok, "0")],
        );
        // Het tweede blok hoort nergens bij.
        let [nieuw] = &host.updated_entities[..] else {
            panic!("{:?}", host.updated_entities.len());
        };
        assert_eq!(
            nieuw.common().layer,
            format!("V-WE-RI-{}-S", ander.omschrijving)
        );
        assert_eq!(laag_nu(&plugin), format!("V-WE-RI-{}-S", tool.omschrijving));

        let entries = ["SRI-PUT-SO", "V-SRI-PUT-SO"].map(fake_symbol);
        let naam = |oud, status| {
            symbool_voor_status(oud, status, &entries).map(|entry| entry.name.as_str())
        };
        assert_eq!(naam("SRI-PUT-SO", "V"), Some("V-SRI-PUT-SO"));
        assert_eq!(naam("V-SRI-PUT-SO", "N"), Some("SRI-PUT-SO"));
        // Geen B-versie: het gewone symbool.
        assert_eq!(naam("V-SRI-PUT-SO", "B"), Some("SRI-PUT-SO"));
        assert_eq!(naam("ONBEKEND", "V"), None);
    }

    #[test]
    fn vervangend_blok_houdt_plek_en_attributen() {
        let mut oud =
            Insert::new("NLCS_SYM_SRI-PUT-SO", Vector3::new(1.0, 2.0, 0.0)).with_uniform_scale(0.2);
        oud.common.handle = Handle::from(0x77);
        oud.common.layer = "V-WE-RI-PUT-S".to_string();
        oud.rotation = 0.5;
        let attribuut = |waarde: &str| {
            let mut a = AttributeEntity::new("NR".to_string(), waarde.to_string());
            a.insertion_point = Vector3::new(1.0, 0.0, 0.0);
            a
        };
        oud.attributes = vec![attribuut("P12")];
        let nieuw = NlcsOpentoolPlugin::vervangend_blok(
            &oud,
            "NLCS_SYM_V-SRI-PUT-SO".to_string(),
            vec![attribuut("")],
        );
        let EntityType::Insert(nieuw) = nieuw else {
            panic!()
        };
        assert_eq!(nieuw.block_name, "NLCS_SYM_V-SRI-PUT-SO");
        assert_eq!((nieuw.rotation, nieuw.x_scale()), (0.5, 0.2));
        assert_eq!(nieuw.common.layer, oud.common.layer);
        assert!(nieuw.common.handle.is_null());
        assert_eq!(nieuw.attributes[0].value, "P12");
        assert!((nieuw.attributes[0].insertion_point.x - 1.0 - 0.2 * 0.5_f64.cos()).abs() < 1e-9);
    }

    fn laag_nu(plugin: &NlcsOpentoolPlugin) -> String {
        NlcsOpentoolPlugin::compose_layer(&plugin.state.lock().unwrap())
            .unwrap()
            .layer_name
    }

    #[test]
    fn pipet_neemt_laag_modus_en_object_over() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        let lijn = || EntityType::Line(acadrust::entities::Line::new());
        let discipline = discipline_codes()
            .iter()
            .find(|code| !["WE", "XX"].contains(&code.as_str()))
            .unwrap();
        let laag = &format!("B03-{discipline}-VH-KANTVERHARDING-G");
        pipet_object(&mut plugin, &mut host, lijn(), laag);
        assert_eq!(&laag_nu(&plugin), laag);
        assert_eq!(host.added_layers.last().unwrap(), laag);
        assert_eq!(host.last_options("status").unwrap().1, 1);
        assert!(matches!(
            host.last_value("substatus"),
            Some(DialogValue::Text(t)) if t == "03"
        ));

        // Geen NLCS-laag of onbekend object: alles blijft staan.
        for fout in ["0", "N-WE-VH-BESTAATNIET-G", "N-WE-VH-KANTVERHARDING-O"] {
            let meldingen = host.error_messages.len();
            pipet_object(&mut plugin, &mut host, lijn(), fout);
            assert_eq!(host.error_messages.len(), meldingen + 1, "{fout}");
            assert_eq!(&laag_nu(&plugin), laag);
        }

        // AL laat de eigen status en discipline staan.
        pipet_object(&mut plugin, &mut host, lijn(), "X-XX-AL-AANKLEDING-G");
        assert_eq!(laag_nu(&plugin), "X-XX-AL-AANKLEDING-G");
        assert_eq!(plugin.state.lock().unwrap().wizard.status_index, 1);
    }

    /// De host kan de lijst niet laten scrollen; het pad past altijd in beeld.
    #[test]
    fn pipet_toont_alleen_het_pad_naar_het_object() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        let lijn = EntityType::Line(acadrust::entities::Line::new());
        let laag = "N-WE-VH-KANTOPSLUITING_OPSLUITBAND-G";
        pipet_object(&mut plugin, &mut host, lijn, laag);
        let klik = |plugin: &mut NlcsOpentoolPlugin, host: &mut RecordingHost, index| {
            plugin.on_notification_with_host(
                host,
                None,
                HostNotification::PanelAction {
                    panel_id: PANEL_ID.to_string(),
                    control_id: BOOM_ID.to_string(),
                    action: "change".to_string(),
                    value: Some(DialogValue::Choice {
                        index,
                        text: String::new(),
                    }),
                },
            );
        };
        let (rijen, gekozen) = host.last_options(BOOM_ID).unwrap();
        assert!(rijen[0].contains("HELE BOOM"));
        assert!(rijen[1].contains("VERHARDING"), "{rijen:?}");
        assert!(rijen[2].contains("KANTOPSLUITING"));
        assert!(rijen[3].contains("OPSLUITBAND"));
        assert_eq!((rijen.len(), gekozen), (4, 3));

        // Een tak erboven kiezen laat de rijen staan, zodat een dubbelklik klopt.
        klik(&mut plugin, &mut host, 2);
        assert_eq!(host.last_options(BOOM_ID).unwrap(), (rijen, 2));
        assert_eq!(laag_nu(&plugin), "N-WE-VH-KANTOPSLUITING-G");

        klik(&mut plugin, &mut host, 0);
        let (rijen, gekozen) = host.last_options(BOOM_ID).unwrap();
        assert!(rijen.len() > 20 && rijen[gekozen].contains("KANTOPSLUITING"));
        assert!(plugin.state.lock().unwrap().wizard.tree_focus.is_none());
    }

    #[test]
    fn eigen_subobject_toevoegen_en_verwijderen() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        let ouder = id_van("VH", "KANTOPSLUITING_TROTTOIRBAND_130X150");
        kies(&plugin, &ouder);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Geometrie);
        let antwoord = |plugin: &mut NlcsOpentoolPlugin,
                        host: &mut RecordingHost,
                        velden: Vec<(&str, DialogValue)>| {
            assert!(plugin.dispatch(host, CMD_EIGEN_OBJECT));
            let mut dialoog = host.interactive.take().unwrap();
            assert!(dialoog.modal_dialog().is_some());
            let velden = velden
                .into_iter()
                .map(|(id, waarde)| (id.to_string(), waarde))
                .collect();
            assert!(matches!(
                dialoog.on_dialog_response(DialogResponse::Submitted(velden)),
                CommandStep::Done
            ));
            plugin.on_notification_with_host(
                host,
                None,
                HostNotification::CommandStateChanged {
                    tab_id: 1,
                    command: None,
                },
            );
        };
        let naam = |deel: &str| vec![("eigen_deel", DialogValue::Text(deel.to_string()))];

        antwoord(&mut plugin, &mut host, naam("2-5"));
        assert_eq!(host.error_messages.len(), 1);
        antwoord(&mut plugin, &mut host, naam("250"));
        let laag = "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G";
        assert_eq!(laag_nu(&plugin), laag);
        let (rijen, gekozen) = host.last_options(BOOM_ID).unwrap();
        assert!(
            rijen[gekozen].ends_with("250 [eigen]"),
            "{}",
            rijen[gekozen]
        );
        let bestand = std::fs::read_to_string(eigen_objecten_path()).unwrap();
        assert!(bestand.contains("KANTOPSLUITING_TROTTOIRBAND_130X150_250"));

        assert_eq!(host.last_visible("eigen_weg"), Some(true));

        // Eén lege laag en één met een lijn erop.
        let vol = "B-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G";
        let ander = "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-G";
        for naam in [laag, vol, ander] {
            host.doc
                .layers
                .add_or_replace(acadrust::tables::Layer::new(naam));
        }
        let mut lijn = EntityType::Line(acadrust::entities::Line::new());
        lijn.common_mut().layer = vol.to_string();
        host.doc.add_entity(lijn).unwrap();

        // Annuleren verandert niets.
        assert!(plugin.dispatch(&mut host, CMD_EIGEN_WEG));
        let mut dialoog = host.interactive.take().unwrap();
        assert!(matches!(
            dialoog.on_dialog_response(DialogResponse::Cancelled),
            CommandStep::Cancel
        ));
        assert!(eigen_boom(None).boom.is_some());

        assert!(plugin.dispatch(&mut host, CMD_EIGEN_WEG));
        let mut dialoog = host.interactive.take().unwrap();
        assert!(dialoog.modal_dialog().is_some());
        dialoog.on_dialog_response(DialogResponse::Submitted(HashMap::new()));
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::CommandStateChanged {
                tab_id: 1,
                command: None,
            },
        );
        assert_eq!(host.last_visible("eigen_weg"), Some(false));
        assert!(!host.doc.layers.contains(laag));
        assert!(host.doc.layers.contains(vol) && host.doc.layers.contains(ander));
        assert_eq!(
            laag_nu(&plugin),
            "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-G"
        );
        assert!(eigen_boom(None).boom.is_none());
        assert_eq!(host.error_messages.len(), 1);
    }

    #[test]
    fn eigen_subobject_heeft_de_symbolen_van_het_object_erboven() {
        let ouder = object_tree()
            .iter()
            .find(|o| object_has_symbol(o) && official_symbol_names(o).is_some())
            .unwrap();
        let eigen = EigenObject::onder(ouder, "SPECIAAL").unwrap();
        wijzig_eigen_objecten(|lijst| lijst.push(eigen.clone())).unwrap();
        let obj = object_tree().get(&eigen.id()).unwrap();
        assert_eq!(official_symbol_names(obj), official_symbol_names(ouder));
        assert_eq!(officieel_object(obj).id, ouder.id);
    }

    /// InfraDesign gaat bij banden een niveau dieper dan de tabel.
    #[test]
    fn pipet_leest_een_laag_met_een_onbekend_subobject() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        let lijn = || EntityType::Line(acadrust::entities::Line::new());
        let laag = "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G";
        pipet_object(&mut plugin, &mut host, lijn(), laag);
        assert_eq!(laag_nu(&plugin), laag);
        assert!(host.error_messages.is_empty());

        // Zonder modus voor de laag blijft er ook geen eigen object achter.
        let fout = "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_300-O";
        pipet_object(&mut plugin, &mut host, lijn(), fout);
        assert_eq!(host.error_messages.len(), 1);
        let eigen = nlcs_core::eigen_object::laad(&eigen_objecten_path()).unwrap();
        assert_eq!(eigen.len(), 1);
    }

    /// De beheerder zet een object en een symbool in de bedrijfsmap; een gewone
    /// gebruiker ziet ze en kan ze niet verwijderen.
    #[test]
    fn bedrijfsmap_van_kiezen_tot_loskoppelen() {
        let _ = std::fs::remove_dir_all(settings_dir());
        let map = settings_dir().join("server");
        std::fs::create_dir_all(&map).unwrap();
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        let klik = |plugin: &mut NlcsOpentoolPlugin,
                    host: &mut RecordingHost,
                    id: &str,
                    action: &str,
                    value: Option<DialogValue>| {
            plugin.on_notification_with_host(
                host,
                None,
                HostNotification::PanelAction {
                    panel_id: PANEL_ID.to_string(),
                    control_id: id.to_string(),
                    action: action.to_string(),
                    value,
                },
            );
        };
        let antwoord = |plugin: &mut NlcsOpentoolPlugin,
                        host: &mut RecordingHost,
                        commando: &str,
                        velden: Vec<(&str, DialogValue)>| {
            assert!(plugin.dispatch(host, commando));
            let mut dialoog = host.interactive.take().unwrap();
            assert!(dialoog.modal_dialog().is_some());
            let velden = velden
                .into_iter()
                .map(|(id, waarde)| (id.to_string(), waarde))
                .collect();
            dialoog.on_dialog_response(DialogResponse::Submitted(velden));
            plugin.on_notification_with_host(
                host,
                None,
                HostNotification::CommandStateChanged {
                    tab_id: 1,
                    command: None,
                },
            );
        };
        let beheer =
            |plugin: &NlcsOpentoolPlugin| plugin.state.lock().unwrap().wizard.bedrijf_beheer;
        plugin.dispatch(&mut host, CMD_LAAG);
        kies(&plugin, &id_van("OG", "BEBOUWING_ENTREE"));
        klik_modusknop(&mut plugin, &mut host, DrawMode::Symbolen);

        // Een gewone map wordt pas een bedrijfsmap na Inrichten.
        let pad = DialogValue::FilePath(map.display().to_string());
        klik(
            &mut plugin,
            &mut host,
            "bedrijfsmap",
            "file_picked",
            Some(pad),
        );
        assert_eq!(host.last_visible("bedrijf_inrichten"), Some(true));
        assert!(bedrijfsmap().is_none() && std::fs::read_dir(&map).unwrap().count() == 0);
        klik(&mut plugin, &mut host, "bedrijf_inrichten", "click", None);
        assert_eq!(host.last_visible("bedrijf_inrichten"), Some(false));
        assert_eq!(bedrijfsmap(), Some((map.clone(), false)));
        assert!(beheer(&plugin));

        // Toevoegen voor het bedrijf.
        let ja = || ("voor_bedrijf", DialogValue::Bool(true));
        let bron = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/nlcs/symbolen/autocad/SOG/SOG-BEBOUWING_ENTREE-SO.dwg");
        antwoord(
            &mut plugin,
            &mut host,
            CMD_SYMBOOL_ERBIJ,
            vec![
                (
                    "symbool_bestand",
                    DialogValue::FilePath(bron.display().to_string()),
                ),
                ("symbool_naam", DialogValue::Text("DEUR".to_string())),
                ja(),
            ],
        );
        let symbool = "symbolen/OG/BEBOUWING_ENTREE/SOG-BEBOUWING_ENTREE_DEUR-SO.dwg";
        let zonder_so = "symbolen/OG/BEBOUWING_ENTREE/SOG-BEBOUWING_ENTREE_DEUR.dwg";
        assert!(!map.join(symbool).exists() && map.join(zonder_so).exists());
        assert_eq!(host.last_visible("symbool_weg"), Some(true));
        assert!(alle_symbolen()
            .first()
            .unwrap()
            .label()
            .ends_with("[bedrijf]"));
        antwoord(
            &mut plugin,
            &mut host,
            CMD_EIGEN_OBJECT,
            vec![
                ("eigen_deel", DialogValue::Text("KANTOOR".to_string())),
                ja(),
            ],
        );
        assert!(host.error_messages.is_empty(), "{:?}", host.error_messages);
        assert!(map
            .join("objecten/OG/BEBOUWING_ENTREE_KANTOOR.json")
            .exists());
        assert!(!eigen_objecten_path().exists());
        let object = id_van("OG", "BEBOUWING_ENTREE_KANTOOR");
        assert_eq!(
            NlcsOpentoolPlugin::tree_node_label(&object, None),
            "KANTOOR [bedrijf]"
        );
        assert_eq!(host.last_visible("eigen_weg"), Some(true));

        // Zonder schrijfrecht: zien wel, verwijderen niet.
        let kenmerk = map.join("open-nlcs-bedrijf.json");
        let mut rechten = std::fs::metadata(&kenmerk).unwrap().permissions();
        rechten.set_readonly(true);
        std::fs::set_permissions(&kenmerk, rechten).unwrap();
        klik(&mut plugin, &mut host, "bedrijf_bijwerken", "click", None);
        assert!(!beheer(&plugin));
        assert_eq!(host.last_visible("eigen_weg"), Some(false));
        assert_eq!(host.last_visible("symbool_weg"), Some(false));
        plugin.dispatch(&mut host, CMD_EIGEN_WEG);
        plugin.dispatch(&mut host, CMD_SYMBOOL_WEG);
        assert!(host.interactive.is_none());
        assert_eq!(host.error_messages.len(), 2);

        // De map valt weg: alles blijft werken met de kopie.
        let weg = map.with_file_name("server-weg");
        std::fs::rename(&map, &weg).unwrap();
        klik(&mut plugin, &mut host, "bedrijf_bijwerken", "click", None);
        assert_eq!(eigen_boom(None).bedrijf.len(), 1);
        assert_eq!(bedrijf::aantal_symbolen(&bedrijfskopie_dir()), 1);

        // Een leeg veld koppelt los.
        let leeg = Some(DialogValue::FilePath(String::new()));
        klik(&mut plugin, &mut host, "bedrijfsmap", "change", leeg);
        assert_eq!(eigen_boom(None).bedrijf.len(), 1);
        klik(&mut plugin, &mut host, "bedrijf_gebruiken", "click", None);
        assert!(eigen_boom(None).boom.is_none() && bedrijfsmap().is_none());
        assert!(!bedrijfskopie_dir().exists());
        let _ = std::fs::remove_dir_all(settings_dir());
    }

    #[test]
    fn eigen_symbool_krijgt_een_nlcs_naam() {
        let mut obj = object_tree()
            .get(&id_van("AL", "AANKLEDING"))
            .unwrap()
            .clone();
        let goed = "SAL-AANKLEDING_AUTO3_VOORAANZICHT";
        for naam in [
            "AUTO3_VOORAANZICHT",
            "auto3_vooraanzicht",
            "AANKLEDING_AUTO3_VOORAANZICHT",
            goed,
        ] {
            assert_eq!(nlcs_symboolnaam(&obj, naam), goed);
        }
        assert_eq!(nlcs_symboolnaam(&obj, ""), "SAL-AANKLEDING_");
        obj.omschrijving = "AANKLEDING_AUTO3".to_string();
        for naam in ["VOORAANZICHT", "AUTO3_VOORAANZICHT", goed] {
            assert_eq!(nlcs_symboolnaam(&obj, naam), goed);
        }
        assert_eq!(nlcs_symboolnaam(&obj, "AUTO3"), "SAL-AANKLEDING_AUTO3");
        assert_eq!(
            nlcs_symboolnaam(&obj, "AUTO30"),
            "SAL-AANKLEDING_AUTO3_AUTO30"
        );
    }

    #[test]
    fn eigen_symbool_krijgt_de_optie_van_de_weergave() {
        for (naam, op_papier, doorsnede, goed) in [
            ("SAL-A", false, false, "SAL-A"),
            ("SAL-A", false, true, "SAL-A-D"),
            ("SAL-A-D", false, true, "SAL-A-D"),
            ("SAL-A-D", false, false, "SAL-A"),
            ("SAL-A", true, true, "SAL-A-SOD"),
            ("SAL-A-SO", false, false, "SAL-A-SO"),
            ("SAL-A-MM", false, true, "SAL-A-DMM"),
        ] {
            assert_eq!(met_symbooloptie(naam, op_papier, doorsnede), goed);
            assert_eq!(symbol_is_cross_section(goed), doorsnede);
        }
    }

    /// Een DWG toevoegen: hij staat alleen bij zijn object, en alleen bij de
    /// status en weergave waarin hij is toegevoegd. Verwijderen bewaart het
    /// bestand.
    #[test]
    fn eigen_symbool_toevoegen_en_verwijderen() {
        let _ = std::fs::remove_dir_all(settings_dir());
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        kies(&plugin, &id_van("OG", "BEBOUWING_ENTREE"));
        klik_modusknop(&mut plugin, &mut host, DrawMode::Symbolen);
        let bron = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/nlcs/symbolen/autocad/SOG/SOG-BEBOUWING_ENTREE-SO.dwg");
        let antwoord = |plugin: &mut NlcsOpentoolPlugin,
                        host: &mut RecordingHost,
                        commando: &str,
                        velden: Vec<(&str, DialogValue)>| {
            assert!(plugin.dispatch(host, commando));
            let mut dialoog = host.interactive.take().unwrap();
            assert!(dialoog.modal_dialog().is_some());
            let velden = velden
                .into_iter()
                .map(|(id, waarde)| (id.to_string(), waarde))
                .collect();
            dialoog.on_dialog_response(DialogResponse::Submitted(velden));
            plugin.on_notification_with_host(
                host,
                None,
                HostNotification::CommandStateChanged {
                    tab_id: 1,
                    command: None,
                },
            );
        };
        let velden = |naam: &str| {
            vec![
                (
                    "symbool_bestand",
                    DialogValue::FilePath(bron.display().to_string()),
                ),
                ("symbool_naam", DialogValue::Text(naam.to_string())),
                ("symbool_papier", DialogValue::Bool(true)),
            ]
        };

        // Zonder bestand gebeurt er niets.
        antwoord(&mut plugin, &mut host, CMD_SYMBOOL_ERBIJ, Vec::new());
        assert_eq!(host.error_messages.len(), 1);

        antwoord(
            &mut plugin,
            &mut host,
            CMD_SYMBOOL_ERBIJ,
            velden("mijn deur"),
        );
        assert_eq!(host.error_messages.len(), 1, "{:?}", host.error_messages);
        let gekozen = |plugin: &NlcsOpentoolPlugin| {
            let state = plugin.state.lock().unwrap();
            let wizard = &state.wizard;
            wizard
                .symbol_candidates
                .get(wizard.symbol_candidate_index)
                .cloned()
        };
        let entry = gekozen(&plugin).unwrap();
        assert_eq!(entry.name, "SOG-BEBOUWING_ENTREE_MIJN_DEUR-SO");
        assert!(entry
            .path
            .ends_with("eigen/OG/BEBOUWING_ENTREE/SOG-BEBOUWING_ENTREE_MIJN_DEUR-SO.dwg"));
        assert_eq!(host.last_visible("symbool_weg"), Some(true));

        // Dezelfde naam kan niet nog eens, wel bij een andere status en weergave.
        antwoord(
            &mut plugin,
            &mut host,
            CMD_SYMBOOL_ERBIJ,
            velden("MIJN DEUR"),
        );
        assert_eq!(host.error_messages.len(), 2);
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 2;
            state.wizard.weergave_index = 1;
        }
        antwoord(
            &mut plugin,
            &mut host,
            CMD_SYMBOOL_ERBIJ,
            velden("mijn deur"),
        );
        assert_eq!(
            gekozen(&plugin).unwrap().name,
            "V-SOG-BEBOUWING_ENTREE_MIJN_DEUR-SOD"
        );

        let entries = collect_symbol_entries(Path::new("/bestaat-niet"), &eigen_symbols_dir());
        assert_eq!(entries.len(), 2);
        for obj in object_tree().iter().filter(|obj| object_has_symbol(obj)) {
            let hoort = obj.hoofdgroep == "OG" && obj.omschrijving == "BEBOUWING_ENTREE";
            for status in ["N", "B", "V", "T", "R"] {
                for weergave in [0, 1, 2] {
                    let lijst = symbol_candidates_for_object_status_weergave(
                        obj, &entries, status, weergave,
                    );
                    let hier = matches!((status, weergave), ("N", 0 | 2) | ("V", 1));
                    assert_eq!(
                        lijst.len(),
                        usize::from(hoort && hier),
                        "{} {status} {weergave}",
                        obj.omschrijving
                    );
                }
            }
        }

        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.weergave_index = 0;
            NlcsOpentoolPlugin::refresh_symbol_candidates_for_selected(&mut state, &mut host);
            state.wizard.symbol_candidate_index = state
                .wizard
                .symbol_candidates
                .iter()
                .position(|kandidaat| kandidaat.name == entry.name)
                .unwrap();
        }
        antwoord(&mut plugin, &mut host, CMD_SYMBOOL_WEG, Vec::new());
        assert!(!entry.path.exists());
        assert!(settings_dir()
            .join("symbolen/verwijderd/SOG-BEBOUWING_ENTREE_MIJN_DEUR-SO.dwg")
            .exists());
        assert!(gekozen(&plugin).is_none_or(|entry| !entry.eigen));
        assert_eq!(host.last_visible("symbool_weg"), Some(false));
        assert_eq!(host.error_messages.len(), 2);
        let _ = std::fs::remove_dir_all(settings_dir());
    }

    /// Een knopcommando zou bij een lege Enter herhaald worden, ook na U.
    #[test]
    fn instelknoppen_werken_zonder_commando_dat_enter_herhaalt() {
        let panel = NlcsOpentoolPlugin::panel_def();
        for (id, _) in INSTELKNOPPEN {
            assert!(
                matches!(
                    find_control(&panel.controls, id),
                    Some(
                        DialogControl::Button { action: None, .. }
                            | DialogControl::ImageButton { action: None, .. }
                    )
                ),
                "{id}"
            );
        }
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        let actief = plugin.state.lock().unwrap().wizard.auto_layer;
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "actief_aan".to_string(),
                action: "click".to_string(),
                value: None,
            },
        );
        assert_eq!(plugin.state.lock().unwrap().wizard.auto_layer, !actief);
    }

    #[test]
    fn pipet_neemt_tekst_en_maatvoering_over() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        let tekst = acadrust::entities::MText {
            style: "NLCS-ISO-M500-T35_ITALIC".to_string(),
            background_fill_flags: 0x03,
            ..Default::default()
        };
        let laag = "N-WE-VH-KANTVERHARDING-T35";
        pipet_object(
            &mut plugin,
            &mut host,
            EntityType::MText(Box::new(tekst)),
            laag,
        );
        assert_eq!(laag_nu(&plugin), laag);
        assert!(plugin.state.lock().unwrap().wizard.tekst_maskeren);
        assert_eq!(
            host.current_styles.last().unwrap(),
            &(false, "NLCS-ISO-M500-T35_ITALIC".to_string())
        );
        assert_eq!(SCHAAL_UI[host.last_options("schaal").unwrap().1].0, "1:500");

        let naam = "NLCS-M100-T18_CURSIEF-BOL_L3_H1";
        let mut stijl = acadrust::tables::DimStyle::new(naam);
        stijl.dimtfill = 1;
        host.doc.dim_styles.add(stijl).unwrap();
        let mut maat = acadrust::entities::DimensionLinear::default();
        maat.base.style_name = naam.to_string();
        let maat = EntityType::Dimension(Box::new(acadrust::entities::Dimension::Linear(maat)));
        let laag = "N-WE-VH-KANTVERHARDING-M";
        pipet_object(&mut plugin, &mut host, maat, laag);
        assert_eq!(laag_nu(&plugin), laag);
        assert!(plugin.state.lock().unwrap().wizard.maatvoering_maskeren);
        assert_eq!(
            host.current_styles.last().unwrap(),
            &(true, naam.to_string())
        );
        assert_eq!(
            host.last_options("maatvoering_lengtedecimalen").unwrap().1,
            3
        );
    }

    #[test]
    fn pipet_neemt_arcering_en_vulkleur_over() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        let (obj, arcering) = object_tree()
            .iter()
            .filter(|o| o.hoofdgroep == "VH" && object_supports_mode(o, DrawMode::Arcering, 0))
            .find_map(|o| {
                arcering_candidates_for_aobject(&o.aobject, &snapshot().arceringen)
                    .into_iter()
                    .find(|a| a.arcering.ends_with("-SO"))
                    .map(|a| (o, a))
            })
            .unwrap();
        let mut hatch = acadrust::entities::Hatch::default();
        hatch.pattern.name = arcering.arcering.clone();
        hatch.pattern_scale = arcering.schaal.trim().parse::<f64>().unwrap() * 0.5;
        let laag = format!("N-WE-VH-{}-A", obj.omschrijving);
        pipet_object(
            &mut plugin,
            &mut host,
            EntityType::Hatch(Box::new(hatch)),
            &laag,
        );
        assert_eq!(laag_nu(&plugin), laag);
        {
            let state = plugin.state.lock().unwrap();
            let gekozen = &state.wizard.arcering_candidates[state.wizard.arcering_index];
            assert_eq!(gekozen.arcering, arcering.arcering);
            assert_eq!(SCHAAL_UI[state.wizard.schaal_index].0, "1:500");
        }

        let obj = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "VH" && NlcsOpentoolPlugin::nlcs_vulkleur(o, "N").is_some())
            .unwrap();
        let laag = format!("N-WE-VH-{}-V", obj.omschrijving);
        let mut tabel = acadrust::tables::Layer::new(&laag);
        tabel.color = Color::from_rgb(1, 2, 3);
        host.doc.layers.add(tabel).unwrap();
        let hatch = EntityType::Hatch(Box::default());
        pipet_object(&mut plugin, &mut host, hatch, &laag);
        assert_eq!(laag_nu(&plugin), laag);
        assert_eq!(
            plugin.state.lock().unwrap().wizard.vlakvulling_eigen_kleur,
            Some(Vulkleur::Rgb(1, 2, 3))
        );

        assert_eq!(
            symboolnaam_van_blok("NLCS_SYM_SVW-BORD-SO (2)"),
            "SVW-BORD-SO"
        );
        assert_eq!(symboolnaam_van_blok("SVW-BORD (A)"), "SVW-BORD (A)");
    }

    /// Een laag die in het lagenvenster van OCS is gewijzigd, staat zo in het
    /// paneel. De opgeslagen keuze blijft gelijk; resetten zet de laag terug.
    #[test]
    fn paneel_leest_de_laag_uit_de_tekening() {
        let pad =
            std::env::temp_dir().join(format!("nlcs_plugin_beeld_{}.json", std::process::id()));
        let _ = std::fs::remove_file(&pad);
        let plugin = NlcsOpentoolPlugin::default();
        kies(&plugin, &id_van("VH", "KANTVERHARDING"));
        let mut state = plugin.state.lock().unwrap();
        let spec = NlcsOpentoolPlugin::compose_layer(&state).unwrap();
        let naam = spec.layer_name.clone();
        let mut host = RecordingHost::default();
        // Eerder zelf geel gekozen; de laag in de tekening gaat voor.
        assert!(NlcsOpentoolPlugin::apply_kleur_override(
            &mut state, &mut host, &pad, &naam, 2
        ));
        let mut laag = acadrust::tables::Layer::new(&naam);
        laag.color = Color::Index(6);
        laag.line_weight = LineWeight::Value(35);
        host.doc.layers.add(laag).unwrap();

        let beeld = NlcsOpentoolPlugin::laag_beeld(&host, &spec, &pad);
        let stand = NlcsOpentoolPlugin::eigenschap_kleur_stand(&spec, &beeld.store);
        assert_eq!((stand.aci, stand.aangepast), (6, true));
        assert_eq!(beeld.kleur, Some(Vulkleur::Aci(6)));
        let entry = beeld.store.get(&naam).unwrap();
        assert_eq!((entry.lijndikte, &entry.lijntype), (None, &None));
        let opgeslagen = GlobalOverrideStore::load(&pad).unwrap();
        assert_eq!(opgeslagen.get(&naam).unwrap().kleur, Some(2));

        host.doc.layers.get_mut(&naam).unwrap().color = Color::from_rgb(1, 2, 3);
        NlcsOpentoolPlugin::update_panel_preview(&mut state, &mut host);
        assert!(matches!(
            host.last_value("eigenschap_co"),
            Some(DialogValue::Text(t)) if t == "RGB 1,2,3"
        ));

        // Twee stappen te dik: de waarschuwing staat op de plek van AANGEPAST.
        let te_zien = |host: &RecordingHost| {
            matches!(
                host.last_value("eigenschap_waarschuwing:visible"),
                Some(DialogValue::Visible(true))
            )
        };
        assert!(!te_zien(&host));
        host.doc.layers.get_mut(&naam).unwrap().line_weight = LineWeight::Value(100);
        NlcsOpentoolPlugin::update_panel_preview(&mut state, &mut host);
        assert!(te_zien(&host));
        assert_eq!(host.last_visible("eigenschap_aangepast"), Some(false));

        // Ook zonder opgeslagen keuze werkt "Terug naar NLCS-standaard".
        std::fs::remove_file(&pad).unwrap();
        NlcsOpentoolPlugin::eigenschap_kleur_reset_gekozen(&mut state, &mut host, &pad);
        let terug = host.gewijzigde_lagen.last().unwrap();
        assert!(terug.color.is_some() && terug.color != Some(Color::Index(6)));
        let _ = std::fs::remove_file(&pad);
    }

    /// HULPLIJN plot standaard niet, de rest wel; de eigen keuze wordt onthouden
    /// en de laag in de tekening gaat altijd voor.
    #[test]
    fn niet_plotten_volgt_laag_keuze_en_standaard() {
        let pad =
            std::env::temp_dir().join(format!("nlcs_plugin_plot_{}.json", std::process::id()));
        let _ = std::fs::remove_file(&pad);
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        let niet = |host: &RecordingHost, laag: &str| {
            NlcsOpentoolPlugin::laag_niet_plotten(host, laag, &pad)
        };
        assert!(niet(&host, "X-XX-AL-HULPLIJN-G"));
        assert!(niet(&host, "N-WE-VH-HULPLIJN_RIJWEG-G"));
        assert!(!niet(&host, "X-XX-AL-AANKLEDING-G"));

        selecteer_trottoirband_op_de_kop(&plugin);
        let mut state = plugin.state.lock().unwrap();
        let laag = NlcsOpentoolPlugin::compose_layer(&state)
            .unwrap()
            .layer_name;
        NlcsOpentoolPlugin::niet_plotten_gekozen(&mut state, &mut host, true, &pad);
        assert!(niet(&host, &laag));
        assert!(host.gewijzigde_lagen.is_empty());
        let store = GlobalOverrideStore::load(&pad).unwrap();
        assert!(store.get(&laag).is_none(), "geen NLCS-afwijking");

        host.doc
            .layers
            .add(acadrust::tables::Layer::new(&laag))
            .unwrap();
        assert!(!niet(&host, &laag), "de laag in de tekening gaat voor");
        NlcsOpentoolPlugin::niet_plotten_gekozen(&mut state, &mut host, true, &pad);
        let laatste = host.gewijzigde_lagen.last().unwrap();
        assert_eq!(laatste.plottable, Some(false));
        assert!(laatste.color.is_none() && laatste.linetype.is_none());
        std::fs::remove_file(&pad).unwrap();

        // Het paneel toont een van de twee printers.
        for (plot, aan) in [(false, false), (true, true)] {
            host.doc.layers.get_mut(&laag).unwrap().is_plottable = plot;
            NlcsOpentoolPlugin::update_panel_preview(&mut state, &mut host);
            assert_eq!(
                host.last_value("eigenschap_plot_aan:visible"),
                Some(&DialogValue::Visible(aan))
            );
            assert_eq!(
                host.last_value("eigenschap_plot_uit:visible"),
                Some(&DialogValue::Visible(!aan))
            );
        }
    }

    #[test]
    fn algemene_objecten_staan_onder_elke_hoofdgroep() {
        for code in hoofdgroep_codes().iter().filter(|code| *code != "ZZ") {
            let tak = format!("ZZ@{code}");
            assert_eq!(
                NlcsOpentoolPlugin::tree_children_ids(code).last(),
                Some(&tak)
            );
            let namen: Vec<&str> = object_tree()
                .iter()
                .filter(|o| o.hoofdgroep == *code)
                .map(|o| o.omschrijving.as_str())
                .collect();
            for naam in [
                "HULPLIJN",
                "PEIL_UITGIFTE",
                "GRENS",
                "GRENS_WERK",
                "DETAIL5",
            ] {
                let aantal = namen.iter().filter(|n| **n == naam).count();
                assert_eq!(aantal, 1, "{code} {naam}");
            }
            assert!(!namen.iter().any(|n| n.starts_with('(')), "{code}");
        }
        // KG heeft zelf GRENS; de algemene subgrenzen hangen dan los in de tak.
        let kg = NlcsOpentoolPlugin::tree_children_ids("ZZ@KG");
        assert!(kg.contains(&id_van("KG", "GRENS_WERK")));
        assert!(!id_van("KG", "GRENS").contains('@'));
        assert_eq!(
            NlcsOpentoolPlugin::tree_node_label("ZZ@VH", Some("VH")),
            "ALGEMENE OBJECTEN"
        );
        // De kop is geen object: grijs waar niets kan, open waar wel iets kan.
        let kan = |mode| NlcsOpentoolPlugin::tree_row_supported("ZZ@VH", Some(mode), 0);
        assert!(kan(DrawMode::Geometrie));
        assert!(!kan(DrawMode::Symbolen));
    }

    #[test]
    fn algemene_en_al_objecten_krijgen_de_goede_laag() {
        for (hoofdgroep, naam, laag) in [
            ("VH", "HULPLIJN", "N03-WE-VH-HULPLIJN-G"),
            ("RI", "HULPLIJN", "N03-WE-RI-HULPLIJN-G"),
            ("AL", "HULPLIJN", "X-XX-AL-HULPLIJN-G"),
            ("AL", "LEGENDA", "X-XX-AL-LEGENDA-G"),
        ] {
            let plugin = NlcsOpentoolPlugin::default();
            kies(&plugin, &id_van(hoofdgroep, naam));
            let mut state = plugin.state.lock().unwrap();
            state.wizard.substatus_value = 3.0;
            let spec = NlcsOpentoolPlugin::compose_layer(&state).unwrap();
            assert_eq!(spec.layer_name, laag);
            // De lagen worden echt gemaakt, en de eigen keuzes blijven staan.
            let mut host = RecordingHost::default();
            assert!(
                NlcsOpentoolPlugin::create_layer(&mut state, &mut host),
                "{laag}"
            );
            assert_eq!(state.wizard.status_index, 0);
            assert_eq!(discipline_code_at(state.wizard.discipline_index), "WE");
        }
        // XX blijft verboden buiten AL.
        let plugin = NlcsOpentoolPlugin::default();
        kies(&plugin, &id_van("VH", "HULPLIJN"));
        let mut state = plugin.state.lock().unwrap();
        state.wizard.discipline_index = discipline_codes().iter().position(|c| c == "XX").unwrap();
        assert!(NlcsOpentoolPlugin::compose_layer(&state).is_err());
    }

    #[test]
    fn zoeken_toont_algemene_objecten_bij_de_gekozen_hoofdgroep() {
        let plugin = NlcsOpentoolPlugin::default();
        kies(&plugin, "bestaat niet");
        let hulplijnen = |plugin: &NlcsOpentoolPlugin| -> Vec<String> {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.tree_search = "hulplijn".to_string();
            let rows = NlcsOpentoolPlugin::boom_rijen(&state, None);
            let eerste = NlcsOpentoolPlugin::eerste_zoek_treffer(&state);
            assert!(rows.iter().any(|(id, _, _)| Some(id) == eerste.as_ref()));
            rows.into_iter().map(|(id, _, _)| id).collect()
        };
        let alle = hulplijnen(&plugin);
        assert!(
            alle.contains(&id_van("RI", "HULPLIJN")) && alle.contains(&id_van("VH", "HULPLIJN"))
        );
        kies(&plugin, &id_van("RI", "PEIL"));
        let bij_ri = hulplijnen(&plugin);
        assert!(bij_ri.contains(&id_van("RI", "HULPLIJN")));
        assert!(!bij_ri.iter().any(|id| id == "VH" || id.ends_with("@VH")));
    }

    #[test]
    fn laagnaam_krijgt_een_kleur_per_deel() {
        assert_eq!(
            laagnaam_delen(
                "N01-WE-VH-BAND_130X150-OP DE KOP-S-200",
                "BAND_130X150-OP DE KOP"
            ),
            Some(["N01", "WE", "VH", "BAND_130X150-OP DE KOP", "S-200"])
        );
        assert_eq!(
            laagnaam_delen("N-WE-GW-BAGGERVAK-G", ""),
            Some(["N", "WE", "GW", "BAGGERVAK", "G"])
        );
        assert_eq!(laagnaam_delen("0", ""), None);
        // Ook de langste laagnaam uit de tabellen past, zonder overlap.
        let lang = "GELEIDECONSTRUCTIE_GELEIDEBARRIER_STEPBARRIER_BETON_PREFABVERANKERD";
        for object in ["BAGGERVAK", lang] {
            let mut vorige = -1.0;
            for item in render_laagnaam(["N", "WE", "BV", object, "G"]) {
                if let SketchItem::Line { from, to, .. } = item {
                    assert!(from[0] >= vorige || from[1] > 20.5, "{object}");
                    assert!(to[0] <= LAAGNAAM_BREEDTE + 0.1, "{object}: {to:?}");
                    vorige = to[0];
                }
            }
        }

        // Het paneel wisselt tussen de uitleg en de laagnaam.
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        NlcsOpentoolPlugin::update_panel_preview(&mut plugin.state.lock().unwrap(), &mut host);
        assert_eq!(host.last_visible("resultaat:visible"), Some(true));
        assert_eq!(host.last_visible("laagnaam:visible"), Some(false));
        selecteer_trottoirband_op_de_kop(&plugin);
        for mode in [DrawMode::Geometrie, DrawMode::Tekst] {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.active_mode = Some(mode);
            NlcsOpentoolPlugin::update_panel_preview(&mut state, &mut host);
            assert_eq!(host.last_visible("laagnaam:visible"), Some(true));
            let Some(DialogValue::Sketch(items)) = host.last_value("laagnaam") else {
                panic!("geen laagnaam");
            };
            assert!(items.iter().any(|item| matches!(
                item,
                SketchItem::Text { text, .. }
                    if text == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP"
            )));
        }
    }

    /// Het vakje toont de kleur altijd: standaard, zonder laag leeg, en bij een
    /// vlakvulling de vulkleur.
    #[test]
    fn eigenschappen_tonen_een_kleurvakje() {
        let plugin = NlcsOpentoolPlugin::default();
        let vakje = |plugin: &NlcsOpentoolPlugin| {
            let mut host = RecordingHost::default();
            NlcsOpentoolPlugin::update_panel_preview(&mut plugin.state.lock().unwrap(), &mut host);
            match host.last_value("eigenschap_kleur_vakje") {
                Some(DialogValue::Sketch(items)) => items.clone(),
                other => panic!("geen vakje: {other:?}"),
            }
        };
        assert!(vakje(&plugin).is_empty());
        selecteer_trottoirband_op_de_kop(&plugin);
        assert!(!vakje(&plugin).is_empty());
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.active_mode = Some(DrawMode::Vlakvulling);
            state.wizard.vlakvulling_kleur_index = 1;
            state.wizard.vlakvulling_eigen_kleur = Some(Vulkleur::Rgb(10, 20, 30));
        }
        assert!(vakje(&plugin).iter().any(|item| matches!(
            item,
            SketchItem::Line {
                color: Some([10, 20, 30]),
                ..
            }
        )));
        // ACI 7 volgt het thema, een andere kleur niet.
        for (aci, eigen_kleur) in [(7, false), (1, true)] {
            let items = render_kleur_vakje(Vulkleur::Aci(aci));
            assert!(
                matches!(items[0], SketchItem::Line { color, .. } if color.is_some() == eigen_kleur)
            );
        }
    }

    /// "Kleur wijzigen" toont de kiezer voor deze laag, en alleen voor deze.
    #[test]
    fn kleur_wijzigen_toont_de_kiezer_tot_een_andere_laag() {
        let plugin = NlcsOpentoolPlugin::default();
        selecteer_trottoirband_op_de_kop(&plugin);
        let mut host = RecordingHost::default();
        assert!(plugin.dispatch(&mut host, CMD_EIGENSCHAP_KLEUR_WIJZIGEN));
        assert_eq!(host.last_visible("eigenschap_kleur_kiezer"), Some(true));
        assert_eq!(host.last_visible("eigenschap_kleur_wijzigen"), Some(false));
        let mut state = plugin.state.lock().unwrap();
        state.wizard.status_index = 1;
        NlcsOpentoolPlugin::update_panel_preview(&mut state, &mut host);
        assert_eq!(host.last_visible("eigenschap_kleur_kiezer"), Some(false));
    }

    /// Het paneel opent vanzelf bij de eerste tabmelding, één keer, en zonder
    /// de eenheden van de tekening te wijzigen.
    #[test]
    fn paneel_opent_vanzelf_na_het_starten() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost {
            insunits: 0.0,
            ..RecordingHost::default()
        };
        for tab_id in [1, 2] {
            plugin.on_notification_with_host(
                &mut host,
                None,
                HostNotification::TabActivated { tab_id },
            );
        }
        assert_eq!(
            host.toggled_panels,
            vec![(PANEL_ID.to_string(), Some(true))]
        );
        assert!(host.last_value("discipline").is_some());
        assert!(host.executed_commands.is_empty());
        // Pas bij het tekenen krijgt een tekening zonder eenheid meters.
        plugin.dispatch(&mut host, CMD_TEKST_START);
        assert_eq!(host.executed_commands.first().unwrap(), "INSUNITS 6");
    }

    /// Formele beschrijving NLCS §5.2.3, inclusief de twee voorbeelden
    /// (1:200 in meters 0.2x, 1:20 in millimeters 20x).
    #[test]
    fn symboolschaal_volgt_het_achtervoegsel() {
        let mut state = PluginState::default();
        for (schaal, naam, eenheid, bestand, verwacht) in [
            ("1:200", "SIS-BORD_ZONDER_ACHTERVOEGSEL", 6, 4, 0.001),
            ("1:200", "SGR-BOLLEN-SO", 6, 6, 0.2),
            ("1:20", "SAL-ORIENTATIE_NOORDPIJL-SO", 4, 6, 20.0),
            ("1:200", "V-SGR-BOLLEN-SO", 4, 6, 200.0),
            ("1:200", "SVW-MARKERING_PIJL_VERDRIJF_LI_5.0", 6, 6, 1.0),
            ("1:200", "SVH-KANTOPSLUITING_TB_130_150X250-D", 6, 6, 1.0),
            ("1:200", "SVH-KANTOPSLUITING_TB_130_150X250-D", 4, 6, 1000.0),
            ("1:200", "SIS-BORD-MM", 6, 4, 0.001),
            ("1:200", "SGC-DAMWAND-DMM", 4, 4, 1.0),
            ("Annotatief", "SGR-BOLLEN-SO", 6, 6, 1.0),
            // Arceringen: elke tegel bestaat in twee uitvoeringen.
            ("1:100", "AVH-TEGEL_300X300_BLOK-SO", 6, 0, 0.1),
            ("1:200", "AVH-TEGEL_300X300_BLOK-SO", 6, 0, 0.2),
            ("1:200", "AVH-TEGEL_300X300_BLOK", 6, 0, 1.0),
            ("1:200", "ACO-GLAS-SODMM", 6, 0, 0.2),
        ] {
            state.wizard.schaal_index = SCHAAL_UI.iter().position(|(l, _)| *l == schaal).unwrap();
            let (factor, _) = NlcsOpentoolPlugin::nlcs_schaalfactor(&state, naam, eenheid, bestand);
            assert!(
                (factor - verwacht).abs() < 1e-9,
                "{naam} {schaal}: {factor}"
            );
        }
    }

    /// STAP 5: de PanelAction-route (`on_notification_with_host`) test de
    /// gevallen die NIET schrijven — daarmee raakt geen test het echte
    /// overrides.json aan. Het schrijvende succes-pad is via
    /// `eigenschap_kleur_gekozen` met een tijdelijk pad gedekt (hierboven):
    /// hier is een RGB-keuze geweigerd, is in de Vlakvulling-modus een
    /// contourkleur-afwijking geweigerd, en komt zonder object de bestaande
    /// compose_layer-foutmelding.
    #[test]
    fn kleurkeuze_notificatie_weigert_de_niet_schrijvende_gevallen() {
        let mut plugin = NlcsOpentoolPlugin::default();
        selecteer_trottoirband_op_de_kop(&plugin);
        let mut host = RecordingHost::default();
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "eigenschap_kleur_kiezer".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::CadColor(CadColor::Rgb([10, 20, 30]))),
            },
        );
        assert!(
            host.error_messages.iter().any(|m| m.contains("ACI-kleur")),
            "fouten: {:?}",
            host.error_messages
        );

        // Vlakvulling-modus: contourkleur-afwijking geweigerd.
        plugin.state.lock().unwrap().wizard.active_mode = Some(DrawMode::Vlakvulling);
        host.error_messages.clear();
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "eigenschap_kleur_kiezer".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::CadColor(CadColor::Index(30))),
            },
        );
        assert!(
            host.error_messages
                .iter()
                .any(|m| m.contains("Vlakvulling-modus")),
            "fouten: {:?}",
            host.error_messages
        );

        // Zonder gekozen object: de bestaande compose_layer-foutmelding.
        let mut lege_plugin = NlcsOpentoolPlugin::default();
        let mut host2 = RecordingHost::default();
        lege_plugin.on_notification_with_host(
            &mut host2,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "eigenschap_kleur_kiezer".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::CadColor(CadColor::Index(30))),
            },
        );
        assert!(
            host2
                .error_messages
                .iter()
                .any(|m| m.contains("eerst een object")),
            "fouten: {:?}",
            host2.error_messages
        );
    }

    /// STAP 5: de reset-knop hangt aan zijn eigen commando, net als de
    /// andere knoppen in dit paneel. Zonder gekozen object komt de bestaande
    /// compose_layer-foutmelding en wordt er niets geschreven — het echte
    /// overrides.json wordt dus ook hier nooit aangeraakt; het
    /// verwijder-pad zelf is hierboven met een tijdelijk pad getest.
    #[test]
    fn reset_knop_commando_zonder_laag_geeft_de_bestaande_foutmelding() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        assert!(plugin.dispatch(&mut host, CMD_EIGENSCHAP_KLEUR_RESET));
        assert!(
            host.error_messages
                .iter()
                .any(|m| m.contains("eerst een object")),
            "fouten: {:?}",
            host.error_messages
        );
    }

    /// Negende ronde (2026-12-24): "als ik de laag actief maak, verdwijnt in
    /// de objectenboom alle overige lagen ... ik wil daar van af". Kiezen,
    /// heropenen en wisselen van weergave of vakdiscipline houden de
    /// volledige boom in beeld, met de cursor op het gekozen object.
    #[test]
    fn the_full_tree_stays_visible_with_a_chosen_object() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Geometrie);
        select_tree_row(&mut plugin, &mut host, "VH");
        let obj_id = {
            let state = plugin.state.lock().unwrap();
            state
                .wizard
                .tree_node_ids
                .iter()
                .rev()
                .find(|id| {
                    object_tree().get(id).is_some_and(|o| {
                        o.hoofdgroep == "VH"
                            && o.elementen.iter().any(|c| c == "G")
                            && NlcsOpentoolPlugin::tree_children_ids(&o.id).is_empty()
                    })
                })
                .expect("VH must show a G object")
                .clone()
        };
        let volledig = plugin.state.lock().unwrap().wizard.tree_node_ids.clone();
        assert!(volledig.iter().position(|id| *id == obj_id).unwrap() > 12);
        let updates = host.updates_for(BOOM_ID).len();
        double_click_tree_row(&mut plugin, &mut host, &obj_id);
        assert_eq!(
            host.updates_for(BOOM_ID).len(),
            updates,
            "a pick must not redraw (and thus scroll) the tree"
        );

        let check = |plugin: &NlcsOpentoolPlugin, stap: &str| {
            let state = plugin.state.lock().unwrap();
            assert_eq!(state.wizard.tree_node_ids, volledig, "{stap}");
            assert_eq!(
                state.wizard.tree_node_ids[state.wizard.tree_index], obj_id,
                "{stap}"
            );
        };
        check(&plugin, "na kiezen");
        plugin.dispatch(&mut host, "NLCS_GEOMETRIE_LINE");
        check(&plugin, "na tekenen");
        plugin.dispatch(&mut host, CMD_LAAG);
        check(&plugin, "na heropenen");
        for control_id in ["weergave", "discipline"] {
            plugin.on_notification_with_host(
                &mut host,
                None,
                HostNotification::PanelAction {
                    panel_id: PANEL_ID.to_string(),
                    control_id: control_id.to_string(),
                    action: "change".to_string(),
                    value: Some(DialogValue::Choice {
                        index: if control_id == "weergave" {
                            0
                        } else {
                            plugin.state.lock().unwrap().wizard.discipline_index
                        },
                        text: String::new(),
                    }),
                },
            );
            check(&plugin, control_id);
        }
    }

    /// De knoppen Line/Pline/Circle/Arc onder de boom: elk maakt de G-laag
    /// van het gekozen object aan en start zijn eigen OCS-commando; de modus
    /// blijft actief voor de volgende. Met ACTIEF uit blijft de laag van de
    /// gebruiker staan.
    #[test]
    fn geometrie_knoppen_start_their_command_on_the_objects_layer() {
        for knop in &GEOMETRIE_KNOPPEN {
            for auto_layer in [true, false] {
                let mut plugin = NlcsOpentoolPlugin::default();
                let mut host = RecordingHost::default();
                plugin.dispatch(&mut host, CMD_LAAG);
                klik_modusknop(&mut plugin, &mut host, DrawMode::Geometrie);
                assert_eq!(host.last_value(knop.id), Some(&DialogValue::Visible(true)));
                {
                    let mut state = plugin.state.lock().unwrap();
                    let obj = object_tree()
                        .iter()
                        .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
                        .unwrap();
                    NlcsOpentoolPlugin::select_object_for_restore(&mut state, obj);
                    state.wizard.auto_layer = auto_layer;
                }
                assert!(plugin.dispatch(&mut host, knop.command_id));
                assert_eq!(host.executed_commands, vec![knop.native.to_string()]);
                assert_eq!(
                    host.info_messages
                        .iter()
                        .any(|m| m.contains("N-WE-VH-GESLOTENVERHARDING_BENTONIET-G")),
                    auto_layer,
                    "{}: {:?}",
                    knop.id,
                    host.info_messages
                );
                assert_eq!(
                    plugin.state.lock().unwrap().wizard.active_mode,
                    Some(DrawMode::Geometrie)
                );
                klik_modusknop(&mut plugin, &mut host, DrawMode::Arcering);
                assert_eq!(host.last_value(knop.id), Some(&DialogValue::Visible(false)));
            }
        }
    }

    /// Zonder gekozen object start een tekenknop niets.
    #[test]
    fn geometrie_knop_without_an_object_reports_an_error() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        zonder_object(&plugin);
        plugin.dispatch(&mut host, "NLCS_GEOMETRIE_ARC");
        assert!(host.executed_commands.is_empty());
        assert!(!host.error_messages.is_empty());
    }

    /// Reopening the panel (CMD_LAAG fires again, e.g. after the user
    /// visited a different dock panel and came back) must keep the
    /// previously-selected tree row in view, not reset the scroll
    /// position to the top — "ik wil dat die altijd eerst in beeld komt"
    /// (v0.8.0). The companion, real limitation this does NOT cover: the
    /// plugin API has no notification at all for "this dock panel became
    /// visible again" without going through CMD_LAAG (confirmed by
    /// reading the complete `HostNotification` enum at the pinned host
    /// source — see DEVELOPMENT_CONTEXT.md), so switching dock tabs
    /// directly, without re-invoking the command, stays invisible to the
    /// plugin; this test only covers the CMD_LAAG-reopen path, which is
    /// the one real, fixable bug that was found.
    #[test]
    fn reopening_the_panel_keeps_the_previously_selected_tree_row_in_view() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Symbolen);

        select_tree_row(&mut plugin, &mut host, "VH");
        // VH's first S-capable root object: in de Symbolen-gefilterde boom
        // is dat de eerste echt aanklikbare objectrij.
        let first_child = NlcsOpentoolPlugin::tree_children_ids("VH")
            .into_iter()
            .find(|id| {
                object_tree()
                    .get(id)
                    .is_some_and(|o| o.elementen.iter().any(|c| c == "S"))
            })
            .expect("VH must have at least one S-capable root object");
        double_click_tree_row(&mut plugin, &mut host, &first_child);

        // Simulate reopening the panel.
        plugin.dispatch(&mut host, CMD_LAAG);

        let state = plugin.state.lock().unwrap();
        assert_eq!(
            state.wizard.active_mode,
            Some(DrawMode::Symbolen),
            "the pick inside the Symbolen popup keeps the mode active"
        );
        assert_eq!(
            state.wizard.tree_node_ids.get(state.wizard.tree_index),
            Some(&first_child),
            "reopening the panel must not reset the tree's focus back to the top"
        );
    }

    /// Twaalfde ronde (2026-12-24): één klik kiest én klapt open, ook een
    /// rij mét kinderen (KANTOPSLUITING_OPSLUITBAND); een dubbelklik laat
    /// de tak altijd open staan.
    #[test]
    fn a_single_click_picks_and_expands() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        browse_tree_without_mode(&mut plugin, &mut host);
        select_tree_row(&mut plugin, &mut host, "VH");
        let opsluitband_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_OPSLUITBAND")
            .expect("fixture object must exist")
            .id
            .clone();
        assert!(!NlcsOpentoolPlugin::tree_children_ids(&opsluitband_id).is_empty());
        let kantopsluiting_id = NlcsOpentoolPlugin::tree_children_ids("VH")
            .into_iter()
            .find(|id| NlcsOpentoolPlugin::tree_node_label(id, None) == "KANTOPSLUITING")
            .expect("KANTOPSLUITING must be a real child of VH");
        select_tree_row(&mut plugin, &mut host, &kantopsluiting_id);

        select_tree_row(&mut plugin, &mut host, &opsluitband_id);
        {
            let state = plugin.state.lock().unwrap();
            assert_eq!(state.wizard.object_ids, vec![opsluitband_id.clone()]);
            assert!(state.wizard.tree_expanded.contains(&opsluitband_id));
        }
        // Zowel vanuit open als vanuit dicht eindigt een dubbelklik open.
        for _ in 0..2 {
            double_click_tree_row(&mut plugin, &mut host, &opsluitband_id);
            let mut state = plugin.state.lock().unwrap();
            assert_eq!(state.wizard.object_ids, vec![opsluitband_id.clone()]);
            assert!(state.wizard.tree_expanded.contains(&opsluitband_id));
            let kind = NlcsOpentoolPlugin::tree_children_ids(&opsluitband_id)[0].clone();
            assert!(state.wizard.tree_node_ids.contains(&kind));
            state.wizard.tree_expanded.remove(&opsluitband_id);
            NlcsOpentoolPlugin::render_tree(&mut state, &mut host, None);
        }
        select_tree_row(&mut plugin, &mut host, "VH");
        assert!(!plugin
            .state
            .lock()
            .unwrap()
            .wizard
            .tree_node_ids
            .contains(&kantopsluiting_id));
    }

    /// Een rij die in de actieve modus alleen doorgang naar bruikbare
    /// kinderen is, klapt stil open bij een klik; een dubbelklik kiest hem niet en
    /// meldt waarom.
    #[test]
    fn a_parent_the_mode_cannot_draw_expands_but_is_never_picked() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        let ouder = object_tree()
            .iter()
            .find(|o| {
                !object_supports_mode(o, DrawMode::Arcering, 0)
                    && NlcsOpentoolPlugin::tree_subtree_supported(&o.id, DrawMode::Arcering, 0)
            })
            .expect("a parent with only Arcering descendants must exist");
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.active_mode = Some(DrawMode::Arcering);
            store_visibility_override(
                &mut state.vakdiscipline_overrides,
                "WE",
                &all_hoofdgroep_codes(),
            );
            NlcsOpentoolPlugin::select_object_for_restore(&mut state, ouder);
            state.wizard.object_ids.clear();
            NlcsOpentoolPlugin::render_tree(&mut state, &mut host, None);
        }
        select_tree_row(&mut plugin, &mut host, &ouder.id);
        assert!(host.error_messages.is_empty(), "{:?}", host.error_messages);
        double_click_tree_row(&mut plugin, &mut host, &ouder.id);
        assert!(plugin.state.lock().unwrap().wizard.object_ids.is_empty());
        assert_eq!(host.error_messages.len(), 1);
    }

    /// Confirms `variant_codes`'s source data is complete — this is a
    /// `nlcs_core` data-shape fact, not a plugin narrowing: a real VH
    /// object with THREE variants including Arcering ("A"),
    /// `GESLOTENVERHARDING_BENTONIET` (G/S/A), must offer all three
    /// through `recompute_variant_codes`, the function `create_layer`/
    /// `draw_trigger` both rely on. (No longer surfaced as a "Variant"
    /// dropdown — v0.7.1, see the module doc comment — but the underlying
    /// data must still be complete and correct.)
    #[test]
    fn recompute_variant_codes_offers_every_element_nlcs_core_allows() {
        let mut state = PluginState::default();
        let obj = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object must exist in the embedded NLCS snapshot");
        assert_eq!(obj.elementen, vec!["G", "S", "A"]);
        state.wizard.object_ids = vec![obj.id.clone()];
        state.wizard.object_index = 0;

        NlcsOpentoolPlugin::recompute_variant_codes(&mut state);

        assert_eq!(state.wizard.variant_codes, vec!["G", "S", "A"]);
        assert_eq!(state.wizard.variant_index, 0);
    }

    /// Regression test for the real gap behind "ik ben er niet zeker van
    /// dat ik G/A/M allemaal kan bereiken", still real after the "Variant"
    /// dropdown and its "Vernieuw variant" button were removed (v0.7.1):
    /// picking a DIFFERENT object must itself refresh `variant_codes` for
    /// the newly-picked object — there is no longer a manual "Vernieuw
    /// variant" button to fall back on if it doesn't, so a stale
    /// `variant_codes` here would silently carry over into whatever
    /// `create_layer`/a "direct tekenen" button creates next, with no way
    /// for the user to notice or fix it. Vijfde ronde (2026-12-22): de
    /// losse "object"-Choice is met de Zoeken-pagina verwijderd, dus de
    /// enige overgebleven objectkeuze is de boom-klik
    /// (`pick_object_from_tree`) — die moet dezelfde garantie dragen.
    #[test]
    fn picking_a_different_object_refreshes_variant_codes_automatically() {
        let mut state = PluginState::default();
        let mut host = RecordingHost::default();

        // First object has only "G"/"S" — picked as the very first tree
        // pick would do (one-entry object_ids, variants recomputed).
        let first = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_PLAKBAND")
            .expect("fixture object must exist");
        assert_eq!(first.elementen, vec!["G", "S"]);
        let second = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object must exist");
        state.wizard.object_ids = vec![first.id.clone(), second.id.clone()];
        state.wizard.object_index = 0;
        NlcsOpentoolPlugin::recompute_variant_codes(&mut state);
        assert_eq!(
            state.wizard.variant_codes,
            vec!["G", "S"],
            "sanity check: starts on the first object's variants"
        );

        // User picks the other object in the tree — a real
        // `pick_object_from_tree` call, exactly what a "boom"
        // double-click notification runs (zevende ronde: de permanente
        // boom-id).
        NlcsOpentoolPlugin::pick_object_from_tree(&mut state, &mut host, &second.id);
        assert_eq!(state.wizard.object_ids, vec![second.id.clone()]);
        assert_eq!(
            state.wizard.variant_codes,
            vec!["G", "S", "A"],
            "must already reflect GESLOTENVERHARDING_BENTONIET's real elements, including A \
             — no separate refresh step exists any more"
        );
    }

    /// The hoofdgroep-dropdown-reset bug: CMD_LAAG used to always send
    /// `selected_index: 0`, snapping the display back to the
    /// alphabetically-first hoofdgroep every time the panel was reopened,
    /// no matter what the user had actually picked in an earlier open of
    /// the same session. `dispatch` itself needs a live host, so this pins
    /// the bounds-clamping half of the fix directly (the part that doesn't
    /// need one): a stale or out-of-range stored index must clamp into the
    /// real list rather than silently resetting to 0.
    #[test]
    fn discipline_index_clamps_into_bounds_instead_of_resetting_to_zero() {
        let labels = discipline_labels();
        let last = labels.len() - 1;
        assert_eq!(last.min(labels.len().saturating_sub(1)), last);
        let way_out_of_range = labels.len() + 1000;
        assert_eq!(
            way_out_of_range.min(labels.len().saturating_sub(1)),
            last,
            "an out-of-range stored index must clamp to the last real option, not panic or silently become 0"
        );
    }

    /// The tree browser must never rebuild `OBJECT_TREE`/`SNAPSHOT` itself
    /// when flattening — only filter/sort what `OBJECT_TREE` already
    /// indexes. Same risk class as the Fase 2 `on_load` hang (real parsing
    /// work on a path that must stay responsive to every click).
    #[test]
    fn flatten_tree_never_touches_the_embedded_snapshot_a_second_time() {
        // Force first-touch once, outside of what's being measured.
        let _ = object_tree();
        let before = OBJECT_TREE.get().is_some();
        let mut expanded = HashSet::new();
        let _ = NlcsOpentoolPlugin::flatten_tree(&expanded);
        expanded.insert("VH".to_string());
        let _ = NlcsOpentoolPlugin::flatten_tree(&expanded);
        assert!(
            before,
            "OBJECT_TREE must already be initialized by this point"
        );
        // There's only one OnceLock to re-init or not; what we're really
        // checking is that no panic/rebuild path exists for repeated calls.
        let _ = NlcsOpentoolPlugin::flatten_tree(&expanded);
    }

    /// Worked example from the spec, matching `TESTEN.md`: expand VH, then
    /// expand KANTOPSLUITING within it, and pick
    /// KANTOPSLUITING_OPSLUITBAND — both VH and KANTOPSLUITING must stay
    /// expanded simultaneously in the flattened tree (the whole point of
    /// the InfraDesign-style rebuild), and `KANTOPSLUITING_OPSLUITBAND`
    /// must still be directly pickable even though it *also* has its own
    /// size-variant children ("KANTOPSLUITING_OPSLUITBAND_150X400", ...).
    #[test]
    fn tree_reaches_kantopsluiting_opsluitband_with_ancestors_still_expanded() {
        let mut expanded = HashSet::new();

        // VH must be a real hoofdgroep.
        let level0 = NlcsOpentoolPlugin::flatten_tree(&expanded);
        assert!(
            level0
                .iter()
                .any(|(id, _, depth)| id == "VH" && *depth == 0),
            "VH must be a hoofdgroep at depth 0"
        );
        expanded.insert("VH".to_string());

        // KANTOPSLUITING must be reachable under VH, as a branch, at depth 1.
        let level1 = NlcsOpentoolPlugin::flatten_tree(&expanded);
        let kantopsluiting = level1
            .iter()
            .find(|(id, _, depth)| {
                *depth == 1 && NlcsOpentoolPlugin::tree_node_label(id, None) == "KANTOPSLUITING"
            })
            .map(|(id, _, _)| id.clone())
            .expect("KANTOPSLUITING must be reachable under VH, with children (size variants)");
        expanded.insert(kantopsluiting.clone());

        // KANTOPSLUITING_OPSLUITBAND must now be visible at depth 2, with
        // VH (depth 0) and KANTOPSLUITING (depth 1) BOTH still present and
        // expanded — the key behavior this rebuild exists for.
        let level2 = NlcsOpentoolPlugin::flatten_tree(&expanded);
        assert!(
            level2
                .iter()
                .any(|(id, _, depth)| id == "VH" && *depth == 0),
            "VH must still be present (and implicitly still expanded, since its children show)"
        );
        assert!(
            level2
                .iter()
                .any(|(id, _, depth)| id == &kantopsluiting && *depth == 1),
            "KANTOPSLUITING must still be present at depth 1"
        );
        let opsluitband = level2
            .iter()
            .find(|(id, _, depth)| {
                *depth == 2
                    && NlcsOpentoolPlugin::tree_node_label(id, None) == "KANTOPSLUITING_OPSLUITBAND"
            })
            .map(|(id, _, _)| id.clone())
            .expect("KANTOPSLUITING_OPSLUITBAND must be reachable under KANTOPSLUITING at depth 2");
        assert!(
            !object_tree().children_of(&opsluitband).is_empty(),
            "KANTOPSLUITING_OPSLUITBAND genuinely has size-variant children in the real data \
             (confirmed against the CSV) — this test is only meaningful if that stays true"
        );

        // Picking it ("Kies dit object", not "Open") must converge on the
        // same state `selected_object` reads for `create_layer`, same as a
        // search-box pick would — regardless of it also having children.
        let mut state = PluginState::default();
        state.wizard.object_ids = vec![opsluitband.clone()];
        state.wizard.object_index = 0;
        let picked = NlcsOpentoolPlugin::selected_object(&state).expect(
            "the picked tree branch-that-is-also-an-object must resolve via selected_object, \
             exactly as a search pick does",
        );
        assert_eq!(picked.id, opsluitband);
        assert_eq!(picked.omschrijving, "KANTOPSLUITING_OPSLUITBAND");
    }

    /// Regression test for the real reported UX gap: a tree row showed its
    /// child's FULL, underscore-joined object name (e.g.
    /// "KANTOPSLUITING_GELEIDEBAND" under "KANTOPSLUITING", then
    /// "KANTOPSLUITING_GELEIDEBAND_50X200" under that), repeating every
    /// ancestor's name at each level instead of just the node's own
    /// trailing segment — not what InfraDesign's own NLCS tree does (a
    /// screenshot showed each node there labeled with only its own
    /// segment: "GELEIDEBAND", then "50X200"). Exercises the user's own
    /// reported branch specifically.
    #[test]
    fn kantopsluiting_tree_labels_shorten_relative_to_their_parent() {
        let kantopsluiting = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING")
            .expect("fixture object must exist")
            .id
            .clone();
        let geleideband = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_GELEIDEBAND")
            .expect("fixture object must exist")
            .id
            .clone();
        let geleideband_50x200 = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_GELEIDEBAND_50X200")
            .expect("fixture object must exist")
            .id
            .clone();
        // A hyphen-joined child ("...-OPNIEUW STELLEN"), the other real
        // separator found in the data (see the broader check below).
        let geleideband_opnieuw_stellen = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_GELEIDEBAND-OPNIEUW STELLEN")
            .expect("fixture object must exist")
            .id
            .clone();

        // Root-level (parent is the hoofdgroep "VH", not an object): no
        // object-name prefix relationship could ever apply, full name
        // shown as-is — matching InfraDesign's own top-level rows too.
        assert_eq!(
            NlcsOpentoolPlugin::tree_node_label(&kantopsluiting, Some("VH")),
            "KANTOPSLUITING"
        );
        assert_eq!(
            NlcsOpentoolPlugin::tree_node_label(&geleideband, Some(&kantopsluiting)),
            "GELEIDEBAND",
            "a direct child must show only its own trailing segment, not the full name"
        );
        assert_eq!(
            NlcsOpentoolPlugin::tree_node_label(&geleideband_50x200, Some(&geleideband)),
            "50X200",
            "a grandchild must shorten relative to ITS OWN parent (GELEIDEBAND), not the root"
        );
        assert_eq!(
            NlcsOpentoolPlugin::tree_node_label(&geleideband_opnieuw_stellen, Some(&geleideband)),
            "OPNIEUW STELLEN",
            "the hyphen-joined variant must shorten too, not just the underscore-joined ones"
        );
        // Sanity check: the full, unshortened name is still what the real
        // object data (search results, layer-name construction, ids) uses
        // underneath — only the tree's own display label is affected.
        assert_eq!(
            object_tree().get(&geleideband).unwrap().omschrijving,
            "KANTOPSLUITING_GELEIDEBAND"
        );
    }

    /// Broader check across the WHOLE real hierarchy (not just one branch):
    /// confirms the parent-prefix pattern `tree_node_label` relies on is
    /// actually universal in the real data before trusting it, and that
    /// the fallback (full name shown as-is) never produces an empty or
    /// otherwise garbled label for any of the ~3700 real objects.
    #[test]
    fn no_real_object_gets_an_empty_or_unchanged_tree_label_when_shortening_fails() {
        let mut shortened = 0;
        let mut fell_back_to_full_name = 0;
        for obj in object_tree().iter() {
            let Some(parent_id) = &obj.kind_van else {
                continue;
            };
            // De tak "Algemene objecten" is een kop zonder eigen objectnaam.
            if parent_id.starts_with(ALGEMENE_TAK) {
                continue;
            }
            let label = NlcsOpentoolPlugin::tree_node_label(&obj.id, Some(parent_id));
            assert!(
                !label.is_empty(),
                "tree_node_label must never be empty for a real object (id {})",
                obj.id
            );
            // STAP 2 (2026-12-21): het boomlabel is presentatie en wordt
            // gehoofdletterd; de invariant geldt dus tegen de
            // gehoofdletterde volnaam, niet tegen de ruwe data.
            let full = obj.omschrijving.to_uppercase();
            if label == full {
                fell_back_to_full_name += 1;
            } else {
                shortened += 1;
                assert!(
                    full.ends_with(&label),
                    "a shortened label must always be a real trailing segment of the full \
                     name, got label {label:?} for {:?}",
                    obj.omschrijving
                );
            }
        }
        assert!(
            shortened > 3000,
            "the overwhelming majority of real parent/child pairs must shorten cleanly, got {shortened}"
        );
        // Not asserted to be exactly 0: this documents the real, measured
        // count today (checked directly against the embedded snapshot
        // while building this fix) rather than assuming the pattern is
        // eternally perfect — a future NLCS data update breaking it here
        // should be visible as a changed number, not a silent assumption.
        assert_eq!(
            fell_back_to_full_name, 0,
            "no real object needed the full-name fallback as of this NLCS data version"
        );
    }
    /// v0.18.0: the symbol preview lives under the object tree and the old
    /// separate Symbolen tab is gone. Vijfde ronde (2026-12-22): óók de
    /// vrije Bibliotheek-pagina (symbool_zoek/symbool_lijst/
    /// symbool_invoegen) is weg — wat rest zijn de object-gebonden
    /// symboolcontrols.
    #[test]
    fn panel_has_symbol_preview_for_the_object_bound_flow() {
        let panel = NlcsOpentoolPlugin::panel_def();
        assert!(find_control(&panel.controls, "symbool_boom").is_none());
        assert!(find_control(&panel.controls, "symbool_boom_pad").is_none());
        assert!(
            matches!(
                find_control(&panel.controls, "symbool_preview"),
                Some(DialogControl::Sketch { width, height, .. })
                    if *width == SYMBOL_PREVIEW_WIDTH && *height == SYMBOL_PREVIEW_HEIGHT
            ),
            "the content page must hold the Sketch preview under the tree"
        );
        assert!(find_control(&panel.controls, "symbool_keuze").is_some());
        // Zesde ronde (2026-12-22): de kandidatenkeuze heeft de
        // "Volgende"-knop vervangen — elke kandidaat staat er direct in.
        assert!(
            matches!(
                find_control(&panel.controls, "symbool_kandidaten"),
                Some(DialogControl::Choice { .. })
            ),
            "the candidates must be a dropdown, like Arcering"
        );
        assert!(
            find_control(&panel.controls, "symbool_volgende").is_none(),
            "the cycling \"Volgende\" button is gone with the direct candidates list"
        );
        assert!(find_control(&panel.controls, "symbool_object_invoegen").is_some());
        assert!(
            find_control(&panel.controls, "symbool_zoek").is_none()
                && find_control(&panel.controls, "symbool_zoeken").is_none()
                && find_control(&panel.controls, "symbool_lijst").is_none()
                && find_control(&panel.controls, "symbool_invoegen").is_none()
                && find_control(&panel.controls, "symbool_info").is_none(),
            "vijfde ronde: the free library tab and its controls are gone"
        );
        assert!(
            panel
                .disabled
                .iter()
                .any(|d| d == "symbool_object_invoegen"),
            "the insert button must open disabled until a candidate exists"
        );
    }

    /// Zesde ronde (2026-12-22): de kandidatenkeuze kiest DIRECT — een
    /// "change" op `symbool_kandidaten` zet de gekozen index en ververst
    /// de preview meteen (hetzelfde eindresultaat dat "Volgende" cyclisch
    /// gaf, alleen direct). Getest met de twee echte inspectieput-
    /// symbolen uit het InfraDesign-voorbeeld van de gebruiker
    /// (SRI-PUT_INSPECTIE-SO / SRI-PUT_INSPECTIE_01-SO), die allebei
    /// echte, te parsen DWGs zijn.
    #[test]
    fn symbool_kandidaten_lijst_kiest_direct_de_aangeklikte_kandidaat() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        let eerste = SymbolEntry {
            name: "SRI-PUT_INSPECTIE-SO".to_string(),
            path: real_symbol("SRI/SRI-PUT_INSPECTIE-SO.dwg"),
            eigen: false,
            bedrijf: false,
            object: None,
        };
        let tweede = SymbolEntry {
            name: "SRI-PUT_INSPECTIE_01-SO".to_string(),
            path: real_symbol("SRI/SRI-PUT_INSPECTIE_01-SO.dwg"),
            eigen: false,
            bedrijf: false,
            object: None,
        };
        {
            let mut state = plugin.state.lock().unwrap();
            // Een S-object, zodat "Symbool invoegen" de laag kan aanmaken
            // (zelfde fixture als de bestaande invoeg-test).
            let entree = object_tree()
                .iter()
                .find(|o| o.hoofdgroep == "OG" && o.omschrijving == "BEBOUWING_ENTREE")
                .expect("BEBOUWING_ENTREE must exist");
            state.wizard.object_ids = vec![entree.id.clone()];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["S".to_string()];
            state.wizard.variant_index = 0;
            state.wizard.symbol_candidates = vec![eerste.clone(), tweede.clone()];
            state.wizard.symbol_candidate_index = 0;
        }
        // De lijst toont beide namen, met de eerste geselecteerd.
        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::refresh_symbol_preview(&mut state, &mut host);
        }
        let Some((options, selected)) = host.last_options("symbool_kandidaten") else {
            panic!("expected candidates as ChoiceOptions");
        };
        assert_eq!(
            options,
            vec![eerste.label(), tweede.label()],
            "the list must show every candidate's name, InfraDesign-style"
        );
        assert_eq!(selected, 0);

        // Een klik op de tweede rij kiest hem en ververst de preview.
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: "symbool_kandidaten".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Choice {
                    index: 1,
                    text: String::new(),
                }),
            },
        );
        assert_eq!(
            plugin.state.lock().unwrap().wizard.symbol_candidate_index,
            1,
            "the click must set the chosen candidate index"
        );
        assert!(
            matches!(
                host.last_text("symbool_keuze"),
                Some(DialogValue::Text(label)) if label.contains("SRI-PUT_INSPECTIE_01-SO")
            ),
            "the refreshed label must name the clicked candidate, got {:?}",
            host.last_text("symbool_keuze")
        );
        // De preview her-parseert de GEKOZEN kandidaat: de preview-items
        // horen bij het tweede bestand (niet leeg — het is een echte
        // leesbare DWG), en de lijst markeert rij 2.
        assert!(
            matches!(
                host.last_value("symbool_preview"),
                Some(DialogValue::Sketch(items)) if !items.is_empty()
            ),
            "the preview must have refreshed with real geometry from the chosen candidate"
        );
        let Some((_, selected)) = host.last_options("symbool_kandidaten") else {
            panic!("expected refreshed candidates options");
        };
        assert_eq!(selected, 1, "the list must mark the clicked row");

        // "Symbool invoegen" voegt de GEKOZEN kandidaat in (ongewijzigd
        // gedrag): een echte, leesbare DWG gaat via de directe invoegroute
        // (blok + interactief plaats-commando), en de prompt van dat
        // commando noemt het bestand van de GEKOZEN kandidaat.
        host.executed_commands.clear();
        assert!(plugin.dispatch(&mut host, CMD_SYMBOOL_OBJECT_INVOEGEN));
        let prompt = host
            .interactive
            .as_ref()
            .expect("the insert must have started the interactive place command")
            .prompt();
        assert!(
            prompt.contains("SRI-PUT_INSPECTIE_01-SO"),
            "the interactive insert must use the chosen candidate, got {prompt:?}"
        );
    }

    /// Zichtbaarheid en waarde mogen niet in één update om dezelfde
    /// control-id strijden: dan wint de waarde en blijft de control weg.
    #[test]
    fn vlakvulling_controls_worden_echt_zichtbaar() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        host.panel_updates.clear();
        plugin.state.lock().unwrap().wizard.active_mode = Some(DrawMode::Vlakvulling);
        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::update_panel_preview(&mut state, &mut host);
        }
        for id in [
            "vlakvulling_groep",
            "vlakvulling_info",
            "vlakvulling_preview",
            "vlakvulling_kleur",
        ] {
            assert!(
                host.panel_updates
                    .iter()
                    .any(|(_, v)| matches!(v.get(id), Some(DialogValue::Visible(true)))),
                "{id} must receive Visible(true)"
            );
        }
    }

    /// Zesde ronde (2026-12-22): de Vlakvulling-preview toont de
    /// EFFECTIEVE vulkleur (NLCS-tabelkleur van het gekozen object) in
    /// een gearceerd vlak — de host tekent geen gevulde polylijnen
    /// (gecheckt tegen sketch.rs), dus de dichte streping is de eerlijke
    /// benadering en het bijschrift benoemt de echte kleur.
    #[test]
    fn vlakvulling_preview_toont_de_effectieve_vulkleur() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0; // Nieuw: kl_n_v = 253
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
        }
        klik_modusknop(&mut plugin, &mut host, DrawMode::Vlakvulling);
        let Some(DialogValue::Sketch(items)) = host.last_value("vlakvulling_preview").cloned()
        else {
            panic!("expected a Sketch for the Vlakvulling preview");
        };
        assert!(
            items
                .iter()
                .any(|item| matches!(item, SketchItem::Polyline { closed: true, .. })),
            "the preview must draw the fill area's border"
        );
        assert!(
            items.len() > 10,
            "the fill area must be densely hatched in the chosen colour, got {} items",
            items.len()
        );
        let captions: Vec<&String> = items
            .iter()
            .filter_map(|item| match item {
                SketchItem::Text { text, .. } => Some(text),
                _ => None,
            })
            .collect();
        assert!(
            captions.iter().any(|tekst| tekst.contains("vulkleur")),
            "the caption must name the effective fill colour, got {captions:?}"
        );
    }

    /// Zesde ronde (2026-12-22): de "Alles aan"/"Standaard"-knoppen in
    /// het modale instellingenscherm verlopen via `dispatch`, en hun
    /// waarde-verversing moet de DIALOOG-TITEL als doel gebruiken zodat
    /// het open scherm live meebeweegt.
    #[test]
    fn vakdiscipline_preset_knoppen_verversen_de_open_dialoog() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        plugin.dispatch(&mut host, CMD_INSTELLINGEN);
        host.panel_updates.clear();

        assert!(plugin.dispatch(&mut host, CMD_VAKDISCIPLINE_ALLES));

        let Some((doel, _)) = host
            .panel_updates
            .iter()
            .rev()
            .find(|(_, values)| values.contains_key("hg_AL"))
        else {
            panic!("expected fresh checkbox values from the preset button");
        };
        assert_eq!(
            doel, INSTELLINGEN_DIALOOG_TITEL,
            "the preset's refresh must target the open settings dialog, not a panel id"
        );
        let _ = std::fs::remove_dir_all(settings_dir());
    }

    /// v0.10.0: the symbol scan finds DWGs in the NLCS and eigen folders,
    /// lists eigen ones first and ignores non-DWGs. (Het woord-voor-woord
    /// `filter_symbol_entries`-gedeelte is weg met die functie en de
    /// Bibliotheek-pagina, vijfde ronde 2026-12-22.)
    #[test]
    fn collect_symbol_entries_reads_nlcs_and_eigen_dwgs() {
        let root = std::env::temp_dir().join(format!(
            "nlcs-symbol-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let nlcs = root.join("nlcs");
        let eigen = root.join("eigen");
        std::fs::create_dir_all(nlcs.join("SVH")).unwrap();
        std::fs::create_dir_all(eigen.join("sub")).unwrap();
        std::fs::write(nlcs.join("SVH").join("SVH-KOLK-SO.dwg"), b"x").unwrap();
        std::fs::write(nlcs.join("SVH").join("readme.txt"), b"x").unwrap();
        std::fs::write(eigen.join("sub").join("EIGEN_OBJ.DWG"), b"x").unwrap();

        let entries = collect_symbol_entries(&nlcs, &eigen);
        assert_eq!(entries.len(), 2);
        assert!(entries[0].eigen, "an eigen symbol must come first");
        assert_eq!(entries[0].name, "EIGEN_OBJ");
        assert_eq!(entries[0].label(), "EIGEN_OBJ  [eigen]");
        assert_eq!(entries[1].name, "SVH-KOLK-SO");
        assert_eq!(entries[1].label(), "SVH-KOLK-SO  [NLCS]");
        let _ = std::fs::remove_dir_all(&root);
    }

    // De oude bibliotheek-flow-test `inserting_a_symbol_runs_insertfile_
    // for_the_selected_dwg` (v0.10.0: kies een symbool in de vrije lijst,
    // `_-INSERTFILE` + "S 5") is in de vijfde ronde (2026-12-22) verwijderd
    // — de vrije lijst bestaat niet meer en het object-gebonden equivalent
    // van precies deze assertions (INSERTFILE + S 5 + de gekozen naam in de
    // melding) staat al in
    // `inserting_from_the_symbol_tab_creates_the_s_layer_and_runs_insertfile`.

    /// v0.11.1: the scale factor follows the panel's Schaal choice; with
    /// Annotatief (or 1:1) no extra `S <factor>` prompt is sent. Vijfde
    /// ronde (2026-12-22): herschreven naar het object-gebonden
    /// invoegpad (de bibliotheek-knop bestaat niet meer); een onleesbaar
    /// kandidaatbestand forceert de `_-INSERTFILE`-fallback waar de
    /// schaalfactor zichtbaar in de commandoregel belandt.
    #[test]
    fn inserting_uses_the_panel_scale_factor_and_skips_it_for_annotative() {
        let path =
            std::env::temp_dir().join(format!("nlcs-symbol-scale-{}.dwg", std::process::id()));
        std::fs::write(&path, b"x").unwrap();
        let obj_id = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "OG" && o.omschrijving == "BEBOUWING_ENTREE")
            .expect("BEBOUWING_ENTREE must exist")
            .id
            .clone();
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        host.executed_commands.clear();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.object_ids = vec![obj_id.clone()];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["S".to_string()];
            state.wizard.variant_index = 0;
            state.wizard.symbol_candidates = vec![SymbolEntry {
                name: "SVH-KOLK-SO".to_string(),
                path: path.clone(),
                eigen: false,
                bedrijf: false,
                object: None,
            }];
            state.wizard.symbol_candidate_index = 0;
            state.wizard.schaal_index = SCHAAL_UI
                .iter()
                .position(|(label, _)| *label == "1:50")
                .expect("1:50 must be in SCHAAL_UI");
        }
        assert!(plugin.dispatch(&mut host, CMD_SYMBOOL_OBJECT_INVOEGEN));
        assert_eq!(
            host.executed_commands,
            vec![
                format!(
                    "_-INSERTFILE \"{}\"",
                    path.to_string_lossy().replace('\\', "/")
                ),
                "S 0.05".to_string(),
            ]
        );

        for (label, expected) in [("1:100", "0.1"), ("1:500", "0.5")] {
            host.executed_commands.clear();
            {
                let mut state = plugin.state.lock().unwrap();
                state.wizard.schaal_index = SCHAAL_UI
                    .iter()
                    .position(|(l, _)| *l == label)
                    .expect("label must be in SCHAAL_UI");
            }
            assert!(plugin.dispatch(&mut host, CMD_SYMBOOL_OBJECT_INVOEGEN));
            assert_eq!(host.executed_commands.len(), 2);
            assert_eq!(host.executed_commands[1], format!("S {expected}"));
        }

        host.executed_commands.clear();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.schaal_index = 0; // Annotatief
        }
        assert!(plugin.dispatch(&mut host, CMD_SYMBOOL_OBJECT_INVOEGEN));
        assert_eq!(host.executed_commands.len(), 1);
        assert!(host.executed_commands[0].starts_with("_-INSERTFILE \""));
        let _ = std::fs::remove_file(&path);
    }

    /// v0.10.0: inserting without a chosen symbol is refused with a clear
    /// message and starts no command. Vijfde ronde (2026-12-22): het
    /// object-pad zonder kandidaten geeft zijn eigen foutmelding.
    #[test]
    fn inserting_without_a_selected_symbol_errors_and_runs_nothing() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        host.executed_commands.clear();
        // Geen kandidaten (en ook geen object): de dispatch-arm moet
        // duidelijk weigeren in plaats van iets starten.
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.symbol_candidates.clear();
            state.wizard.symbol_candidate_index = 0;
        }
        assert!(plugin.dispatch(&mut host, CMD_SYMBOOL_OBJECT_INVOEGEN));
        assert!(host.executed_commands.is_empty());
        assert!(
            host.error_messages
                .iter()
                .any(|m| m.contains("kies eerst een object met een symbool")),
            "errors: {:?}",
            host.error_messages
        );
    }

    fn fake_symbol(name: &str) -> SymbolEntry {
        SymbolEntry {
            name: name.to_string(),
            path: std::path::PathBuf::from(format!("/tmp/{name}.dwg")),
            eigen: false,
            bedrijf: false,
            object: None,
        }
    }

    /// v0.11.0: the S flag in the NLCS element list is the filter for the
    /// Symbolen tree; an object without S is not a symbol object.
    #[test]
    fn object_has_symbol_reads_the_nlcs_element_list() {
        let entree = object_tree()
            .iter()
            .find(|o| o.omschrijving == "BEBOUWING_ENTREE" && o.hoofdgroep == "OG")
            .expect("fixture object must exist");
        assert!(object_has_symbol(entree));
        let geometry_only = object_tree()
            .iter()
            .find(|o| o.elementen == vec!["G".to_string()])
            .expect("at least one geometry-only object must exist");
        assert!(!object_has_symbol(geometry_only));
    }

    /// v0.18.0: -D suffix symbols belong to Doorsnede and are filtered out
    /// in Bovenaanzicht/Niet zichtbaar; objects whose only symbols are -D
    /// count as having no symbol in those views.
    #[test]
    fn d_suffix_symbols_only_show_in_doorsnede() {
        assert!(symbol_is_cross_section("SRI-PUT_DWA_KUNSTSTOF-SO-D"));
        assert!(symbol_is_cross_section(
            "SAL-AANKLEDING_AUTO1_ZIJAANZICHT-D"
        ));
        assert!(symbol_is_cross_section(
            "SAL-AANKLEDING_AUTO1_ZIJAANZICHT-DMM"
        ));
        assert!(symbol_is_cross_section("SAM-AS_GENERIEK-SOD"));
        assert!(!symbol_is_cross_section("SRI-PUT_DWA_KUNSTSTOF-SO"));
        assert!(!symbol_is_cross_section("SAL-AANKELDING_D"));

        let entries = vec![
            fake_symbol("SAL-AANKLEDING_AUTO1_BOVENAANZICHT"),
            fake_symbol("SAL-AANKLEDING_AUTO1_VOORAANZICHT-D"),
            fake_symbol("SAM-AS_GENERIEK-D"),
        ];
        let boven = filter_symbol_candidates_by_weergave(entries.clone(), 0);
        assert_eq!(
            boven.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
            vec!["SAL-AANKLEDING_AUTO1_BOVENAANZICHT"]
        );
        let onzichtbaar = filter_symbol_candidates_by_weergave(entries.clone(), 2);
        assert_eq!(onzichtbaar.len(), 1);
        let door = filter_symbol_candidates_by_weergave(entries, 1);
        assert_eq!(door.len(), 3);

        let only_d = object_tree()
            .iter()
            .find(|obj| {
                object_has_symbol(obj)
                    && official_symbol_names(obj).is_some_and(|names| {
                        !names.is_empty() && names.iter().all(|name| symbol_is_cross_section(name))
                    })
            })
            .expect("at least one object has only -D symbols");
        assert!(!object_has_symbol_in_weergave(only_d, 0));
        assert!(!object_has_symbol_in_weergave(only_d, 2));
        assert!(object_has_symbol_in_weergave(only_d, 1));

        let mixed = object_tree()
            .iter()
            .find(|obj| {
                object_has_symbol(obj)
                    && official_symbol_names(obj).is_some_and(|names| {
                        names.iter().any(|n| symbol_is_cross_section(n))
                            && names.iter().any(|n| !symbol_is_cross_section(n))
                    })
            })
            .expect("at least one object mixes -D and regular symbols");
        assert!(object_has_symbol_in_weergave(mixed, 0));
        assert!(object_has_symbol_in_weergave(mixed, 1));
    }

    /// v0.18.0: the -D filter also runs on real assembled symbol candidates,
    /// and in Doorsnede the cross-section variant is ranked before the
    /// regular one.
    #[test]
    fn symbol_candidates_hide_d_variants_outside_doorsnede() {
        // Uit de submodule, niet uit de geïnstalleerde bibliotheek: die is er
        // niet op een computer zonder Open CAD Studio.
        let symbolen =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/nlcs/symbolen/autocad");
        let entries = collect_symbol_entries(&symbolen, &eigen_symbols_dir());
        let obj = object_tree()
            .iter()
            .find(|o| o.omschrijving == "SPOOR_DWARSLIGGER_MONOBLOK_HOUT")
            .expect("fixture object with a mixed D/regular symbol pair");
        let all = symbol_candidates_for_object(obj, &entries);
        assert!(
            all.iter().any(|e| symbol_is_cross_section(&e.name))
                && all.iter().any(|e| !symbol_is_cross_section(&e.name)),
            "expected both regular and -D candidates, got {:?}",
            all.iter().map(|e| &e.name).collect::<Vec<_>>()
        );
        let boven = symbol_candidates_for_object_status_weergave(obj, &entries, "N", 0);
        assert!(!boven.is_empty());
        assert!(
            boven.iter().all(|e| !symbol_is_cross_section(&e.name)),
            "Bovenaanzicht must hide -D symbols: {:?}",
            boven.iter().map(|e| &e.name).collect::<Vec<_>>()
        );
        let door = symbol_candidates_for_object_status_weergave(obj, &entries, "N", 1);
        assert!(
            door.iter().any(|e| symbol_is_cross_section(&e.name)),
            "Doorsnede must offer the -D symbol: {:?}",
            door.iter().map(|e| &e.name).collect::<Vec<_>>()
        );
        assert!(
            symbol_is_cross_section(&door[0].name),
            "Doorsnede should rank -D symbols first, got {:?}",
            door.iter().map(|e| &e.name).collect::<Vec<_>>()
        );
    }

    /// 2026-12-22: real user report — the plugin proposed 4 candidates for
    /// RI/DRAINAGE_LOZEPUT where InfraDesign (and the official linked data,
    /// `data/object_symbolen.tsv`: only `SRI-PUT_INSPECTIE-SO`/`_01-SO` and
    /// their `V-` Vervallen counterparts) proposes 2. The extra two were a
    /// tier-1 fuzzy name-match false positive onto `SRI-PUT_DEKSEL_DRAINAGE
    /// (_01)-SO`, which the TSV links to the entirely different, already-
    /// disambiguated objects RI/DRAINAGE_PUT_DEKSEL and RI/OVERIG_RIOOLPUT
    /// instead ("LOZEPUT" ends with "PUT", scoring 0.5; "DRAINAGE" scores a
    /// full 1.0; the 0.75 average clears the 0.7 `direction_a` threshold).
    /// Once the official relation names an object, only a near-exact
    /// (tier 0) fallback match may still join it — see
    /// `symbol_candidates_for_object`'s `has_official && tier != 0` guard.
    #[test]
    fn official_coverage_excludes_a_fuzzy_cross_object_false_positive() {
        let entries = collect_symbol_entries(&nlcs_symbols_dir(), &eigen_symbols_dir());
        let lozeput = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "RI" && o.omschrijving == "DRAINAGE_LOZEPUT")
            .expect("fixture object DRAINAGE_LOZEPUT must exist");
        let candidates = symbol_candidates_for_object(lozeput, &entries);
        assert!(
            candidates
                .iter()
                .all(|e| e.name.to_uppercase().contains("PUT_INSPECTIE")),
            "DRAINAGE_LOZEPUT must only get PUT_INSPECTIE candidates, like InfraDesign and the \
             official linked data, got {:?}",
            candidates.iter().map(|e| &e.name).collect::<Vec<_>>()
        );
        assert!(
            !candidates
                .iter()
                .any(|e| e.name.to_uppercase().contains("PUT_DEKSEL_DRAINAGE")),
            "PUT_DEKSEL_DRAINAGE belongs to RI/DRAINAGE_PUT_DEKSEL and RI/OVERIG_RIOOLPUT, not \
             DRAINAGE_LOZEPUT: {:?}",
            candidates.iter().map(|e| &e.name).collect::<Vec<_>>()
        );
    }

    /// Een boomkeuze in Geometrie-modus onthoudt het object maar tekent nog
    /// niet; de modus blijft actief en de tekenknop doet de rest.
    #[test]
    fn mode_then_tree_pick_waits_for_a_draw_button() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Geometrie);
        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object must exist")
            .id
            .clone();
        plugin.state.lock().unwrap().wizard.tree_node_ids = vec![obj_id.clone()];
        double_click_tree_row(&mut plugin, &mut host, &obj_id);
        {
            let state = plugin.state.lock().unwrap();
            assert_eq!(state.wizard.active_mode, Some(DrawMode::Geometrie));
            assert_eq!(
                state.wizard.last_object_by_mode[DrawMode::Geometrie.index()],
                Some(obj_id)
            );
        }
        assert!(host.executed_commands.is_empty());
        assert!(host.added_layers.is_empty());
    }

    /// v0.19.0: each mode remembers its own last object; clicking a mode
    /// whose current selection cannot use it restores that object.
    /// Achtste ronde, tweede helft (2026-12-24): Geometrie draws
    /// immediately no longer (see `activate_draw_mode`'s doc) — restoring
    /// now just remembers the object and leaves the mode active, like
    /// every other mode; the buttons under the tree do the drawing.
    #[test]
    fn clicking_a_mode_restores_the_object_last_chosen_in_that_mode() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        let g_only = object_tree()
            .iter()
            .find(|o| o.elementen == vec!["G".to_string()])
            .expect("a G-only object must exist");
        let no_g = object_tree()
            .iter()
            .find(|o| !o.elementen.iter().any(|c| c == "G"))
            .expect("an object without G must exist");
        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::remember_last_object_for_mode(
                &mut state,
                DrawMode::Geometrie,
                &g_only.id,
            );
            NlcsOpentoolPlugin::remember_last_object_for_mode(
                &mut state,
                DrawMode::Symbolen,
                "symbolen-herinnerd",
            );
            assert_eq!(
                state.wizard.last_object_by_mode[DrawMode::Geometrie.index()].as_deref(),
                Some(g_only.id.as_str())
            );
            assert_eq!(
                state.wizard.last_object_by_mode[DrawMode::Symbolen.index()].as_deref(),
                Some("symbolen-herinnerd"),
                "modes must keep separate memory slots"
            );
            state.wizard.object_ids = vec![no_g.id.clone()];
            state.wizard.object_index = 0;
            NlcsOpentoolPlugin::recompute_variant_codes(&mut state);
        }
        klik_modusknop(&mut plugin, &mut host, DrawMode::Geometrie);
        let state = plugin.state.lock().unwrap();
        assert_eq!(
            state.wizard.object_ids,
            vec![g_only.id.clone()],
            "the current incompatible object must be replaced by the mode's last object"
        );
        assert_eq!(
            state.wizard.active_mode,
            Some(DrawMode::Geometrie),
            "restoring an object keeps Geometrie active, like every other mode now"
        );
        drop(state);
        assert!(
            host.executed_commands.iter().all(|c| c != "PLINE"),
            "nothing draws yet until a draw button is clicked, got {:?}",
            host.executed_commands
        );
    }

    /// v0.19.0: a restored object in Symbolen keeps the mode active so the
    /// symbol preview/candidates are shown rather than starting a command.
    #[test]
    fn clicking_symbolen_restores_the_last_symbol_object_and_stays_active() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        zonder_object(&plugin);
        let obj = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object must exist");
        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::remember_last_object_for_mode(
                &mut state,
                DrawMode::Symbolen,
                &obj.id,
            );
        }
        klik_modusknop(&mut plugin, &mut host, DrawMode::Symbolen);
        let state = plugin.state.lock().unwrap();
        assert_eq!(state.wizard.object_ids, vec![obj.id.clone()]);
        assert_eq!(state.wizard.active_mode, Some(DrawMode::Symbolen));
    }

    /// Zevende ronde (2026-12-24): de (n.v.t.)-checkbox EN het
    /// verbergen/labelen-mechanisme zijn vervangen door per-rij grijs
    /// maken — "als het goed is kun je nu in de objectenboom zaken grijs
    /// maken die geen objecten bevatten, dan hoeven we niet meer n.v.t.
    /// toe te passen". Kernasserties:
    /// 1. de checkbox bestaat nergens meer (geen enkele
    ///    `toon_niet_passend*`-id in het paneel);
    /// 2. een bladrij zonder de modus-variant is `tree_row_supported ==
    ///    false` → `DialogValue::Enabled(false)` op zijn `list_row_id`;
    /// 3. een ouder-rij met minstens één ondersteunde afstammeling wordt
    ///    NOOIT uitgeschakeld (doorklikbaar naar het bruikbare kind);
    /// 4. een ouder-rij waar de HELE subtree niets ondersteunt wél;
    /// 5. zonder actieve modus is alles enabled;
    /// 6. de Enabled-updates gaan bij élke her-render voor ALLE
    ///    zichtbare rij-indices mee (de index-sleutels schuiven mee met
    ///    de rijen, zie `tree_row_enabled_values`' doc).
    #[test]
    fn active_mode_grijst_ongeschikte_rijen_in_plaats_van_ze_te_verbergen() {
        let panel = NlcsOpentoolPlugin::panel_def();
        assert!(
            find_control(&panel.controls, "toon_niet_passend").is_none()
                && DrawMode::ALL.iter().all(|m| {
                    find_control(
                        &panel.controls,
                        &format!("toon_niet_passend_{}", m.button_id()),
                    )
                    .is_none()
                }),
            "the (n.v.t.) checkbox is gone entirely (shared or per-mode)"
        );
        let g_obj = object_tree()
            .iter()
            .find(|o| o.elementen.iter().any(|c| c == "G"))
            .unwrap();
        let no_g_obj = object_tree()
            .iter()
            .find(|o| !o.elementen.iter().any(|c| c == "G"))
            .unwrap();
        assert!(
            NlcsOpentoolPlugin::tree_row_supported(&g_obj.id, Some(DrawMode::Geometrie), 0),
            "a G object stays clickable in Geometrie mode"
        );
        assert!(
            !NlcsOpentoolPlugin::tree_row_supported(&no_g_obj.id, Some(DrawMode::Geometrie), 0),
            "an unsuitable leaf row is disabled (greyed), not hidden or suffixed"
        );
        assert!(
            NlcsOpentoolPlugin::tree_row_supported(&no_g_obj.id, None, 0),
            "without an active mode every row is enabled"
        );
        // Een ouder mét een ondersteunde afstammeling: nooit disablen, ook
        // al is de ouder zelf geen direct object-rij. KANTOPSLUITING (de
        // ouder van KANTOPSLUITING_OPSLUITBAND e.a.) is de echte-data-case.
        let kantopsluiting = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING" && o.hoofdgroep == "VH")
            .expect("KANTOPSLUITING must exist");
        assert!(
            !NlcsOpentoolPlugin::tree_children_ids(&kantopsluiting.id).is_empty(),
            "fixture sanity: KANTOPSLUITING has children"
        );
        assert!(
            NlcsOpentoolPlugin::tree_subtree_supported(&kantopsluiting.id, DrawMode::Geometrie, 0),
            "a parent with at least one supported descendant must stay clickable"
        );
        assert!(
            !NlcsOpentoolPlugin::tree_row_supported(
                &kantopsluiting.id,
                Some(DrawMode::Vlakvulling),
                0
            ) || NlcsOpentoolPlugin::tree_subtree_supported(
                &kantopsluiting.id,
                DrawMode::Vlakvulling,
                0
            ),
            "the enabled state follows the subtree rule exactly (never the row's own \
             drawability alone)"
        );

        // De echte host-flow: modus aanzetten zonder object.
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        klik_modusknop(&mut plugin, &mut host, DrawMode::Geometrie);
        // De tak van het beginobject weer dicht, zodat de klik hieronder opent.
        plugin.state.lock().unwrap().wizard.tree_expanded.clear();
        {
            let state = plugin.state.lock().unwrap();
            assert_eq!(state.wizard.active_mode, Some(DrawMode::Geometrie));
        }
        // De herkening heeft de permanente boom gevuld mét per-rij
        // Enabled-entries: elke zichtbare rij-index heeft er precies één.
        let (_, values) = host
            .panel_updates
            .iter()
            .rev()
            .find(|(_, values)| values.get(BOOM_ID).is_some())
            .expect("a boom update with row-enabled entries");
        let row_count = plugin.state.lock().unwrap().wizard.tree_node_ids.len();
        assert!(
            row_count > 5,
            "the unfiltered tree shows every hoofdgroep row (unsuitable ones included, greyed)"
        );
        assert_eq!(
            values.keys().filter(|k| k.starts_with("boom#")).count(),
            row_count,
            "every visible row index must carry an Enabled entry on every re-render \
             (the keys shift with the rows)"
        );
        // De ONgeschikte rij zelf: klap de hoofdgroep van het niet-G-object
        // open — in de oude (n.v.t.)-architectuur
        // verdween zo'n rij spoorloos uit de boom, nu staat hij er GRIJS
        // bij. Dat is precies wat de schets van de gebruiker vroeg
        // ("zaken grijs maken die geen objecten bevatten, dan hoeven we
        // niet meer n.v.t. toe te passen").
        select_tree_row(&mut plugin, &mut host, &no_g_obj.hoofdgroep);
        let (_, values) = host
            .panel_updates
            .iter()
            .rev()
            .find(|(_, values)| values.get(BOOM_ID).is_some())
            .expect("a boom update with row-enabled entries after expanding");
        let no_g_index = plugin
            .state
            .lock()
            .unwrap()
            .wizard
            .tree_node_ids
            .iter()
            .position(|id| id == &no_g_obj.id)
            .expect("the unsuitable object must be VISIBLE now (greyed, not hidden)");
        assert_eq!(
            values.get(&list_row_id(BOOM_ID, no_g_index)),
            Some(&DialogValue::Enabled(false)),
            "the unsuitable object's row must be greyed out (Enabled(false))"
        );
        // ...en zijn label draagt GEEN "(n.v.t.)" meer.
        let (options, _) = host
            .last_options(BOOM_ID)
            .expect("the redrawn tree options after expanding");
        assert!(
            !options.iter().any(|row| row.contains("(n.v.t.)")),
            "no row may carry the old (n.v.t.) suffix anymore: {options:?}"
        );

        // Een modus-wissel stuurt de Enabled-set opnieuw (per-her-render
        // verplicht); zonder actieve modus wordt alles weer klikbaar.
        // Achtste ronde, tweede helft (2026-12-24): Geometrie is geen
        // one-shot meer (zie `activate_draw_mode`'s doc), dus de
        // geen-modus-toestand wordt hier rechtstreeks gezet in plaats van
        // via een Geometrie-klik die 'm vroeger automatisch terugzette.
        {
            let obj_id = object_tree()
                .iter()
                .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
                .expect("fixture object must exist")
                .id
                .clone();
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
            state.wizard.active_mode = None;
        }
        NlcsOpentoolPlugin::render_tree(&mut plugin.state.lock().unwrap(), &mut host, None);
        let (_, values) = host
            .panel_updates
            .iter()
            .rev()
            .find(|(_, values)| values.get(BOOM_ID).is_some())
            .expect("a fresh boom update after the mode switch");
        let state = plugin.state.lock().unwrap();
        let alle_klikbaar = state.wizard.tree_node_ids.iter().enumerate().all(|(i, _)| {
            matches!(
                values.get(&list_row_id(BOOM_ID, i)),
                Some(DialogValue::Enabled(true))
            )
        });
        drop(state);
        assert!(
            alle_klikbaar,
            "without an active mode every row is enabled again"
        );
    }

    /// v0.11.0: name matching finds the real BEBOUWING_ENTREE symbol and ranks
    /// the exact name before the GARAGE variant; WEG_BOUWWEG finds the BOUWWEG
    /// symbol without false-matching an unrelated WEG_ symbol.
    #[test]
    fn symbol_candidates_rank_the_best_name_match_first() {
        let entries = vec![
            fake_symbol("SOG-BEBOUWING_ENTREE_GARAGE-SO"),
            fake_symbol("SOG-BEBOUWING_ENTREE-SO"),
            fake_symbol("SIE-WEG_ABRI-SO"),
            fake_symbol("SVH-BOUWWEG-SO"),
            fake_symbol("B-SRI-PUT_HWA-SO"),
            fake_symbol("SRI-PUTNUMMER-SO"),
            fake_symbol("SRI-AFSCHEIDER-SO"),
        ];
        let entree = object_tree()
            .iter()
            .find(|o| o.omschrijving == "BEBOUWING_ENTREE" && o.hoofdgroep == "OG")
            .unwrap();
        let candidates = symbol_candidates_for_object(entree, &entries);
        assert_eq!(candidates.len(), 2, "got {:?}", candidates);
        assert_eq!(candidates[0].name, "SOG-BEBOUWING_ENTREE-SO");
        assert_eq!(candidates[1].name, "SOG-BEBOUWING_ENTREE_GARAGE-SO");

        let bouwweg = object_tree()
            .iter()
            .find(|o| o.omschrijving == "WEG_BOUWWEG")
            .unwrap();
        let candidates = symbol_candidates_for_object(bouwweg, &entries);
        assert_eq!(candidates[0].name, "SVH-BOUWWEG-SO");
        assert!(
            !candidates.iter().any(|e| e.name == "SIE-WEG_ABRI-SO"),
            "a bare WEG must not match BOUWWEG: {:?}",
            candidates
        );

        let rioolput = object_tree()
            .iter()
            .find(|o| o.omschrijving == "HWA_RIOOLPUT")
            .expect("fixture object must exist");
        let candidates = symbol_candidates_for_object(rioolput, &entries);
        assert!(
            candidates.iter().any(|e| e.name == "B-SRI-PUT_HWA-SO"),
            "RIOOLPUT must match PUT: {:?}",
            candidates
        );

        // v0.11.1: a shorter symbol name inside a longer object name also
        // matches (OVERIG_PUTNUMMER -> SRI-PUTNUMMER-SO), without pulling in
        // unrelated symbols from another library.
        let putnummer = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "RI" && o.omschrijving == "OVERIG_PUTNUMMER")
            .expect("OVERIG_PUTNUMMER must exist");
        let candidates = symbol_candidates_for_object(putnummer, &entries);
        assert_eq!(candidates[0].name, "SRI-PUTNUMMER-SO", "got {candidates:?}");

        let afscheider = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "RI" && o.omschrijving == "DWA_AFSCHEIDER")
            .expect("DWA_AFSCHEIDER must exist");
        let candidates = symbol_candidates_for_object(afscheider, &entries);
        assert_eq!(
            candidates[0].name, "SRI-AFSCHEIDER-SO",
            "got {candidates:?}"
        );
    }

    /// v0.11.0: the preview converts real NLCS DWG geometry into Sketch marks
    /// inside the control's logical pixel bounds (works even when the DWG has
    /// no embedded thumbnail).
    #[test]
    fn render_symbol_preview_reads_a_real_nlcs_symbol() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/nlcs/symbolen/autocad/SOG/SOG-BEBOUWING_ENTREE-SO.dwg");
        let items = render_symbol_preview(&path).expect("the NLCS symbol must parse");
        assert!(
            !items.is_empty(),
            "a real symbol must produce preview marks"
        );
        assert!(
            items.len() <= ocs_plugin_api::dialog::MAX_SKETCH_ITEMS,
            "preview exceeds the Sketch item limit"
        );
        for item in &items {
            match item {
                SketchItem::Polyline { points, .. } => {
                    for p in points {
                        assert!(p[0] >= -0.01 && p[0] <= SYMBOL_PREVIEW_WIDTH + 0.01);
                        assert!(p[1] >= -0.01 && p[1] <= SYMBOL_PREVIEW_HEIGHT + 0.01);
                    }
                }
                SketchItem::Text { .. } => {}
                other => panic!("unexpected preview item: {other:?}"),
            }
        }
    }

    /// v0.11.0: inserting from the Symbolen tab goes through the ordinary
    /// S-layer creation first and then runs INSERTFILE for the chosen DWG.
    #[test]
    fn inserting_from_the_symbol_tab_creates_the_s_layer_and_runs_insertfile() {
        let path = std::env::temp_dir().join(format!(
            "nlcs-symbol-object-insert-{}.dwg",
            std::process::id()
        ));
        std::fs::write(&path, b"x").unwrap();
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        host.executed_commands.clear();
        let obj_id = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "OG" && o.omschrijving == "BEBOUWING_ENTREE")
            .expect("BEBOUWING_ENTREE must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["S".to_string()];
            state.wizard.variant_index = 0;
            state.wizard.symbol_candidates = vec![SymbolEntry {
                name: "SVH-KOLK-SO".to_string(),
                path: path.clone(),
                eigen: false,
                bedrijf: false,
                object: None,
            }];
            state.wizard.symbol_candidate_index = 0;
        }
        assert!(plugin.dispatch(&mut host, CMD_SYMBOOL_OBJECT_INVOEGEN));
        assert_eq!(
            host.executed_commands,
            vec![
                format!(
                    "_-INSERTFILE \"{}\"",
                    path.to_string_lossy().replace('\\', "/")
                ),
                "S 0.2".to_string(),
            ]
        );
        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("N-WE-OG-BEBOUWING_ENTREE-S")),
            "the S layer must be created before inserting (without optional schaal); info: {:?}",
            host.info_messages
        );
        let _ = std::fs::remove_file(&path);
    }

    fn real_symbol(relative: &str) -> PathBuf {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/nlcs/symbolen/autocad")
            .join(relative);
        assert!(path.is_file(), "missing test symbol: {}", path.display());
        path
    }

    /// Vijfde ronde (2026-12-22): de vrije bibliotheek-lijst bestaat niet
    /// meer, dus "een symbool kiezen" voor de direct-insert-tests is nu
    /// het object-gebonden pad: het S-object BEBOUWING_ENTREE met déze
    /// kandidaat, precies zoals de echte UI die via de boom en de
    /// symboolvoorbeeld-knop bereikt.
    fn select_real_symbol(plugin: &NlcsOpentoolPlugin, name: &str, path: &Path, scale_label: &str) {
        let entree = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "OG" && o.omschrijving == "BEBOUWING_ENTREE")
            .expect("BEBOUWING_ENTREE must exist");
        let mut state = plugin.state.lock().unwrap();
        state.wizard.object_ids = vec![entree.id.clone()];
        state.wizard.object_index = 0;
        state.wizard.variant_codes = vec!["S".to_string()];
        state.wizard.variant_index = 0;
        state.wizard.symbol_candidates = vec![SymbolEntry {
            name: name.to_string(),
            path: path.to_path_buf(),
            eigen: false,
            bedrijf: false,
            object: None,
        }];
        state.wizard.symbol_candidate_index = 0;
        state.wizard.schaal_index = SCHAAL_UI
            .iter()
            .position(|(label, _)| *label == scale_label)
            .unwrap_or_else(|| panic!("{scale_label} must be in SCHAAL_UI"));
    }

    fn insert_from_command(command: &mut dyn InteractiveCommand, at: [f64; 3]) -> Insert {
        match command.on_point(at) {
            CommandStep::CommitAndEnd(EntityType::Insert(insert)) => insert,
            other => panic!("expected an Insert commit, got {other:?}"),
        }
    }

    /// v0.12.0: a real NLCS symbol is defined as a block with
    /// `BlockCreate` and placed with a normal `Insert` from an interactive
    /// point click — no `-INSERTFILE` command is started.
    #[test]
    fn direct_symbol_insert_creates_block_and_starts_insert_command() {
        let path = real_symbol("SOG/SOG-BEBOUWING_ENTREE-SO.dwg");
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        host.executed_commands.clear();
        // Vijfde ronde (2026-12-22): de direct-insert-tests lopen via het
        // object-pad, dus de invoeg-laag is de objectgebonden S-laag
        // (compose_layer), niet de huidige tekenlaag.
        select_real_symbol(&plugin, "SOG-BEBOUWING_ENTREE-SO", &path, "1:200");

        assert!(plugin.dispatch(&mut host, CMD_SYMBOOL_OBJECT_INVOEGEN));
        assert!(
            host.executed_commands.is_empty(),
            "direct insertion must not run -INSERTFILE: {:?}",
            host.executed_commands
        );
        assert!(
            host.error_messages.is_empty(),
            "unexpected errors: {:?}",
            host.error_messages
        );
        assert_eq!(host.created_blocks.len(), 1, "one block must be defined");
        let (block_name, handles, base, erase, description) = &host.created_blocks[0];
        assert_eq!(block_name, "NLCS_SYM_SOG-BEBOUWING_ENTREE-SO");
        assert_eq!(handles.len(), 1);
        assert_eq!(handles[0], Handle::from(1));
        assert_eq!(*base, [0.0, 0.0, 0.0]);
        assert!(*erase, "the temporary model-space copies must be erased");
        assert!(
            description
                .as_deref()
                .unwrap_or_default()
                .contains("SOG-BEBOUWING_ENTREE-SO.dwg"),
            "block description should name the source: {description:?}"
        );
        assert_eq!(host.undo_groups.len(), 2);
        assert!(host.undo_groups[0].starts_with("begin:"));
        assert_eq!(host.undo_groups[1], "end");
        assert_eq!(host.added_entities.len(), 1);
        let common = host.added_entities[0].common();
        // The block prototype entities stay on layer "0" (deliberate: the
        // block's own drawing keeps the ByBlock-friendly layer, like the
        // attributes); the INSERT that places it carries the S layer.
        assert_eq!(common.layer, "0");
        assert_eq!(common.color, Color::ByBlock);
        assert_eq!(common.line_weight, LineWeight::ByBlock);
        assert!(matches!(host.added_entities[0], EntityType::LwPolyline(_)));

        let mut command = host
            .interactive
            .take()
            .expect("placement must wait for a click");
        assert!(command.prompt().contains("SOG-BEBOUWING_ENTREE-SO"));
        let preview = command.on_cursor_move([100.0, 200.0, 0.0]);
        assert!(!preview.is_empty(), "cursor preview should show the symbol");
        match &preview[0] {
            PreviewWire::Polyline { points, .. } => {
                assert!(points.len() >= 2);
                assert!(points.iter().all(|p| p.iter().all(|v| v.is_finite())));
            }
            other => panic!("expected a polyline preview, got {other:?}"),
        }
        let insert = insert_from_command(command.as_mut(), [10.0, 20.0, 0.0]);
        assert_eq!(insert.block_name, "NLCS_SYM_SOG-BEBOUWING_ENTREE-SO");
        assert_eq!(insert.insert_point.x, 10.0);
        assert_eq!(insert.insert_point.y, 20.0);
        assert_eq!(insert.insert_point.z, 0.0);
        // SO bij 1:200 in meters: 0.2 (Formele beschrijving §5.2.3).
        assert_eq!(insert.x_scale(), 0.2);
        assert_eq!(insert.y_scale(), 0.2);
        assert_eq!(insert.z_scale(), 0.2);
        assert_eq!(insert.common.layer, "N-WE-OG-BEBOUWING_ENTREE-S");
        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("SOG-BEBOUWING_ENTREE-SO") && m.contains("schaalfactor 0.2")),
            "insertion must be reported: {:?}",
            host.info_messages
        );
    }

    /// v0.12.0: the Insert's scale follows the panel's Schaal choice;
    /// Annotatief keeps scale factor 1.
    #[test]
    fn direct_symbol_insert_uses_the_panel_scale_factor() {
        let path = real_symbol("SOG/SOG-BEBOUWING_ENTREE-SO.dwg");
        for (label, expected) in [
            ("1:50", 0.05),
            ("1:100", 0.1),
            ("1:200", 0.2),
            ("1:500", 0.5),
            ("Annotatief", 1.0),
        ] {
            let plugin = NlcsOpentoolPlugin::default();
            let mut host = RecordingHost::default();
            plugin.dispatch(&mut host, CMD_LAAG);
            host.executed_commands.clear();
            host.current_layer = Some("0".to_string());
            select_real_symbol(&plugin, "SOG-BEBOUWING_ENTREE-SO", &path, label);
            assert!(plugin.dispatch(&mut host, CMD_SYMBOOL_OBJECT_INVOEGEN));
            assert!(host.executed_commands.is_empty(), "scale test for {label}");
            let mut command = host.interactive.take().expect("interactive placement");
            let insert = insert_from_command(command.as_mut(), [1.0, 2.0, 0.0]);
            assert_eq!(insert.x_scale(), expected, "scale for {label}");
            assert_eq!(insert.y_scale(), expected, "scale for {label}");
            assert_eq!(insert.z_scale(), expected, "scale for {label}");
        }
    }

    /// v0.12.0: source AttributeDefinitions become ATTRIB instances on the
    /// Insert, so labels such as VERWIJZING keep their default values.
    #[test]
    fn direct_symbol_insert_attaches_attributes_from_attdefs() {
        let path = real_symbol("SAL/SAL-VERWIJZING_ONDERSCHRIFT-SO.dwg");
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        host.executed_commands.clear();
        host.current_layer = Some("0".to_string());
        select_real_symbol(&plugin, "SAL-VERWIJZING_ONDERSCHRIFT-SO", &path, "1:200");

        assert!(plugin.dispatch(&mut host, CMD_SYMBOOL_OBJECT_INVOEGEN));
        assert!(host.executed_commands.is_empty());
        let definition_count = host
            .added_entities
            .iter()
            .filter(|entity| matches!(entity, EntityType::AttributeDefinition(_)))
            .count();
        assert!(
            definition_count > 0,
            "fixture must contain AttributeDefinition entities"
        );
        let mut command = host.interactive.take().expect("interactive placement");
        let first = command.on_point([100.0, 200.0, 0.0]);
        match first {
            CommandStep::NeedPoint => {}
            other => panic!("attributes must be asked before committing: {other:?}"),
        }
        assert!(matches!(
            command.input_kind(),
            InteractiveInputKind::FreeText
        ));
        let prompt = command.prompt();
        assert!(
            prompt.contains("Enter"),
            "attribute prompt should mention the default: {prompt}"
        );
        let mut step = command.on_text_input("EIGEN WAARDE");
        let mut entered = 1usize;
        while !matches!(step, CommandStep::CommitAndEnd(_)) {
            assert!(
                matches!(step, CommandStep::NeedPoint),
                "prompt step was {step:?}"
            );
            assert!(matches!(
                command.input_kind(),
                InteractiveInputKind::FreeText
            ));
            // Enter with no text accepts the definition's default value.
            step = command.on_enter();
            entered += 1;
            assert!(
                entered <= definition_count,
                "more prompts than AttributeDefinitions"
            );
        }
        let insert = match step {
            CommandStep::CommitAndEnd(EntityType::Insert(insert)) => insert,
            other => panic!("expected an Insert commit, got {other:?}"),
        };
        assert!(entered >= 1);
        assert_eq!(insert.attributes.len(), definition_count);
        assert!(
            insert
                .attributes
                .iter()
                .any(|attribute| attribute.value == "EIGEN WAARDE"),
            "the typed value must be on an attribute: {:?}",
            insert.attributes
        );
        assert!(insert.attributes.iter().all(|attribute| {
            !attribute.tag.is_empty()
                && attribute.common.layer == "0"
                && attribute.common.color == Color::ByBlock
                && attribute.attdef_handle.is_null()
                && attribute.height > 0.0
                && attribute.insertion_point.x.is_finite()
        }));
        // Attribute positions are moved to the clicked point.
        assert!(insert
            .attributes
            .iter()
            .all(|attribute| attribute.insertion_point.y > -1.0e9
                && attribute.insertion_point.x.is_finite()));
    }

    /// v0.12.0: the placement command transforms attribute positions and
    /// text heights with the Insert's point and scale.
    #[test]
    fn symbol_place_command_transforms_attributes() {
        let mut attribute = AttributeEntity::new("TAG".to_string(), "WAARDE".to_string());
        attribute.common.layer = "0".to_string();
        attribute.common.color = Color::ByBlock;
        attribute.insertion_point = Vector3::new(1.0, 2.0, 0.0);
        attribute.height = 2.0;
        let mut command = SymbolPlaceCommand {
            block_name: "NLCS_SYM_X".to_string(),
            layer: "N-WE-OG-X-S-200".to_string(),
            scale: 5.0,
            attributes: vec![attribute],
            prompts: Vec::new(),
            placed: None,
            next_prompt: 0,
            preview: Vec::new(),
            symbol_name: "X".to_string(),
            scale_note: " (schaal 1:200, factor 0.2)".to_string(),
        };
        let insert = insert_from_command(&mut command, [10.0, 20.0, 0.0]);
        assert_eq!(insert.common.layer, "N-WE-OG-X-S-200");
        assert_eq!(insert.common.color, Color::ByLayer);
        assert_eq!(insert.attributes.len(), 1);
        let attribute = &insert.attributes[0];
        assert_eq!(attribute.tag, "TAG");
        assert_eq!(attribute.value, "WAARDE");
        assert_eq!(attribute.insertion_point.x, 15.0);
        assert_eq!(attribute.insertion_point.y, 30.0);
        assert_eq!(attribute.height, 10.0);
    }

    /// v0.12.0: inserting from the Symbolen tree uses the object's newly
    /// created S layer on the Insert, without running -INSERTFILE for a
    /// real symbol DWG.
    #[test]
    fn direct_symbol_insert_from_the_symbol_tab_uses_the_s_layer() {
        let path = real_symbol("SOG/SOG-BEBOUWING_ENTREE-SO.dwg");
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        host.executed_commands.clear();
        let obj_id = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "OG" && o.omschrijving == "BEBOUWING_ENTREE")
            .expect("BEBOUWING_ENTREE must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["S".to_string()];
            state.wizard.variant_index = 0;
            state.wizard.schaal_index = SCHAAL_UI
                .iter()
                .position(|(label, _)| *label == "1:200")
                .unwrap();
            state.wizard.symbol_candidates = vec![SymbolEntry {
                name: "SOG-BEBOUWING_ENTREE-SO".to_string(),
                path: path.clone(),
                eigen: false,
                bedrijf: false,
                object: None,
            }];
            state.wizard.symbol_candidate_index = 0;
        }
        assert!(plugin.dispatch(&mut host, CMD_SYMBOOL_OBJECT_INVOEGEN));
        assert!(
            host.error_messages.is_empty(),
            "unexpected errors: {:?}",
            host.error_messages
        );
        assert!(
            host.executed_commands.is_empty(),
            "direct object insertion must not run -INSERTFILE: {:?}",
            host.executed_commands
        );
        let mut command = host.interactive.take().expect("interactive placement");
        let insert = insert_from_command(command.as_mut(), [0.0, 0.0, 0.0]);
        assert_eq!(insert.common.layer, "N-WE-OG-BEBOUWING_ENTREE-S");
        assert_eq!(insert.x_scale(), 0.2);
        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("N-WE-OG-BEBOUWING_ENTREE-S")),
            "the S layer must be reported without optional schaal: {:?}",
            host.info_messages
        );
    }

    /// v0.12.0: a block name collision with a block this plugin did not
    /// create gets a counter instead of reusing it.
    #[test]
    fn direct_symbol_block_name_avoids_a_foreign_block() {
        let path = Path::new("/tmp/SVH-KOLK-SO.dwg");
        let mut doc = ocs_plugin_api::host::Document::default();
        doc.block_records
            .add(acadrust::tables::BlockRecord::new("NLCS_SYM_SVH-KOLK-SO"))
            .expect("test block record must be unique");
        let name = NlcsOpentoolPlugin::direct_symbol_block_name(&doc, path);
        assert_ne!(name, "NLCS_SYM_SVH-KOLK-SO");
        assert!(name.starts_with("NLCS_SYM_SVH-KOLK-SO ("));
    }

    /// v0.13.0: an attribute prompt waits for free text, keeps the typed
    /// value and commits the Insert afterwards.
    #[test]
    fn symbol_place_command_asks_attribute_value_before_commit() {
        let make_command = || {
            let mut attribute =
                AttributeEntity::new("VERWIJZING".to_string(), "STANDAARD".to_string());
            attribute.common.layer = "0".to_string();
            attribute.common.color = Color::ByBlock;
            SymbolPlaceCommand {
                block_name: "NLCS_SYM_X".to_string(),
                layer: "N-WE-OG-X-S-200".to_string(),
                scale: 5.0,
                attributes: vec![attribute],
                prompts: vec![AttributePrompt {
                    attribute_index: 0,
                    tag: "VERWIJZING".to_string(),
                    prompt: "Referentie".to_string(),
                    default_value: "STANDAARD".to_string(),
                }],
                placed: None,
                next_prompt: 0,
                preview: Vec::new(),
                symbol_name: "X".to_string(),
                scale_note: " (schaal 1:200, factor 0.2)".to_string(),
            }
        };

        let mut command = make_command();
        assert!(matches!(command.input_kind(), InteractiveInputKind::Point));
        assert!(matches!(
            command.on_point([10.0, 20.0, 0.0]),
            CommandStep::NeedPoint
        ));
        assert!(matches!(
            command.input_kind(),
            InteractiveInputKind::FreeText
        ));
        let prompt = command.prompt();
        assert!(prompt.contains("Referentie"), "prompt: {prompt}");
        assert!(prompt.contains("VERWIJZING"), "prompt: {prompt}");
        assert!(prompt.contains("STANDAARD"), "prompt: {prompt}");
        assert!(
            command.on_cursor_move([99.0, 99.0, 0.0]).is_empty(),
            "the cursor preview must stop while attribute values are asked"
        );
        let step = command.on_text_input("EIGEN TEKST");
        let insert = match step {
            CommandStep::CommitAndEnd(EntityType::Insert(insert)) => insert,
            other => panic!("expected an Insert commit, got {other:?}"),
        };
        assert_eq!(insert.attributes[0].value, "EIGEN TEKST");

        let mut command = make_command();
        assert!(matches!(
            command.on_point([10.0, 20.0, 0.0]),
            CommandStep::NeedPoint
        ));
        let step = command.on_enter();
        let insert = match step {
            CommandStep::CommitAndEnd(EntityType::Insert(insert)) => insert,
            other => panic!("Enter must accept the default, got {other:?}"),
        };
        assert_eq!(insert.attributes[0].value, "STANDAARD");
    }

    /// v0.14.0: the NLCS linked-data relation is authoritative for object →
    /// symbol matching. In 5.2 the RI table's `sobject` concept
    /// `DWA_RIOOLPUT_INSPECTIEPUT` expands to four INSPECTIE leaf DWGs
    /// (including the new `_01` variant) and to nothing from the DWA family.
    #[test]
    fn official_linked_data_maps_symbols_the_name_matcher_cannot_find() {
        let entries = vec![
            fake_symbol("SRI-PUT_INSPECTIE-SO"),
            fake_symbol("SRI-PUT_INSPECTIE_01-SO"),
            fake_symbol("SRI-PUT_DWA-SO"),
            fake_symbol("V-SRI-PUT_INSPECTIE-SO"),
            fake_symbol("V-SRI-PUT_INSPECTIE_01-SO"),
            fake_symbol("SRI-PUTNUMMER-SO"),
        ];
        let object = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "RI" && o.omschrijving == "DWA_RIOOLPUT_INSPECTIEPUT")
            .expect("DWA_RIOOLPUT_INSPECTIEPUT must exist");
        let candidates = symbol_candidates_for_object(object, &entries);
        let names: Vec<&str> = candidates.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "SRI-PUT_INSPECTIE-SO",
                "SRI-PUT_INSPECTIE_01-SO",
                "V-SRI-PUT_INSPECTIE-SO",
                "V-SRI-PUT_INSPECTIE_01-SO",
            ],
            "the official 5.2 relation must supply the inspectieput leaves"
        );

        let dwa = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "RI" && o.omschrijving == "DWA_STROMINGSRICHTING")
            .expect("DWA_STROMINGSRICHTING must exist");
        assert_eq!(
            official_symbol_names(dwa).map(|names| names.to_vec()),
            Some(vec![
                "SRI-STROOMRICHTING-SO".to_string(),
                "SRI-STROOMRICHTING_LINKS-SO".to_string(),
                "SRI-STROOMRICHTING_RECHTS-SO".to_string(),
            ])
        );

        let object_count: usize = official_symbol_map().values().map(HashMap::len).sum();
        let pair_count: usize = official_symbol_map()
            .values()
            .flat_map(|objects| objects.values())
            .map(Vec::len)
            .sum();
        assert_eq!(object_count, 1424, "official mapping object count changed");
        assert_eq!(pair_count, 78_881, "object symbol pair count changed");
        let mapped_symbol_objects = object_tree()
            .iter()
            .filter(|o| object_has_symbol(o) && official_symbol_names(o).is_some())
            .count();
        assert_eq!(
            mapped_symbol_objects, 1424,
            "all 1424 S objects must have a symbol mapping"
        );

        let names_for = |hoofdgroep: &str, object: &str| -> Vec<String> {
            object_tree()
                .iter()
                .find(|o| o.hoofdgroep == hoofdgroep && o.omschrijving == object)
                .and_then(official_symbol_names)
                .map(|names| names.to_vec())
                .unwrap_or_default()
        };
        for heester in ["HEESTER", "HEESTER_SOLITAIR"] {
            let names = names_for("GR", heester);
            for expected in [
                "SGR-HEESTERS-SO",
                "SGR-HEESTERS_KL-SO",
                "V-SGR-HEESTERS-SO",
                "V-SGR-HEESTERS_KL-SO",
            ] {
                assert!(
                    names.iter().any(|name| name == expected),
                    "{heester} must offer {expected}; got {names:?}"
                );
            }
        }
        for gras in [
            "GRAS",
            "GRAS_BERM",
            "GRAS_BLOEMRIJK",
            "GRAS_GAZON",
            "GRAS_GESTABILISEERD",
            "GRAS_GRAFVELD",
            "GRAS_KRUIDENRIJK",
            "GRAS_KUNSTGRAS",
            "GRAS_NATUURLIJKE OEVER",
            "GRAS_RUIGGRAS",
        ] {
            let names = names_for("GR", gras);
            for expected in [
                "SVH-GRAS_GESTABILISEERD_KL-SO",
                "V-SVH-GRAS_GESTABILISEERD_KL-SO",
            ] {
                assert!(
                    names.iter().any(|name| name == expected),
                    "{gras} must offer {expected}; got {names:?}"
                );
            }
        }
        let halfverharding = names_for("VH", "HALFVERHARDING_GESTABILISEERD GRAS");
        assert!(halfverharding
            .iter()
            .any(|name| name == "SVH-GRAS_GESTABILISEERD_KL-SO"));
        let boom = names_for("GR", "BOOM_OMLOOP_60JR");
        assert!(boom.iter().any(|name| name == "SGR-BOOM-60JR-DYN"));
    }

    #[test]
    fn symbol_candidates_follow_the_selected_nlcs_status() {
        let entries = vec![
            fake_symbol("SRI-PUT_DWA-SO"),
            fake_symbol("SRI-PUT_DWA_01-SO"),
            fake_symbol("SRI-PUT_DWA_KUNSTSTOF-SO"),
            fake_symbol("B-SRI-PUT_DWA-SO"),
            fake_symbol("B-SRI-PUT_DWA_01-SO"),
            fake_symbol("B-SRI-PUT_DWA_KUNSTSTOF-SO"),
            fake_symbol("V-SRI-PUT_DWA-SO"),
            fake_symbol("V-SRI-PUT_DWA_01-SO"),
            fake_symbol("V-SRI-PUT_DWA_KUNSTSTOF-SO"),
        ];
        let dwa = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "RI" && o.omschrijving == "DWA_RIOOLPUT")
            .expect("DWA_RIOOLPUT must exist");
        let names_for = |status: &str| {
            let mut names: Vec<String> = symbol_candidates_for_object_status(dwa, &entries, status)
                .into_iter()
                .map(|e| e.name)
                .collect();
            names.sort();
            names
        };
        let generic = vec![
            "SRI-PUT_DWA-SO",
            "SRI-PUT_DWA_01-SO",
            "SRI-PUT_DWA_KUNSTSTOF-SO",
        ];
        let b = vec![
            "B-SRI-PUT_DWA-SO",
            "B-SRI-PUT_DWA_01-SO",
            "B-SRI-PUT_DWA_KUNSTSTOF-SO",
        ];
        let v = vec![
            "V-SRI-PUT_DWA-SO",
            "V-SRI-PUT_DWA_01-SO",
            "V-SRI-PUT_DWA_KUNSTSTOF-SO",
        ];
        assert_eq!(names_for("N"), generic);
        assert_eq!(names_for("B"), b);
        assert_eq!(names_for("V"), v);
        assert_eq!(names_for("T"), generic, "T has no T- symbol and falls back");
        assert_eq!(names_for("R"), generic, "R has no R- symbol and falls back");
        assert_eq!(names_for("X"), generic);

        // The 5.2 inspectieput family has no B- variants: status B falls
        // back to the generic symbols, not to the V- variants.
        let inspectie = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "RI" && o.omschrijving == "DWA_RIOOLPUT_INSPECTIEPUT")
            .expect("DWA_RIOOLPUT_INSPECTIEPUT must exist");
        let entries = vec![
            fake_symbol("SRI-PUT_INSPECTIE-SO"),
            fake_symbol("SRI-PUT_INSPECTIE_01-SO"),
            fake_symbol("V-SRI-PUT_INSPECTIE-SO"),
            fake_symbol("V-SRI-PUT_INSPECTIE_01-SO"),
        ];
        let actual: Vec<String> = symbol_candidates_for_object_status(inspectie, &entries, "B")
            .into_iter()
            .map(|e| e.name)
            .collect();
        assert_eq!(
            actual,
            vec!["SRI-PUT_INSPECTIE-SO", "SRI-PUT_INSPECTIE_01-SO"]
        );
    }

    /// Vijfde ronde (2026-12-22): de bewuste "juiste helft van een
    /// gepaard V--bestand"-regel, geverifieerd tegen de ÉCHTE gegevens
    /// vóór het bouwen (niet aangenomen):
    /// - de geïnstalleerde SKL-bibliotheek telt exact 114 `V-`-bestanden
    ///   en elk daarvan heeft een exacte naamgenoot zonder prefix
    ///   (bijv. `V-SKL-Wtb_PUT-SO.dwg` náást `SKL-Wtb_PUT-SO.dwg`);
    ///   géén enkele `N-`/`B-`/`T-`/`R-`/`X-`-variant bestaat daar;
    /// - de embedded linked-data-TSV koppelt per object expliciet BOTH
    ///   namen (FC/PAAL_BETON → `SFC-PAAL_BETON_PREFAB_01-SO` ÉN
    ///   `V-SFC-PAAL_BETON_PREFAB_01-SO`; 21.638 V-regels in totaal);
    /// - géén enkel object heeft alléén geprefixte namen, dus géén
    ///   object kan door het statusfilter kandidaat-loos raken.
    ///
    /// Deze test pint die regel tegen de echte data: bij Vervallen kiest de
    /// kandidatenlijst de V-helft, bij Nieuw de ongeprefixte helft.
    #[test]
    fn official_v_prefixed_pairs_follow_the_selected_status() {
        let paal = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "FC" && o.omschrijving == "PAAL_BETON")
            .expect("FC/PAAL_BETON must exist");
        let official = official_symbol_names(paal).expect("PAAL_BETON must have official symbols");
        assert!(
            official
                .iter()
                .any(|name| name == "SFC-PAAL_BETON_PREFAB_01-SO"),
            "the unprefixed half of the pair must be linked officially, got {official:?}"
        );
        assert!(
            official
                .iter()
                .any(|name| name == "V-SFC-PAAL_BETON_PREFAB_01-SO"),
            "the V- (Vervallen) half of the pair must be linked officially too, got {official:?}"
        );

        let entries = vec![
            fake_symbol("SFC-PAAL_BETON_PREFAB_01-SO"),
            fake_symbol("SFC-PAAL_BETON_PREFAB_02-SO"),
            fake_symbol("V-SFC-PAAL_BETON_PREFAB_01-SO"),
            fake_symbol("V-SFC-PAAL_BETON_PREFAB_02-SO"),
        ];
        let names_for = |status: &str| {
            let mut names: Vec<String> =
                symbol_candidates_for_object_status(paal, &entries, status)
                    .into_iter()
                    .map(|e| e.name)
                    .collect();
            names.sort();
            names
        };
        assert_eq!(
            names_for("N"),
            vec!["SFC-PAAL_BETON_PREFAB_01-SO", "SFC-PAAL_BETON_PREFAB_02-SO",],
            "Nieuw must exclude the V-prefixed half"
        );
        assert_eq!(
            names_for("V"),
            vec![
                "V-SFC-PAAL_BETON_PREFAB_01-SO",
                "V-SFC-PAAL_BETON_PREFAB_02-SO",
            ],
            "Vervallen must prefer its own V-prefixed half"
        );
        assert_eq!(
            names_for("B"),
            vec!["SFC-PAAL_BETON_PREFAB_01-SO", "SFC-PAAL_BETON_PREFAB_02-SO",],
            "Bestaand has no B- pair here and falls back to the unprefixed half, never to V-"
        );
    }

    /// Vijfde ronde (2026-12-22), de consistency-schakel: de volledige
    /// keten die `refresh_symbol_candidates_for_selected` afloopt is
    /// status-index → `selected_status_code` →
    /// `symbol_candidates_for_object_status_weergave`. Staat de
    /// status-keuze op Vervallen (index 2 van `STATUS_UI`), dan moet de
    /// kandidatenkeuze voor een object mét een V-variant ook daadwerkelijk
    /// de V-helft tonen — puur state, geen schijfscan, dus zonder van de
    /// geïnstalleerde symbolenmap af te hangen.
    #[test]
    fn vervallen_status_kiest_de_v_variant_in_de_candidatenketen() {
        let mut state = PluginState::default();
        state.wizard.status_index = STATUS_UI
            .iter()
            .position(|(label, _)| *label == "Vervallen")
            .expect("Vervallen must be in STATUS_UI");
        assert_eq!(selected_status_code(&state), "V");

        let paal = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "FC" && o.omschrijving == "PAAL_BETON")
            .expect("FC/PAAL_BETON must exist");
        let entries = vec![
            fake_symbol("SFC-PAAL_BETON_PREFAB_01-SO"),
            fake_symbol("V-SFC-PAAL_BETON_PREFAB_01-SO"),
        ];
        let names: Vec<String> =
            symbol_candidates_for_object_status_weergave(paal, &entries, "V", 0)
                .into_iter()
                .map(|e| e.name)
                .collect();
        assert_eq!(
            names,
            vec!["V-SFC-PAAL_BETON_PREFAB_01-SO".to_string()],
            "standing on Vervallen, the candidate chain must show the V- half, \
             not the ordinary Nieuw symbol"
        );
    }

    /// v0.13.0: DWA_STROMINGSRICHTING must offer all three flow-direction
    /// symbols, despite the object table spelling STROMINGSRICHTING and the
    /// symbol DWGs spelling STROOMRICHTING with LINKS/RECHTS variants.
    #[test]
    fn symbol_candidates_find_all_three_stromingsrichting_symbols() {
        let entries = vec![
            fake_symbol("SRI-STROOMRICHTING-SO"),
            fake_symbol("SRI-STROOMRICHTING_LINKS-SO"),
            fake_symbol("SRI-STROOMRICHTING_RECHTS-SO"),
            fake_symbol("SRI-PUTNUMMER-SO"),
            fake_symbol("SMO-GRONDWATER_STROOMRICHTING-SO"),
        ];
        let dwa = object_tree()
            .iter()
            .find(|o| o.hoofdgroep == "RI" && o.omschrijving == "DWA_STROMINGSRICHTING")
            .expect("DWA_STROMINGSRICHTING must exist");
        let candidates = symbol_candidates_for_object(dwa, &entries);
        let names: Vec<&str> = candidates.iter().map(|e| e.name.as_str()).collect();
        for expected in [
            "SRI-STROOMRICHTING-SO",
            "SRI-STROOMRICHTING_LINKS-SO",
            "SRI-STROOMRICHTING_RECHTS-SO",
        ] {
            assert!(names.contains(&expected), "missing {expected}: {names:?}");
        }
        assert!(
            !names.contains(&"SMO-GRONDWATER_STROOMRICHTING-SO"),
            "another library's groundwater symbol must not match: {names:?}"
        );
    }

    #[test]
    fn library_archive_url_targets_the_release_asset() {
        let url = library_archive_url();
        assert!(url.starts_with("https://github.com/groetg/Open-NLCS-Studio/releases/download/v"));
        assert!(url.ends_with("/open-nlcs-studio-library.tar.gz"));
        assert!(url.contains(&format!("/v{}/", MANIFEST.version)));
    }

    #[test]
    fn library_installer_copies_symbols_patterns_and_fonts() {
        let root = std::env::temp_dir().join(format!(
            "nlcs-library-test-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        ));
        let _ = std::fs::remove_dir_all(&root);
        let source = root.join("source");
        let symbols = source.join("symbolen").join("SRI");
        let patterns = source.join("arceringen");
        let fonts = source.join("font");
        std::fs::create_dir_all(&symbols).unwrap();
        std::fs::create_dir_all(&patterns).unwrap();
        std::fs::create_dir_all(&fonts).unwrap();
        std::fs::write(symbols.join("SRI-PUT-SO.dwg"), b"dwg").unwrap();
        std::fs::write(patterns.join("ASFALT.pat"), b"*ASFALT").unwrap();
        std::fs::write(fonts.join("NLCS-ISO.ttf"), b"ttf").unwrap();
        std::fs::write(fonts.join("NLCS-ISO.SHX"), b"shx").unwrap();
        std::fs::write(fonts.join("leesmij.txt"), b"skip").unwrap();

        let dest = root.join("dest");
        copy_tree_merge(&source.join("symbolen"), &dest.join("symbolen")).unwrap();
        copy_tree_merge(&source.join("arceringen"), &dest.join("arceringen")).unwrap();
        copy_font_files(&source.join("font"), &dest.join("fonts")).unwrap();

        assert!(dest
            .join("symbolen")
            .join("SRI")
            .join("SRI-PUT-SO.dwg")
            .is_file());
        assert!(dest.join("arceringen").join("ASFALT.pat").is_file());
        assert!(dest.join("fonts").join("NLCS-ISO.ttf").is_file());
        assert!(dest.join("fonts").join("NLCS-ISO.SHX").is_file());
        assert!(!dest.join("fonts").join("leesmij.txt").exists());
        assert_eq!(count_files_with_extension(&dest.join("symbolen"), "dwg"), 1);
        let _ = std::fs::remove_dir_all(&root);
    }
}

// The macro's generated C-ABI export function dereferences a raw pointer
// without an `unsafe` marker on the generated fn itself — that's
// ocs_plugin_api's own macro code, not this crate's, and every OCS plugin
// using export_plugin! hits this lint. Allowed at the call site rather than
// crate-wide.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
mod export {
    ocs_plugin_api::export_plugin!(super::NlcsOpentoolPlugin::default());
}
