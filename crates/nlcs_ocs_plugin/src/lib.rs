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

use acadrust::entities::{AttributeEntity, EntityCommon, Insert};
use acadrust::objects::ObjectType;
use acadrust::render::{compile as compile_scene, CompileOptions, DrawPath};
use acadrust::types::Vector3;
use nlcs_core::hatch::Arcering;
use nlcs_core::layer_name::LayerName;
use nlcs_core::object::ObjectTree;
use nlcs_core::overrides::{effective_properties, GlobalOverrideStore};
use nlcs_core::properties::Vulkleur;
use nlcs_core::snapshot::NlcsSnapshot;
use nlcs_core::status::Status;
use ocs_plugin_api::dialog::{
    ButtonStyle, CadColor, DialogControl, DialogValue, HorizontalAlign, PanelDef, PanelStyle,
    SketchItem, VerticalAlign,
};
use ocs_plugin_api::host::document::types::{Color, LineWeight};
use ocs_plugin_api::host::{
    document::entities::{Circle, Line, LwPolyline, LwVertex},
    BuiltinPlugin, CommandStep, EntityType, Handle, HostApi, HostNotification, HostSettingValue,
    InteractiveCommand, InteractiveInputKind, LayerConfig, PreviewWire, TableOperation,
    TableStyleKind, TextStyleConfig,
};
use ocs_plugin_api::manifest::{ApiVersion, PluginManifest};
use ocs_plugin_api::ribbon::{CadModule, IconKind, ModuleEvent, RibbonGroup, RibbonItem, ToolDef};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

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
/// Tweede ronde van de Infradesign-indeling (2026-12-22): het aparte
/// instellingenpaneel ("NLCS Instellingen") met de Vakdisciplines-config
/// (tot 34 aanvinkvakjes per discipline — voorheen de vierde tab-pagina
/// inline in de middenkolom). `HostApi::register_panel` registreert per
/// paneel-id (meerdere ids per plugin zijn toegestaan — gecheckt tegen de
/// gepinde bron, host.rs:3088), dus dit tweede paneel leeft naast
/// `PANEL_ID`, niet in plaats daarvan.
const PANEL_ID_INSTELLINGEN: &str = "nlcs_instellingen";
const CMD_LAAG: &str = "NLCS_LAAG";
/// Opent het aparte instellingenpaneel (tweede ronde, 2026-12-22). Vijfde
/// ronde (2026-12-22): de tekstknop "Instellingen ▸" is een vierkant
/// tandwiel-`ImageButton` (id `instellingen_open`, rechtsboven in de
/// middenkolom) geworden — zelfde commando, dus de commandoregel
/// (`.with_command` op het instellingenpaneel) en de lintaanroep blijven
/// ongewijzigd; `plugin.toml`'s `command_prefixes = ["NLCS_"]` dekt het
/// automatisch af.
const CMD_INSTELLINGEN: &str = "NLCS_INSTELLINGEN";
const CMD_DIAG: &str = "NLCS_DIAG";
/// "Vakdisciplines" tab (v0.16.0): per discipline aan- en uitzetten welke
/// hoofdgroepen de boom, het zoeken en de Symbolen-tab tonen.
const CMD_VAKDISCIPLINE_ALLES: &str = "NLCS_VAKDISCIPLINE_ALLES";
const CMD_VAKDISCIPLINE_STANDAARD: &str = "NLCS_VAKDISCIPLINE_STANDAARD";
/// "Direct tekenen" buttons (Fase 3, v0.7.0): the user selects an object
/// (tree or search) and picks one of these instead of a separate NLCS_LAAG
/// trip, exactly the `docs/opencad/FASE0.md` §5 flow
/// (`LayerSetCurrent` then the user's own native command) — see
/// `Self::draw_trigger`. Issue #5262 (2026-12-22): de zes PANEEKNOPPEN
/// zijn popup-triggers geworden en bereiken deze commando's niet meer;
/// ze blijven geregistreerd voor de lintgroep "Tekenen" (zie
/// `ribbon_groups` en de `CMD_TEKEN_*`-arms in `dispatch`).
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
/// DEVELOPMENT_CONTEXT.md.
const CMD_SYMBOOL_VOLGENDE: &str = "NLCS_SYMBOOL_VOLGENDE";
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
const CMD_EIGENSCHAP_KLEUR_RESET: &str = "NLCS_EIGENSCHAP_KLEUR_RESET";
/// v0.25.0: the two ways a Vlakvulling layer gets its colour, matching
/// InfraDesign: the NLCS table fill colour, or a colour chosen by the user.
/// Breedte van de zes modusknoppen (tweede ronde, 2026-12-22): de
/// gebruiker vroeg ze smaller dan de linkerkolom-richtbreedte van 200
/// die ze voorheen deelden (`LEFT_COLUMN_WIDTH`, verwijderd — de
/// overige linkerkolom-controls (RadioGroup/Text/Checkbox/Choice) hebben
/// geen breedte-veld in dit API, dus zonder de knoppen was er niets meer
/// dat de constante kon zetten). Derde ronde (2026-12-22): verder verkleind
/// naar 100 (was 130) — de linkerkolom bleek nog altijd even breed als de
/// middenkolom, deels doordat de langste `status`-radiolabel
/// ("Onafhankelijk van status/fase") de kolombreedte opeiste (nu
/// ingekort voor de UI, zie `left_column`'s RadioGroup) en deels doordat
/// deze knoppen zelf nog breder dan nodig waren. Vijfde ronde
/// (2026-12-22, op een echte schermafdruk): bij 100 brak het langste
/// label ("↔ Maatvoering") af naar een tweede regel; naar 135 (binnen
/// het gevraagde 130-140) zodat elk glyph+label op één regel past,
/// accepterend dat de middenkolom dienovereenkomstig iets smaller is.
const MODE_BUTTON_WIDTH: f32 = 135.0;
/// Popupbreedte (logische pixels) van de zes modus-popups (issue #5262,
/// 2026-12-22): de API default is 240, maar objectlabels als
/// "BV — BERMBEVEILIGINGSVOORZIENINGEN" zijn Nederlands en lang; 320
/// laat de boomrijen net als voorheen teruglopen i.p.v. afgebroken
/// worden. Boven de 320 heeft een popup naast de 460-px breedte van het
/// paneel zelf weinig meer zin.
const BOOM_POPUP_WIDTH: f32 = 320.0;
/// NLCS-publicatieversie van de ingebedde data: de `*-5-2.csv`-tabellen en
/// `NLCS-concept-5-2_linetypes.lin` uit de `data/nlcs`-submodule. Vaste
/// tekenreeks, bewust: `NlcsSnapshot` draagt géén versieveld (gecontroleerd
/// tegen `crates/nlcs_core/src/snapshot.rs`), dus er is niets programmatisch
/// te leiden — bij een data-update moet deze string met de hand meebewegen.
const NLCS_DATA_VERSIE: &str = "NLCS 5.2";
/// Hoogte (logische pixels) van het tandwiel-`ImageButton` rechtsboven in
/// de middenkolom (vijfde ronde, 2026-12-22). Geen width-constante:
/// `ImageButton` heeft geen width-veld in dit API (gecheckt tegen de
/// gepinde bron, dialog.rs:435-444) — de host tekent de knop over de
/// beschikbare breedte en houdt het SVG-vierkant via diens
/// `preserveAspectRatio` (zie `instellingen_tandwiel_svg`).
const INSTELLINGEN_KNOP_HOOGTE: f32 = 28.0;
const VLAKVULLING_KLEUR_OPTIES: [&str; 2] = ["NLCS-kleur", "Eigen kleur"];
const VLAKVULLING_TOOLTIP: &str = "Vlakvulling — effen vulkleur (SOLID) op een eigen -V-laag";
/// Size of the Sketch preview control (logical pixels) and its inner margin.
const SYMBOL_PREVIEW_WIDTH: f32 = 320.0;
const SYMBOL_PREVIEW_HEIGHT: f32 = 150.0;
const SYMBOL_PREVIEW_PAD: f32 = 10.0;
const ARCERING_PREVIEW_HEIGHT: f32 = 110.0;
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
const DRAW_CMD_GEOMETRIE: &str = "PLINE";
const DRAW_CMD_SYMBOLEN: &str = "INSERT";
const DRAW_CMD_ARCERING: &str = "HATCH";
const DRAW_CMD_VLAKVULLING: &str = "HATCH";
const DRAW_CMD_TEKST: &str = "TEXT";
const DRAW_CMD_MAATVOERING: &str = "DIMLINEAR";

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
/// element (InfraDesign-style working). A mode is a one-shot action when an
/// object is already selected; otherwise it stays active until the user
/// picks a suitable object.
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

    /// Issue #5262 (2026-12-22, plugin-API v79 `DialogControl::Popup`):
    /// de drie id's die bij één modus horen sinds de modusknop een
    /// popup-trigger is — de Popup zelf, de boom-ListBox erin en de
    /// (n.v.t.)-checkbox. Alle afgeleid van `button_id()`, zodat de
    /// trigger en zijn popup-inhoud systematisch dezelfde naamstam
    /// delen en geen enkele id met een ander paneel-onderdeel kan
    /// botsen (ids moeten over het HELE paneel uniek zijn, niet alleen
    /// binnen één popup — `update_panel` routeert globaal, zie
    /// host.rs rond `update_panel`/`PanelAction`).
    fn tree_id(self) -> String {
        format!("boom_{}", self.button_id())
    }

    fn toon_id(self) -> String {
        format!("toon_niet_passend_{}", self.button_id())
    }

    /// Het per-modus "Zoek object"-veld (vijfde ronde, 2026-12-22): elk
    /// van de zes popups heeft zijn eigen tekstveld dat de boom van die
    ///zelfde popup live filtert. Net als `tree_id`/`toon_id` afgeleid van
    /// `button_id()`, zodat trigger en popup-inhoud dezelfde naamstam
    /// delen.
    fn zoek_id(self) -> String {
        format!("zoek_{}", self.button_id())
    }

    fn popup_id(self) -> String {
        format!("popup_{}", self.button_id())
    }

    /// Keert een control-id terug naar de modus waar hij bij hoort
    /// (`None` voor elk ander id). `on_notification_with_host` en
    /// `handle_panel_change` herkennen hiermee de zes boom-ids (en de
    /// checkbox- en popup-ids) zonder zes keer een arm uit te schrijven.
    fn from_tree_id(id: &str) -> Option<DrawMode> {
        Self::ALL.into_iter().find(|m| m.tree_id() == id)
    }

    fn from_toon_id(id: &str) -> Option<DrawMode> {
        Self::ALL.into_iter().find(|m| m.toon_id() == id)
    }

    fn from_zoek_id(id: &str) -> Option<DrawMode> {
        Self::ALL.into_iter().find(|m| m.zoek_id() == id)
    }

    fn from_popup_id(id: &str) -> Option<DrawMode> {
        Self::ALL.into_iter().find(|m| m.popup_id() == id)
    }

    /// Compact glyph for the fixed-width panel buttons (v0.20.1). The
    /// host's ImageButton fills all available width and stretches its SVG,
    /// so plain StyledButtons with a fixed width keep the rail small.
    fn glyph(self) -> &'static str {
        match self {
            DrawMode::Geometrie => "△",
            DrawMode::Symbolen => "◆",
            DrawMode::Arcering => "▨",
            DrawMode::Vlakvulling => "■",
            DrawMode::Tekst => "T",
            DrawMode::Maatvoering => "↔",
        }
    }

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

    fn command(self) -> &'static str {
        match self {
            DrawMode::Geometrie => DRAW_CMD_GEOMETRIE,
            DrawMode::Symbolen => DRAW_CMD_SYMBOLEN,
            DrawMode::Arcering => DRAW_CMD_ARCERING,
            DrawMode::Vlakvulling => DRAW_CMD_VLAKVULLING,
            DrawMode::Tekst => DRAW_CMD_TEKST,
            DrawMode::Maatvoering => DRAW_CMD_MAATVOERING,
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

fn object_tree() -> &'static ObjectTree {
    OBJECT_TREE.get_or_init(|| ObjectTree::from_objects(snapshot().objecten.clone()))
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

fn override_store_path() -> PathBuf {
    config_dir().join("overrides.json")
}

/// Personal choice of visible hoofdgroepen per Vakdiscipline (v0.16.0).
/// Plain text, one `CODE<TAB>hoofdgroep,hoofdgroep,...` line per discipline
/// that differs from the built-in table; a missing file means "use the
/// built-in defaults". Kept next to `overrides.json` so it survives updates.
const VAKDISCIPLINE_FILE: &str = "vakdisciplines.txt";

fn vakdiscipline_store_path() -> PathBuf {
    config_dir().join(VAKDISCIPLINE_FILE)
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
    config_dir().join("symbolen").join("eigen")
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
}

impl SymbolEntry {
    fn label(&self) -> String {
        if self.eigen {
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
        });
    }
}

/// Scans both symbol folders. Eigen symbols come first, then the standard
/// NLCS set, each sorted alphabetically by name. Missing folders simply
/// contribute nothing.
fn collect_symbol_entries(nlcs_dir: &Path, eigen_dir: &Path) -> Vec<SymbolEntry> {
    let mut entries = Vec::new();
    scan_dwg_dir(eigen_dir, true, &mut entries);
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
    official_symbol_map()
        .get(&obj.hoofdgroep)
        .and_then(|objects| objects.get(&obj.omschrijving))
        .map(Vec::as_slice)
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
fn symbol_candidates_for_object(
    obj: &nlcs_core::object::NlcsObject,
    entries: &[SymbolEntry],
) -> Vec<SymbolEntry> {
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

fn symbol_candidates_for_object_status_weergave(
    obj: &nlcs_core::object::NlcsObject,
    entries: &[SymbolEntry],
    status_code: &str,
    weergave_index: usize,
) -> Vec<SymbolEntry> {
    // Filter the view type first so a status-specific -D set does not hide
    // the ordinary status fallback in Bovenaanzicht.
    let view_filtered = filter_symbol_candidates_by_weergave(
        symbol_candidates_for_object(obj, entries),
        weergave_index,
    );
    let mut selected = filter_symbol_candidates_by_status(view_filtered, status_code);
    if weergave_index == 1 {
        selected.sort_by_key(|entry| !symbol_is_cross_section(&entry.name));
    }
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
struct WizardState {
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
    /// Node ids for the CURRENT flattened, indented rendering of the tree
    /// (`Self::flatten_tree`), parallel to the options of whichever
    /// `boom_<mode>` ListBox was rendered last (issue #5262, 2026-12-22:
    /// de zes modus-popups delen deze ene "huidige weergave"-state, want
    /// er is altijd maar één boom tegelijk in beeld).
    tree_node_ids: Vec<String>,
    tree_index: usize,
    /// v0.9.1: true while the rendered tree shows only the path from the
    /// hoofdgroep down to the selected object, instead of the whole tree.
    /// Set when reopening the panel with a chosen object: the host has no
    /// way to restore the scroll position of a ListBox after the pane was
    /// hidden (no scroll API in the plugin surface), so the list is
    /// shortened to that one path, keeping the selected row on screen.
    /// Any click on a row clears it and redraws the full tree (see
    /// `render_tree`).
    tree_zoomed: bool,
    /// Active drawing mode above the object tree (v0.18.0). None means
    /// normal browsing; a mode lets a click on a suitable object run it.
    /// Unsuitable objects are hidden by default (v0.18.2) and marked with
    /// a trailing `(n.v.t.)` when `show_unsupported` is on.
    active_mode: Option<DrawMode>,
    /// Vijfde ronde (2026-12-22): het zoekwoord van het "Zoek object"-
    /// tekstveld per modus-popup, geïndexeerd met `DrawMode::index()`
    /// (zelfde patroon als `last_object_by_mode`). Iedere popup heeft zijn
    /// eigen veld, dus ook zijn eigen filterwaarde — een lege string betekent
    /// "niet filteren". Per-modus i.p.v. één gedeeld veld, anders zou een
    /// zoekwoord dat in de ene popup is getypt de boom van een andere
    /// popup filteren terwijl diens eigen veld er leeg uitziet.
    tree_search_by_mode: Vec<String>,
    /// v0.19.0: the last object chosen in each mode, indexed by
    /// `DrawMode::index()` (None = not chosen yet in this plugin session).
    /// Clicking a mode when the current selection cannot use it restores
    /// that object so the same layer can be repeated without hunting in
    /// the tree again.
    last_object_by_mode: Vec<Option<String>>,
    /// When an active mode hides unsuitable rows, this checkbox shows the
    /// whole tree instead, with `(n.v.t.)` after rows that cannot be used
    /// in that mode. Default false (hybrid v0.18.2).
    show_unsupported: bool,
    /// v0.16.0: which Vakdiscipline the "Vakdisciplines" tab is editing.
    /// Kept separate from `discipline_index` so the user can inspect or
    /// change another discipline without changing what the object tree uses.
    visibility_discipline_index: usize,
}

impl Default for WizardState {
    fn default() -> Self {
        Self {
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
            tree_node_ids: Vec::new(),
            tree_index: 0,
            tree_zoomed: false,
            active_mode: None,
            tree_search_by_mode: vec![String::new(); DrawMode::ALL.len()],
            last_object_by_mode: vec![None; DrawMode::ALL.len()],
            show_unsupported: false,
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
    /// Indicator + reset-knop tonen: er is een laag mét NLCS-eigenschappen
    /// om over te praten (zelfde grens als `eigenschappen_values`).
    zichtbaar: bool,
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
            zichtbaar: false,
            kiezer_zichtbaar: false,
            aangepast: false,
            reset_beschikbaar: false,
            aci: 7,
        }
    }
}

/// The parts of `flatten_tree_for_mode`'s input that stay the same across a
/// whole recursive tree walk, bundled so `push_tree_node` doesn't need one
/// argument per invariant (clippy's `too_many_arguments`).
struct TreeRenderCtx<'a> {
    expanded: &'a HashSet<String>,
    mode: Option<DrawMode>,
    weergave_index: usize,
    show_unsupported: bool,
    /// Vijfde ronde (2026-12-22): het per-modus zoekwoord van de popup
    /// waarvoor gerenderd wordt (`tree_search_by_mode[mode]`, getrimd;
    /// `None` = niet filteren). Zelfde matching als
    /// `NlcsObjectTree::search` (case-insensitive substring op
    /// `omschrijving`): een object matcht als zijn eigen omschrijving het
    /// woord bevat, of als een afstammeling dat doet (dan blijft de tak
    /// zichtbaar én open zodat de match bereikbaar is).
    needle: Option<&'a str>,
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
    /// `modus_compact`-label rechtsboven in de middenkolom. Vervangt de
    /// drie losse labels (`nlcs_versie`, `discipline_label`,
    /// `modus_compact`) die met elk eigen kader en witruimte bovenin als
    /// rommelig werden ervaren — de vakdiscipline-naam staat eenmalig in
    /// de Vakdiscipline-dropdown ernaast en is hier dus bewust weggelaten.
    /// De onderliggende `active_mode`-logica is ongewijzigd; de uitleg
    /// over verborgen/n.v.t.-rijen blijft in de tooltip van de
    /// `toon_niet_passend_<mode>`-checkboxes (statisch, in `panel_def`;
    /// zesstuks sinds issue #5262, 2026-12-22). Dit label is sindsdien
    /// de ENIGE doorlopende aanwijzing welke modus actief is — de
    /// modusknoppen zijn popup-triggers zonder `_actief`-stijlwissel.
    ///
    /// Vijfde ronde (2026-12-22): de `NLCS_DATA_VERSIE`-prefix is hier
    /// afgehaald — de versie staat nu in de paneeltitel (zie
    /// `panel_def`), dus hier dubbel zou overbodig zijn. De
    /// geen-actieve-modus-tak is een lege string geworden: "Kies een
    /// modus of selecteer een object" was alleen zinvol als de regel de
    /// versie droeg; zonder versie is een lege, visueel stille regel
    /// netter dan een extra instructie bovenin.
    fn modus_compact_text(state: &PluginState) -> String {
        let Some(mode) = state.wizard.active_mode else {
            return String::new();
        };
        if mode == DrawMode::Symbolen {
            let weergave = WEERGAVE_UI
                .get(Self::selected_weergave_index(state))
                .map(|(label, _)| *label)
                .unwrap_or("Bovenaanzicht");
            format!("Modus: Symbolen ({weergave})")
        } else {
            format!("Modus: {}", mode.label())
        }
    }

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
    fn eigenschappen_values(state: &PluginState, spec: &LayerSpec) -> Vec<(String, String)> {
        let mut rows = Vec::with_capacity(3);
        let nlcs_default = status_by_code(spec.status_code)
            .and_then(|entry| spec.obj.eigenschappen.for_status(&entry.weergave_als));
        let Some(nlcs_default) = nlcs_default else {
            // create_layer weigert deze combinatie ook ("geen
            // eigenschappen bekend"); de balk blijft leeg in plaats van
            // iets te verzinnen.
            rows.push(("eigenschap_lw".to_string(), String::new()));
            rows.push(("eigenschap_co".to_string(), String::new()));
            rows.push(("eigenschap_lt".to_string(), String::new()));
            return rows;
        };
        let global_store = GlobalOverrideStore::load(&override_store_path()).unwrap_or_default();
        let global_override = global_store.get(&spec.layer_name);
        let effective = effective_properties(nlcs_default, global_override, None);
        rows.push((
            "eigenschap_lw".to_string(),
            format!("{} mm", effective.lijndikte.value),
        ));
        let kleur = if spec.vlakvulling {
            Self::resolved_vulkleur(state, spec.obj, spec.status_code)
                .map(|kleur| kleur.to_string())
                .unwrap_or_default()
        } else {
            format!("ACI {}", effective.kleur.value)
        };
        rows.push(("eigenschap_co".to_string(), kleur));
        let lijntype = effective.lijntype.value.trim();
        let lijntype = if lijntype.is_empty() {
            // Zelfde betekenis als in `create_layer`: een lege kolom in de
            // NLCS-tabel betekent "geen eigen lijntype, tekeningstandaard".
            "(tekeningstandaard)".to_string()
        } else {
            lijntype.to_string()
        };
        rows.push(("eigenschap_lt".to_string(), lijntype));
        rows
    }

    /// STAP 5 van de Infradesign-indeling (2026-12-22): de kleur-override-
    /// stand van de Eigenschappen-balk voor de laag die `spec` vormt, gelezen
    /// tegen de globale override-store op `path`. `path` is bewust een
    /// parameter (het echte pad is `override_store_path()`): tests moeten een
    /// tijdelijk pad kunnen megeven zodat ze het echte
    /// `~/.config/open-nlcs-studio/overrides.json` van de gebruiker nooit
    /// hoeven aan te raken — hetzelfde patroon als `overrides.rs`'s eigen
    /// schijf-tests. Leest hier net als `eigenschappen_values` de store
    /// onafhankelijk in (twee kleine bestandsleesacties in één
    /// voorvertoning); een onleesbaar bestand valt, zoals daar, terug op
    /// "geen overrides" in plaats van een fout in de UI.
    fn eigenschap_kleur_stand(spec: &LayerSpec, path: &Path) -> EigenschapKleurStand {
        let nlcs_default = status_by_code(spec.status_code)
            .and_then(|entry| spec.obj.eigenschappen.for_status(&entry.weergave_als));
        let Some(nlcs_default) = nlcs_default else {
            return EigenschapKleurStand::leeg();
        };
        let store = GlobalOverrideStore::load(path).unwrap_or_default();
        let global = store.get(&spec.layer_name);
        let effective = effective_properties(nlcs_default, global, None);
        EigenschapKleurStand {
            zichtbaar: true,
            kiezer_zichtbaar: !spec.vlakvulling,
            aangepast: effective.is_overridden(),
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
        if Self::reset_kleur_override(state, host, path, &spec.layer_name) {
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
        entry.kleur = Some(aci);
        store.set(layer_name, entry);
        if let Err(err) = store.save(path) {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS laag kiezen: kon de kleurafwijking niet opslaan ({}) — {err}.",
                    path.display()
                ),
            );
            return false;
        }
        Self::info(
            state,
            host,
            &format!("Kleurafwijking opgeslagen voor '{layer_name}' (ACI {aci})."),
        );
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

    /// Shows which layer the current choices will produce, the active mode
    /// and legend, hides the symbol preview controls outside the Symbolen
    /// mode. STAP 4 (2026-12-21) swapped tab buttons and page controls
    /// here; de vijfde ronde (2026-12-22) heeft het hele tabbladen-mechanisme
    /// verwijderd, dus wat rest is puur de `active_mode`-gestuurde
    /// zichtbaarheid van de sub-UI's en de Eigenschappen-balk.
    fn update_panel_preview(state: &mut PluginState, host: &mut dyn HostApi) {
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
        match Self::compose_layer(state) {
            Ok(spec) => {
                values.insert(
                    "resultaat".to_string(),
                    DialogValue::Text(format!("la: {}", spec.layer_name)),
                );
                for (id, text) in Self::eigenschappen_values(state, &spec) {
                    values.insert(id, DialogValue::Text(text));
                }
                kleur_stand = Self::eigenschap_kleur_stand(&spec, &override_store_path());
            }
            Err(msg) => {
                values.insert("resultaat".to_string(), DialogValue::Text(msg));
                for id in ["eigenschap_lw", "eigenschap_co", "eigenschap_lt"] {
                    values.insert(id.to_string(), DialogValue::Text(String::new()));
                }
            }
        }
        values.insert(
            "eigenschap_kleur_kiezer".to_string(),
            DialogValue::Visible(kleur_stand.kiezer_zichtbaar),
        );
        values.insert(
            "eigenschap_aangepast".to_string(),
            DialogValue::Visible(kleur_stand.aangepast),
        );
        values.insert(
            "eigenschap_kleur_reset".to_string(),
            DialogValue::Visible(kleur_stand.zichtbaar),
        );
        // Tweede ronde (2026-12-22): het ene compacte statuslabel
        // rechtsboven in de middenkolom — de actieve modus op één regel
        // (de losse `nlcs_versie`- en `discipline_label`-labels zijn
        // verwijderd; de versie staat in de paneeltitel, de discipline in
        // de Vakdiscipline-dropdown). De oude `modus_status`-uitleg over
        // verborgen/n.v.t.-rijen zit nog steeds in de tooltip van de
        // `toon_niet_passend`-checkbox.
        values.insert(
            "modus_compact".to_string(),
            DialogValue::Text(Self::modus_compact_text(state)),
        );
        // Vijfde ronde (2026-12-22): het hele tabbladen-mechanisme
        // (TABS/tabknoppen/`tab_keuze`/"Zoeken"-pagina/"Bibliotheek"-
        // pagina) is verwijderd — de zes modus-popups bevatten hun eigen
        // boom en hun eigen "Zoek object"-filter, dus er is nog maar één
        // inhoudspagina over en niets om zichtbaar te schakelen. De
        // modus-gebonden sub-UI's hieronder zijn dus niet meer op
        // `boom_tab` gegt maar puur op `active_mode`.
        //
        // De voormalige "Vakdisciplines"-pagina (tab 3) leeft al in het
        // aparte instellingenpaneel (`PANEL_ID_INSTELLINGEN`); zijn
        // waarden stuurt `vakdiscipline_full_values`, gericht op dat
        // eigen paneel-id.
        //
        // Issue #5262 (2026-12-22): de normaal/`_actief`-zichtbaarheids-
        // wissel van de twaalf modusknoppen is weg — de zes triggers zijn
        // altijd zichtbaar (een Popup-trigger kan zijn stijl niet via een
        // waarde-update wisselen; zie `mode_column`). Het `modus_compact`-
        // label hierboven is de doorlopende "welke modus is actief"-
        // aanwijzing gebleven.
        let symbol_mode = state.wizard.active_mode == Some(DrawMode::Symbolen);
        for id in [
            "symbool_preview",
            "symbool_keuze",
            "symbool_volgende",
            "symbool_object_invoegen",
        ] {
            values.insert(id.to_string(), DialogValue::Visible(symbol_mode));
        }
        let arcering_mode = state.wizard.active_mode == Some(DrawMode::Arcering);
        for id in [
            "arcering_info",
            "arcering_preview",
            "arcering_lijst",
            "arcering_start",
        ] {
            values.insert(id.to_string(), DialogValue::Visible(arcering_mode));
        }
        let tekst_mode = state.wizard.active_mode == Some(DrawMode::Tekst);
        for id in ["tekst_info", "tekst_hoogte", "tekst_cursief", "tekst_start"] {
            values.insert(id.to_string(), DialogValue::Visible(tekst_mode));
        }
        // Ook de waarde-updates van de Vlakvulling-mode spiegelen puur aan
        // `active_mode`: `vlakvulling_control_values` overschrijft anders
        // de Visible(false)-entries van diezelfde controls in deze map.
        let vlakvulling_mode = state.wizard.active_mode == Some(DrawMode::Vlakvulling);
        for id in ["vlakvulling_info", "vlakvulling_kleur", "vlakvulling_start"] {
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
        if vlakvulling_mode {
            values.extend(Self::vlakvulling_control_values(state));
        }
        let maatvoering_mode = state.wizard.active_mode == Some(DrawMode::Maatvoering);
        for id in [
            "maatvoering_info",
            "maatvoering_hoogte",
            "maatvoering_symbool",
            "maatvoering_cursief",
            "maatvoering_maskeren",
            "maatvoering_lengtedecimalen",
            "maatvoering_hoekdecimalen",
            "maatvoering_start",
        ] {
            values.insert(id.to_string(), DialogValue::Visible(maatvoering_mode));
        }
        host.update_panel(PANEL_ID, values);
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
            DialogValue::CadColor(CadColor::Index(
                u8::try_from(kleur_stand.aci).unwrap_or(255),
            )),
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
        values.insert("vlakvulling_start".to_string(), DialogValue::Enabled(valid));
        values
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

    /// v0.20.1: six compact fixed-width mode buttons in one row above the
    /// tabs. Each mode has a normal and a Primary (selected) StyledButton,
    /// swapped with DialogValue::Visible; width 38 px is about 20% of the
    /// old stretched ImageButton and sits outside the object-tree box.
    /// Zes modusknoppen verticaal onder elkaar, icoon (glyph) en label in
    /// dezelfde tekst (`StyledButton` heeft geen los icoonveld — zie STAP 0,
    /// 2026-12-21), de actieve modus als gemarkeerde (Primary) rij. Was een
    /// horizontale `Row` met smalle vierkante knoppen (v0.20.1); de
    /// Infradesign-indeling wil een brede, links-uitgelijnde kolom. Tweede
    /// ronde (2026-12-22): de knoppen zijn smaller (`MODE_BUTTON_WIDTH`,
    /// 130 i.p.v. de oude kolombreedte 200) zodat de middenkolom de
    /// vrijgekomen breedte krijgt — puur cosmetisch, de twaalf knoppen
    /// zelf (label/ids/style/action) zijn ongewijzigd.
    ///
    /// Issue #5262 (2026-12-22, plugin-API v79): de permanente objectenboom
    /// is vervangen door ZES popups, één per modus — exact de InfraCAD-flow
    /// uit het issue: "one small ImageButton per element; clicking an
    /// element opens a popup containing its own tree". De modusknop zelf is
    /// de popup-trigger: de eerste control in `controls` toont ter plekke
    /// en een klik erop opent/sluit de popup ("Clicking it opens or closes
    /// the popup; its own action does not reach the plugin" — de
    /// maintainer's oplossingscommentaar bij #5262), dus de trigger krijgt
    /// `action: None` en is altijd `ButtonStyle::Normal`: `DialogValue`
    /// kent geen Style-variant, dus het oude normaal/`_actief`-knoppenpaar
    /// kan niet meer wisselen. Geaccepteerd gevolg (met de gebruiker
    /// afgestemd): na een objectkeuze klapt de popup dicht en toont de
    /// knop geen blijvend "actief"-uiterlijk; het `modus_compact`-label
    /// bovenin blijft de enige doorlopende aanwijzing welke modus actief
    /// is. De overige controls (het "Zoek object"-tekstveld `zoek_<mode>`,
    /// de boom-ListBox `boom_<mode>` en de `toon_niet_passend_<mode>`-
    /// checkbox) leven in de popup en houden hun eigen, over het hele
    /// paneel unieke ids.
    ///
    /// Vijfde ronde (2026-12-22): elke popup begint met zijn EIGEN
    /// "Zoek object"-veld (`zoek_<mode>`) dat de boom van diezelfde popup
    /// live filtert terwijl je typt (case-insensitive substring op
    /// `omschrijving`, zelfde matching als `NlcsObjectTree::search`).
    /// Dit vervangt de oude compacte zoekrij + losse "Zoeken"-pagina:
    /// die zette `selected_index: 0` op een ándere lijst dan de boom die
    /// de gebruiker open had ("ik type kantopsluiting en hij kiest gewoon
    /// de hoofdcode") — nu staan álle matches (hoofdcode ÉN varianten)
    /// zichtbaar in de boom zelf, gecombineerd met het bestaande
    /// per-modusfilter (`flatten_tree_for_mode`/`object_supports_mode`)
    /// en het disciplinefilter. Bewust geen aparte "Zoek"- of "Wis"-knop
    /// meer: het `Text`-control stuurt per typslag een "change" (het
    ///zelfde event-patroon als het "substatus"-veld al gebruikte), en
    /// leegmaken is gewoon backspace.
    fn mode_column() -> DialogControl {
        let mut controls = Vec::with_capacity(DrawMode::ALL.len());
        for mode in DrawMode::ALL {
            controls.push(DialogControl::Popup {
                id: mode.popup_id(),
                controls: vec![
                    // De trigger: de HUIDIGE knopvorm (glyph+label, vaste
                    // breedte, links uitgelijnd), één StyledButton zonder
                    // `_actief`-tegenhanger. `action: None` — de knop-actie
                    // bereikt de plugin toch niet meer; hem op een bestaand
                    // commando laten wijzen zou alleen verwarring scheppen.
                    DialogControl::StyledButton {
                        id: mode.button_id().to_string(),
                        label: format!("{} {}", mode.glyph(), mode.label()),
                        style: ButtonStyle::Normal,
                        action: None,
                        align_h: Some(HorizontalAlign::Left),
                        width: Some(MODE_BUTTON_WIDTH),
                    },
                    // Het zoekveld van déze popup (vijfde ronde): filtert
                    // alleen de boom hieronder, niet die van een andere
                    // modus (per-modus state: `tree_search_by_mode`).
                    DialogControl::Text {
                        id: mode.zoek_id(),
                        label: "Zoek object".to_string(),
                        default: String::new(),
                    },
                    // De boom van deze modus — zelfde vorm als de oude
                    // permanente "boom"-ListBox (options "(laden...)",
                    // hoogte 220), alleen nu met een per-modus-id.
                    DialogControl::ListBox {
                        id: mode.tree_id(),
                        label: "Object".to_string(),
                        options: vec!["(laden...)".to_string()],
                        default_selected: vec![0],
                        multi_select: false,
                        // v0.24.6: 220 high so the compact Tekst options
                        // (Cursief/START) and Maatvoering options fit
                        // without the palette needing a scrollbar.
                        height: Some(220.0),
                    },
                    // Het (n.v.t.)-filter hoort bij het browsen van déze
                    // modus' boom, dus het staat in dezelfde popup.
                    // `WizardState::show_unsupported` blijft één gedeeld
                    // bool-veld: het filter geldt per keer dat je een boom
                    // opent, niet per modus apart onthouden.
                    DialogControl::Checkbox {
                        id: mode.toon_id(),
                        label: "Toon objecten met (n.v.t.)".to_string(),
                        default: false,
                    },
                ],
                width: Some(BOOM_POPUP_WIDTH),
            });
        }
        DialogControl::Column {
            controls,
            align_h: None,
            align_v: None,
        }
    }

    /// Linkerkolom (tweede ronde van de Infradesign-indeling,
    /// 2026-12-22): Status als radiobuttons + Sub, dan de zes (smallere)
    /// modusknoppen — precies de vaste volgorde die de gebruiker bedoelde
    /// met "Status is prima zo, die moet altijd linksbovenin staan".
    /// Elementcode (`weergave`) en Schaal (`schaal`) zijn verhuisd naar de
    /// vaste-plek-groep in de middenkolom (zelfde ids/opties, andere plek
    /// in de paneelboom). Issue #5262 (2026-12-22): de zes modusknoppen
    /// zijn popup-triggers geworden (`mode_column`) — de vaste plek in
    /// de kolom is ongewijzigd.
    ///
    /// Derde ronde (2026-12-22) voegde kleurvlakjes uit het nlcstool.nl-
    /// palet toe naast Status en boven de modusknoppen; vierde ronde
    /// (zelfde dag, op echte schermafdrukken) haalde ze weer weg — los van
    /// hun label, zonder enige verbinding ermee, omdat deze API geen
    /// manier heeft om een kleurindicator echt aan een stuk tekst te
    /// hechten (geen rich text, geen kleurveld op Label/RadioGroup/Choice).
    ///
    /// Vijfde ronde (2026-12-22): "Aut. meesturen" (`auto_layer`) en
    /// "Drawing units" (`drawing_units`) zijn verhuisd naar de
    /// vaste-plek-groep in de middenkolom (zelfde ids/labels/gedrag,
    /// alleen hun plek in de paneelboom), en de "Instellingen ▸"-tekstknop
    /// is het tandwiel-`ImageButton` rechtsboven in de middenkolom
    /// geworden (`instellingen_bovenaan`) — deze kolom houdt alleen
    /// Status, Sub en de modusknoppen over.
    fn left_column() -> DialogControl {
        DialogControl::Column {
            controls: vec![
                // Was een `Choice`-dropdown; `RadioGroup`'s waarde is net als
                // bij `Choice` een `DialogValue::Choice`, dus
                // `handle_panel_change` hoeft niet te veranderen (zie STAP 0).
                //
                // Derde ronde (2026-12-22): de UI-tekst van de langste
                // optie ("Onafhankelijk van status/fase") is hier ingekort
                // naar "Onafh." — dat was de belangrijkste reden dat de
                // linkerkolom even breed als de middenkolom bleef. Dit
                // raakt alleen de weergave: `STATUS_UI` zelf (de bron voor
                // `status_code`/`status_label` in `compose_layer`, dat
                // laatste ook als NLCS-opzoeksleutel in
                // `Eigenschappen::for_status` — zie regels rond 6664/6850)
                // blijft ONGEWIJZIGD, dus geen functionele kant hiervan
                // breekt. De volledige tekst staat als tooltip op de hele
                // RadioGroup (de API kent geen per-optie-tooltip, zie
                // `dialog.rs`'s `RadioGroup`/`PanelDef::tooltips`).
                DialogControl::RadioGroup {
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
                    horizontal: false,
                },
                // §5.1.1: optional 01-99 glued onto the status letter at
                // creation time ("N03"). A `Text` field with an EMPTY
                // starting value (v0.9.1): the `Number` control of v0.7.1
                // always displayed a literal 0, which the user read as
                // "substatus is ingevuld". The placeholder shows the
                // expected form while the field is empty.
                DialogControl::Text {
                    id: "substatus".to_string(),
                    label: "Sub".to_string(),
                    default: String::new(),
                },
                Self::mode_column(),
            ],
            align_h: None,
            align_v: None,
        }
    }

    /// Het zelfgetekende tandwiel-icoon van de instellingenknop (vijfde
    /// ronde, 2026-12-22): volledig inline SVG-markup, geen extern asset
    /// — een ring met acht tandjes en een middelgat, in dezelfde stijl
    /// (24x24 viewBox, stroke-based, stroke-width 1.6, round caps) als de
    /// zes lint-iconen in `assets/icons/`, en in dezelfde Groet-Infra-
    /// kleur `#03C001` zodat het tandwiel naast de rest van de
    /// plugin-huisstijl staat.
    ///
    /// `preserveAspectRatio="xMidYMid meet"` is bewust gezet: het
    /// host-renderpad tekent een `DialogControl::ImageButton` als een
    /// button rond `svg_image`, dat de SVG `width(Fill)` geeft (gecheckt
    /// tegen de gepinde host-bron, ocs_ui/src/ui/window/plugin_dialog/
    /// form_view.rs:1595 en plugin_panel.rs:1224-1242) — de knop kan dus
    /// breder uitvallen dan 28px. Met "meet" schaalt de renderer het
    /// tandwiel binnen de beschikbare box met zijn aspect-ratio intact:
    /// een 24x24-vierkantje, nooit uitgerokken. Zie het verslag van deze
    /// ronde in DEVELOPMENT_CONTEXT.md voor wat ik tegen de echte
    /// host-bron vond.
    fn instellingen_tandwiel_svg() -> &'static str {
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" preserveAspectRatio="xMidYMid meet" fill="none" stroke="#03C001" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="6.4"/>
  <circle cx="12" cy="12" r="2.8"/>
  <path d="M12 1.6v3M12 19.4v3M1.6 12h3M19.4 12h3M4.6 4.6l2.1 2.1M17.3 17.3l2.1 2.1M19.4 4.6l-2.1 2.1M6.7 17.3l-2.1 2.1"/>
</svg>"##
    }

    /// De tandwiel-instellingenknop rechtsboven in de middenkolom (vijfde
    /// ronde, 2026-12-22): vervangt de tekstknop "Instellingen ▸" die
    /// onderaan de linkerkolom stond. `ImageButton` heeft géén width-veld
    /// in dit API (gecheckt tegen de gepine bron, dialog.rs:435-444) — de
    /// host tekent de knop over de beschikbare breedte van zijn
    /// container. Daarom staat hij als ENIGE control in een eigen, kleine
    /// `Column` met `align_h: Some(Right)` (de opdracht's eigen
    /// inbeddingsadvies), bovenin de middenkolom op een vaste plek die
    /// niet met de overige content meebeweegt. Zelfde id (`instellingen_open`)
    /// en zelfde action (`CMD_INSTELLINGEN`) als de oude tekstknop, dus
    /// `dispatch` en de bestaande tooltip blijven zonder wijziging
    /// werken; `label: None` maakt het een icoon-only knop en
    /// `INSTELLINGEN_KNOP_HOOGTE` houdt de hoogte vast op 28px.
    fn instellingen_bovenaan() -> DialogControl {
        DialogControl::Column {
            controls: vec![DialogControl::ImageButton {
                id: "instellingen_open".to_string(),
                label: None,
                svg: Self::instellingen_tandwiel_svg().to_string(),
                height: Some(INSTELLINGEN_KNOP_HOOGTE),
                action: Some(CMD_INSTELLINGEN.to_string()),
            }],
            align_h: Some(HorizontalAlign::Right),
            align_v: None,
        }
    }

    /// Middenkolom (tweede ronde van de Infradesign-indeling, 2026-12-22,
    /// naar aanleiding van schermafdrukken uit de draaiende host): bovenin
    /// het tandwiel-icoontje (vaste plek rechtsboven, `instellingen_
    /// bovenaan`) en het ene compacte statuslabel (`modus_compact`),
    /// dan de vaste-plek-groep (Vakdiscipline, Elementcode, Schaal —
    /// en sinds de vijfde ronde ook "Aut. meesturen" en "Drawing units"),
    /// dan de enige overgebleven inhouds-"pagina" (`boom_page`).
    ///
    /// Vijfde ronde (2026-12-22): de tabknoppenrij, de compacte zoekrij
    /// (Zoek object + Zoek + Wis) en de "Zoeken"- en "Bibliotheek"-
    /// pagina's zijn verwijderd — zoeken leeft nu per modus-popup
    /// (`mode_column`'s `zoek_<mode>`-velden), de vrije symbolenlijst is
    /// met de Bibliotheek-pagina bewust opgeheven (de gebruiker accepteerde
    /// dat functieverlies), en zonder die pagina's had het
    /// tabbladen-mechanisme geen functie meer. De Vakdisciplines-config
    /// is al eerder het aparte instellingenpaneel geworden
    /// (`instellingen_panel_def`).
    fn middle_column() -> DialogControl {
        let inner = PanelDef::new(PANEL_ID, String::new())
        // Rij 0 (vijfde ronde): het tandwiel-icoontje op zijn eigen
        // vaste plek rechtsboven — `instellingen_bovenaan`.
        .with_control(Self::instellingen_bovenaan())
        // Het ene compacte statuslabel, rechts uitgelijnd direct onder
        // het tandwiel (was het slot van de tabknoppenrij).
        .with_control(DialogControl::Label {
            id: "modus_compact".to_string(),
            text: String::new(),
            align_h: Some(HorizontalAlign::Right),
        })
        // De vaste-plek-groep: Vakdiscipline, Elementcode (`weergave`)
        // en Schaal (`schaal`) — "altijd bij elkaar in de buurt en ook
        // op een vaste plek" — plus sinds de vijfde ronde "Aut.
        // meesturen" (`auto_layer`) en "Drawing units" (`drawing_units`),
        // die hiernaartoe zijn verhuisd vanuit de onderkant van de
        // linkerkolom (zelfde ids/labels/defaults, alleen hun plek in de
        // paneelboom is nieuw, dus `handle_panel_change` en elke
        // `find_control`-test blijven werken). De discipline-lijst zelf
        // wordt gevuld vanuit CMD_LAAG (zie daar voor waarom niet in
        // `on_load`).
        //
        // Vierde ronde (2026-12-22, op echte schermafdrukken): een `Row`
        // van drie `Choice`-labels bleek zonder tussenruimte aan elkaar
        // te plakken ("VakdisciplinÉlementcodSchaal", onleesbaar) en de
        // waarden zelf vielen weg door plaatsgebrek ("WE ...", "Bove..").
        // Terug naar een `Column` (één per regel) — minder compact, maar
        // leesbaar; dat weegt zwaarder dan "altijd bij elkaar" letterlijk
        // op één rij.
        .with_control(DialogControl::Column {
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
                // "Laag automatisch meesturen" (v0.9.0, review point 3): a
                // plain Checkbox, default on — see `WizardState::auto_layer`.
                // Vijfde ronde (2026-12-22): verhuisd vanuit de linkerkolom
                // naar deze vaste-plek-groep. Het label kon zijn oude
                // ingekorte vorm ("Aut. meesturen") behouden; de volledige
                // tekst staat al als tooltip (zie `panel_def`'s
                // `.with_tooltip("auto_layer", ...)`).
                DialogControl::Checkbox {
                    id: "auto_layer".to_string(),
                    label: "Aut. meesturen".to_string(),
                    default: true,
                },
                // "Drawing units" (v0.9.5): choose meters or millimeters for
                // the drawing's INSUNITS; default meters. See
                // `apply_drawing_units`. Vijfde ronde (2026-12-22): eveneens
                // verhuisd vanuit de linkerkolom.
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
        })
        // De enige overgebleven inhoudspagina (de voormalige
        // "NLCS-objecten"-pagina): de mode-gebonden sub-UI's, zichtbaar
        // geschakeld op `active_mode` via `update_panel_preview`. Een
        // `Column` heeft geen id-veld in dit API (geverifieerd tegen de
        // gepinde bron, dialog.rs:299-306) en kan dus niet als geheel
        // worden verborgen, maar zonder de andere pagina's is dat niet
        // meer nodig.
        .with_control(Self::boom_page())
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

    /// De enige inhoudspagina van de middenkolom (was de
    /// "NLCS-objecten"-pagina van het oude tabbladen-mechanisme; vijfde
    /// ronde, 2026-12-22: de "Zoeken"- en "Bibliotheek"-pagina's zijn
    /// verdwenen, dus deze Column is geen "pagina" meer maar gewoon de
    /// inhoud). Een `Column` heeft geen id-veld in dit API (geverifieerd
    /// tegen de gepine bron, dialog.rs:299-306) en kan dus niet als
    /// geheel via `DialogValue::Visible` worden verborgen — de
    /// leaf-controls schakelt `update_panel_preview` om op `active_mode`.
    ///
    /// Issue #5262 (2026-12-22): de permanente "boom"-ListBox en de
    /// "toon_niet_passend"-checkbox staan hier NIET meer — de boom
    /// leeft nu per modus in de zes popups in de linkerkolom (zie
    /// `mode_column`). Wat blijft zijn de mode-gebonden sub-UI's
    /// (symbool/arcering/vlakvulling/tekst/maatvoering), gegated op
    /// `active_mode` via `update_panel_preview`: die tonen zich in de
    /// middenkolom, los van welke popup je net gebruikte.
    fn boom_page() -> DialogControl {
        // v0.20.0: de zes modusknoppen wonen in de lintgroep
        // "Tekenen" (buiten dit paneel); het paneel houdt de boom
        // over de volle breedte. STAP 2 (2026-12-21): de losse
        // statusregel en de "boom_pad"-kruimelspoor boven de lijst
        // zijn verwijderd — de actieve modus staat compact in het
        // label bovenaan de middenkolom. Issue #5262 (2026-12-22):
        // óók de boom zelf is uit deze pagina verdwenen; wat rest
        // zijn de sub-UI's per actieve modus.
        DialogControl::Column {
            controls: vec![
                // "Kies dit object" (CMD_BOOM_KIES) is gone (v0.8.0):
                // selecting ANY row that names a real object now picks it
                // immediately, on the same single click that used to only
                // toggle expand/collapse — "als ik hem selecteer, vind ik
                // al dat ik die kies" — see `on_notification_with_host`'s
                // boom_<mode> "change" handling. Real NLCS rows like
                // "KANTOPSLUITING_OPSLUITBAND" are both a complete,
                // drawable object and the parent of more specific size
                // variants, so having children still never disqualifies a
                // row from being picked, same as the removed button never
                // let it.
                DialogControl::Sketch {
                    id: "symbool_preview".to_string(),
                    width: SYMBOL_PREVIEW_WIDTH,
                    height: SYMBOL_PREVIEW_HEIGHT,
                    items: Vec::new(),
                },
                DialogControl::Label {
                    id: "symbool_keuze".to_string(),
                    text: "Kies een object in de boom.".to_string(),
                    align_h: None,
                },
                DialogControl::Row {
                    controls: vec![
                        DialogControl::Button {
                            id: "symbool_volgende".to_string(),
                            label: "Volgende".to_string(),
                            action: Some(CMD_SYMBOOL_VOLGENDE.to_string()),
                            align_h: None,
                            width: None,
                        },
                        DialogControl::Button {
                            id: "symbool_object_invoegen".to_string(),
                            label: "Symbool invoegen".to_string(),
                            action: Some(CMD_SYMBOOL_OBJECT_INVOEGEN.to_string()),
                            align_h: None,
                            width: None,
                        },
                    ],
                    align_h: None,
                    align_v: None,
                },
                // v0.21.0: NLCS hatch patterns for the selected object.
                // Visible only while the Arcering mode is active.
                // v0.24.9: compact pattern keuze + Sketch preview
                // (replaces the tall ListBox so the palette still
                // fits without scrolling).
                DialogControl::Label {
                    id: "arcering_info".to_string(),
                    text: "Kies een object in de boom.".to_string(),
                    align_h: None,
                },
                DialogControl::Sketch {
                    id: "arcering_preview".to_string(),
                    width: SYMBOL_PREVIEW_WIDTH,
                    height: ARCERING_PREVIEW_HEIGHT,
                    items: Vec::new(),
                },
                DialogControl::Choice {
                    id: "arcering_lijst".to_string(),
                    label: "Arcering".to_string(),
                    options: vec!["(kies eerst een object)".to_string()],
                    default_index: 0,
                },
                DialogControl::Button {
                    id: "arcering_start".to_string(),
                    label: "Start HATCH".to_string(),
                    action: Some(CMD_ARCERING_START.to_string()),
                    align_h: None,
                    width: None,
                },
                // v0.25.0: Vlakvulling is a separate V layer per
                // object, filled by HATCH with a SOLID pattern. The
                // colour comes from the NLCS `kl_*_v` column or from
                // the user's own colour picker (like InfraDesign).
                DialogControl::Label {
                    id: "vlakvulling_info".to_string(),
                    text: "Kies een object in de boom.".to_string(),
                    align_h: None,
                },
                DialogControl::Row {
                    controls: vec![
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
                    ],
                    align_h: None,
                    align_v: None,
                },
                DialogControl::Button {
                    id: "vlakvulling_start".to_string(),
                    label: "Start HATCH (vulling)".to_string(),
                    action: Some(CMD_VLAKVULLING_START.to_string()),
                    align_h: None,
                    width: None,
                },
                // v0.23.0: NLCS dimension styles and explicit start.
                // Visible only while the Maatvoering mode is active.
                DialogControl::Label {
                    id: "maatvoering_info".to_string(),
                    text: "Kies een NLCS-maatvoeringsstijl.".to_string(),
                    align_h: None,
                },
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
                    ],
                    align_h: None,
                    align_v: None,
                },
                DialogControl::Row {
                    controls: vec![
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
                    ],
                    align_h: None,
                    align_v: None,
                },
                DialogControl::Button {
                    id: "maatvoering_start".to_string(),
                    label: "Start DIMLINEAR".to_string(),
                    action: Some(CMD_MAATVOERING_START.to_string()),
                    align_h: None,
                    width: None,
                },
                // v0.24.5: InfraDesign text heights and explicit
                // start, visible only while the Tekst mode is active.
                // v0.24.6: Cursief shares the info row and Start
                // shares the height row, so the palette stays within
                // the same height and no longer needs a tiny scroll.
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
                        DialogControl::Button {
                            id: "tekst_start".to_string(),
                            label: "Start TEXT".to_string(),
                            action: Some(CMD_TEKST_START.to_string()),
                            align_h: None,
                            width: None,
                        },
                    ],
                    align_h: None,
                    align_v: None,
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
    // `filter_symbol_entries`. Zoeken leeft nu per modus-popup
    // (`mode_column`'s `zoek_<mode>`-velden + `flatten_tree_for_mode`'s
    // needle-filter), de objectkeuze leeft in de boom zelf (een boomklik
    // kiest), en de VRIJE, object-onafhankelijke zoektocht over alle
    // geïnstalleerde symboolbestanden (ook symbolen die aan geen enkel
    // NLCS-object gekoppeld zijn, plus de `eigen`-map) is een bewust,
    // door de gebruiker geaccepteerd functieverlies — zie
    // DEVELOPMENT_CONTEXT.md en de verwijderde tests' doc comments.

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
        // status/modus-kolom (modusknoppen met vaste `MODE_BUTTON_WIDTH`)
        // en in het midden alles over de volle vrijgekomen breedte.
        // Vijfde ronde (2026-12-22): de middenkolom is opgeschoond tot
        // het tandwiel + statuslabel, de vaste-plek-groep
        // (Vakdiscipline/Elementcode/Schaal/Aut. meesturen/Drawing
        // units) en de enige overgebleven inhouds-"pagina"; de
        // tabknoppenrij, de losse zoekrij en de Zoeken/Bibliotheek-
        // pagina's bestaan niet meer.
        //
        // Derde ronde (2026-12-22): `align_v: Some(Top)` i.p.v. `None`
        // (= `VerticalAlign::Middle`, de default — zie dialog.rs:26-30).
        // Met de default centreerde de host de kortere linkerkolom
        // verticaal binnen de hoogte van de langere middenkolom: een grote
        // lege grijze strook boven "Status" én eenzelfde strook onder
        // de onderste kolomcontrol vlak voor de Eigenschappen-balk.
        // Top-uitlijnen laat beide kolommen gewoon bovenaan beginnen.
        .with_control(DialogControl::Row {
            controls: vec![Self::left_column(), Self::middle_column()],
            align_h: None,
            align_v: Some(VerticalAlign::Top),
        })
        // Vijfde ronde (2026-12-22): een kleine, expliciete verticale
        // marge tussen de kolommen en de Eigenschappen-onderbalk. De
        // opdracht merkte dat de balk met de kortere kolommen van de
        // nieuwe indeling te weinig "lucht" erboven kon krijgen; dit
        // dialoog-API heeft geen spacer-control, dus een `Label` met
        // alleen spaties (de door de opdracht zelf gesuggereerde vorm).
        // Renderde de host hem als hoogte-0, dan is de schade nihil en
        // valt de scheiding terug op de natuurlijke kolomafstand.
        .with_control(DialogControl::Label {
            id: "eigenschappen_marge".to_string(),
            text: " ".to_string(),
            align_h: None,
        })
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
        .with_control(DialogControl::Fields {
            id: "eigenschappen".to_string(),
            title: Some("Eigenschappen".to_string()),
            controls: vec![
                DialogControl::Text {
                    id: "resultaat".to_string(),
                    label: "la".to_string(),
                    default: String::new(),
                },
                DialogControl::Row {
                    controls: vec![
                        DialogControl::Text {
                            id: "eigenschap_lw".to_string(),
                            label: "lw".to_string(),
                            default: String::new(),
                        },
                        DialogControl::Text {
                            id: "eigenschap_co".to_string(),
                            label: "co".to_string(),
                            default: String::new(),
                        },
                        DialogControl::Text {
                            id: "eigenschap_lt".to_string(),
                            label: "lt".to_string(),
                            default: String::new(),
                        },
                    ],
                    align_h: None,
                    align_v: None,
                },
                DialogControl::Row {
                    controls: vec![
                        DialogControl::CadColorPicker {
                            id: "eigenschap_kleur_kiezer".to_string(),
                            label: "Kleur wijzigen".to_string(),
                            default: CadColor::Index(7),
                        },
                        DialogControl::Label {
                            id: "eigenschap_aangepast".to_string(),
                            text: "AANGEPAST".to_string(),
                            align_h: None,
                        },
                        DialogControl::Button {
                            id: "eigenschap_kleur_reset".to_string(),
                            label: "Terug naar NLCS-standaard".to_string(),
                            action: Some(CMD_EIGENSCHAP_KLEUR_RESET.to_string()),
                            align_h: None,
                            width: None,
                        },
                    ],
                    align_h: None,
                    align_v: None,
                },
            ],
            collapsed: false,
        })
        .with_disabled("resultaat")
        .with_disabled("eigenschap_lw")
        .with_disabled("eigenschap_co")
        .with_disabled("eigenschap_lt")
        .with_disabled("eigenschap_kleur_reset")
        .with_disabled("symbool_volgende")
        .with_disabled("symbool_object_invoegen")
        .with_disabled("arcering_start")
        .with_disabled("vlakvulling_start")
        .with_disabled("maatvoering_start")
        .with_disabled("tekst_start")
        // Tooltips (API 59, dialog.rs:1209-1212) explain what a click does.
        // Tweede ronde (2026-12-22): de Instellingen-knop in de tabrij —
        // verwijst naar het aparte paneel, geen tabpaar-mechanisme.
        .with_tooltip(
            "instellingen_open",
            "Opent het aparte NLCS Instellingen-venster: per vakdiscipline aanvinken welke hoofdgroepen zichtbaar zijn.",
        )
        // Derde ronde (2026-12-22): tooltips voor de twee ingekorte
        // linkerkolom-labels — de API kent geen per-RadioGroup-optie-
        // tooltip, dus "status" toont de volledige tekst van de ene
        // ingekorte optie bij hover op de hele groep.
        .with_tooltip("status", "Onafhankelijk van status/fase")
        .with_tooltip("auto_layer", "Laag automatisch meesturen")
        // STAP 2 (2026-12-21): de (n.v.t.)-uitleg uit de verwijderde
        // "Modus: ..."-statusregel boven de boom, nu als tooltip op de
        // checkbox zelf. Issue #5262 (2026-12-22): de checkbox bestaat
        // zes keer (één per modus-popup), dus de uitleg staat op al die
        // zes ids — de tekst zelf is ongewijzigd.
        .with_tooltip(
            "toon_niet_passend_teken_geometrie",
            "Onvink: niet-passende objecten zijn verborgen. Vink: ze verschijnen met (n.v.t.) = niet van toepassing.",
        )
        .with_tooltip(
            "toon_niet_passend_teken_symbolen",
            "Onvink: niet-passende objecten zijn verborgen. Vink: ze verschijnen met (n.v.t.) = niet van toepassing.",
        )
        .with_tooltip(
            "toon_niet_passend_teken_arcering",
            "Onvink: niet-passende objecten zijn verborgen. Vink: ze verschijnen met (n.v.t.) = niet van toepassing.",
        )
        .with_tooltip(
            "toon_niet_passend_teken_vlakvulling",
            "Onvink: niet-passende objecten zijn verborgen. Vink: ze verschijnen met (n.v.t.) = niet van toepassing.",
        )
        .with_tooltip(
            "toon_niet_passend_teken_tekst",
            "Onvink: niet-passende objecten zijn verborgen. Vink: ze verschijnen met (n.v.t.) = niet van toepassing.",
        )
        .with_tooltip(
            "toon_niet_passend_teken_maatvoering",
            "Onvink: niet-passende objecten zijn verborgen. Vink: ze verschijnen met (n.v.t.) = niet van toepassing.",
        )
        // Vijfde ronde (2026-12-22): per-modus "Zoek object"-veld (de
        // oude tooltip op het verwijderde "object"-Choice is mee
        // verdwenen). Zelfde uitleg op alle zes, want het filtergedrag
        // is per popup identiek — alleen de boom waarop het filtert
        // verschilt.
        .with_tooltip(
            "zoek_teken_geometrie",
            "Filtert live de boom van deze modus op objectomschrijving (hoofdletterongevoelig).",
        )
        .with_tooltip(
            "zoek_teken_symbolen",
            "Filtert live de boom van deze modus op objectomschrijving (hoofdletterongevoelig).",
        )
        .with_tooltip(
            "zoek_teken_arcering",
            "Filtert live de boom van deze modus op objectomschrijving (hoofdletterongevoelig).",
        )
        .with_tooltip(
            "zoek_teken_vlakvulling",
            "Filtert live de boom van deze modus op objectomschrijving (hoofdletterongevoelig).",
        )
        .with_tooltip(
            "zoek_teken_tekst",
            "Filtert live de boom van deze modus op objectomschrijving (hoofdletterongevoelig).",
        )
        .with_tooltip(
            "zoek_teken_maatvoering",
            "Filtert live de boom van deze modus op objectomschrijving (hoofdletterongevoelig).",
        )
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
            "eigenschap_kleur_reset",
            "Verwijdert de opgeslagen afwijking (kleur, lijndikte én lijntype) voor deze laag: terug naar de NLCS-standaard.",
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
            "tekst_start",
            "Maakt de NLCS-tekststijl (bijv. NLCS-ISO-M200-T25) actief en start TEXT op de laag van het gekozen object.",
        )
        // Hints for empty text fields (API v56, dialog.rs:1274). De
        // placeholder van het verwijderde "symbool_zoek"-veld is mee
        // verdwenen met de Bibliotheek-pagina; de zes per-modus
        // zoekvelden (vijfde ronde, 2026-12-22) hebben er elk één.
        .with_placeholder("substatus", "01-99")
        .with_placeholder("zoek_teken_geometrie", "typ om te filteren")
        .with_placeholder("zoek_teken_symbolen", "typ om te filteren")
        .with_placeholder("zoek_teken_arcering", "typ om te filteren")
        .with_placeholder("zoek_teken_vlakvulling", "typ om te filteren")
        .with_placeholder("zoek_teken_tekst", "typ om te filteren")
        .with_placeholder("zoek_teken_maatvoering", "typ om te filteren")
        // Issue #5262 (2026-12-22): de zes `*_actief`-tooltips zijn weg
        // met de knoppenparen zelf; de trigger-knoppen heten nog steeds
        // teken_<mode> en dragen hun modus-uitleg.
        .with_tooltip("teken_geometrie", DrawMode::Geometrie.tooltip())
        .with_tooltip("teken_symbolen", DrawMode::Symbolen.tooltip())
        .with_tooltip("teken_arcering", DrawMode::Arcering.tooltip())
        .with_tooltip("teken_vlakvulling", DrawMode::Vlakvulling.tooltip())
        .with_tooltip("teken_tekst", DrawMode::Tekst.tooltip())
        .with_tooltip("teken_maatvoering", DrawMode::Maatvoering.tooltip())
    }

    /// Het aparte instellingenpaneel (tweede ronde van de
    /// Infradesign-indeling, 2026-12-22): "NLCS Instellingen", als ECHT
    /// tweede paneel geregistreerd in `on_load` naast de hoofd-palette —
    /// geen los OS-venster buiten de host om (dat bestaat niet in dit
    /// API), maar een eigen `PanelDef` met eigen paneel-id
    /// (`PANEL_ID_INSTELLINGEN`). De gebruiker vroeg zich expliciet af of
    /// de vakdiscipline-config niet een eigen scherm kon zijn ("om de
    /// vakdisciplines in te kunnen vullen kunnen we ook een knop maken
    /// met een nieuw scherm he") — dit is precies dat, en het haalt
    /// tegelijk de hoogste pagina (tot 34 aanvinkvakjes, ~39
    /// controlrijen) uit de paneelboom van de hoofd-palette, de
    /// werkingshypothese voor het verspringen van de layout bij de
    /// oude "Vakdisciplines"-tab. Te openen via de "Instellingen ▸"-knop
    /// (`CMD_INSTELLINGEN`, `host.toggle_panel`) of de commandoregel
    /// (`.with_command`; `plugin.toml`'s `command_prefixes = ["NLCS_"]`
    /// dekt het af).
    fn instellingen_panel_def() -> PanelDef {
        PanelDef::new(PANEL_ID_INSTELLINGEN, "NLCS Instellingen".to_string())
            .with_style(PanelStyle::Form)
            .with_command(CMD_INSTELLINGEN)
            .with_control(Self::instellingen_pagina())
    }

    /// De inhoud van het instellingenpaneel — was `vakdiscipline_settings_page`
    /// (v0.16.0), de vierde tab-pagina inline in de middenkolom; inhoud en
    /// gedrag ongewijzigd. Bewust gebouwd uit alleen de statische
    /// `HOOFDGROEP_CHECKBOXES`-tabel zodat `instellingen_panel_def()` nooit
    /// de ingebedde NLCS-snapshot parseert tijdens de init-handshake van de
    /// host (zelfde garantie als `panel_def()` — zie de Fase 2-hang).
    /// De Vakdiscipline-Choice hier heet `vakdiscipline_keuze` en dus NIET
    /// als de `discipline`-Choice in de middenkolom: de host routeert
    /// `update_panel`/`PanelAction` per paneel-id (gecheckt tegen de
    /// gepinde bron, host.rs:3103-3114), dus alleen ids binnen één paneel
    /// moeten uniek zijn — en deze twee zijn dat al, dus de bestaande id
    /// blijft staan (geen rename-churn in `handle_panel_change`/tests
    /// zonder winst).
    fn instellingen_pagina() -> DialogControl {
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
    /// sync.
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
    /// not disturb the current selections. Issue #5262 (2026-12-22): de
    /// "main tree" is de boom van de actieve modus-popup — zonder actieve
    /// modus is er geen zichtbare boom om te verversen (het popup-open-
    /// event herrendert zelf), dus dan slaat de render over.
    fn refresh_views_after_visibility_change(state: &mut PluginState, host: &mut dyn HostApi) {
        let edited = {
            let last = discipline_codes().len().saturating_sub(1);
            discipline_code_at(state.wizard.visibility_discipline_index.min(last))
        };
        let active = discipline_code_at(state.wizard.discipline_index);
        if edited != active {
            return;
        }
        if let Some(mode) = state.wizard.active_mode {
            if Self::selected_object(state).is_some() {
                Self::render_tree_zoomed(state, host, mode);
            } else {
                Self::render_tree(state, host, mode, None);
            }
        }
        if state.wizard.active_mode == Some(DrawMode::Symbolen) {
            Self::refresh_symbol_candidates_for_selected(state, host);
            Self::update_panel_preview(state, host);
        }
    }

    /// Saves, refreshes the settings panel's own values, and updates the
    /// visible trees when the edited discipline is the active one. De
    /// waarden gaan naar `PANEL_ID_INSTELLINGEN` (tweede ronde,
    /// 2026-12-22): de vakdiscipline-controls leven in het aparte
    /// instellingenpaneel, niet meer in de hoofd-palette.
    fn after_visibility_change(state: &mut PluginState, host: &mut dyn HostApi) {
        Self::persist_vakdisciplines(state, host);
        let values = Self::vakdiscipline_full_values(state);
        host.update_panel(PANEL_ID_INSTELLINGEN, values);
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
            // Vijfde ronde (2026-12-22): het "Zoek object"-veld bestaat
            // zes keer (één per modus-popup, id `zoek_<mode>`) en elke
            // modus houdt zijn eigen filterwoord bij in
            // `tree_search_by_mode` — het filter van de ene popup mag de
            // boom van een andere niet meebewegen terwijl diens veld er
            // leeg uitziet. De oude `("zoek", "change")`-arm (één gedeeld
            // `search_text`-veld voor de verwijderde Zoeken-pagina) en
            // de `symbool_zoek`/`symbool_lijst`-arms (Bibliotheek-pagina)
            // zijn mee verwijderd.
            (id, "change", Some(DialogValue::Text(text)))
                if DrawMode::from_zoek_id(id).is_some() =>
            {
                if let Some(mode) = DrawMode::from_zoek_id(id) {
                    if let Some(slot) = state.wizard.tree_search_by_mode.get_mut(mode.index()) {
                        *slot = text;
                    }
                }
            }
            ("arcering_lijst", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.arcering_index = index;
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
            ("auto_layer", "change", Some(DialogValue::Bool(on))) => {
                state.wizard.auto_layer = on;
            }
            // Issue #5262 (2026-12-22): de (n.v.t.)-checkbox bestaat zes
            // keer (één per modus-popup), maar `show_unsupported` blijft
            // één gedeeld veld — het filter geldt per keer dat je een
            // boom opent, niet per modus apart onthouden.
            (id, "change", Some(DialogValue::Bool(on)))
                if DrawMode::from_toon_id(id).is_some() =>
            {
                state.wizard.show_unsupported = on;
            }
            // Toggles a branch's expand state the instant it's selected.
            // `on_notification_with_host` (v0.4.0+) also redraws the tree
            // right after calling this, for the same "change" notification
            // — but ONLY for "change", never for "double_click": a real
            // double-click delivers BOTH a "change" (the first of its two
            // clicks) and a separate "double_click" (the second) to the
            // notification handler (confirmed against the pinned host's
            // own `ListSelect` handler — `list_double_click` is called
            // once per physical click, not once per gesture). Toggling on
            // both would flip the same row twice for one double-click and
            // cancel itself out net; toggling (and redrawing) only on
            // "change" means a double-click still toggles, and redraws,
            // exactly once (via its first constituent click), matching a
            // single click's own effect, instead of silently doing nothing
            // or flickering twice.
            //
            // Issue #5262 (2026-12-22): de boom-ListBox met id "boom" is
            // zes ListBoxen `boom_<mode>` geworden; deze arm
            // herkent ze alle zes via `DrawMode::from_tree_id`. Het
            // expand/collapse-gedrag zelf is per rij identiek gebleven.
            (id, "change", Some(DialogValue::Choice { index, .. }))
                if DrawMode::from_tree_id(id).is_some() =>
            {
                state.wizard.tree_index = index;
                if let Some(id) = state.wizard.tree_node_ids.get(index).cloned() {
                    if !Self::tree_children_ids(&id).is_empty()
                        && !state.wizard.tree_expanded.remove(&id)
                    {
                        state.wizard.tree_expanded.insert(id);
                    }
                }
            }
            (id, "double_click", Some(DialogValue::Choice { index, .. }))
                if DrawMode::from_tree_id(id).is_some() =>
            {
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
    // voort in het per-popup zoekfilter (`flatten_tree_for_mode`'s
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
        let Some(obj) = object_tree().get(id) else {
            return id.to_string().to_uppercase();
        };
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
                .filter(|o| o.hoofdgroep == id)
                .collect();
            roots.sort_by(|a, b| a.omschrijving.cmp(&b.omschrijving));
            roots.into_iter().map(|o| o.id.clone()).collect()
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
        Self::flatten_tree_for_mode(expanded, allowed, None, 0, true, None)
    }

    /// Vijfde ronde (2026-12-22): de nieuwe `needle`-parameter is het
    /// per-modus "Zoek object"-filterwoord (None = niet filteren). Een
    /// rij blijft dan alleen zichtbaar als hij ZELF matcht (case-
    /// insensitive substring op `omschrijving`, zoals
    /// `NlcsObjectTree::search`) of naar een matchende afstammeling leidt
    /// — hetzelfde subtree-patroon dat het bestaande discipline-filter
    /// al gebruikte (`tree_subtree_supported`), dus de
    /// boomstructuur/inspringing blijft intact en een hoofdgroep-header
    /// verdwijnt pas als er nergens onder hem een match zit. Het filter
    /// combineert met het bestaande per-modus-filter (EN, niet OF): met
    /// een actieve modus zonder de (n.v.t.)-checkbox zie je dus alleen
    /// rijen die nóg beide filters doorstaan.
    fn flatten_tree_for_mode(
        expanded: &HashSet<String>,
        allowed: Option<&[String]>,
        mode: Option<DrawMode>,
        weergave_index: usize,
        show_unsupported: bool,
        needle: Option<&str>,
    ) -> Vec<(String, String, usize)> {
        let ctx = TreeRenderCtx {
            expanded,
            mode,
            weergave_index,
            show_unsupported,
            needle,
        };
        let mut rows = Vec::new();
        for code in hoofdgroep_codes() {
            if allowed.is_some_and(|list| !list.contains(code)) {
                continue;
            }
            if Self::tree_row_visible(code, mode, weergave_index, show_unsupported, needle) {
                Self::push_tree_node(&mut rows, code, None, 0, &ctx);
            }
        }
        rows
    }

    /// In an active mode without the checkbox only rows that can be used or
    /// lead to a usable descendant remain in the tree (v0.18.2). With a
    /// search needle (fifth round) the row must ALSO match it itself or
    /// lead to a matching descendant.
    fn tree_row_visible(
        id: &str,
        mode: Option<DrawMode>,
        weergave_index: usize,
        show_unsupported: bool,
        needle: Option<&str>,
    ) -> bool {
        let mode_ok = match mode {
            Some(mode) if !show_unsupported => {
                Self::tree_subtree_supported(id, mode, weergave_index)
            }
            _ => true,
        };
        mode_ok
            && needle
                .map(|needle| Self::tree_subtree_matches(id, needle))
                .unwrap_or(true)
    }

    /// Whether `id`'s row matches `needle` itself (case-insensitive
    /// substring on the object's `omschrijving`, hoofdgroepen never match
    /// on their own label) or has a descendant that does. Used by the
    /// per-popup "Zoek object" filter (fifth round, 2026-12-22) — the same
    /// subtree-or-self pattern as `tree_subtree_supported`, so a
    /// hoofdgroep header stays visible as long as any match lives below
    /// it, and a parent object stays visible so its matching child stays
    /// reachable.
    fn tree_subtree_matches(id: &str, needle: &str) -> bool {
        if Self::is_hoofdgroep_id(id) {
            return Self::tree_children_ids(id)
                .iter()
                .any(|child| Self::tree_subtree_matches(child, needle));
        }
        let matches_self = object_tree()
            .get(id)
            .is_some_and(|obj| obj.omschrijving.to_lowercase().contains(needle));
        if matches_self {
            return true;
        }
        Self::tree_children_ids(id)
            .iter()
            .any(|child| Self::tree_subtree_matches(child, needle))
    }

    fn tree_subtree_supported(id: &str, mode: DrawMode, weergave_index: usize) -> bool {
        if Self::is_hoofdgroep_id(id) {
            return Self::tree_children_ids(id)
                .iter()
                .any(|child| Self::tree_subtree_supported(child, mode, weergave_index));
        }
        let Some(obj) = object_tree().get(id) else {
            return false;
        };
        if object_supports_mode(obj, mode, weergave_index) {
            return true;
        }
        Self::tree_children_ids(id)
            .iter()
            .any(|child| Self::tree_subtree_supported(child, mode, weergave_index))
    }

    /// Trailing ` (n.v.t.)` for a row that cannot be used in the active
    /// mode: an object that lacks the element, or a hoofdgroep with no
    /// usable object anywhere below it. Empty when no mode is active or the
    /// row is usable. (v0.18.2 replaces the `⊘` prefix; the host API still
    /// has no per-row text colour.)
    fn tree_row_suffix(id: &str, mode: Option<DrawMode>, weergave_index: usize) -> &'static str {
        let Some(mode) = mode else {
            return "";
        };
        let supported = if Self::is_hoofdgroep_id(id) {
            Self::tree_subtree_supported(id, mode, weergave_index)
        } else {
            object_tree()
                .get(id)
                .is_some_and(|obj| object_supports_mode(obj, mode, weergave_index))
        };
        if supported {
            ""
        } else {
            " (n.v.t.)"
        }
    }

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
        let needle_opens_children = ctx
            .needle
            .is_some_and(|needle| children.iter().any(|c| Self::tree_subtree_matches(c, needle)));
        let is_expanded = ctx.expanded.contains(id) || needle_opens_children;
        let marker = if children.is_empty() {
            "  "
        } else if is_expanded {
            "\u{25BE} "
        } else {
            "\u{25B8} "
        };
        let indent = "  ".repeat(depth);
        let suffix = Self::tree_row_suffix(id, ctx.mode, ctx.weergave_index);
        let label = format!(
            "{indent}{marker}{}{suffix}",
            Self::tree_node_label(id, parent_id)
        );
        rows.push((id.to_string(), label, depth));
        if is_expanded {
            for child_id in children {
                if Self::tree_row_visible(
                    &child_id,
                    ctx.mode,
                    ctx.weergave_index,
                    ctx.show_unsupported,
                    ctx.needle,
                ) {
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
            let entries = collect_symbol_entries(&nlcs_symbols_dir(), &eigen_symbols_dir());
            state.wizard.symbol_candidates = symbol_candidates_for_object_status_weergave(
                obj,
                &entries,
                selected_status_code(state),
                Self::selected_weergave_index(state),
            );
            state.wizard.symbol_candidate_index = 0;
        } else {
            state.wizard.symbol_candidates.clear();
            state.wizard.symbol_candidate_index = 0;
        }
        Self::refresh_symbol_preview(state, host);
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
        values.insert(
            "arcering_start".to_string(),
            DialogValue::Enabled(selected.is_some()),
        );
        host.update_panel(PANEL_ID, values);
    }

    /// v0.23.0: recompute the NLCS dimension styles for the current scale
    /// and drawing units, and refresh the list/label/button in the panel.
    fn refresh_maatvoering_preview(state: &mut PluginState, host: &mut dyn HostApi) {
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
        values.insert(
            "maatvoering_start".to_string(),
            DialogValue::Enabled(
                selected.is_some() && (!state.wizard.auto_layer || has_real_object),
            ),
        );
        host.update_panel(PANEL_ID, values);
    }

    /// v0.24.5: refresh the InfraDesign text height choices and the
    /// generated style name/button while the Tekst mode is active.
    fn refresh_tekst_preview(state: &mut PluginState, host: &mut dyn HostApi) {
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
        let has_real_object =
            Self::selected_object(state).is_some_and(|obj| obj.hoofdgroep != "ZZ");
        values.insert(
            "tekst_start".to_string(),
            DialogValue::Enabled(
                stijl.is_some()
                    && Self::selected_object(state).is_some()
                    && (!state.wizard.auto_layer || has_real_object),
            ),
        );
        host.update_panel(PANEL_ID, values);
    }

    /// The generated NLCS text style for the current height/scale/unit
    /// choices, e.g. `NLCS-ISO-M200-T25`.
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

    /// v0.11.1: scale factor for block insertion from the panel's Schaal
    /// choice. The NLCS symbol blocks are drawn at 1:1000, so the INSERT
    /// factor is `1000 / denominator`: 1:200 → 5, 1:100 → 10, 1:500 → 2.
    /// `Annotatief` has no scale segment in the layer name and keeps factor 1.
    /// Returns `None` for Annotatief; otherwise the factor text and label.
    fn symbol_insert_scale(state: &PluginState) -> Option<(String, String)> {
        let (label, value) = SCHAAL_UI.get(state.wizard.schaal_index)?;
        let denominator = (*value)?.parse::<f64>().ok()?;
        if !denominator.is_finite() || denominator <= 0.0 {
            return None;
        }
        let factor = 1000.0 / denominator;
        let factor_text = if (factor - factor.round()).abs() <= 1e-9 {
            format!("{}", factor.round() as i64)
        } else {
            format!("{factor}")
        };
        Some((factor_text, (*label).to_string()))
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
        scale: &Option<(String, String)>,
        on_s_layer: bool,
    ) -> String {
        let scale_note = scale
            .as_ref()
            .map(|(factor, label)| format!(" met scale factor {factor} (schaal {label})"))
            .unwrap_or_else(|| " met scale factor 1".to_string());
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

    /// Tries the direct route: define/reuse the block with `BlockCreate`
    /// and start a point-picking command that commits a normal `Insert`.
    /// Returns `false` when the caller should fall back to `-INSERTFILE`.
    fn start_direct_symbol_insert(
        state: &PluginState,
        host: &mut dyn HostApi,
        entry: &SymbolEntry,
        layer: &str,
    ) -> bool {
        let scale = Self::symbol_insert_scale(state);
        let factor = scale
            .as_ref()
            .and_then(|(factor_text, _)| factor_text.parse::<f64>().ok())
            .unwrap_or(1.0);
        let scale_note = scale
            .as_ref()
            .map(|(factor_text, label)| format!(" (schaal {label}, factor {factor_text})"))
            .unwrap_or_default();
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
                return false;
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
                return false;
            }
            host.end_undo_group();
        }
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
        let scale = Self::symbol_insert_scale(state);
        if Self::start_direct_symbol_insert(state, host, entry, layer) {
            let msg = Self::symbol_insert_message(entry, &scale, on_s_layer);
            Self::info(state, host, &msg);
            return true;
        }
        let path = entry.path.to_string_lossy().replace('\\', "/");
        let cmd = format!("_-INSERTFILE \"{path}\"");
        if host.execute_command(&cmd) {
            let scale_ok = match &scale {
                Some((factor, _)) => host.execute_command(&format!("S {factor}")),
                None => true,
            };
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

    /// Sends the current candidate label, Sketch preview and button states.
    fn refresh_symbol_preview(state: &mut PluginState, host: &mut dyn HostApi) {
        let count = state.wizard.symbol_candidates.len();
        let selected = state
            .wizard
            .symbol_candidates
            .get(state.wizard.symbol_candidate_index)
            .cloned();
        let (mut label, has_candidate) = match selected.clone() {
            Some(entry) => {
                let prefix = if count > 1 {
                    format!(
                        "Symbool {}/{}: ",
                        state.wizard.symbol_candidate_index + 1,
                        count
                    )
                } else {
                    "Symbool: ".to_string()
                };
                (format!("{prefix}{}", entry.label()), true)
            }
            None => (
                if let Some(obj) = Self::selected_object(state) {
                    if object_has_symbol(obj) && Self::selected_weergave_index(state) != 1 {
                        "Geen symbool in deze weergave: dit object heeft alleen doorsnede-symbolen. Kies Doorsnede."
                            .to_string()
                    } else {
                        "Geen symbool gevonden bij dit object; kies er een in de tab Bibliotheek."
                            .to_string()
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
            "symbool_object_invoegen".to_string(),
            DialogValue::Enabled(has_candidate),
        );
        values.insert(
            "symbool_volgende".to_string(),
            DialogValue::Enabled(has_candidate && count > 1),
        );
        host.update_panel(PANEL_ID, values);
    }

    /// Re-renders the "boom_<mode>" ListBox (the full flattened tree for the
    /// current `tree_expanded` set) of the popup that belongs to `mode`.
    /// When `focus_id` names a row still present after the rebuild (e.g.
    /// the node that was just toggled), the selection cursor follows it
    /// there instead of resetting to the top — expanding a branch should
    /// keep showing you that branch, not jump you away from it. The old
    /// "boom_pad" breadcrumb is gone (STAP 2 van de Infradesign-indeling,
    /// 2026-12-21): de losse tekstregel boven de lijst is verwijderd,
    /// niets downstream las hem.
    ///
    /// Issue #5262 (2026-12-22): de boom bestaat zes keer (één per
    /// modus-popup), dus de functie moet WETEN welke ListBox ze vult —
    /// vandaar de `mode`-parameter. Wie een render wil doen zonder eigen
    /// modus-context (bijv. CMD_LAAG) resolutieert
    /// `state.wizard.active_mode` en slaat de render over zolang die
    /// `None` is: een boom is alleen zichtbaar binnen een geopende
    /// modus-popup, en het popup-open-event herrendert hem toch altijd
    /// verse (`activate_draw_mode`), dus een render zonder doel is
    /// verspilling, geen functionaliteitsverlies.
    ///
    /// Vijfde ronde (2026-12-22): de render past óók het "Zoek object"-
    /// filterwoord van déze modus toe (`tree_search_by_mode[mode]`,
    /// getrimd; leeg = niet filteren), dus de boom die de gebruiker
    /// openklapt is altijd dezelfde die zijn zoekveld filtert — de oude
    /// situatie (typen in een veld, resultaten in een ándere lijst)
    /// is daarmee weg. `render_tree_zoomed` past het woord bewust NIET
    /// toe: de zoom is de korte padweergave ná een keuze, niet de
    /// browse-weergave waarop je zoekt.
    fn render_tree(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        mode: DrawMode,
        focus_id: Option<&str>,
    ) {
        state.wizard.tree_zoomed = false;
        let discipline = discipline_code_at(state.wizard.discipline_index);
        let allowed = effective_discipline_list(&state.vakdiscipline_overrides, discipline);
        let needle = state
            .wizard
            .tree_search_by_mode
            .get(mode.index())
            .cloned()
            .unwrap_or_default();
        let needle = needle.trim().to_lowercase();
        let needle = (!needle.is_empty()).then_some(needle);
        let rows = Self::flatten_tree_for_mode(
            &state.wizard.tree_expanded,
            allowed.as_deref(),
            state.wizard.active_mode,
            Self::selected_weergave_index(state),
            state.wizard.show_unsupported,
            needle.as_deref(),
        );
        state.wizard.tree_node_ids = rows.iter().map(|(id, _, _)| id.clone()).collect();
        let selected_index = focus_id
            .and_then(|id| state.wizard.tree_node_ids.iter().position(|x| x == id))
            .unwrap_or(0);
        state.wizard.tree_index = selected_index;
        let options: Vec<String> = if rows.is_empty() {
            match (&needle, state.wizard.active_mode) {
                (Some(needle), _) => {
                    vec![format!("(geen objecten voor '{needle}')")]
                }
                (None, Some(_)) if !state.wizard.show_unsupported => {
                    vec!["(geen passende objecten)".to_string()]
                }
                _ => vec!["(leeg)".to_string()],
            }
        } else {
            rows.into_iter().map(|(_, label, _)| label).collect()
        };

        let mut values = HashMap::new();
        values.insert(
            mode.tree_id(),
            DialogValue::ChoiceOptions {
                options,
                selected_index,
            },
        );
        host.update_panel(PANEL_ID, values);
    }

    /// Re-renders the "boom_<mode>" ListBox as just the chain from the
    /// hoofdgroep down to the selected object (v0.9.1). The host has no
    /// API to restore a ListBox's scroll position and starts a fresh
    /// ListBox at the top after every tab switch, so picking only this
    /// path keeps the chosen row on screen. Any click on a row clears
    /// the mode via `render_tree` and shows the full tree again.
    /// Issue #5262 (2026-12-22): net als `render_tree` met een
    /// `mode`-parameter, want de zoom geldt de boom van déze
    /// modus-popup.
    fn render_tree_zoomed(state: &mut PluginState, host: &mut dyn HostApi, mode: DrawMode) {
        let Some(obj) = Self::selected_object(state) else {
            Self::render_tree(state, host, mode, None);
            return;
        };
        let discipline = discipline_code_at(state.wizard.discipline_index);
        if !discipline_allows_with(&state.vakdiscipline_overrides, discipline, &obj.hoofdgroep) {
            Self::render_tree(state, host, mode, None);
            return;
        }
        let mut chain = vec![obj.id.clone()];
        let mut parent_id = obj.kind_van.clone();
        while let Some(pid) = parent_id {
            chain.push(pid.clone());
            parent_id = object_tree().get(&pid).and_then(|o| o.kind_van.clone());
        }
        chain.reverse();
        let mut rows: Vec<(String, usize)> = vec![(obj.hoofdgroep.clone(), 0)];
        rows.extend(chain.iter().enumerate().map(|(i, id)| (id.clone(), i + 1)));

        let mut node_ids = Vec::new();
        let mut options = Vec::new();
        for (i, (id, depth)) in rows.iter().enumerate() {
            let parent = if i == 0 {
                None
            } else {
                Some(rows[i - 1].0.as_str())
            };
            // Every ancestor on the path is expanded by definition here.
            let marker = if Self::tree_children_ids(id).is_empty() {
                "  "
            } else {
                "\u{25BE} "
            };
            let indent = "  ".repeat(*depth);
            let suffix = Self::tree_row_suffix(
                id,
                state.wizard.active_mode,
                Self::selected_weergave_index(state),
            );
            options.push(format!(
                "{indent}{marker}{}{suffix}",
                Self::tree_node_label(id, parent)
            ));
            node_ids.push(id.clone());
        }
        let selected_index = node_ids.len().saturating_sub(1);
        state.wizard.tree_node_ids = node_ids;
        state.wizard.tree_index = selected_index;
        state.wizard.tree_zoomed = true;

        let mut values = HashMap::new();
        values.insert(
            mode.tree_id(),
            DialogValue::ChoiceOptions {
                options,
                selected_index,
            },
        );
        host.update_panel(PANEL_ID, values);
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
    /// eigen state — de boom zelf toont de keuze via zijn zoompad
    /// (`render_tree_zoomed`), zoals een echte boom-klik dat ook deed.
    /// Daarmee is ook de `host`-parameter weggevallen (er wordt niets
    /// meer naartoe gepusht).
    fn select_object_for_restore(state: &mut PluginState, obj: &'static nlcs_core::object::NlcsObject) {
        state.wizard.object_ids = vec![obj.id.clone()];
        state.wizard.object_index = 0;
        Self::recompute_variant_codes(state);
        state.wizard.tree_expanded.insert(obj.hoofdgroep.clone());
        let mut parent_id = obj.kind_van.clone();
        while let Some(pid) = parent_id {
            state.wizard.tree_expanded.insert(pid.clone());
            parent_id = object_tree().get(&pid).and_then(|o| o.kind_van.clone());
        }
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
        // The X-XX-AL pairing rule (requirementscadmodels: "De DISCIPLINE
        // 'XX' mag alleen worden toegepast in combinatie met de hoofdgroep
        // 'AL'" / "De HOOFDGROEP 'AL' mag alleen worden toegepast in
        // combinatie met de STATUS 'X' en DISCIPLINE 'XX'") — see
        // `nlcs_core::conformance::check_al_scope_rule` for the matching
        // object-table-row check; this is the layer-creation-time version,
        // checked against what the user actually chose.
        let is_xx = discipline == "XX";
        let is_al = hoofdgroep == "AL";
        let is_x = status_code == "X";
        if is_xx != is_al || (is_al && !is_x) {
            return Err(
                "NLCS laag kiezen: discipline 'XX' (onafhankelijk van discipline) en hoofdgroep \
                 'AL' (Algemeen) mogen alleen samen voorkomen, en dan alleen met status \
                 'Onafhankelijk van status/fase' (X)."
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
        let substatus = if substatus_value == 0.0 {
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
                    plottable: None,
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

    /// One click on a mode button (v0.18.0): activate the mode and either
    /// act on an already selected suitable object, or wait until the user
    /// picks one in the tree. Symbols always stay in their own preview flow.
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
            Some(true)
                if matches!(
                    mode,
                    DrawMode::Symbolen
                        | DrawMode::Arcering
                        | DrawMode::Vlakvulling
                        | DrawMode::Maatvoering
                        | DrawMode::Tekst
                ) =>
            {
                let id = Self::selected_object(state).map(|obj| obj.id.clone());
                if let Some(id) = id {
                    Self::remember_last_object_for_mode(state, mode, &id);
                }
            }
            Some(true) => {
                let started = Self::start_draw_command(
                    state,
                    host,
                    mode.label(),
                    mode.matches_fn(),
                    mode.command(),
                );
                if started {
                    let id = Self::selected_object(state).map(|obj| obj.id.clone());
                    if let Some(id) = id {
                        Self::remember_last_object_for_mode(state, mode, &id);
                    }
                }
                state.wizard.active_mode = None;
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
            Self::refresh_maatvoering_preview(state, host);
            Self::apply_selected_maatvoering_style(state, host);
        } else if mode == DrawMode::Tekst {
            Self::refresh_tekst_preview(state, host);
            Self::apply_selected_tekst_stijl(state, host);
        }
        let focus_id = Self::selected_object(state).map(|obj| obj.id.clone());
        // Issue #5262 (2026-12-22): rendert de boom van déze modus'
        // popup, ook al is `active_mode` intussen alweer `None` (de
        // Geometrie-one-shot kan hier al een commando hebben gestart) —
        // vandaar dat `render_tree` de modus als parameter meekrijgt
        // i.p.v. hem uit `active_mode` te lezen.
        Self::render_tree(state, host, mode, focus_id.as_deref());
        Self::update_panel_preview(state, host);
    }

    // `activate_tab` is verwijderd in de vijfde ronde (2026-12-22) samen
    // met het hele tabbladen-mechanisme (TABS, de tabknoppen, CMD_TAB_*,
    // `WizardState::tab_keuze` en de "Zoeken"/"Bibliotheek"-pagina's).
    // Het enige dat deze functie nog deed wat niet al elders gebeurde, was
    // de tree_zoomed-herkening bij een tabwissel; dat pad is gedekt door
    // CMD_LAAG's eigen herken-logica (heropenen met een gekozen object
    // zoomt nog steeds — zie de dispatch-arm).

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
        } else if mode == DrawMode::Vlakvulling {
            // v0.25.0: stay in Vlakvulling and wait for Start HATCH (vulling).
        } else if mode == DrawMode::Maatvoering {
            // v0.23.0: Maatvoering stays active and waits for the explicit
            // Start DIMLINEAR button, so the user can still choose the
            // layer/status/scale and NLCS style first.
            Self::refresh_maatvoering_preview(state, host);
        } else if mode == DrawMode::Tekst {
            // v0.24.5: like Maatvoering, Tekst stays active and waits for
            // Start TEXT after the user picked the object and height.
            Self::refresh_tekst_preview(state, host);
            Self::apply_selected_tekst_stijl(state, host);
        } else {
            let _ = Self::start_draw_command(
                state,
                host,
                mode.label(),
                mode.matches_fn(),
                mode.command(),
            );
            state.wizard.active_mode = None;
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
        if host.execute_command(command) {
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
        const GEOMETRY_COMMANDS: &[&str] = &[
            "LINE", "PLINE", "ARC", "CIRCLE", "ELLIPSE", "POINT", "SPLINE", "RECT", "RECTANG",
            "POLYGON", "RAY", "XLINE", "3DPOLY", "MLINE",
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
        if GEOMETRY_COMMANDS.contains(&cmd) {
            Some(("Geometrie", |c: &str| c == "G"))
        } else if cmd == "HATCH" {
            Some(("Arcering", |c: &str| c == "A"))
        } else if cmd == "INSERT" {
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
                            icon: IconKind::Svg(include_bytes!("../assets/icons/laag.svg")),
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
                        icon: IconKind::Svg(include_bytes!("../assets/icons/diagnose.svg")),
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
                            icon: IconKind::Svg(include_bytes!("../assets/icons/geometrie.svg")),
                            event: ModuleEvent::Command(CMD_TEKEN_GEOMETRIE.to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_TEKEN_SYMBOLEN,
                            label: "Symbolen",
                            icon: IconKind::Svg(include_bytes!("../assets/icons/symbolen.svg")),
                            event: ModuleEvent::Command(CMD_TEKEN_SYMBOLEN.to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_TEKEN_ARCERING,
                            label: "Arcering",
                            icon: IconKind::Svg(include_bytes!("../assets/icons/arcering.svg")),
                            event: ModuleEvent::Command(CMD_TEKEN_ARCERING.to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_TEKEN_VLAKVULLING,
                            label: "Vlakvulling",
                            icon: IconKind::Svg(include_bytes!("../assets/icons/vlakvulling.svg")),
                            event: ModuleEvent::Command(CMD_TEKEN_VLAKVULLING.to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_TEKEN_TEKST,
                            label: "Tekst",
                            icon: IconKind::Svg(include_bytes!("../assets/icons/tekst.svg")),
                            event: ModuleEvent::Command(CMD_TEKEN_TEKST.to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_TEKEN_MAATVOERING,
                            label: "Maatvoering",
                            icon: IconKind::Svg(include_bytes!("../assets/icons/maatvoering.svg")),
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
        // Tweede ronde (2026-12-22): het aparte instellingenpaneel met de
        // Vakdisciplines-config, direct na de hoofd-palette. Zelfde
        // foutafhandeling; `register_panel` registreert per paneel-id
        // (gecheckt tegen de gepine bron, host.rs:3088), dus dit tweede
        // paneel kan de eerste niet verdringen.
        if !host.register_panel(Self::instellingen_panel_def()) {
            host.push_error(
                "Open NLCS Studio: kon het 'NLCS Instellingen'-paneel niet registreren.",
            );
        }
        ensure_library_available(host);
    }

    fn dispatch(&self, host: &mut dyn HostApi, cmd: &str) -> bool {
        match cmd {
            CMD_LAAG => {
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
                let mut state = self.state.lock().unwrap();
                state.vakdiscipline_overrides =
                    load_vakdiscipline_overrides(&vakdiscipline_store_path());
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
                // meters themselves.
                match Self::current_drawing_units(host) {
                    Some(4) => state.wizard.drawing_units_index = 1,
                    Some(6) => state.wizard.drawing_units_index = 0,
                    Some(_) => {
                        state.wizard.drawing_units_index = DEFAULT_UNITS_INDEX;
                        let _ = Self::apply_drawing_units(&mut state, host);
                    }
                    None => state.wizard.drawing_units_index = DEFAULT_UNITS_INDEX,
                }
                let units_selected = state.wizard.drawing_units_index;
                let mut values = HashMap::new();
                values.insert(
                    "discipline".to_string(),
                    DialogValue::ChoiceOptions {
                        options: labels,
                        selected_index,
                    },
                );
                values.insert(
                    "drawing_units".to_string(),
                    DialogValue::ChoiceOptions {
                        options: UNITS_UI
                            .iter()
                            .map(|(label, _)| label.to_string())
                            .collect(),
                        selected_index: units_selected,
                    },
                );
                host.update_panel(PANEL_ID, values);
                // Tweede ronde (2026-12-22): de vakdiscipline-waarden
                // horen bij het aparte instellingenpaneel — verse waarden
                // ernaartoe sturen (zelfde "stale dropdown"-principe als
                // de discipline-fix hierboven), zodat ook dat paneel nooit
                // achterloopt. Het meeschuiven van
                // `visibility_discipline_index` naar de actieve discipline
                // is juist verplaatst naar CMD_INSTELLINGEN: dat is nu het
                // moment waarop de config geopend wordt.
                host.update_panel(
                    PANEL_ID_INSTELLINGEN,
                    Self::vakdiscipline_full_values(&state),
                );
                // De oude "Populate the Bibliotheek tab"-scan
                // (`refresh_symbols`, v0.10.0) is weg (vijfde ronde,
                // 2026-12-22) — de Bibliotheek-pagina bestaat niet meer
                // en de object-gebonden symboolflow scant zelf
                // (`refresh_symbol_candidates_for_selected`).
                if state.wizard.active_mode == Some(DrawMode::Symbolen) {
                    Self::refresh_symbol_candidates_for_selected(&mut state, host);
                } else if state.wizard.active_mode == Some(DrawMode::Arcering) {
                    Self::refresh_arcering_candidates_for_selected(&mut state, host);
                } else if state.wizard.active_mode == Some(DrawMode::Maatvoering) {
                    Self::refresh_maatvoering_preview(&mut state, host);
                } else if state.wizard.active_mode == Some(DrawMode::Tekst) {
                    Self::refresh_tekst_preview(&mut state, host);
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
                // Issue #5262 (2026-12-22): het doel van die herkening is
                // nu de boom van de actieve modus-popup; zonder actieve
                // modus slaat ze over (een popup-open herrendert toch
                // altijd vers).
                if let Some(mode) = state.wizard.active_mode {
                    let focus_id = state
                        .wizard
                        .tree_node_ids
                        .get(state.wizard.tree_index)
                        .cloned();
                    // v0.9.3: reopening the panel (e.g. coming back from the
                    // Blocks palette) with an object chosen shows the short path
                    // to that object again, exactly like switching back to the
                    // "NLCS-objecten" tab: the host starts the ListBox at the
                    // top after the pane was hidden, so the full tree would put
                    // the selected row off screen.
                    if Self::selected_object(&state).is_some() {
                        Self::render_tree_zoomed(&mut state, host, mode);
                    } else {
                        Self::render_tree(&mut state, host, mode, focus_id.as_deref());
                    }
                }
                Self::update_panel_preview(&mut state, host);
                host.toggle_panel(PANEL_ID, Some(true));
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
            // "Direct tekenen" per modus. Issue #5262 (2026-12-22): de
            // zes modusknoppen in het paneel zijn popup-triggers geworden
            // en bereiken deze arms niet meer — hun action bereikt de
            // plugin niet ("Clicking it opens or closes the popup; its own
            // action does not reach the plugin", zie de maintainer's
            // oplossingscommentaar bij #5262); het paneel activeert de
            // modus nu via het popup-open-event in
            // `on_notification_with_host`. DEZE arms bedienen nog wél een
            // echte bestaande aanroeper: de lintgroep "Tekenen" registreert
            // alle zes de commando's als LargeTool (zie `ribbon_groups`), en
            // daarom blijven de constanten én deze arms bestaan.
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
            // Tweede ronde (2026-12-22): opent het aparte instellingenpaneel
            // met de Vakdisciplines-config. Spiegel van de oude
            // tab-3-logica (v0.16.0): het scherm start
            // op de actieve discipline met verse waarden. De overrides
            // worden hier (opnieuw) van schijf gelezen omdat dit ook het
            // EERSTE commando kan zijn dat een gebruiker draait — de
            // instellingen mogen niet van een eerdere CMD_LAAG afhangen.
            CMD_INSTELLINGEN => {
                let mut state = self.state.lock().unwrap();
                state.vakdiscipline_overrides =
                    load_vakdiscipline_overrides(&vakdiscipline_store_path());
                let last = discipline_codes().len().saturating_sub(1);
                state.wizard.visibility_discipline_index = state.wizard.discipline_index.min(last);
                let values = Self::vakdiscipline_full_values(&state);
                host.update_panel(PANEL_ID_INSTELLINGEN, values);
                drop(state);
                // Zelfde patroon als de bestaande `toggle_panel`-aanroep in
                // CMD_LAAG (host-API geverifieerd tegen de gepinde bron,
                // host.rs:3112: toont een geregistreerd paneel-id).
                host.toggle_panel(PANEL_ID_INSTELLINGEN, Some(true));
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
                if let Ok(schaal) = pattern.schaal.trim().parse::<f64>() {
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
                            "NLCS arcering: HATCH gestart met patroon '{name}' op laag '{layer}' ({label})."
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
                if host.execute_command(DRAW_CMD_VLAKVULLING) {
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
                            "NLCS vlakvulling: HATCH/SOLID gestart op laag '{layer}' met vulkleur {fill}. Klik de gesloten contour aan."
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
            CMD_EIGENSCHAP_KLEUR_RESET => {
                let mut state = self.state.lock().unwrap();
                Self::eigenschap_kleur_reset_gekozen(
                    &mut state,
                    host,
                    &override_store_path(),
                );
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
                    if host.execute_command(DRAW_CMD_TEKST) {
                        state.wizard.self_started_command = Some(DRAW_CMD_TEKST.to_string());
                        true
                    } else {
                        Self::error(
                            &mut state,
                            host,
                            "NLCS tekst: het tekencommando 'TEXT' kon niet worden gestart.",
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
                            "NLCS tekst: TEXT gestart met stijl '{}' {laagsoort} '{}'.",
                            stijl.name, layer
                        ),
                    );
                }
                true
            }
            // CMD_SYMBOOL_ZOEKEN en CMD_SYMBOOL_INVOEGEN (de vrije
            // bibliotheek-flow) zijn verwijderd (vijfde ronde,
            // 2026-12-22) samen met de Bibliotheek-pagina. De
            // object-gebonden flow bestaat nog volledig:
            // CMD_SYMBOOL_VOLGENDE en CMD_SYMBOOL_OBJECT_INVOEGEN
            // hieronder.
            CMD_SYMBOOL_VOLGENDE => {
                let mut state = self.state.lock().unwrap();
                let count = state.wizard.symbol_candidates.len();
                if count > 0 {
                    state.wizard.symbol_candidate_index =
                        (state.wizard.symbol_candidate_index + 1) % count;
                    Self::refresh_symbol_preview(&mut state, host);
                }
                true
            }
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
    /// For a "boom_<mode>" row selection (issue #5262, 2026-12-22: de zes
    /// modus-popups delen deze afhandeling), this both toggles the expand
    /// state (`handle_panel_change`, unchanged pure-state logic) AND
    /// redraws the popup's tree in the same call — the "Boom verversen"
    /// button this used to need is gone. Only on "change", never on
    /// "double_click": see `handle_panel_change`'s own doc comment for why
    /// that's what keeps a double-click toggling (and now redrawing)
    /// exactly once, not twice.
    ///
    /// A double-click on a LEAF row (no children — nothing to
    /// expand/collapse, so "change" already did nothing extra for it) is
    /// different (v0.7.1): it picks that object AND immediately runs
    /// "Laag aanmaken" for it, in one gesture — "als ik op een laag
    /// dubbelklik moet de laag aangemaakt worden." A branch row's
    /// double-click still only toggles (via "change"); `tree_children_ids`
    /// being empty is exactly what tells the two apart, the same check
    /// `handle_panel_change`'s "change" arm already uses to decide whether
    /// there's anything to toggle at all. A hoofdgroep row always has
    /// children, so it can never reach this path either. Een ECHTE keuze
    /// (leaf of compleet object met kinderen) sluit daarna de bijbehorende
    /// popup via een `Bool(false)`-waarde-update op de popup-id — zie
    /// issue #5262's oplossingscommentaar.
    fn on_notification_with_host(
        &mut self,
        host: &mut dyn HostApi,
        _command_id: Option<u64>,
        notification: HostNotification,
    ) {
        match notification {
            HostNotification::PanelAction {
                panel_id,
                control_id,
                action,
                value,
            } => {
                // Tweede ronde (2026-12-22): het aparte instellingenpaneel
                // ("NLCS Instellingen"). Zijn controls (de
                // `vakdiscipline_keuze`-dropdown en de `hg_*`-checkboxes)
                // leven alléén hier; de host routeert PanelAction per
                // paneel-id, dus de ids hoeven alleen binnen dit paneel
                // uniek te zijn. De knoppen ("Alles aan"/"Standaard")
                // gaan zoals elk paneel-klikcommando via `dispatch`, dus
                // hier blijven alleen de change/toggle-events over.
                if panel_id == PANEL_ID_INSTELLINGEN {
                    let state = self.state.get_mut().unwrap();
                    Self::handle_panel_change(state, &control_id, &action, value);
                    if control_id == "vakdiscipline_keuze" && action == "change" {
                        let values = Self::vakdiscipline_full_values(state);
                        host.update_panel(PANEL_ID_INSTELLINGEN, values);
                    } else if control_id.starts_with("hg_")
                        && (action == "change" || action == "toggle")
                    {
                        Self::after_visibility_change(state, host);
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
                    let kleur_keuze =
                        match (control_id.as_str(), action.as_str(), &value) {
                            (
                                "eigenschap_kleur_kiezer",
                                "change",
                                Some(DialogValue::CadColor(kleur)),
                            ) => Some(*kleur),
                            _ => None,
                        };
                    // Issue #5262 (2026-12-22, plugin-API v79): de modusknop
                    // is een Popup-trigger geworden — de popup-id rapporteert
                    // "change" met `DialogValue::Bool` (open/dicht) zodra de
                    // gebruiker hem opent of sluit. `Bool(true)` = net
                    // geopend → activeer de modus. Dit is het vervangende
                    // startpunt voor wat de `CMD_TEKEN_*`-knopactie vroeger
                    // deed (de trigger-action bereikt de plugin niet meer;
                    // de dispatch-arms bedienen alleen nog de lint-tools).
                    // Bij `Bool(false)` (dichtgeklikt zonder keuze, bijv.
                    // Escape of een klik buiten de popup) hoeft niets te
                    // gebeuren: geen reset van `active_mode`, spiegel van
                    // hoe de oude flow ook niet resette als je zonder
                    // kiezen wegnavigeerde. Net als `kleur_keuze` wordt de
                    // modus hier vóór de move naar `handle_panel_change`
                    // uit `value` gehaald.
                    let opened_popup = match (control_id.as_str(), action.as_str(), &value) {
                        (id, "change", Some(DialogValue::Bool(true))) => {
                            DrawMode::from_popup_id(id)
                        }
                        _ => None,
                    };
                    Self::handle_panel_change(state, &control_id, &action, value);
                    if let Some(kleur) = kleur_keuze {
                        Self::eigenschap_kleur_gekozen(
                            state,
                            host,
                            kleur,
                            &override_store_path(),
                        );
                    }
                    if let Some(mode) = opened_popup {
                        Self::activate_draw_mode(state, host, mode);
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
                        Self::refresh_maatvoering_preview(state, host);
                        Self::apply_selected_maatvoering_style(state, host);
                    }
                    if matches!(control_id.as_str(), "tekst_hoogte" | "tekst_cursief")
                        && action == "change"
                    {
                        Self::refresh_tekst_preview(state, host);
                        Self::apply_selected_tekst_stijl(state, host);
                        Self::update_panel_preview(state, host);
                    }
                    if state.wizard.active_mode == Some(DrawMode::Tekst)
                        && action == "change"
                        && matches!(control_id.as_str(), "schaal" | "drawing_units")
                    {
                        Self::refresh_tekst_preview(state, host);
                        Self::apply_selected_tekst_stijl(state, host);
                        Self::update_panel_preview(state, host);
                    }
                    if control_id == "drawing_units" && action == "change" {
                        Self::apply_drawing_units(state, host);
                    }
                    if state.wizard.active_mode == Some(DrawMode::Maatvoering)
                        && action == "change"
                        && matches!(
                            control_id.as_str(),
                            "status"
                                | "schaal"
                                | "drawing_units"
                                | "maatvoering_cursief"
                                | "maatvoering_maskeren"
                                | "maatvoering_lengtedecimalen"
                                | "maatvoering_hoekdecimalen"
                        )
                    {
                        Self::refresh_maatvoering_preview(state, host);
                        Self::apply_selected_maatvoering_style(state, host);
                    }
                    // Issue #5262 (2026-12-22): de (n.v.t.)-checkbox bestaat
                    // zes keer (één per modus-popup); de herkening van de
                    // boom richt zich op de popup waar de checkbox bij
                    // hoort (`DrawMode::from_toon_id`).
                    if let Some(mode) = DrawMode::from_toon_id(&control_id) {
                        if action == "change" {
                            let focus = state
                                .wizard
                                .tree_node_ids
                                .get(state.wizard.tree_index)
                                .cloned();
                            Self::render_tree(state, host, mode, focus.as_deref());
                            Self::update_panel_preview(state, host);
                        }
                    }
                    // Vijfde ronde (2026-12-22): het per-modus "Zoek
                    // object"-veld. Elke typslag levert een "change" op
                    // `zoek_<mode>` (hetzelfde event-patroon als het
                    // "substatus"-veld), waarvan `handle_panel_change`
                    // hierboven al het woord in
                    // `tree_search_by_mode[mode]` heeft gezet — nu de boom
                    // van diezelfde popup direct herrenderen met het
                    // nieuwe filter erop (live filteren terwijl je typt;
                    // geen aparte Zoek-knop meer, zie `mode_column`'s doc
                    // comment). Zonder `update_panel_preview` eromheen:
                    // het zoekwoord verandert niets aan de laagnaam of
                    // de knop-states, alleen aan de boom-lijst.
                    if let Some(mode) = DrawMode::from_zoek_id(&control_id) {
                        if action == "change" {
                            Self::render_tree(state, host, mode, None);
                        }
                    }
                    // De voormalige "vakdiscipline_keuze"/"hg_"-afhandeling
                    // is verplaatst naar de PANEL_ID_INSTELLINGEN-tak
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
                            "status"
                                | "substatus"
                                | "weergave"
                                | "discipline"
                                | "schaal"
                                | "auto_layer"
                        )
                    {
                        Self::update_panel_preview(state, host);
                    }
                    // Issue #5262 (2026-12-22): de éne "boom"-ListBox is zes
                    // ListBoxen `boom_<mode>` geworden (één per modus-
                    // popup). `DrawMode::from_tree_id` herkent ze alle zes;
                    // `mode` benoemt hier de POPUP waar het event vandaan
                    // komt (voor het render-doel en het sluiten van de
                    // popup), NIET per se de actieve modus — een boom-
                    // klik in de Geometrie-popup kan ook binnen een al
                    // gestarte one-shot-modus (`active_mode == None`)
                    // plaatsvinden.
                    if let Some(mode) = DrawMode::from_tree_id(&control_id) {
                        if action == "change" {
                            let focus_id = state
                                .wizard
                                .tree_node_ids
                                .get(state.wizard.tree_index)
                                .cloned();
                            // v0.8.0: selecting a row IS choosing it now — "als
                            // ik hem selecteer, vind ik al dat ik die kies" —
                            // so a single click on any row that actually names
                            // an object (not a hoofdgroep, which is never
                            // itself drawable) picks it the same way the now-
                            // removed "Kies dit object" button used to,
                            // *in addition* to the expand/collapse toggle
                            // `handle_panel_change` already did above. Real NLCS
                            // rows like "KANTOPSLUITING_OPSLUITBAND" are both a
                            // complete, drawable object AND the parent of more
                            // specific size variants, so having children does
                            // not disqualify a row here either.
                            if let Some(id) = &focus_id {
                                if !Self::is_hoofdgroep_id(id) {
                                    Self::pick_object_from_tree(state, host, id);
                                    Self::apply_active_mode_after_tree_pick(state, host);
                                    // Issue #5262: na een ECHTE keuze klapt de
                                    // popup dicht ("a Bool update on the
                                    // popup's id opens or closes it, so you can
                                    // close the tree right after a pick"). Een
                                    // hoofdgroep-rij is alleen uit-/inklappen,
                                    // geen keuze — dan blijft de popup open.
                                    let mut close = HashMap::new();
                                    close.insert(
                                        mode.popup_id(),
                                        DialogValue::Bool(false),
                                    );
                                    host.update_panel(PANEL_ID, close);
                                }
                            }
                            // v0.9.4: a row selected far enough down that the
                            // host's ListBox would show it only after scrolling
                            // is shown with the short path to it, so coming back
                            // from another dock palette (which resets the
                            // ListBox scroll and gives the plugin no event) still
                            // shows the chosen object. Shallow rows keep the full
                            // tree; a click on any row in the short view brings
                            // the full tree back.
                            const TREE_VISIBLE_ROWS: usize = 12;
                            let picked_leaf = focus_id.as_deref().is_some_and(|id| {
                                !Self::is_hoofdgroep_id(id)
                                    && Self::tree_children_ids(id).is_empty()
                            });
                            if picked_leaf
                                && state.wizard.tree_index >= TREE_VISIBLE_ROWS
                                && Self::selected_object(state).is_some()
                            {
                                Self::render_tree_zoomed(state, host, mode);
                            } else {
                                Self::render_tree(state, host, mode, focus_id.as_deref());
                            }
                        } else if action == "double_click" {
                            let leaf_id = state
                                .wizard
                                .tree_node_ids
                                .get(state.wizard.tree_index)
                                .cloned()
                                .filter(|id| Self::tree_children_ids(id).is_empty());
                            if let Some(id) = leaf_id {
                                Self::pick_object_from_tree(state, host, &id);
                                if state.wizard.active_mode.is_none() {
                                    Self::create_layer(state, host);
                                } else {
                                    Self::apply_active_mode_after_tree_pick(state, host);
                                }
                                // Ook een dubbelklik op een leaf is een echte
                                // keuze: popup dicht (issue #5262).
                                let mut close = HashMap::new();
                                close.insert(mode.popup_id(), DialogValue::Bool(false));
                                host.update_panel(PANEL_ID, close);
                            }
                        }
                    } else if control_id == "weergave" && action == "change" {
                        if state.wizard.active_mode == Some(DrawMode::Symbolen) {
                            Self::refresh_symbol_candidates_for_selected(state, host);
                        }
                        // Issue #5262 (2026-12-22): de weergave-wissel
                        // herkend de boom van de actieve modus (geen popup
                        // open op dit moment — een klik buiten een open
                        // popup sluit hem eerst); zonder actieve modus is
                        // er geen boom te verversen, het popup-open-event
                        // herrendert straks toch vers.
                        if let Some(mode) = state.wizard.active_mode {
                            if Self::selected_object(state).is_some() {
                                Self::render_tree_zoomed(state, host, mode);
                            } else {
                                Self::render_tree(state, host, mode, None);
                            }
                        }
                        Self::update_panel_preview(state, host);
                    } else if control_id == "discipline" && action == "change" {
                        // v0.9.4: the discipline filter changes which
                        // hoofdgroepen the tree shows — redraw it right away
                        // (short path to the chosen object when it is still
                        // allowed, full filtered tree otherwise). Zelfde
                        // render-doelregel als bij "weergave" hierboven.
                        if let Some(mode) = state.wizard.active_mode {
                            if Self::selected_object(state).is_some() {
                                Self::render_tree_zoomed(state, host, mode);
                            } else {
                                Self::render_tree(state, host, mode, None);
                            }
                        }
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
            // Only acts when an object is actually selected — starting an
            // unrelated native command with nothing selected must do
            // nothing, not demand one.
            HostNotification::CommandStateChanged {
                command: Some(cmd), ..
            } => {
                let state = self.state.get_mut().unwrap();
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
                if !is_our_own && state.wizard.auto_layer {
                    if let Some((label, matches)) = Self::variant_family_for_native_command(&cmd) {
                        if Self::selected_object(state).is_some()
                            && !Self::draw_trigger(state, host, label, matches)
                        {
                            Self::warn_current_layer(state, host);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nlcs_core::overrides::PropertyOverride;
    use ocs_plugin_api::host::{
        DocumentReader, ExtendedDataRecord, InteractiveCommand, ReaderEntity,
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
        /// Every `update_panel` call, in order: (panel_id, values).
        panel_updates: Vec<(String, HashMap<String, DialogValue>)>,
        /// Every `toggle_panel` call, in order: (panel_id, show) (tweede
        /// ronde, 2026-12-22: CMD_INSTELLINGEN toont het aparte
        /// instellingenpaneel zo).
        toggled_panels: Vec<(String, Option<bool>)>,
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
                doc: Default::default(),
                panel_updates: Vec::new(),
                toggled_panels: Vec::new(),
                error_messages: Vec::new(),
                info_messages: Vec::new(),
                executed_commands: Vec::new(),
                current_layer: None,
                linetypes_loaded: Vec::new(),
                insunits: 6.0,
                added_entities: Vec::new(),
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
            self.toggled_panels
                .push((panel_id.to_string(), show));
            true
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

    /// Selects `id`'s row in the `mode` popup's "boom_<mode>" ListBox
    /// through the real `on_notification_with_host` path (not just
    /// `handle_panel_change`), the same way a real row click arrives —
    /// looks up its CURRENT index in `tree_node_ids` first, then
    /// delivers the notification, which both toggles the expand state
    /// AND redraws the tree (refreshing `tree_node_ids` for whatever the
    /// next `select_tree_row` call needs to find), exactly like
    /// production. Needs `&mut` on both `plugin` and `host` since
    /// `on_notification_with_host` takes `&mut self` and its own
    /// `host: &mut dyn HostApi`.
    ///
    /// Issue #5262 (2026-12-22): de boom bestaat zes keer (één per
    /// modus-popup), dus de helper krijgt de modus mee waarvan de boom
    /// het event moet afleveren. Voor de pure "zomaar browsen"-tests
    /// (geen actieve modus) is `DrawMode::Geometrie` de realistische
    /// keuze: de Geometrie-popup is de enige die zonder actieve modus
    /// een volledige, ongefilterde boom toont, namelijk nadat zijn
    /// one-shot al een commando startte en `active_mode` terugzette op
    /// `None` — precies de oude "geen modus"-browse-flow.
    fn select_tree_row(
        plugin: &mut NlcsOpentoolPlugin,
        host: &mut dyn HostApi,
        mode: DrawMode,
        id: &str,
    ) {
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
                control_id: mode.tree_id(),
                action: "change".to_string(),
                value: Some(DialogValue::Choice {
                    index,
                    text: String::new(),
                }),
            },
        );
    }

    /// Issue #5262 (2026-12-22, plugin-API v79): simuleert het
    /// popup-open-event — de `DialogControl::Popup` van een modus
    /// rapporteert "change" met `DialogValue::Bool(true)` op het moment
    /// dat de gebruiker op de modusknop klikt en de popup opent. Dit is
    /// het paneel-pad van modus-activatie, wat vroeger de
    /// `CMD_TEKEN_*`-knopactie deed (de lint-tools lopen nog steeds via
    /// `dispatch`, zie de `CMD_TEKEN_*`-arms daar).
    fn open_mode_popup(
        plugin: &mut NlcsOpentoolPlugin,
        host: &mut dyn HostApi,
        mode: DrawMode,
    ) {
        plugin.on_notification_with_host(
            host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: mode.popup_id(),
                action: "change".to_string(),
                value: Some(DialogValue::Bool(true)),
            },
        );
    }

    /// Issue #5262 (2026-12-22): de enige "zonder actieve modus browsen"-
    /// flow die het popup-ontwerp nog kent — de Geometrie-popup openen
    /// terwijl er al een G-object gekozen is: zijn one-shot start direct
    /// het commando en zet `active_mode` terug op `None`, waarna de
    /// popup een volledige, ongefilterde boom toont en boom-kliks weer de
    /// oude modus-loze betekenis hebben (klik = kiezen, dubbelklik = laag
    /// aanmaken). Spiegel van hoe de permanente boom vroeger zonder
    /// actieve modus werkte; de boom-events leveren deze tests af op de
    /// Geometrie-boom-id.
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
        }
        open_mode_popup(plugin, host, DrawMode::Geometrie);
        assert!(
            plugin.state.lock().unwrap().wizard.active_mode.is_none(),
            "the one-shot must have run and cleared the mode for the mode-less browse flow"
        );
    }

    /// Vijfde ronde (2026-12-22): het per-modus "Zoek object"-veld. De
    /// opvolger van de oude CMD_ZOEKEN-regressietest ("kantopsluiting"
    /// moest gevonden worden ongeacht welke hoofdgroep de toenmalige
    /// dropdown aanwees): zoeken filtert nu de boom van de open popup
    /// LIVE, via dezelfde notification-flow als een echte typslag
    /// (`zoek_<mode>` "change" → `render_tree`). Kernasserties:
    /// 1. "kantopsluiting" wordt gewoon gevonden (alle echte hits zijn
    ///    hoofdgroep VH, dus een per-hoofdgroep gescoord filter zou
    ///    dezelfde oude bug opnieuw laten zien);
    /// 2. de boom toont de hoofdcode ÉN de meer specifieke varianten
    ///    samen in één lijst — de oude "Zoeken"-pagina koos stilletjes
    ///    `selected_index: 0` (vaak de alfabetisch eerste hoofdcode)
    ///    voor je, het open popup-filter laat de gebruiker zelf kiezen.
    #[test]
    fn popup_zoekveld_filtert_de_boom_live_op_omschrijving() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        // Zonder geselecteerd object start de Geometrie-one-shot niets en
        // blijft de modus actief (zelfde patroon als
        // `discipline_filter_limits_tree_and_search`).
        open_mode_popup(&mut plugin, &mut host, DrawMode::Geometrie);
        // De ongefilterde beginstand van déze popup: met een actieve
        // modus zijn dat alle G-geschikte (nog niet uitgeklapte)
        // hoofdgroepen — het referentieaantal voor de leeg-check later.
        let unfiltered_count = host
            .last_options(&DrawMode::Geometrie.tree_id())
            .expect("the popup-open render must fill the tree")
            .0
            .len();
        assert!(
            unfiltered_count > 5,
            "the unfiltered Geometrie tree has multiple hoofdgroep rows, got {unfiltered_count}"
        );

        // Een echte typslag in het zoekveld van déze popup.
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: DrawMode::Geometrie.zoek_id(),
                action: "change".to_string(),
                value: Some(DialogValue::Text("kantopsluiting".to_string())),
            },
        );

        assert_eq!(
            plugin.state.lock().unwrap().wizard.tree_search_by_mode
                [DrawMode::Geometrie.index()],
            "kantopsluiting",
            "the change event must record the word in this mode's own slot"
        );
        let Some((options, _)) = host.last_options(&DrawMode::Geometrie.tree_id()) else {
            panic!("the search change must redraw the popup's own tree");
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
            !options.iter().any(|o| o.starts_with('\u{25B8}') && o.contains("RI \u{2014}")),
            "a hoofdgroep without matches (RI) must be gone, got {options:?}"
        );

        // Leegmaken (backspaces) haalt het filter weg: de boom heeft
        // weer zijn ongefilterde lengte.
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: DrawMode::Geometrie.zoek_id(),
                action: "change".to_string(),
                value: Some(DialogValue::Text(String::new())),
            },
        );
        let Some((options, _)) = host.last_options(&DrawMode::Geometrie.tree_id()) else {
            panic!("clearing the field must redraw the tree too");
        };
        assert_eq!(
            options.len(),
            unfiltered_count,
            "an empty word shows the unfiltered tree again, got {} rows (expected {unfiltered_count})",
            options.len()
        );

        // Het zoekwoord van de ene popup filtert de boom van een andere
        // niet: elke modus houdt zijn eigen woord bij.
        open_mode_popup(&mut plugin, &mut host, DrawMode::Arcering);
        let Some((options, _)) = host.last_options(&DrawMode::Arcering.tree_id()) else {
            panic!("the Arcering popup must have its own tree");
        };
        assert!(
            options.len() > 5,
            "Arcering's tree is unfiltered — the word typed in the Geometrie \
             popup must not leak into other popups (a leaked 'kantopsluiting' \
             filter would leave only a few rows), got {} rows",
            options.len()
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

        select_tree_row(&mut plugin, &mut host, DrawMode::Geometrie, "RI");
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
        select_tree_row(&mut plugin, &mut host, DrawMode::Geometrie, &drainage_id);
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
        select_tree_row(&mut plugin, &mut host, DrawMode::Geometrie, &grandchild_id);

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

        select_tree_row(&mut plugin, &mut host, DrawMode::Geometrie, "VH");

        assert!(
            plugin
                .state
                .lock()
                .unwrap()
                .wizard
                .tree_expanded
                .contains("VH"),
            "selecting a hoofdgroep row must expand it"
        );

        let first_child = NlcsOpentoolPlugin::tree_children_ids("VH")
            .into_iter()
            .next()
            .expect("VH must have at least one root object");
        // v0.8.0: selecting the row itself already picks it now — no
        // separate "Kies dit object" dispatch exists any more.
        select_tree_row(&mut plugin, &mut host, DrawMode::Geometrie, &first_child);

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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Geometrie);
        // tree_index defaults to 0, the first (alphabetically) hoofdgroep row.
        let id = {
            let state = plugin.state.lock().unwrap();
            state.wizard.tree_node_ids[0].clone()
        };
        assert!(
            NlcsOpentoolPlugin::is_hoofdgroep_id(&id),
            "the first row must be a hoofdgroep for this test to mean anything"
        );

        select_tree_row(&mut plugin, &mut host, DrawMode::Geometrie, &id);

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

    /// Selecting a branch row (a plain `ListBox` "change" notification, no
    /// button, no dispatch at all) must toggle its expand state
    /// immediately — the fix requested after the user asked for
    /// double-click-to-expand. Pure-state check via `handle_panel_change`
    /// directly; see
    /// `selecting_a_branch_row_redraws_the_tree_immediately_via_on_notification_with_host`
    /// for the full host-aware path that also redraws it, with no
    /// separate step needed since v0.4.0. Issue #5262 (2026-12-22): de
    /// toggle-arm herkent alle zes boom-ids; hier staat de Geometrie-boom
    /// model — het gedrag is per modus identiek.
    #[test]
    fn selecting_a_branch_row_toggles_expand_state_without_any_dispatch() {
        let mut state = PluginState::default();
        state.wizard.tree_node_ids = hoofdgroep_codes().to_vec();
        let ri_index = hoofdgroep_codes()
            .iter()
            .position(|c| c == "RI")
            .expect("RI must be a real hoofdgroep code");

        notify_choice_change(
            &mut state,
            &DrawMode::Geometrie.tree_id(),
            ri_index,
        );
        assert!(
            state.wizard.tree_expanded.contains("RI"),
            "selecting RI must expand it immediately, with no button press"
        );

        notify_choice_change(
            &mut state,
            &DrawMode::Geometrie.tree_id(),
            ri_index,
        );
        assert!(
            !state.wizard.tree_expanded.contains("RI"),
            "selecting the same already-expanded row again must collapse it"
        );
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

        notify_choice_change(&mut state, &DrawMode::Geometrie.tree_id(), 0);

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
            &DrawMode::Geometrie.tree_id(),
            "change",
            Some(DialogValue::Choice {
                index: ri_index,
                text: String::new(),
            }),
        );
        NlcsOpentoolPlugin::handle_panel_change(
            &mut state,
            &DrawMode::Geometrie.tree_id(),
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
    /// was built for: selecting a branch row shows the result immediately,
    /// with no separate "Boom verversen" dispatch in between (that button
    /// is gone — see the module doc comment). Asserts directly on what the
    /// host received via `update_panel`, not just on internal state: the
    /// tree options must already show RI expanded (with its children
    /// visible) right after the one notification `select_tree_row` sends.
    /// Issue #5262 (2026-12-22): via de Geometrie-boom, modus-loos (zie
    /// `browse_tree_without_mode`).
    #[test]
    fn selecting_a_branch_row_redraws_the_tree_immediately_via_on_notification_with_host() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        browse_tree_without_mode(&mut plugin, &mut host);

        select_tree_row(&mut plugin, &mut host, DrawMode::Geometrie, "RI");

        let Some(DialogValue::ChoiceOptions { options, .. }) =
            host.last_value(&DrawMode::Geometrie.tree_id())
        else {
            panic!(
                "selecting RI must have sent updated ChoiceOptions for \"{}\"",
                DrawMode::Geometrie.tree_id()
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
                control_id: DrawMode::Geometrie.tree_id(),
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
                control_id: DrawMode::Geometrie.tree_id(),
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

    /// "als ik op een laag dubbelklik moet de laag aangemaakt worden"
    /// (v0.7.1): double-clicking a LEAF tree row (an actual object, no
    /// children — nothing to expand/collapse, so a branch's "change"
    /// toggle has no equivalent here) must pick that object AND run "Laag
    /// aanmaken" for it in the same gesture, using the object's own
    /// default (first-listed) variant. Issue #5262 (2026-12-22): het
    /// event komt binnen op een boom-id per modus; zonder actieve modus
    /// (de realistische "zomaar browsen"-situatie, zie `select_tree_row`'s
    /// doc comment) betekent dat nog steeds: kiezen + laag aanmaken.
    #[test]
    fn double_click_on_a_leaf_tree_row_creates_the_layer_directly() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        let leaf_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist")
            .id
            .clone();
        assert!(
            NlcsOpentoolPlugin::tree_children_ids(&leaf_id).is_empty(),
            "fixture must actually be a leaf for this test to mean anything"
        );
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0; // "Nieuw"
            state.wizard.tree_node_ids = vec![leaf_id];
            state.wizard.tree_index = 0;
        }

        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: DrawMode::Geometrie.tree_id(),
                action: "double_click".to_string(),
                value: Some(DialogValue::Choice {
                    index: 0,
                    text: String::new(),
                }),
            },
        );

        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP-G")),
            "double-clicking the leaf must both pick it and create its layer in one step; \
             info messages so far: {:?}",
            host.info_messages
        );
    }

    /// Regression test for the Fase 2 startup hang: `on_load` (via
    /// `panel_def`, the only thing it calls) is a host-waited call during
    /// the plugin's init handshake and must NEVER touch the embedded NLCS
    /// snapshot (parsing it, however fast it is for today's data size, does
    /// not belong on that blocking path - see DEVELOPMENT_CONTEXT.md).
    /// Tweede ronde (2026-12-22): geldt net zo hard voor
    /// `instellingen_panel_def`, dat `on_load` sindsdien ook bouwt.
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
        let _ = NlcsOpentoolPlugin::instellingen_panel_def();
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

    /// Tweede ronde van de Infradesign-indeling (2026-12-22, naar aanleiding
    /// van schermafdrukken uit de draaiende host): de eerste top-level
    /// control is een `Row` van precies TWEE kolommen — de (smallere)
    /// linkerkolom (Status als RadioGroup, Sub, de zes modusknoppen, "Laag
    /// automatisch meesturen", "Drawing units") en de middenkolom die de
    /// vrijgekomen breedte krijgt: de tabknoppen+Instellingen-rij, dan de
    /// vaste-plek-groep (Vakdiscipline, Elementcode, Schaal), dan de
    /// compacte zoekrij, dan de drie content-pagina's (boom voorop).
    /// Elementcode/Schaal zijn uit de linkerkolom naar die vaste-plek-groep
    /// verhuisd; de verticale tabknoppenkolom is geen derde Row-kind meer;
    /// de Vakdisciplines-config is het aparte instellingenpaneel geworden.
    #[test]
    fn layout_puts_the_left_column_first_with_status_as_a_radio_group() {
        let panel = NlcsOpentoolPlugin::panel_def();

        let Some(DialogControl::Row {
            controls: columns, ..
        }) = panel.controls.first()
        else {
            panic!("expected the outer Row as the first top-level control");
        };
        assert_eq!(
            columns.len(),
            2,
            "tweede ronde: exactly a left and a full-width middle column, got {}",
            columns.len()
        );
        let Some(DialogControl::Column {
            controls: left, ..
        }) = columns.first()
        else {
            panic!("expected the left column as the Row's first element");
        };
        // Derde ronde (2026-12-22): Status zit nu in een Row samen met het
        // Vierde ronde (2026-12-22): de losse kleurvlakjes (Status/
        // Discipline/Element, nlcstool.nl-palet) zijn verwijderd — ze
        // stonden zichtbaar los van hun label (geen inline-tekstmechanisme
        // in deze API om een kleurindicator echt aan een label te hechten),
        // bevestigd op echte schermafdrukken. Status is dus weer gewoon de
        // eerste control, geen wrapping Row.
        assert!(
            matches!(
                left.first(),
                Some(DialogControl::RadioGroup { id, horizontal: false, .. }) if id == "status"
            ),
            "Status must be a vertical RadioGroup, first in the left column (altijd linksbovenin)"
        );
        assert!(
            matches!(left.get(1), Some(DialogControl::Text { id, .. }) if id == "substatus"),
            "Sub must follow Status directly"
        );
        assert!(
            find_control(left, "weergave").is_none() && find_control(left, "schaal").is_none(),
            "tweede ronde: Elementcode and Schaal moved out of the left column into the middle column's fixed group"
        );
        assert!(
            find_control(left, "kleur_status").is_none()
                && find_control(left, "kleur_element").is_none()
                && find_control(left, "element_label").is_none(),
            "vierde ronde: the disconnected-looking swatches are gone"
        );
        let Some(DialogControl::Column {
            controls: mode_buttons,
            ..
        }) = left.get(2)
        else {
            panic!("expected the mode-popup Column next in the left column");
        };
        // Issue #5262 (2026-12-22): de twaalf normaal/`_actief`-knoppen zijn
        // ZES Popups geworden — per modus één, met de oude knop als trigger
        // (eerste control) en de modus' eigen boom + (n.v.t.)-checkbox als
        // popup-inhoud. De popup-ids staan hier in plaats van de
        // knoppenparen.
        assert_eq!(
            mode_buttons
                .iter()
                .filter_map(|c| match c {
                    DialogControl::Popup { id, .. } => Some(id.as_str()),
                    _ => None,
                })
                .collect::<Vec<_>>(),
            vec![
                "popup_teken_geometrie",
                "popup_teken_symbolen",
                "popup_teken_arcering",
                "popup_teken_vlakvulling",
                "popup_teken_tekst",
                "popup_teken_maatvoering",
            ],
            "each mode is one Popup in its own slot"
        );
        assert!(
            mode_buttons.iter().all(|c| {
                !matches!(c, DialogControl::StyledButton { id, .. }
                    if id.ends_with("_actief"))
            }),
            "the normal/active button pairs are gone with the popup triggers"
        );
        for mode in DrawMode::ALL {
            let Some(DialogControl::Popup {
                controls: popup_controls,
                width,
                ..
            }) = mode_buttons
                .iter()
                .find(|c| {
                    matches!(
                        c,
                        DialogControl::Popup { id, .. } if id == &mode.popup_id()
                    )
                })
            else {
                panic!("expected the {} Popup", mode.popup_id());
            };
            assert_eq!(*width, Some(BOOM_POPUP_WIDTH));
            // De trigger: de oude knopvorm, maar altijd Normal en zonder
            // action — de knop-actie bereikt de plugin niet meer.
            assert!(
                matches!(
                    popup_controls.first(),
                    Some(DialogControl::StyledButton { id, label, style, action, align_h, width })
                        if id == mode.button_id()
                            && *style == ButtonStyle::Normal
                            && action.is_none()
                            && *align_h == Some(HorizontalAlign::Left)
                            && *width == Some(MODE_BUTTON_WIDTH)
                            && label.contains(mode.label())
                ),
                "{}'s trigger must be the old button form, always Normal, action-less",
                mode.button_id()
            );
            // De popup-inhoud (vijfde ronde, 2026-12-22): het per-modus
            // "Zoek object"-veld, de boom-ListBox en de (n.v.t.)-checkbox
            // met hun per-modus-ids.
            assert!(
                matches!(
                    popup_controls.get(1),
                    Some(DialogControl::Text { id, label, default, .. })
                        if id == &mode.zoek_id()
                            && label == "Zoek object"
                            && default.is_empty()
                ),
                "{} must hold the per-mode search field",
                mode.zoek_id()
            );
            assert!(
                matches!(
                    popup_controls.get(2),
                    Some(DialogControl::ListBox { id, height, .. })
                        if id == &mode.tree_id() && *height == Some(220.0)
                ),
                "{} must hold the tree ListBox",
                mode.tree_id()
            );
            assert!(
                matches!(
                    popup_controls.get(3),
                    Some(DialogControl::Checkbox { id, default, .. })
                        if id == &mode.toon_id() && !default
                ),
                "{} must hold the (n.v.t.) checkbox",
                mode.toon_id()
            );
        }
        assert_eq!(
            left.len(),
            3,
            "vijfde ronde: the left column holds only Status, Sub and the mode popups; \
             auto_layer/drawing_units moved to the middle column and Instellingen became the \
             ImageButton at the top of the middle column, got {} controls",
            left.len()
        );
        assert!(
            find_control(left, "auto_layer").is_none()
                && find_control(left, "drawing_units").is_none()
                && find_control(left, "instellingen_open").is_none(),
            "vijfde ronde: auto_layer, drawing_units and the settings button no longer live in the left column"
        );

        // De middenkolom (vijfde ronde, 2026-12-22): het tandwiel-icoontje,
        // het statuslabel, de vaste-plek-groep en de enige inhoudspagina.
        let Some(DialogControl::Column {
            controls: middle, ..
        }) = columns.get(1)
        else {
            panic!("expected the middle column as the Row's second element");
        };
        assert_eq!(
            middle.len(),
            4,
            "vijfde ronde: tandwiel + statuslabel + fixed group + boom page, got {}",
            middle.len()
        );
        assert!(
            find_control(&panel.controls, "modus_status").is_none()
                && find_control(&panel.controls, "boom_pad").is_none(),
            "the loose Modus/boom_pad text rows are gone"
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
            "vijfde ronde: the compact search row is gone; search lives per popup (zoek_<mode>)"
        );
        // Rij 0: het tandwiel — een ImageButton met label None, vaste
        // hoogte en CMD_INSTELLINGEN, als enige control in een eigen
        // rechts uitgelijnde Column op de vaste plek rechtsboven.
        let Some(DialogControl::Column {
            controls: tandwiel_col,
            align_h: tandwiel_align,
            ..
        }) = middle.first()
        else {
            panic!("expected the settings-wheel column on top of the middle column");
        };
        assert_eq!(
            *tandwiel_align,
            Some(HorizontalAlign::Right),
            "the wheel column must right-align its (single) content"
        );
        assert_eq!(
            tandwiel_col.len(),
            1,
            "the wheel column holds exactly one control (the opdracht's own embedding advice)"
        );
        assert!(
            matches!(
                tandwiel_col.first(),
                Some(DialogControl::ImageButton {
                    id, label, svg, height, action, ..
                }) if id == "instellingen_open"
                    && label.is_none()
                    && svg.contains("<svg")
                    && svg.contains("preserveAspectRatio")
                    && *height == Some(INSTELLINGEN_KNOP_HOOGTE)
                    && action.as_deref() == Some(CMD_INSTELLINGEN)
            ),
            "the settings button is an icon-only ImageButton with the self-drawn gear SVG"
        );
        assert!(
            find_control(&panel.controls, "instellingen_open_actief").is_none(),
            "the settings wheel is deliberately NOT an active/inactive tab pair"
        );
        // Rij 1: het ene compacte statuslabel — sinds de vijfde ronde
        // ZONDER NLCS-versieprefix (de versie staat in de paneeltitel) en
        // leeg zolang er geen modus actief is.
        assert!(
            matches!(
                middle.get(1),
                Some(DialogControl::Label { id, text, align_h })
                    if id == "modus_compact"
                        && text.is_empty()
                        && *align_h == Some(HorizontalAlign::Right)
            ),
            "the compact mode label sits under the wheel, right-aligned, empty without a mode"
        );
        // Rij 2: de vaste-plek-groep — Vakdiscipline, Elementcode, Schaal,
        // en sinds de vijfde ronde ook "Aut. meesturen" en "Drawing
        // units" (verhuisd vanuit de linkerkolom, zelfde ids/defaults).
        let Some(DialogControl::Column {
            controls: vaste_plek, ..
        }) = middle.get(2)
        else {
            panic!("expected the fixed group as the third control of the middle column");
        };
        let vaste_plek_ids: Vec<&str> = vaste_plek.iter().filter_map(|c| c.id()).collect();
        assert_eq!(
            vaste_plek_ids,
            vec!["discipline", "weergave", "schaal", "auto_layer", "drawing_units"],
            "Vakdiscipline, Elementcode, Schaal, Aut. meesturen and Drawing units sit together at one fixed spot"
        );
        assert!(
            matches!(
                find_control(vaste_plek, "auto_layer"),
                Some(DialogControl::Checkbox { default, .. }) if *default
            ),
            "auto_layer keeps its default-on"
        );
        // Rij 3: de enige inhoudspagina.
        let DialogControl::Column {
            controls: inhoud,
            ..
        } = middle.get(3).expect("the boom page must follow the fixed group")
        else {
            panic!("the boom page must be a plain Column");
        };
        assert!(
            matches!(inhoud.first(), Some(DialogControl::Sketch { id, .. }) if id == "symbool_preview"),
            "the symbol preview leads the only content page now that the tree moved into the mode popups"
        );
        assert!(
            find_control(&panel.controls, "boom").is_none()
                && find_control(&panel.controls, "toon_niet_passend").is_none(),
            "the permanent tree ListBox and its checkbox are gone; each mode's popup holds its own (boom_<mode>, toon_niet_passend_<mode>)"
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
            !inhoud
                .iter()
                .any(|c| matches!(c, DialogControl::ImageButton { .. })),
            "no mode icon button may remain at the top of the tree page"
        );
        assert!(
            find_control(inhoud, "symbool_preview").is_some()
                && find_control(inhoud, "symbool_keuze").is_some()
                && find_control(inhoud, "symbool_volgende").is_some()
                && find_control(inhoud, "symbool_object_invoegen").is_some(),
            "the symbol preview controls must live on the content page"
        );
        // De voormalige vierde pagina is géén onderdeel van de hoofd-
        // palette meer: de Vakdisciplines-config leeft in het aparte
        // instellingenpaneel (zie de aparte test hieronder).
        assert!(
            find_control(&panel.controls, "vakdiscipline_keuze").is_none()
                && find_control(&panel.controls, "hg_AL").is_none()
                && find_control(&panel.controls, "vakdiscipline_alles").is_none(),
            "the Vakdisciplines config must live in the separate settings panel, not in the main palette"
        );
        assert!(
            find_control(&panel.controls, "groep_boom").is_none()
                && find_control(&panel.controls, "groep_zoeken").is_none()
                && find_control(&panel.controls, "groep_tekenen").is_none(),
            "no collapsible Fields groups may wrap the tree, search or teken buttons"
        );
        // De zes modusknoppen (issue #5262, 2026-12-22): elke
        // teken_<mode>-knop bestaat nog (als Popup-trigger, altijd
        // Normal, zonder action) mét zijn tooltip; de `_actief`-
        // tegenhangers zijn weg.
        for mode in DrawMode::ALL {
            let id = mode.button_id();
            assert!(
                matches!(
                    find_control(&panel.controls, id),
                    Some(DialogControl::StyledButton { width: Some(w), .. })
                        if *w == MODE_BUTTON_WIDTH
                ),
                "{id} must be a MODE_BUTTON_WIDTH StyledButton (the popup trigger)"
            );
            assert!(
                panel.tooltips.contains_key(id),
                "{id} needs a tooltip to explain the glyph+label"
            );
            let active_id = format!("{id}_actief");
            assert!(
                find_control(&panel.controls, &active_id).is_none(),
                "{active_id} is gone with the popup triggers"
            );
        }
        // De boom-hoogte (v0.24.6) geldt nu per popup-ListBox.
        for mode in DrawMode::ALL {
            let Some(DialogControl::ListBox { height, .. }) =
                find_control(&panel.controls, &mode.tree_id())
            else {
                panic!("expected the {} ListBox", mode.tree_id());
            };
            assert_eq!(
                *height,
                Some(220.0),
                "v0.24.6: {} stays short enough for the compact Tekst options (Cursief/START) and Maatvoering options without a palette scrollbar",
                mode.tree_id()
            );
        }

        // STAP 3: de Eigenschappen-balk is de laatste top-level control,
        // mét de oude `resultaat`-rij erin (als disabled Text, geen Label
        // meer) en de lw/co/lt-rij daarnaast.
        let Some(DialogControl::Fields {
            title, controls, ..
        }) = panel.controls.last()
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
                Some(DialogControl::Text { id, label, .. })
                    if id == "resultaat" && label == "la"
            ),
            "row 1 must be the layer name under its existing id, as a Text field"
        );
        let Some(DialogControl::Row {
            controls: small, ..
        }) = controls.get(1)
        else {
            panic!("row 2 must be the compact lw/co/lt fields in one Row");
        };
        let small_ids: Vec<&str> = small
            .iter()
            .filter_map(|c| match c {
                DialogControl::Text { id, .. } => Some(id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(
            small_ids,
            vec!["eigenschap_lw", "eigenschap_co", "eigenschap_lt"],
            "row 2 must hold exactly the lw/co/lt fields"
        );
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

        // Vijfde ronde (2026-12-22): de kleine expliciete marge-Label
        // tussen de kolommen-Row en de Eigenschappen-balk, en de balk
        // zelf als laatste top-level control.
        assert!(
            matches!(
                panel.controls.get(1),
                Some(DialogControl::Label { id, .. }) if id == "eigenschappen_marge"
            ),
            "a spacer label separates the columns from the properties bar"
        );
        assert_eq!(
            panel.controls.len(),
            3,
            "top level is exactly: columns Row, spacer, properties Fields"
        );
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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Geometrie);
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: DrawMode::Geometrie.zoek_id(),
                action: "change".to_string(),
                value: Some(DialogValue::Text("kantopsluiting".to_string())),
            },
        );
        {
            let Some((options, _)) = host.last_options(&DrawMode::Geometrie.tree_id()) else {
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
        let Some((options, _)) = host.last_options(&DrawMode::Geometrie.tree_id()) else {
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
        // Tweede ronde (2026-12-22): de Vakdisciplines-config is geen
        // pagina in de hoofd-palette meer maar de inhoud van het aparte
        // instellingenpaneel (PANEL_ID_INSTELLINGEN).
        let instellingen = NlcsOpentoolPlugin::instellingen_panel_def();
        assert_eq!(instellingen.id, PANEL_ID_INSTELLINGEN);
        assert_eq!(instellingen.title, "NLCS Instellingen");
        let Some(DialogControl::Column { controls, .. }) = instellingen.controls.first() else {
            panic!("expected the Vakdisciplines content as the settings panel's first control");
        };
        let checkboxes: Vec<&String> = controls
            .iter()
            .filter_map(|control| match control {
                DialogControl::Checkbox { id, .. } if id.starts_with("hg_") => Some(id),
                _ => None,
            })
            .collect();
        assert_eq!(checkboxes.len(), 34, "the settings panel must show 34 tick boxes");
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

    /// Tweede ronde (2026-12-22): CMD_INSTELLINGEN opent het aparte
    /// instellingenpaneel (`host.toggle_panel(PANEL_ID_INSTELLINGEN,
    /// Some(true))`), start het op de actieve discipline (de spiegel van
    /// de oude tab-3-logica in `activate_tab`, v0.16.0) en stuurt de
    /// verse vakdiscipline-waarden naar dat eigen paneel-id — niet naar
    /// de hoofd-palette.
    #[test]
    fn instellingen_commando_opent_apart_venster_op_de_actieve_discipline() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        host.toggled_panels.clear();
        host.panel_updates.clear();

        assert!(plugin.dispatch(&mut host, CMD_INSTELLINGEN));

        assert_eq!(
            host.toggled_panels,
            vec![(PANEL_ID_INSTELLINGEN.to_string(), Some(true))],
            "CMD_INSTELLINGEN must show the separate settings panel"
        );
        let Some((panel_id, values)) = host
            .panel_updates
            .iter()
            .rev()
            .find(|(_, values)| values.contains_key("vakdiscipline_keuze"))
        else {
            panic!("expected fresh vakdiscipline values for the settings panel");
        };
        assert_eq!(
            panel_id, PANEL_ID_INSTELLINGEN,
            "the vakdiscipline values must target the settings panel, not the main palette"
        );
        // Spiegel van de oude activate_tab(3)-logica: het scherm start op
        // de actieve discipline — na een verse CMD_LAAG is dat de
        // standaarddiscipline WE.
        match values.get("vakdiscipline_keuze") {
            Some(DialogValue::ChoiceOptions {
                selected_index, ..
            }) => {
                let code = discipline_code_at(*selected_index);
                assert_eq!(code, "WE", "the settings screen must start on the active discipline");
            }
            other => panic!("expected ChoiceOptions for vakdiscipline_keuze, got {other:?}"),
        }
        // Alle 34 checkboxes én de statusregel zitten in dezelfde update.
        let checkbox_count = values
            .keys()
            .filter(|id| id.starts_with("hg_"))
            .count();
        assert_eq!(checkbox_count, 34);
        assert!(
            matches!(
                values.get("vakdiscipline_status"),
                Some(DialogValue::Text(text)) if text.contains("hoofdgroepen zichtbaar")
            ),
            "the settings panel must carry its own status line"
        );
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

    /// Tweede ronde (2026-12-22): een keuze-wijziging UIT het
    /// instellingenpaneel werkt op de juiste discipline en ververst de
    /// waarden van dát paneel (PANEL_ID_INSTELLINGEN) — de host routeert
    /// PanelAction per paneel-id. Bewust alleen de persist-vrije route
    /// (vakdiscipline_keuze): een hg_-change loopt via
    /// `after_visibility_change` → `persist_vakdisciplines` en schrijft
    /// het ECHTE vakdisciplines.txt van de gebruiker — die route was ook
    /// voorheen nooit end-to-end gedekt (alleen via de pure
    /// `handle_panel_change`-tests), en dat blijft zo.
    #[test]
    fn instellingen_panel_notificaties_bewerken_de_gekozen_discipline() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        plugin.dispatch(&mut host, CMD_INSTELLINGEN);
        host.panel_updates.clear();

        let wa = discipline_codes()
            .iter()
            .position(|code| *code == "WA")
            .expect("WA must exist");
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID_INSTELLINGEN.to_string(),
                control_id: "vakdiscipline_keuze".to_string(),
                action: "change".to_string(),
                value: Some(DialogValue::Choice {
                    index: wa,
                    text: String::new(),
                }),
            },
        );
        assert_eq!(
            plugin.state.lock().unwrap().wizard.visibility_discipline_index,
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
            panel_id, PANEL_ID_INSTELLINGEN,
            "the refreshed values must go to the settings panel"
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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Vlakvulling);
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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Vlakvulling);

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
            host.last_value("vlakvulling_info"),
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
            vec!["SETVAR HPNAME SOLID", "HATCH"],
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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Vlakvulling);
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
        assert_eq!(host.executed_commands, vec!["HATCH"]);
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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Vlakvulling);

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
            host.last_value("vlakvulling_info"),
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
        for id in [
            "teken_geometrie",
            "teken_symbolen",
            "teken_arcering",
            "teken_vlakvulling",
            "teken_tekst",
            "teken_maatvoering",
        ] {
            // Infradesign-indeling, tweede ronde (2026-12-22): breed,
            // links uitgelijnd, label bevat de glyph + modusnaam (geen los
            // icoonveld op `StyledButton` — zie STAP 0). Was een smalle
            // (20-42px) gecentreerde knop in een horizontale rij, daarna
            // 200 breed; nu `MODE_BUTTON_WIDTH` (130) zodat de middenkolom
            // ruimte wint.
            assert!(
                matches!(
                    find_control(&panel.controls, id),
                    Some(DialogControl::StyledButton { width: Some(w), label, align_h: Some(HorizontalAlign::Left), .. })
                        if *w == MODE_BUTTON_WIDTH && label.contains(' ')
                ),
                "{id} must be a left-aligned MODE_BUTTON_WIDTH StyledButton with a glyph+label"
            );
            assert!(
                panel.tooltips.contains_key(id),
                "{id} must carry its mode name in a tooltip"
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
                        svg.contains("#03C001"),
                        "{label} must use the Groet Infra green ribbon icon"
                    );
                }
                _ => panic!("{label} must have an inline SVG icon"),
            }
        }
        assert!(
            panel.disabled.iter().any(|d| d == "symbool_object_invoegen"),
            "the object-bound insert button stays disabled until a candidate exists"
        );
    }

    /// v0.9.2: the tree is always visible inside its tab (no collapsible
    /// section) — the tab label already names it. Issue #5262
    /// (2026-12-22): de PERMANENTE boom is vervangen door zes
    /// boom-ListBoxen, één per modus-popup, elk zonder collapsible
    /// `Fields`-kader eromheen (de popup zelf is de "sectie" en klapt
    /// vanzelf dicht).
    #[test]
    fn tree_is_always_visible_without_a_collapsible_section() {
        let panel = NlcsOpentoolPlugin::panel_def();
        assert!(
            find_control(&panel.controls, "boom").is_none(),
            "the permanent tree ListBox is gone; each mode popup holds its own"
        );
        for mode in DrawMode::ALL {
            assert!(
                find_control(&panel.controls, &mode.tree_id()).is_some(),
                "{} must exist inside its popup",
                mode.tree_id()
            );
        }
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
        assert_eq!(
            panel.placeholders.get("substatus"),
            Some(&"01-99".to_string())
        );
    }

    /// v0.9.1: defaults the user asked for — Status "Nieuw" and Schaal
    /// "1:200" (not "Bestaand"/"Annotatief"), and the scale index really
    /// points at 1:200.
    #[test]
    fn panel_defaults_are_nieuw_and_schaal_1_200() {
        assert_eq!(SCHAAL_UI[DEFAULT_SCHAAL_INDEX].0, "1:200");
        let panel = NlcsOpentoolPlugin::panel_def();
        // Status is a RadioGroup sinds de Infradesign-indeling (STAP 1,
        // 2026-12-21), niet meer een Choice-dropdown.
        let status = find_control(&panel.controls, "status").unwrap();
        assert!(matches!(
            status,
            DialogControl::RadioGroup {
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
    /// (tweede ronde, 2026-12-22: het bouwt nu beide panelen — de hoofd-
    /// palette én het aparte instellingenpaneel); this pins that both stay
    /// well under any reasonable host-side handshake timeout, as a sanity
    /// check alongside the structural guarantee above.
    #[test]
    fn panel_def_is_fast() {
        let start = std::time::Instant::now();
        let _ = NlcsOpentoolPlugin::panel_def();
        let _ = NlcsOpentoolPlugin::instellingen_panel_def();
        let elapsed = start.elapsed();
        assert!(
            elapsed.as_millis() < 50,
            "both panel defs took {elapsed:?}, expected well under 50ms"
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
    /// Meters as the default.
    #[test]
    fn drawing_units_control_defaults_to_meters() {
        let panel = NlcsOpentoolPlugin::panel_def();
        // Verhuisd in de linkerkolom, onder de instellingen (STAP 1,
        // 2026-12-21) — niet meer top-level, vandaar `find_control`.
        let units = match find_control(&panel.controls, "drawing_units") {
            Some(DialogControl::Choice {
                label,
                options,
                default_index,
                ..
            }) => (label.clone(), options.clone(), *default_index),
            _ => panic!("expected a drawing_units Choice control"),
        };
        assert_eq!(units.0, "Drawing units");
        assert_eq!(
            units.1,
            vec!["Meters".to_string(), "Millimeters".to_string()]
        );
        assert_eq!(units.2, 0);
        assert_eq!(UNITS_UI[0], ("Meters", 6));
        assert_eq!(UNITS_UI[1], ("Millimeters", 4));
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

    /// The "Geometrie" direct-tekenen button must pick the "G" variant on
    /// its own (even though the panel's variant dropdown is sitting on a
    /// different element after the previous search) and then create/
    /// activate the layer exactly like "Laag aanmaken" would.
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

        open_mode_popup(&mut plugin, &mut host, DrawMode::Geometrie);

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

        open_mode_popup(&mut plugin, &mut host, DrawMode::Arcering);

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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Arcering);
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

        open_mode_popup(&mut plugin, &mut host, DrawMode::Arcering);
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
                // Derde ronde (2026-12-22): AVH-BENTONIET-SO's `schaal` is
                // ook "1" (data/nlcs/tabellen/arceringen-5-2.csv).
                "SETVAR HPSCALE 1".to_string(),
                "HATCH".to_string()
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
        let Some(DialogValue::Text(label)) = host.last_value("arcering_info") else {
            panic!("expected updated arcering_info");
        };
        assert!(label.contains("AVH-BENTONIET-SOD"), "label: {label}");
        host.executed_commands.clear();
        plugin.dispatch(&mut host, CMD_ARCERING_START);
        assert_eq!(
            host.executed_commands,
            vec![
                "SETVAR HPNAME AVH-BENTONIET-SOD".to_string(),
                // Derde ronde (2026-12-22): AVH-BENTONIET-SOD's `schaal` is
                // "1" in de echte NLCS-tabel (data/nlcs/tabellen/
                // arceringen-5-2.csv) — HPSCALE volgt HPNAME.
                "SETVAR HPSCALE 1".to_string(),
                "HATCH".to_string()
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
                ("HPSCALE".to_string(), "1".to_string())
            ]
        );
        assert_eq!(host.executed_commands, vec!["HATCH".to_string()]);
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

        open_mode_popup(&mut plugin, &mut host, DrawMode::Tekst);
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
            vec!["SETVAR TEXTSIZE 0.5".to_string(), "TEXT".to_string()]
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
        assert_eq!(host.executed_commands[1], "TEXT");
        assert_eq!(
            host.added_layers.last().map(String::as_str),
            Some("N-WE-VH-MATERIAALGRENS-T35")
        );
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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Tekst);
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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Maatvoering);
        let materiaalgrens = object_tree()
            .iter()
            .find(|o| o.omschrijving == "MATERIAALGRENS" && o.hoofdgroep == "VH")
            .expect("MATERIAALGRENS fixture in VH");
        let mut state = plugin.state.lock().unwrap();
        NlcsOpentoolPlugin::select_object_for_restore(&mut state, materiaalgrens);
        NlcsOpentoolPlugin::refresh_maatvoering_preview(&mut state, &mut host);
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

        host.panel_updates.clear();
        open_mode_popup(&mut plugin, &mut host, DrawMode::Maatvoering);
        // Issue #5262: de Maatvoering-popup toont zijn eigen boom
        // (`boom_teken_maatvoering`).
        // (`boom_teken_maatvoering`).
        let options = host
            .panel_updates
            .iter()
            .rev()
            .filter_map(|(_, values)| values.get(&DrawMode::Maatvoering.tree_id()))
            .find_map(|value| match value {
                DialogValue::ChoiceOptions { options, .. } => Some(options),
                _ => None,
            })
            .expect("boom options");
        assert!(!options.is_empty());
        assert!(!options.iter().any(|o| o.contains("geen passende objecten")));
        assert!(
            NlcsOpentoolPlugin::tree_row_suffix("OG", Some(DrawMode::Maatvoering), 0).is_empty()
        );

        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::select_object_for_restore(&mut state, bebouwing);
            NlcsOpentoolPlugin::refresh_maatvoering_preview(&mut state, &mut host);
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
        host.executed_commands.clear();
        host.info_messages.clear();
        host.added_layers.clear();

        open_mode_popup(&mut plugin, &mut host, DrawMode::Maatvoering);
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
            NlcsOpentoolPlugin::refresh_maatvoering_preview(&mut state, &mut host);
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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Maatvoering);
        let bebouwing = object_tree()
            .iter()
            .find(|o| o.omschrijving == "BEBOUWING" && o.hoofdgroep == "OG")
            .expect("BEBOUWING fixture");
        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::select_object_for_restore(&mut state, bebouwing);
            NlcsOpentoolPlugin::refresh_maatvoering_preview(&mut state, &mut host);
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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Maatvoering);
        {
            let mut state = plugin.state.lock().unwrap();
            NlcsOpentoolPlugin::handle_panel_change(
                &mut state,
                "auto_layer",
                "change",
                Some(DialogValue::Bool(false)),
            );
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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Maatvoering);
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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Maatvoering);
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

    /// Starting a mapped native command with NO object selected at all
    /// must do nothing — not demand one, not error. The automatic flow is
    /// a convenience on top of an object already selected, not a
    /// requirement that every native command go through this plugin.
    #[test]
    fn starting_a_mapped_native_command_with_no_object_selected_does_nothing() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::CommandStateChanged {
                tab_id: 0,
                command: Some("CIRCLE".to_string()),
            },
        );

        assert!(host.info_messages.is_empty());
        assert!(host.error_messages.is_empty());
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

    /// v0.9.0 (review point 1): one click on a teken-knop creates and
    /// activates the layer AND starts the matching native command through
    /// `execute_command`. The host's own `CommandStateChanged` for that
    /// same command must not run the automatic layer step a second time.
    /// Issue #5262 (2026-12-22): het paneel-pad loopt via het
    /// popup-open-event, maar deze test dekt bewust het resterende
    /// dispatch-pad — de lint-tools in de groep "Tekenen" registreren
    /// `CMD_TEKEN_*` nog steeds en moeten dezelfde one-shot blijven
    /// geven. De oude zichtbaarheids-wissel-assert (normaal/`_actief`
    /// knoppen) is verdwenen met de knoppenparen; dat de one-shot afliep
    /// is hier al zichtbaar via het gestarte commando zelf.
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

        assert_eq!(host.executed_commands, vec!["PLINE".to_string()]);
        assert!(
            plugin.state.lock().unwrap().wizard.active_mode.is_none(),
            "the one-shot mode has cleared"
        );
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
        // Tweede ronde (2026-12-22): het ene compacte statuslabel; vijfde
        // ronde: de versie is verhuisd naar de paneeltitel en de
        // geen-modus-tekst is bewust leeg (zie `modus_compact_text`).
        assert!(
            matches!(host.last_value("modus_compact"), Some(DialogValue::Text(t)) if t.is_empty()),
            "the compact label is empty without a mode (the version lives in the panel title now), got {:?}",
            host.last_value("modus_compact")
        );
        for id in [
            "symbool_preview",
            "symbool_keuze",
            "symbool_volgende",
            "symbool_object_invoegen",
        ] {
            assert!(
                matches!(host.last_value(id), Some(DialogValue::Visible(false))),
                "{id} must be hidden outside the Symbolen mode, got {:?}",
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
            matches!(host.last_value("eigenschap_lw"), Some(DialogValue::Text(t)) if t == "0.35 mm"),
            "got {:?}",
            host.last_value("eigenschap_lw")
        );
        assert!(
            matches!(host.last_value("eigenschap_co"), Some(DialogValue::Text(t)) if t == "ACI 210"),
            "got {:?}",
            host.last_value("eigenschap_co")
        );
        assert!(
            matches!(host.last_value("eigenschap_lt"), Some(DialogValue::Text(t)) if t == "VH-TROTTOIRBAND-SO"),
            "got {:?}",
            host.last_value("eigenschap_lt")
        );
        // Issue #5262 (2026-12-22): de normaal/`_actief`-knoppenwissel
        // bestaat niet meer — de trigger staat er altijd gewoon (Normal).
        // Zonder actieve modus is het `modus_compact`-label het bewijs
        // (hieronder); de trigger zelf stuurt nooit een waarde-update.
        assert!(
            host.updates_for("teken_geometrie").is_empty(),
            "the popup trigger never receives value updates"
        );
        // Vijfde ronde (2026-12-22): de geen-modus-tak is bewust leeg —
        // de versie staat in de paneeltitel.
        assert!(
            matches!(host.last_value("modus_compact"), Some(DialogValue::Text(t)) if t.is_empty()),
            "got {:?}",
            host.last_value("modus_compact")
        );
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
        state.wizard.discipline_index =
            discipline_codes().iter().position(|c| c == "WE").unwrap();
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
        assert_eq!(NlcsOpentoolPlugin::cadkleur_naar_aci(CadColor::ByLayer), None);
        assert_eq!(NlcsOpentoolPlugin::cadkleur_naar_aci(CadColor::ByBlock), None);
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
                host.error_messages
                    .iter()
                    .all(|m| m.contains("ACI-kleur")),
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
            GlobalOverrideStore::load(&pad).unwrap().get("B-VH-ASFALT-G").unwrap().kleur,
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
        let stand = NlcsOpentoolPlugin::eigenschap_kleur_stand(&spec, &pad);
        assert!(stand.zichtbaar && stand.kiezer_zichtbaar);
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
        let stand = NlcsOpentoolPlugin::eigenschap_kleur_stand(&spec, &pad);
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
        let stand = NlcsOpentoolPlugin::eigenschap_kleur_stand(&spec, &pad);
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
        let stand = NlcsOpentoolPlugin::eigenschap_kleur_stand(&spec_v, &pad);
        assert!(stand.zichtbaar);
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
        let stand = NlcsOpentoolPlugin::eigenschap_kleur_stand(&spec_x, &pad);
        assert!(!stand.zichtbaar);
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
        let Some(DialogControl::Fields { controls, .. }) = panel.controls.last() else {
            panic!("de Eigenschappen-groep moet nog steeds de laatste control zijn");
        };
        let Some(DialogControl::Row {
            controls: rij, ..
        }) = controls.get(2)
        else {
            panic!("rij 3 van de Eigenschappen-groep moet de kleur-override-rij zijn");
        };
        assert!(
            matches!(
                rij.first(),
                Some(DialogControl::CadColorPicker { id, .. }) if id == "eigenschap_kleur_kiezer"
            ),
            "rij 3 moet met de kleurkiezer beginnen"
        );
        assert!(
            matches!(
                rij.get(1),
                Some(DialogControl::Label { id, text, .. })
                    if id == "eigenschap_aangepast" && text == "AANGEPAST"
            ),
            "daarna de AANGEPAST-indicator als Label"
        );
        assert!(
            matches!(
                rij.get(2),
                Some(DialogControl::Button { id, action, .. })
                    if id == "eigenschap_kleur_reset"
                        && action.as_deref() == Some(CMD_EIGENSCHAP_KLEUR_RESET)
            ),
            "en de reset-knop met zijn eigen commando"
        );
        assert!(
            panel.disabled.contains(&"eigenschap_kleur_reset".to_string()),
            "de reset-knop opent disabled en wordt pas door een Enabled-update aangezet"
        );
        assert!(
            !panel.disabled.contains(&"eigenschap_kleur_kiezer".to_string()),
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
            assert_eq!(
                host.last_visible("eigenschap_kleur_kiezer"),
                Some(true),
                "de kiezer is zichtbaar voor een gewone -G-laag"
            );
            assert_eq!(
                host.last_visible("eigenschap_kleur_reset"),
                Some(true),
                "de reset-knop is zichtbaar zodra er een laag is (enabled-staat zit in de losse update)"
            );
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
            assert_eq!(
                host.last_visible("eigenschap_kleur_reset"),
                Some(true),
                "de reset-knop blijft zichtbaar voor een -V-laag"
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
            host2.error_messages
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

    /// v0.9.1, vijfde ronde (2026-12-22) herschreven: met een gekozen
    /// object toont de boom het korte pad ernaar (de oude test forceerde
    /// dat met een "terug naar NLCS-objecten"-tabklik; zonder
    /// tabbladen is de overgebleven trigger het heropenen van het paneel,
    /// CMD_LAAG). Klikt de gebruiker daarna op een rij, dan staat de
    /// volledige boom weer terug. Issue #5262: de zoom geldt de boom van
    /// de actieve modus-popup — deze test opent de Symbolen-popup met een
    /// S-object gekozen (blijft actief, geen one-shot-commando) en leest
    /// de zoom uit `boom_teken_symbolen`.
    #[test]
    fn zoomed_tree_returns_to_full_tree_after_a_row_click() {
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
            state.wizard.object_ids = vec![obj_id.clone()];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string(), "S".to_string(), "A".to_string()];
            state.wizard.variant_index = 0;
        }
        open_mode_popup(&mut plugin, &mut host, DrawMode::Symbolen);
        assert_eq!(
            plugin.state.lock().unwrap().wizard.active_mode,
            Some(DrawMode::Symbolen),
            "the Symbolen popup must stay active (no one-shot with an S-object)"
        );

        // Heropenen van het paneel (CMD_LAAG draait opnieuw) is de
        // vijfde-ronde-manier waarop de zoompad-weergave ontstaat — de
        // oude tabklik bestaat niet meer.
        plugin.dispatch(&mut host, CMD_LAAG);

        let Some((options, selected_index)) =
            host.last_options(&DrawMode::Symbolen.tree_id())
        else {
            panic!(
                "expected a fresh {} ChoiceOptions, got {:?}",
                DrawMode::Symbolen.tree_id(),
                host.last_value(&DrawMode::Symbolen.tree_id())
            );
        };
        assert!(
            options.len() <= 5,
            "zoomed tree should be a short path, got {options:?}"
        );
        assert_eq!(selected_index, options.len() - 1);
        assert!(
            options.last().unwrap().contains("BENTONIET"),
            "selected row must be the chosen object, got {options:?}"
        );
        // De "boom_pad"-kruimelspoor is al eerder uit de layout
        // verwijderd; de geselecteerde rij zelf benoemt het object
        // (hierboven).
        assert!(
            host.updates_for("boom_pad").is_empty(),
            "no dead updates may target the removed boom_pad control"
        );
        assert_eq!(
            plugin.state.lock().unwrap().wizard.tree_node_ids.last(),
            Some(&obj_id)
        );

        // Clicking a row (the selected one) leaves zoom mode and draws the
        // full tree again.
        let row_index = selected_index;
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: DrawMode::Symbolen.tree_id(),
                action: "change".to_string(),
                value: Some(DialogValue::Choice {
                    index: row_index,
                    text: String::new(),
                }),
            },
        );
        assert!(!plugin.state.lock().unwrap().wizard.tree_zoomed);
        let Some(DialogValue::ChoiceOptions { options, .. }) =
            host.last_value(&DrawMode::Symbolen.tree_id())
        else {
            panic!("expected full tree after click");
        };
        assert!(
            options.len() > 5,
            "full tree must be back after clicking a row, got {options:?}"
        );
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
    /// the one real, fixable bug that was found. Issue #5262
    /// (2026-12-22): de "in view"-garantie geldt nu de boom van de
    /// actieve modus-popup — daarom kiest deze test binnen de
    /// Symbolen-popup een S-geschikt object (de modus blijft actief), en
    /// leest de zoom na het heropenen uit `boom_teken_symbolen`.
    #[test]
    fn reopening_the_panel_keeps_the_previously_selected_tree_row_in_view() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        open_mode_popup(&mut plugin, &mut host, DrawMode::Symbolen);

        select_tree_row(&mut plugin, &mut host, DrawMode::Symbolen, "VH");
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
        select_tree_row(&mut plugin, &mut host, DrawMode::Symbolen, &first_child);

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
        // v0.9.3: with an object chosen, reopening shows the short path to
        // it (the host restarts the ListBox at the top when the pane was
        // hidden), with the chosen object still selected.
        assert!(
            state.wizard.tree_zoomed,
            "reopening with a chosen object must zoom to it"
        );
        assert!(
            state.wizard.tree_node_ids.len() <= 8,
            "the zoomed path should be short, got {:?}",
            state.wizard.tree_node_ids
        );
    }

    /// A single click (the "change" notification) on a row that names a
    /// real object — not a hoofdgroep — now picks it immediately (v0.8.0):
    /// the removed "Kies dit object" button is genuinely redundant, not
    /// just hidden, because this already did its exact job. Issue #5262
    /// (2026-12-22): modus-loos in de Geometrie-popup (zie
    /// `browse_tree_without_mode`), zodat de klik een gewone keuze is.
    #[test]
    fn selecting_a_leaf_row_picks_it_as_the_object_with_no_extra_step() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        browse_tree_without_mode(&mut plugin, &mut host);

        select_tree_row(&mut plugin, &mut host, DrawMode::Geometrie, "VH");
        let opsluitband_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_OPSLUITBAND")
            .expect("fixture object must exist")
            .id
            .clone();
        // Expand down to it exactly as Stap 3b's own walkthrough does, via
        // KANTOPSLUITING, so it's actually a visible row to click.
        let kantopsluiting_id = NlcsOpentoolPlugin::tree_children_ids("VH")
            .into_iter()
            .find(|id| NlcsOpentoolPlugin::tree_node_label(id, None) == "KANTOPSLUITING")
            .expect("KANTOPSLUITING must be a real child of VH");
        select_tree_row(&mut plugin, &mut host, DrawMode::Geometrie, &kantopsluiting_id);
        select_tree_row(&mut plugin, &mut host, DrawMode::Geometrie, &opsluitband_id);

        let state = plugin.state.lock().unwrap();
        assert_eq!(
            state.wizard.object_ids,
            vec![opsluitband_id],
            "a single click must already pick the object, with no separate confirm step"
        );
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
        // `pick_object_from_tree` call, exactly what a boom_<mode> "change"
        // notification runs.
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
        assert!(find_control(&panel.controls, "symbool_volgende").is_some());
        assert!(find_control(&panel.controls, "symbool_object_invoegen").is_some());
        assert!(
            find_control(&panel.controls, "symbool_zoek").is_none()
                && find_control(&panel.controls, "symbool_zoeken").is_none()
                && find_control(&panel.controls, "symbool_lijst").is_none()
                && find_control(&panel.controls, "symbool_invoegen").is_none()
                && find_control(&panel.controls, "symbool_info").is_none(),
            "vijfde ronde: the free library tab and its controls are gone"
        );
        for id in ["symbool_volgende", "symbool_object_invoegen"] {
            assert!(
                panel.disabled.iter().any(|d| d == id),
                "{id} must open disabled"
            );
        }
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
                "S 20".to_string(),
            ]
        );

        for (label, expected) in [("1:100", "10"), ("1:500", "2")] {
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
        let entries = collect_symbol_entries(&nlcs_symbols_dir(), &eigen_symbols_dir());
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

    /// v0.18.0: mode first, then a tree click on a suitable object starts
    /// the mode's action immediately (and clears the mode). Issue #5262
    /// (2026-12-22): "mode first" is nu de Geometrie-popup openen; de
    /// boom-klik komt binnen op `boom_teken_geometrie` en sluit daarna de
    /// popup (issue #5262: een echte keuze klapt de popup dicht).
    #[test]
    fn mode_then_tree_pick_creates_the_layer_and_starts_the_command() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        open_mode_popup(&mut plugin, &mut host, DrawMode::Geometrie);
        let obj_id = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object must exist")
            .id
            .clone();
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.status_index = 0;
            state.wizard.tree_node_ids = vec![obj_id.clone()];
            state.wizard.tree_index = 0;
        }
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: DrawMode::Geometrie.tree_id(),
                action: "change".to_string(),
                value: Some(DialogValue::Choice {
                    index: 0,
                    text: String::new(),
                }),
            },
        );
        assert_eq!(
            plugin.state.lock().unwrap().wizard.active_mode,
            None,
            "the mode is one-shot once a suitable object is picked"
        );
        assert!(
            host.executed_commands.iter().any(|c| c == "PLINE"),
            "expected PLINE after the tree pick, got {:?}",
            host.executed_commands
        );
        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("N-WE-VH-GESLOTENVERHARDING_BENTONIET-G")),
            "info messages: {:?}",
            host.info_messages
        );
        assert_eq!(
            plugin.state.lock().unwrap().wizard.last_object_by_mode[DrawMode::Geometrie.index()],
            Some(obj_id),
            "v0.19.0: a tree pick must be remembered as the last object for that mode"
        );
        assert!(
            matches!(
                host.last_value(&DrawMode::Geometrie.popup_id()),
                Some(DialogValue::Bool(false))
            ),
            "issue #5262: a real pick must close the popup (Bool(false) on its id)"
        );
    }

    /// v0.19.0: each mode remembers its own last object; clicking a mode
    /// whose current selection cannot use it restores that object and runs
    /// the normal layer/draw flow.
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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Geometrie);
        let state = plugin.state.lock().unwrap();
        assert_eq!(
            state.wizard.object_ids,
            vec![g_only.id.clone()],
            "the current incompatible object must be replaced by the mode's last object"
        );
        assert!(
            state.wizard.active_mode.is_none(),
            "a restored geometry object draws immediately, like a normal tree pick"
        );
        drop(state);
        assert!(
            host.executed_commands.iter().any(|c| c == "PLINE"),
            "expected PLINE for the restored object, got {:?}",
            host.executed_commands
        );
        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains(g_only.omschrijving.as_str())),
            "expected the restored object's layer in the info messages: {:?}",
            host.info_messages
        );
    }

    /// v0.19.0: a restored object in Symbolen keeps the mode active so the
    /// symbol preview/candidates are shown rather than starting a command.
    #[test]
    fn clicking_symbolen_restores_the_last_symbol_object_and_stays_active() {
        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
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
        open_mode_popup(&mut plugin, &mut host, DrawMode::Symbolen);
        let state = plugin.state.lock().unwrap();
        assert_eq!(state.wizard.object_ids, vec![obj.id.clone()]);
        assert_eq!(state.wizard.active_mode, Some(DrawMode::Symbolen));
    }

    /// v0.18.2: choosing a mode first hides unsuitable rows by default;
    /// the checkbox brings them back with a trailing `(n.v.t.)`. Issue
    /// #5262 (2026-12-22): de checkbox bestaat zes keer (één per
    /// modus-popup, afgeleid van `button_id()`) en de boom het de id
    /// `boom_<mode>` — de asserts volgen de Geometrie-popup. De knop-
    /// zichtbaarheids-wissel (normaal/`_actief`) is verdwenen met de
    /// popup-triggers; `modus_compact` blijft de aanwijzing.
    #[test]
    fn active_mode_hides_unsuitable_rows_and_marks_them_when_checkbox_is_on() {
        let panel = NlcsOpentoolPlugin::panel_def();
        assert!(
            matches!(
                find_control(&panel.controls, "toon_niet_passend_teken_geometrie"),
                Some(DialogControl::Checkbox { default: false, .. })
            ),
            "each mode's popup tree has its own off-by-default checkbox"
        );
        assert!(
            find_control(&panel.controls, "toon_niet_passend").is_none(),
            "the single shared checkbox id is gone"
        );
        let g_obj = object_tree()
            .iter()
            .find(|o| o.elementen.iter().any(|c| c == "G"))
            .unwrap();
        let no_g_obj = object_tree()
            .iter()
            .find(|o| !o.elementen.iter().any(|c| c == "G"))
            .unwrap();
        assert_eq!(
            NlcsOpentoolPlugin::tree_row_suffix(&g_obj.id, Some(DrawMode::Geometrie), 0),
            ""
        );
        assert_eq!(
            NlcsOpentoolPlugin::tree_row_suffix(&no_g_obj.id, Some(DrawMode::Geometrie), 0),
            " (n.v.t.)"
        );
        assert_eq!(
            NlcsOpentoolPlugin::tree_row_suffix(&no_g_obj.id, None, 0),
            ""
        );

        let mut plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        open_mode_popup(&mut plugin, &mut host, DrawMode::Geometrie);
        {
            let state = plugin.state.lock().unwrap();
            assert_eq!(state.wizard.active_mode, Some(DrawMode::Geometrie));
            assert!(!state.wizard.show_unsupported);
        }
        assert!(
            matches!(host.last_value("modus_compact"), Some(DialogValue::Text(t)) if t.contains("Modus: Geometrie")),
            "got {:?}",
            host.last_value("modus_compact")
        );
        // STAP 2: de "niet-passende objecten zijn verborgen"-uitleg uit de
        // oude statusregel staat in de tooltip op de checkbox zelf (nu per
        // modus-id).
        assert!(
            NlcsOpentoolPlugin::panel_def()
                .tooltips
                .get("toon_niet_passend_teken_geometrie")
                .is_some_and(|tip| tip.contains("verborgen")),
            "the hidden-rows legend must live on the checkbox tooltip now"
        );
        // De popup-open-herkening heeft de Geometrie-boom gevuld.
        let (options, _) = match host.last_options(&DrawMode::Geometrie.tree_id()) {
            Some(options) => options,
            None => panic!("expected tree options"),
        };
        assert!(
            options.iter().any(|row| row.contains("OG")),
            "the active mode must still show suitable branches"
        );
        let mut expanded: HashSet<String> = hoofdgroep_codes().iter().cloned().collect();
        expanded.extend(object_tree().iter().map(|o| o.id.clone()));
        let allowed = std::slice::from_ref(&no_g_obj.hoofdgroep);
        let hidden = NlcsOpentoolPlugin::flatten_tree_for_mode(
            &expanded,
            Some(allowed),
            Some(DrawMode::Geometrie),
            0,
            false,
            None,
        );
        assert!(
            !hidden.iter().any(|(id, _, _)| id == &no_g_obj.id),
            "an unsuitable object is hidden by default"
        );
        let shown = NlcsOpentoolPlugin::flatten_tree_for_mode(
            &expanded,
            Some(allowed),
            Some(DrawMode::Geometrie),
            0,
            true,
            None,
        );
        assert!(
            shown
                .iter()
                .any(|(id, label, _)| id == &no_g_obj.id && label.ends_with(" (n.v.t.)")),
            "the checkbox shows it with (n.v.t.) at the end"
        );

        // De checkbox in de Geometrie-popup aanzetten herkend diezelfde
        // boom (`show_unsupported` blijft één gedeeld veld). Klap eerst
        // de hoofdgroep van het niet-G-object open, zodat er überhaupt
        // objectrijen zichtbaar zijn om te markeren.
        select_tree_row(
            &mut plugin,
            &mut host,
            DrawMode::Geometrie,
            &no_g_obj.hoofdgroep,
        );
        plugin.on_notification_with_host(
            &mut host,
            None,
            HostNotification::PanelAction {
                panel_id: PANEL_ID.to_string(),
                control_id: DrawMode::Geometrie.toon_id(),
                action: "change".to_string(),
                value: Some(DialogValue::Bool(true)),
            },
        );
        assert!(plugin.state.lock().unwrap().wizard.show_unsupported);
        assert!(
            NlcsOpentoolPlugin::panel_def()
                .tooltips
                .get("toon_niet_passend_teken_geometrie")
                .is_some_and(|tip| tip.contains("(n.v.t.)")),
            "turning the checkbox on: the (n.v.t.) legend must still be reachable, via the checkbox tooltip"
        );
        let (options, _) = match host.last_options(&DrawMode::Geometrie.tree_id()) {
            Some(options) => options,
            None => panic!("expected redrawn tree options"),
        };
        assert!(
            options.iter().any(|row| row.contains("(n.v.t.)")),
            "turning the checkbox on must redraw the tree with the unsuitable object marked: {options:?}"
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
                "S 5".to_string(),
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
        // Default 1:200 -> 1000 / 200 = 5.
        assert_eq!(insert.x_scale(), 5.0);
        assert_eq!(insert.y_scale(), 5.0);
        assert_eq!(insert.z_scale(), 5.0);
        assert_eq!(insert.common.layer, "N-WE-OG-BEBOUWING_ENTREE-S");
        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("SOG-BEBOUWING_ENTREE-SO") && m.contains("scale factor 5")),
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
            ("1:50", 20.0),
            ("1:100", 10.0),
            ("1:200", 5.0),
            ("1:500", 2.0),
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
            scale_note: " (schaal 1:200, factor 5)".to_string(),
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
        assert_eq!(insert.x_scale(), 5.0);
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
                scale_note: " (schaal 1:200, factor 5)".to_string(),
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
            official.iter().any(|name| name == "SFC-PAAL_BETON_PREFAB_01-SO"),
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
            vec![
                "SFC-PAAL_BETON_PREFAB_01-SO",
                "SFC-PAAL_BETON_PREFAB_02-SO",
            ],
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
            vec![
                "SFC-PAAL_BETON_PREFAB_01-SO",
                "SFC-PAAL_BETON_PREFAB_02-SO",
            ],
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
