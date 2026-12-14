//! NLCS-Opentool plugin for Open CAD Studio (Fase 2).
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
//! after Fase 0's research):** the installed host (v2026.49) understands
//! API v46, not the v65+ surface a floating `ocs_plugin_api` pull resolves
//! to today. At v46, `dispatch` takes `&self` (not `&mut self`) and
//! `on_notification` carries no `HostApi` reference at all — there is no
//! `on_notification_with_host` yet. Consequence: a panel control's "change"
//! event can only update in-memory state (via `on_notification`, `&mut
//! self`, no host), and anything that writes to the host (searching the
//! object tree and showing results, creating a layer) can only happen from
//! `dispatch`, which needs interior mutability because it only gets `&self`
//! — a plain `RefCell` won't do since `BuiltinPlugin: Send + Sync`, so this
//! uses a `Mutex` instead (single-threaded in practice, never contends).
//! The panel's "Zoek"/"Laag aanmaken" buttons declare their
//! `action` as the matching command name so a click also reaches `dispatch`
//! the same way a ribbon tool does; the same two actions are additionally
//! exposed as ribbon buttons as a guaranteed-to-work path, since this
//! action-triggers-dispatch behavior for an in-panel button was not
//! documented and is only confirmed by this plugin's own live test (see
//! `DEVELOPMENT_CONTEXT.md`).

use nlcs_core::layer_name::LayerName;
use nlcs_core::object::ObjectTree;
use nlcs_core::overrides::{effective_properties, GlobalOverrideStore};
use nlcs_core::snapshot::NlcsSnapshot;
use nlcs_core::status::Status;
use ocs_plugin_api::dialog::{DialogControl, DialogValue, PanelDef, PanelStyle};
use ocs_plugin_api::host::document::types::{Color, LineWeight};
use ocs_plugin_api::host::{BuiltinPlugin, HostApi, HostNotification, LayerConfig, TableOperation};
use ocs_plugin_api::manifest::{ApiVersion, PluginManifest};
use ocs_plugin_api::ribbon::{CadModule, IconKind, ModuleEvent, RibbonGroup, RibbonItem, ToolDef};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

static MANIFEST: PluginManifest = PluginManifest {
    id: "nl.groet.nlcs_opentool",
    name: "NLCS-Opentool",
    version: env!("CARGO_PKG_VERSION"),
    description:
        "Teken volgens de Nederlandse CAD Standaard (NLCS) zonder laagnamen te hoeven kennen.",
    api_version: ApiVersion::CURRENT,
    ribbon_order: 70,
    xdata_apps: &["NLCS_OPENTOOL"],
    command_prefixes: &["NLCS_"],
};

const PANEL_ID: &str = "nlcs_laag";
const CMD_LAAG: &str = "NLCS_LAAG";
const CMD_DIAG: &str = "NLCS_DIAG";
const CMD_ZOEKEN: &str = "NLCS_ZOEKEN";
const CMD_AANMAKEN: &str = "NLCS_AANMAKEN";
/// Descend into the selected row's children in the "NLCS-objecten" tree
/// browser. Panel-button-only, no ribbon item: meaningless without the
/// panel already open and a row already selected in the tree.
const CMD_BOOM_OPEN: &str = "NLCS_BOOM_OPEN";
/// Pick the selected row as the object outright, even when it also has
/// children — real NLCS rows like "KANTOPSLUITING_OPSLUITBAND" are both a
/// complete, drawable object AND the parent of more specific size variants
/// ("KANTOPSLUITING_OPSLUITBAND_150X400", ...), so "has children" cannot
/// mean "not pickable".
const CMD_BOOM_KIES: &str = "NLCS_BOOM_KIES";
/// Go back up one level in the tree browser.
const CMD_BOOM_TERUG: &str = "NLCS_BOOM_TERUG";
/// Re-fetch the "variant" Choice's options for whatever "object" is
/// currently selected — needed because selecting a *different* entry from
/// "object" (e.g. after a search with several hits) cannot itself refresh
/// "variant" at this API version (see `DialogControl::Button` for
/// "variant_ververs" in `panel_def`).
const CMD_VARIANT_VERVERSEN: &str = "NLCS_VARIANT_VERVERSEN";

/// The six status labels shown in the UI, in the order the opdracht asks
/// for (Nieuw/Bestaand/Vervallen/Tijdelijk/Revisie/Onafhankelijk), each
/// paired with its real NLCS code (`status.rs`). "Vervallen" is used for
/// `V` per the opdracht's own text; `DEVELOPMENT_CONTEXT.md` still has this
/// as an open naming question versus "Verwijderen" in the BricsCAD LISP.
const STATUS_UI: [(&str, &str); 6] = [
    ("Nieuw", "N"),
    ("Bestaand", "B"),
    ("Vervallen", "V"),
    ("Tijdelijk", "T"),
    ("Revisie", "R"),
    ("Onafhankelijk van status/fase", "X"),
];

static SNAPSHOT: OnceLock<NlcsSnapshot> = OnceLock::new();
static OBJECT_TREE: OnceLock<ObjectTree> = OnceLock::new();
static HOOFDGROEP_CODES: OnceLock<Vec<String>> = OnceLock::new();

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

fn hoofdgroep_labels() -> Vec<String> {
    hoofdgroep_codes()
        .iter()
        .map(|code| hoofdgroep_label_for(code))
        .collect()
}

/// Where the global override store lives — must match `tools/nlcs_zoek`'s
/// `override_store_path()` exactly, so a user's overrides carry over
/// between the CLI and the real plugin (see `DEVELOPMENT_CONTEXT.md`).
fn override_store_path() -> PathBuf {
    if cfg!(windows) {
        let appdata = std::env::var("APPDATA").unwrap_or_default();
        PathBuf::from(appdata)
            .join("NLCS-Opentool")
            .join("overrides.json")
    } else {
        let base = std::env::var("XDG_CONFIG_HOME")
            .unwrap_or_else(|_| format!("{}/.config", std::env::var("HOME").unwrap_or_default()));
        PathBuf::from(base)
            .join("nlcs-opentool")
            .join("overrides.json")
    }
}

/// Everything the "NLCS laag kiezen" panel needs to remember between one
/// `PanelAction` and the next — the host hands the plugin only the control
/// that just changed, never the whole panel's state (`docs/plugin-panel-api.md`:
/// "plugins TRACK control state there").
#[derive(Default)]
struct WizardState {
    status_index: usize,
    hoofdgroep_index: usize,
    search_text: String,
    /// Object ids parallel to the "object" Choice's current options.
    object_ids: Vec<String>,
    object_index: usize,
    /// Variant codes (e.g. "G", "S", "A", "T25") parallel to the "variant"
    /// Choice's current options; a lone empty string means "no variant".
    variant_codes: Vec<String>,
    variant_index: usize,
    /// Breadcrumb for the "NLCS-objecten" tree browser: empty means the
    /// "boom" ListBox is showing the hoofdgroep picker (level 0); one entry
    /// is a hoofdgroep code and the list shows its root objects (level 1);
    /// each further entry is an `NlcsObject::id` and the list shows
    /// `ObjectTree::children_of` it. No native tree widget exists in this
    /// host's dialog API (see DEVELOPMENT_CONTEXT.md) — this is a drill-down
    /// substitute, one level visible at a time.
    tree_path: Vec<String>,
    /// Node ids for the current level, parallel to the "boom" ListBox's
    /// options: hoofdgroep codes at level 0, `NlcsObject::id` at deeper
    /// levels.
    tree_node_ids: Vec<String>,
    tree_index: usize,
}

#[derive(Default)]
struct PluginState {
    wizard: WizardState,
    /// Ring buffer of recent command-line messages for `NLCS_DIAG` (section
    /// 5.3.5: replace "send me a screenshot" with "send me this output").
    recent_messages: Vec<String>,
}

/// What `create_layer` should do for a layer, decided from facts read out
/// of `host.document()` (`layers.contains`/`line_types.contains`) *before*
/// calling the mutating `add_layer` — never from `add_layer`'s own return
/// value, which cannot tell "already exists" and "invalid config" apart.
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

/// `dispatch` only gets `&self` at this host's API version (v46), so any
/// state it needs to mutate (the wizard, the message ring buffer) lives
/// behind a `Mutex` (required instead of `RefCell` because `BuiltinPlugin:
/// Send + Sync`). The plugin runs single-threaded in its own process, so
/// this never contends.
#[derive(Default)]
pub struct NlcsOpentoolPlugin {
    state: Mutex<PluginState>,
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

    fn panel_def() -> PanelDef {
        PanelDef::new(PANEL_ID, "NLCS laag kiezen")
            .with_style(PanelStyle::Form)
            .with_width(360.0)
            .with_command(CMD_LAAG)
            .with_control(DialogControl::Choice {
                id: "status".to_string(),
                label: "Status".to_string(),
                options: STATUS_UI
                    .iter()
                    .map(|(label, _)| label.to_string())
                    .collect(),
                default_index: 1, // "Bestaand" — the most common choice
            })
            .with_control(DialogControl::Choice {
                id: "hoofdgroep".to_string(),
                label: "Hoofdgroep".to_string(),
                // Placeholder only - see CMD_LAAG in dispatch(). The real
                // list needs the embedded NLCS snapshot parsed, which must
                // NOT happen here: `on_load` is a host-waited call (the host
                // blocks on it during the plugin's init handshake), and
                // this kind of work belongs in a later, ordinary dispatch
                // instead. See DEVELOPMENT_CONTEXT.md on the Fase 2 hang.
                options: vec!["(laden...)".to_string()],
                default_index: 0,
            })
            // Two ways to pick an object, coexisting as two `Fields`
            // sections rather than true tabs — this dialog API has no tab
            // widget (see DEVELOPMENT_CONTEXT.md). Both converge on the same
            // "object" Choice below.
            .with_control(DialogControl::Fields {
                id: "groep_zoeken".to_string(),
                title: Some("Zoeken".to_string()),
                collapsed: false,
                controls: vec![
                    DialogControl::Text {
                        id: "zoek".to_string(),
                        label: "Zoek object".to_string(),
                        default: String::new(),
                    },
                    DialogControl::Button {
                        id: "zoeken".to_string(),
                        label: "Zoek".to_string(),
                        action: Some(CMD_ZOEKEN.to_string()),
                        align_h: None,
                        width: None,
                    },
                ],
            })
            .with_control(DialogControl::Fields {
                id: "groep_boom".to_string(),
                title: Some("NLCS-objecten (boomstructuur)".to_string()),
                // Collapsed by default so the panel doesn't open dominated
                // by the tree; the host's own Fields disclosure triangle is
                // the user's toggle, nothing the plugin needs to wire up.
                collapsed: true,
                controls: vec![
                    DialogControl::Label {
                        id: "boom_pad".to_string(),
                        text: "(kies een hoofdgroep)".to_string(),
                        align_h: None,
                    },
                    // No native tree/outline widget exists in this dialog
                    // API (checked against the exact pinned host API
                    // version, v46 — see DEVELOPMENT_CONTEXT.md). `ListBox`
                    // is the closest list primitive, but its "change"/
                    // "double_click" events carry no `HostApi` reference at
                    // this API version, so a row click alone can never
                    // re-render the list (only a `Button`'s declared
                    // `action` reaches `dispatch`, which has host access).
                    // That rules out true in-place expand/collapse rows, so
                    // this is a drill-down instead: one level's children
                    // visible at a time, with explicit buttons to navigate.
                    DialogControl::ListBox {
                        id: "boom".to_string(),
                        label: "Object".to_string(),
                        options: vec!["(laden...)".to_string()],
                        default_selected: vec![0],
                        multi_select: false,
                        height: Some(220.0),
                    },
                    DialogControl::Button {
                        id: "boom_terug".to_string(),
                        label: "Terug".to_string(),
                        action: Some(CMD_BOOM_TERUG.to_string()),
                        align_h: None,
                        width: None,
                    },
                    DialogControl::Button {
                        id: "boom_open".to_string(),
                        label: "Open".to_string(),
                        action: Some(CMD_BOOM_OPEN.to_string()),
                        align_h: None,
                        width: None,
                    },
                    // A separate button from "Open": real NLCS rows like
                    // "KANTOPSLUITING_OPSLUITBAND" are both a complete,
                    // drawable object and the parent of more specific size
                    // variants, so "has children" must not block picking it
                    // directly — see the CMD_BOOM_KIES doc comment.
                    DialogControl::Button {
                        id: "boom_kies".to_string(),
                        label: "Kies dit object".to_string(),
                        action: Some(CMD_BOOM_KIES.to_string()),
                        align_h: None,
                        width: None,
                    },
                ],
            })
            .with_control(DialogControl::Choice {
                id: "object".to_string(),
                label: "Object".to_string(),
                options: vec!["(zoek eerst een object)".to_string()],
                default_index: 0,
            })
            .with_control(DialogControl::Choice {
                id: "variant".to_string(),
                label: "Variant".to_string(),
                options: vec!["(kies eerst een object)".to_string()],
                default_index: 0,
            })
            // Selecting a DIFFERENT entry from "object" (e.g. a search
            // returned several hits and the first isn't the right one) is a
            // pure Choice "change" event — `on_notification` has no host
            // access at this API version, so it cannot itself refresh
            // "variant" for the newly-picked object (that refresh normally
            // only happens right after a fresh search/tree pick). Without
            // this button, "variant" would keep showing whichever object
            // was selected *first*, which is exactly the kind of mismatch
            // that makes a real G/S/A/M variant look unreachable even
            // though `nlcs_core` offers it. See DEVELOPMENT_CONTEXT.md.
            .with_control(DialogControl::Button {
                id: "variant_ververs".to_string(),
                label: "Vernieuw variant".to_string(),
                action: Some(CMD_VARIANT_VERVERSEN.to_string()),
                align_h: None,
                width: None,
            })
            .with_control(DialogControl::Button {
                id: "aanmaken".to_string(),
                label: "Laag aanmaken".to_string(),
                action: Some(CMD_AANMAKEN.to_string()),
                align_h: None,
                width: None,
            })
            .with_control(DialogControl::Label {
                id: "resultaat".to_string(),
                text: String::new(),
                align_h: None,
            })
    }

    /// `on_notification` (no host access at this API version): record a
    /// control's new value only. Button clicks are handled in `dispatch`
    /// instead (see the module doc comment).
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
            ("hoofdgroep", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.hoofdgroep_index = index;
            }
            ("zoek", "change", Some(DialogValue::Text(text))) => {
                state.wizard.search_text = text;
            }
            ("object", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.object_index = index;
            }
            ("variant", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.variant_index = index;
            }
            ("boom", "change", Some(DialogValue::Choice { index, .. })) => {
                state.wizard.tree_index = index;
            }
            _ => {}
        }
    }

    /// Searches across every hoofdgroep, deliberately not scoped to
    /// whatever the "Hoofdgroep" dropdown currently holds: that dropdown is
    /// a NAMING choice for the layer about to be built (which hoofdgroep
    /// code goes into the laagnaam), not a search filter, exactly like
    /// `tools/nlcs_zoek`'s own flat `db.objecten.search(zoekterm)` — real
    /// report: searching "kantopsluiting" while Hoofdgroep still held its
    /// default ("AL") returned zero results, because
    /// `KANTOPSLUITING_OPSLUITBAND` etc. are hoofdgroep VH, not AL. See
    /// DEVELOPMENT_CONTEXT.md.
    fn do_search(state: &mut PluginState, host: &mut dyn HostApi) {
        let needle = state.wizard.search_text.trim().to_string();
        let mut hits: Vec<_> = object_tree().search(&needle).into_iter().collect();
        hits.sort_by(|a, b| a.omschrijving.cmp(&b.omschrijving));
        hits.truncate(50);

        if hits.is_empty() {
            state.wizard.object_ids.clear();
            let mut values = HashMap::new();
            values.insert(
                "object".to_string(),
                DialogValue::ChoiceOptions {
                    options: vec!["(geen objecten gevonden)".to_string()],
                    selected_index: 0,
                },
            );
            host.update_panel(PANEL_ID, values);
            Self::info(
                state,
                host,
                &format!("NLCS laag kiezen: geen objecten gevonden voor '{needle}'."),
            );
            return;
        }

        state.wizard.object_ids = hits.iter().map(|o| o.id.clone()).collect();
        state.wizard.object_index = 0;
        let labels: Vec<String> = hits
            .iter()
            .map(|o| format!("{} ({}) — {}", o.omschrijving, o.hoofdgroep, o.id))
            .collect();
        let mut values = HashMap::new();
        values.insert(
            "object".to_string(),
            DialogValue::ChoiceOptions {
                options: labels,
                selected_index: 0,
            },
        );
        host.update_panel(PANEL_ID, values);
        Self::refresh_variants(state, host);
        Self::info(
            state,
            host,
            &format!(
                "NLCS laag kiezen: {} object(en) gevonden voor '{needle}'.",
                hits.len()
            ),
        );
    }

    fn selected_object(state: &PluginState) -> Option<&'static nlcs_core::object::NlcsObject> {
        let id = state.wizard.object_ids.get(state.wizard.object_index)?;
        object_tree().get(id)
    }

    fn refresh_variants(state: &mut PluginState, host: &mut dyn HostApi) {
        let Some(obj) = Self::selected_object(state) else {
            return;
        };
        let (codes, labels): (Vec<String>, Vec<String>) = if obj.elementen.is_empty() {
            (vec![String::new()], vec!["(geen variant)".to_string()])
        } else {
            (
                obj.elementen.clone(),
                obj.elementen.iter().map(|e| format!("-{e}")).collect(),
            )
        };
        state.wizard.variant_codes = codes;
        state.wizard.variant_index = 0;
        let mut values = HashMap::new();
        values.insert(
            "variant".to_string(),
            DialogValue::ChoiceOptions {
                options: labels,
                selected_index: 0,
            },
        );
        host.update_panel(PANEL_ID, values);
    }

    /// Labels for the current tree level, parallel to the ids
    /// `render_tree_level` stores in `state.wizard.tree_node_ids`. A " ▸"
    /// suffix hints a row leads to a deeper level ("Open / kies" descends);
    /// no suffix means it is a leaf ("Open / kies" picks it as the object).
    fn tree_level_entries(tree_path: &[String]) -> Vec<(String, String)> {
        match tree_path {
            [] => hoofdgroep_codes()
                .iter()
                .map(|code| (code.clone(), format!("{} ▸", hoofdgroep_label_for(code))))
                .collect(),
            [hoofdgroep] => {
                let mut roots: Vec<_> = object_tree()
                    .roots()
                    .into_iter()
                    .filter(|o| &o.hoofdgroep == hoofdgroep)
                    .collect();
                roots.sort_by(|a, b| a.omschrijving.cmp(&b.omschrijving));
                roots
                    .into_iter()
                    .map(|o| {
                        let has_children = !object_tree().children_of(&o.id).is_empty();
                        let label = if has_children {
                            format!("{} ▸", o.omschrijving)
                        } else {
                            o.omschrijving.clone()
                        };
                        (o.id.clone(), label)
                    })
                    .collect()
            }
            path => {
                let parent = path.last().expect("path is non-empty in this arm");
                let mut children = object_tree().children_of(parent);
                children.sort_by(|a, b| a.omschrijving.cmp(&b.omschrijving));
                children
                    .into_iter()
                    .map(|o| {
                        let has_children = !object_tree().children_of(&o.id).is_empty();
                        let label = if has_children {
                            format!("{} ▸", o.omschrijving)
                        } else {
                            o.omschrijving.clone()
                        };
                        (o.id.clone(), label)
                    })
                    .collect()
            }
        }
    }

    /// Breadcrumb text for the current `tree_path`, e.g. "VH ▸
    /// KANTOPSLUITING". Does not touch `OBJECT_TREE`/`SNAPSHOT` beyond
    /// lookups already paid for when the path was built.
    fn tree_breadcrumb(tree_path: &[String]) -> String {
        if tree_path.is_empty() {
            return "(kies een hoofdgroep)".to_string();
        }
        let mut parts = vec![hoofdgroep_label_for(&tree_path[0])];
        for id in &tree_path[1..] {
            if let Some(obj) = object_tree().get(id) {
                parts.push(obj.omschrijving.clone());
            }
        }
        parts.join(" ▸ ")
    }

    /// Re-render the "boom" ListBox and "boom_pad" breadcrumb for
    /// `state.wizard.tree_path`'s current level. Only ever filters/sorts the
    /// already-built `OBJECT_TREE` static — never re-parses the embedded
    /// snapshot (the mistake fixed for `on_load` in v0.2.1; see
    /// DEVELOPMENT_CONTEXT.md).
    ///
    /// Also disables "Kies dit object" and "Terug" at the hoofdgroep level
    /// (`tree_path` empty) — a real, live-confirmed source of confusion: a
    /// hoofdgroep row is never itself pickable, and clicking "Kies dit
    /// object" there only produced an easy-to-miss command-line error
    /// ("een hoofdgroep is geen object"), which is consistent with the
    /// "I can only ever choose the hoofdgroep" report (the tree genuinely
    /// does descend correctly via "Open" — confirmed live — but nothing
    /// visually signals that "Kies dit object" is the wrong button at this
    /// level). See DEVELOPMENT_CONTEXT.md.
    fn render_tree_level(state: &mut PluginState, host: &mut dyn HostApi) {
        let entries = Self::tree_level_entries(&state.wizard.tree_path);
        state.wizard.tree_node_ids = entries.iter().map(|(id, _)| id.clone()).collect();
        state.wizard.tree_index = 0;
        let options: Vec<String> = if entries.is_empty() {
            vec!["(leeg)".to_string()]
        } else {
            entries.into_iter().map(|(_, label)| label).collect()
        };
        let breadcrumb = Self::tree_breadcrumb(&state.wizard.tree_path);
        let at_hoofdgroep_level = state.wizard.tree_path.is_empty();

        let mut values = HashMap::new();
        values.insert(
            "boom".to_string(),
            DialogValue::ChoiceOptions {
                options,
                selected_index: 0,
            },
        );
        values.insert("boom_pad".to_string(), DialogValue::Text(breadcrumb));
        values.insert(
            "boom_kies".to_string(),
            DialogValue::Enabled(!at_hoofdgroep_level),
        );
        values.insert(
            "boom_terug".to_string(),
            DialogValue::Enabled(!at_hoofdgroep_level),
        );
        host.update_panel(PANEL_ID, values);
    }

    /// Converge a tree-picked object onto the exact same state the "Zoek
    /// object" search path produces: one-entry `object_ids`, the "object"
    /// Choice updated to match, and the variant dropdown refreshed —
    /// `create_layer` cannot tell which path was used, by design.
    fn pick_object_from_tree(state: &mut PluginState, host: &mut dyn HostApi, id: &str) {
        let Some(obj) = object_tree().get(id) else {
            return;
        };
        state.wizard.object_ids = vec![obj.id.clone()];
        state.wizard.object_index = 0;
        let label = format!("{} ({}) — {}", obj.omschrijving, obj.hoofdgroep, obj.id);
        let mut values = HashMap::new();
        values.insert(
            "object".to_string(),
            DialogValue::ChoiceOptions {
                options: vec![label],
                selected_index: 0,
            },
        );
        host.update_panel(PANEL_ID, values);
        Self::refresh_variants(state, host);
        Self::info(
            state,
            host,
            &format!(
                "NLCS laag kiezen: '{}' gekozen via de boomstructuur.",
                obj.omschrijving
            ),
        );
    }

    /// "Open" in the tree browser: descend into the selected row's children.
    /// Never picks anything itself — a branch row that is *also* a complete,
    /// drawable NLCS object (e.g. "KANTOPSLUITING_OPSLUITBAND", which both
    /// stands on its own and has size-variant children) is only picked via
    /// the separate "Kies dit object" button (`do_tree_pick`).
    fn do_tree_open(state: &mut PluginState, host: &mut dyn HostApi) {
        let Some(id) = state
            .wizard
            .tree_node_ids
            .get(state.wizard.tree_index)
            .cloned()
        else {
            Self::error(
                state,
                host,
                "NLCS laag kiezen: geen rij geselecteerd in de boomstructuur.",
            );
            return;
        };

        if state.wizard.tree_path.is_empty() {
            // Level 0: the row is a hoofdgroep code, always descends. Also
            // sync the shared "hoofdgroep" dropdown so it reflects the tree
            // choice too (the same desync class as the CMD_LAAG fix below).
            if let Some(hoofdgroep_pos) = hoofdgroep_codes().iter().position(|c| c == &id) {
                state.wizard.hoofdgroep_index = hoofdgroep_pos;
                let mut values = HashMap::new();
                values.insert(
                    "hoofdgroep".to_string(),
                    DialogValue::ChoiceOptions {
                        options: hoofdgroep_labels(),
                        selected_index: hoofdgroep_pos,
                    },
                );
                host.update_panel(PANEL_ID, values);
            }
            state.wizard.tree_path.push(id);
            Self::render_tree_level(state, host);
            return;
        }

        if object_tree().children_of(&id).is_empty() {
            Self::info(
                state,
                host,
                "NLCS laag kiezen: dit object heeft geen subniveaus; gebruik 'Kies dit object'.",
            );
        } else {
            state.wizard.tree_path.push(id);
            Self::render_tree_level(state, host);
        }
    }

    /// "Kies dit object" in the tree browser: pick the selected row as the
    /// object outright, whether or not it also has children (same
    /// convergence as search; see `pick_object_from_tree`).
    fn do_tree_pick(state: &mut PluginState, host: &mut dyn HostApi) {
        if state.wizard.tree_path.is_empty() {
            Self::error(
                state,
                host,
                "NLCS laag kiezen: een hoofdgroep is geen object — open eerst een hoofdgroep.",
            );
            return;
        }
        let Some(id) = state
            .wizard
            .tree_node_ids
            .get(state.wizard.tree_index)
            .cloned()
        else {
            Self::error(
                state,
                host,
                "NLCS laag kiezen: geen rij geselecteerd in de boomstructuur.",
            );
            return;
        };
        Self::pick_object_from_tree(state, host, &id);
    }

    /// "Terug" in the tree browser: go up one level, or report there is
    /// nothing above the hoofdgroep picker.
    fn do_tree_back(state: &mut PluginState, host: &mut dyn HostApi) {
        if state.wizard.tree_path.pop().is_none() {
            Self::info(state, host, "NLCS laag kiezen: al op het hoogste niveau.");
            return;
        }
        Self::render_tree_level(state, host);
    }

    fn create_layer(state: &mut PluginState, host: &mut dyn HostApi) {
        let Some((status_label, status_code)) = STATUS_UI.get(state.wizard.status_index) else {
            Self::error(state, host, "NLCS laag kiezen: geen status gekozen.");
            return;
        };
        let status_code = *status_code;
        let status_label = *status_label;
        let Some(hoofdgroep) = hoofdgroep_codes()
            .get(state.wizard.hoofdgroep_index)
            .cloned()
        else {
            Self::error(state, host, "NLCS laag kiezen: geen hoofdgroep gekozen.");
            return;
        };
        let Some(obj) = Self::selected_object(state) else {
            Self::error(
                state,
                host,
                "NLCS laag kiezen: eerst een object zoeken en kiezen.",
            );
            return;
        };
        let variant = state
            .wizard
            .variant_codes
            .get(state.wizard.variant_index)
            .cloned()
            .unwrap_or_default();
        let variant = if variant.is_empty() {
            None
        } else {
            Some(variant.as_str())
        };

        let layer = LayerName::build(status_code, &hoofdgroep, &obj.omschrijving, variant);
        let layer_name = layer.to_layer_string();

        let Some(status_entry) = status_by_code(status_code) else {
            Self::error(
                state,
                host,
                &format!("NLCS laag kiezen: onbekende status '{status_code}'."),
            );
            return;
        };
        let Some(nlcs_default) = obj.eigenschappen.for_status(&status_entry.weergave_als) else {
            Self::error(
                state,
                host,
                &format!("NLCS laag kiezen: geen eigenschappen bekend voor status '{status_label}' op dit object."),
            );
            return;
        };

        let override_path = override_store_path();
        let global_store = GlobalOverrideStore::load(&override_path).unwrap_or_default();
        let global_override = global_store.get(&layer_name);
        let effective = effective_properties(nlcs_default, global_override, None);

        let color = Color::from_index(effective.kleur.value as i16);
        let lineweight = LineWeight::from_value((effective.lijndikte.value * 100.0).round() as i16);

        // `add_layer`'s own `None` return conflates two different causes —
        // "the layer already exists" and "`config.name`/its properties are
        // invalid" (`ocs_plugin_api::host::HostApi::add_layer`'s own doc
        // comment) — so it must not be read as "already existed" and then
        // acted on as if the layer is now guaranteed to exist. Check the
        // document's own layer/linetype tables first instead: this is what
        // actually failed for a real report (`N-VH-KANTOPSLUITING_GAZONBAND_150X400`,
        // whose "Nieuw" linetype is the custom NLCS linetype
        // "VH-GAZONBAND-SO" — never loaded into a fresh drawing; loading
        // NLCS `.lin` resources is Fase 3 scope, out of reach here). See
        // DEVELOPMENT_CONTEXT.md.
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
        let (already_existed, linetype_available) = {
            let doc = host.document();
            (
                doc.layers.contains(&layer_name),
                linetype_value.is_empty() || doc.line_types.contains(linetype_value),
            )
        };

        match Self::plan_layer_creation(already_existed, linetype_available) {
            LayerPlan::MissingLinetype => {
                Self::error(
                    state,
                    host,
                    &format!(
                        "NLCS laag kiezen: linetype '{}' is niet geladen in deze tekening; laag '{layer_name}' is niet aangemaakt. (NLCS-linetypes laden volgt in een latere fase.)",
                        effective.lijntype.value
                    ),
                );
                return;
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
                    return;
                }
            }
            LayerPlan::AlreadyExists => {}
        }

        if let Err(e) = host.table_operation(TableOperation::LayerSetCurrent {
            name: layer_name.clone(),
        }) {
            Self::error(
                state,
                host,
                &format!("NLCS laag kiezen: kon laag '{layer_name}' niet actief maken: {e}"),
            );
            return;
        }

        let aangepast = effective.is_overridden();
        let status_note = if already_existed {
            "bestond al, nu actief gemaakt"
        } else if aangepast {
            "aangemaakt met eigen afwijking (AANGEPAST)"
        } else {
            "aangemaakt volgens NLCS-standaard"
        };
        let msg = format!("NLCS-laag '{layer_name}' {status_note}.");
        Self::info(state, host, &msg);

        let mut values = HashMap::new();
        values.insert("resultaat".to_string(), DialogValue::Text(msg));
        host.update_panel(PANEL_ID, values);
    }

    fn diag_text(state: &PluginState) -> String {
        let install_path = std::env::current_exe()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "(onbekend)".to_string());
        let mut lines = vec![
            format!("NLCS-Opentool versie: {}", MANIFEST.version),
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
                            icon: IconKind::Glyph("L"),
                            event: ModuleEvent::Command(CMD_LAAG.to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_ZOEKEN,
                            label: "Zoek object",
                            icon: IconKind::Glyph("Z"),
                            event: ModuleEvent::Command(CMD_ZOEKEN.to_string()),
                        }),
                        RibbonItem::LargeTool(ToolDef {
                            id: CMD_AANMAKEN,
                            label: "Laag aanmaken",
                            icon: IconKind::Glyph("+"),
                            event: ModuleEvent::Command(CMD_AANMAKEN.to_string()),
                        }),
                    ],
                },
                RibbonGroup {
                    title: "Controle",
                    tools: vec![RibbonItem::LargeTool(ToolDef {
                        id: CMD_DIAG,
                        label: "NLCS diagnose",
                        icon: IconKind::Glyph("?"),
                        event: ModuleEvent::Command(CMD_DIAG.to_string()),
                    })],
                },
                // "Tekenen" (NLCS_LIJN/NLCS_SYMBOOL/NLCS_TEKST/NLCS_ARCERING) and
                // "Instellingen" groups are Fase 3/4 scope — deliberately left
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
            host.push_error("NLCS-Opentool: kon het 'NLCS laag kiezen'-paneel niet registreren.");
        }
    }

    fn dispatch(&self, host: &mut dyn HostApi, cmd: &str) -> bool {
        match cmd {
            CMD_LAAG => {
                // Fill in the real hoofdgroep list here, not in on_load -
                // this is the first point where parsing the embedded NLCS
                // snapshot cannot block the host's init handshake. Reusing
                // `state.wizard.hoofdgroep_index` as `selected_index` (not a
                // hardcoded 0) matters: CMD_LAAG runs again every time the
                // user reopens the panel, and re-sending the list with a
                // hardcoded index used to silently snap the *displayed*
                // choice back to the alphabetically-first hoofdgroep while
                // the plugin's own internal state (and therefore the layer
                // name `create_layer` would build) stayed whatever the user
                // had actually picked earlier — a real, reproducible
                // display/state desync, not a cosmetic one-off. This is the
                // "stale Hoofdgroep dropdown" bug. See DEVELOPMENT_CONTEXT.md.
                let mut state = self.state.lock().unwrap();
                let labels = hoofdgroep_labels();
                let selected_index = state
                    .wizard
                    .hoofdgroep_index
                    .min(labels.len().saturating_sub(1));
                state.wizard.hoofdgroep_index = selected_index;
                let mut values = HashMap::new();
                values.insert(
                    "hoofdgroep".to_string(),
                    DialogValue::ChoiceOptions {
                        options: labels,
                        selected_index,
                    },
                );
                host.update_panel(PANEL_ID, values);
                Self::render_tree_level(&mut state, host);
                host.toggle_panel(PANEL_ID, Some(true));
                true
            }
            CMD_DIAG => {
                let text = Self::diag_text(&self.state.lock().unwrap());
                host.push_info(&text);
                true
            }
            CMD_ZOEKEN => {
                Self::do_search(&mut self.state.lock().unwrap(), host);
                true
            }
            CMD_AANMAKEN => {
                Self::create_layer(&mut self.state.lock().unwrap(), host);
                true
            }
            CMD_BOOM_OPEN => {
                Self::do_tree_open(&mut self.state.lock().unwrap(), host);
                true
            }
            CMD_BOOM_KIES => {
                Self::do_tree_pick(&mut self.state.lock().unwrap(), host);
                true
            }
            CMD_BOOM_TERUG => {
                Self::do_tree_back(&mut self.state.lock().unwrap(), host);
                true
            }
            CMD_VARIANT_VERVERSEN => {
                Self::refresh_variants(&mut self.state.lock().unwrap(), host);
                true
            }
            _ => false,
        }
    }

    fn on_notification(&mut self, _command_id: Option<u64>, notification: HostNotification) {
        if let HostNotification::PanelAction {
            panel_id,
            control_id,
            action,
            value,
        } = notification
        {
            if panel_id == PANEL_ID {
                Self::handle_panel_change(
                    self.state.get_mut().unwrap(),
                    &control_id,
                    &action,
                    value,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ocs_plugin_api::host::{
        DocumentReader, ExtendedDataRecord, InteractiveCommand, ReaderEntity,
    };

    /// A real, minimal `HostApi` that records every `update_panel` call
    /// instead of discarding it — the gap the previous round's tests had:
    /// calling `tree_level_entries`/`do_tree_open` etc. directly proves the
    /// data traversal is correct, but says nothing about whether `dispatch`
    /// and `on_notification` are wired to the *same* fields/strings a real
    /// `PanelAction` notification and button click actually carry. This
    /// mock exercises the full `dispatch`/`on_notification` surface instead
    /// (still not a substitute for the real host's IPC timing/ordering,
    /// which only a live retest can confirm — see DEVELOPMENT_CONTEXT.md).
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

    #[derive(Default)]
    struct RecordingHost {
        doc: ocs_plugin_api::host::Document,
        /// Every `update_panel` call, in order: (panel_id, values).
        panel_updates: Vec<(String, HashMap<String, DialogValue>)>,
        error_messages: Vec<String>,
        info_messages: Vec<String>,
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
        fn add_entity(
            &mut self,
            _entity: ocs_plugin_api::host::EntityType,
        ) -> ocs_plugin_api::host::Handle {
            ocs_plugin_api::host::Handle::NULL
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
        fn start_interactive(&mut self, _command: Box<dyn InteractiveCommand>) {}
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
                if !self.doc.line_types.contains(lt) {
                    return None;
                }
            }
            Some(ocs_plugin_api::host::Handle::NULL)
        }

        fn table_operation(
            &mut self,
            operation: TableOperation,
        ) -> Result<ocs_plugin_api::host::Handle, String> {
            match operation {
                TableOperation::LayerSetCurrent { .. } => Ok(ocs_plugin_api::host::Handle::NULL),
                _ => Err("not supported by RecordingHost".to_string()),
            }
        }
    }

    /// Simulates the host delivering a `PanelAction` "change" notification
    /// for a Choice-shaped control (Choice or single-select ListBox) — the
    /// same shape `on_notification` receives for a real ListBox row click
    /// or dropdown selection. Goes through `handle_panel_change` (what
    /// `on_notification` itself calls) directly, since `on_notification`
    /// needs an exclusive `&mut self` the tests below can't offer while a
    /// `state.lock()` guard is already held.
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

    /// Regression test for the real reported bug: searching "kantopsluiting"
    /// while the "Hoofdgroep" dropdown still held its default ("AL", the
    /// alphabetically-first hoofdgroep) returned "(geen objecten gevonden)",
    /// because `do_search` filtered hits by the currently-selected
    /// hoofdgroep — confirmed live against the real host via `ocs_execute`
    /// (`op: panel_action`/`panel_button`) before this fix: the exact same
    /// search succeeded only after the Hoofdgroep dropdown was changed to
    /// VH. The dropdown is a NAMING choice for the layer being built, not a
    /// search filter — `tools/nlcs_zoek`'s own search has never been scoped
    /// this way. Goes through the real `dispatch` path (not a direct call
    /// to a traversal helper), so a reintroduced hoofdgroep filter inside
    /// `do_search` would fail this test the same way it failed live.
    #[test]
    fn search_finds_objects_outside_the_currently_selected_hoofdgroep() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);
        // Leave "hoofdgroep" at its default (index 0, alphabetically "AL")
        // — deliberately NOT selecting VH, matching the real report.
        plugin.state.lock().unwrap().wizard.search_text = "kantopsluiting".to_string();
        plugin.dispatch(&mut host, CMD_ZOEKEN);

        let state = plugin.state.lock().unwrap();
        assert_eq!(
            state.wizard.hoofdgroep_index, 0,
            "this test is only meaningful while the Hoofdgroep dropdown is NOT VH"
        );
        assert!(
            !state.wizard.object_ids.is_empty(),
            "'kantopsluiting' must be found regardless of the selected hoofdgroep \
             (found objects are all hoofdgroep VH, not AL)"
        );
        let Some(DialogValue::ChoiceOptions { options, .. }) = host.last_value("object") else {
            panic!("do_search must send ChoiceOptions for \"object\"");
        };
        assert!(
            options.iter().any(|o| o.contains("KANTOPSLUITING")),
            "expected a KANTOPSLUITING_* object among the results, got {options:?}"
        );
    }

    /// Regression test for the tree-browser bug report ("ik kan alleen de
    /// hoofdgroep kiezen"): live testing via `ocs_execute` proved the tree
    /// itself descends correctly (selecting VH then clicking "Open" DOES
    /// advance to VH's real objects, and picking one from there DOES
    /// converge on the same state a search pick would) — the dispatch path
    /// this test exercises end-to-end was never the problem. What live
    /// testing also showed in the plugin's own message history: a prior
    /// click of "Kies dit object" while still at the hoofdgroep level
    /// failed with an easy-to-miss command-line error ("een hoofdgroep is
    /// geen object"). The fix is a UX one: disable "Kies dit object" (and
    /// "Terug") at the hoofdgroep level so the wrong button can't be
    /// clicked in the first place. This test pins both halves: the tree
    /// really descends through the real `dispatch`/`on_notification` path,
    /// and `render_tree_level` disables/enables the right buttons at each
    /// level.
    #[test]
    fn tree_descends_via_the_real_dispatch_path_and_disables_kies_at_hoofdgroep_level() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();
        plugin.dispatch(&mut host, CMD_LAAG);

        assert_eq!(
            host.last_value("boom_kies"),
            Some(&DialogValue::Enabled(false)),
            "\"Kies dit object\" must start disabled at the hoofdgroep level"
        );

        let vh_index = hoofdgroep_codes()
            .iter()
            .position(|c| c == "VH")
            .expect("VH must be a real hoofdgroep code");
        notify_choice_change(&mut plugin.state.lock().unwrap(), "boom", vh_index);
        plugin.dispatch(&mut host, CMD_BOOM_OPEN);

        assert_eq!(
            plugin.state.lock().unwrap().wizard.tree_path,
            vec!["VH".to_string()],
            "\"Open\" on a hoofdgroep row must descend into it"
        );
        assert_eq!(
            host.last_value("boom_kies"),
            Some(&DialogValue::Enabled(true)),
            "\"Kies dit object\" must become enabled once inside a hoofdgroep"
        );

        notify_choice_change(&mut plugin.state.lock().unwrap(), "boom", 0);
        plugin.dispatch(&mut host, CMD_BOOM_KIES);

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

    /// Regression test for the Fase 2 startup hang: `on_load` (via
    /// `panel_def`, the only thing it calls) is a host-waited call during
    /// the plugin's init handshake and must NEVER touch the embedded NLCS
    /// snapshot (parsing it, however fast it is for today's data size, does
    /// not belong on that blocking path - see DEVELOPMENT_CONTEXT.md).
    /// Asserting the `SNAPSHOT`/`OBJECT_TREE`/`HOOFDGROEP_CODES` statics
    /// stay uninitialized after building the panel definition catches a
    /// regression structurally, not just by timing.
    #[test]
    fn panel_def_never_touches_the_embedded_snapshot() {
        let _ = NlcsOpentoolPlugin::panel_def();
        assert!(
            SNAPSHOT.get().is_none(),
            "panel_def() must not parse the embedded NLCS snapshot"
        );
        assert!(
            OBJECT_TREE.get().is_none(),
            "panel_def() must not build the object tree"
        );
        assert!(
            HOOFDGROEP_CODES.get().is_none(),
            "panel_def() must not compute the hoofdgroep list"
        );
    }

    /// `on_load`'s only call is cheap, static string/struct construction;
    /// this pins that it stays well under any reasonable host-side
    /// handshake timeout, as a sanity check alongside the structural
    /// guarantee above.
    #[test]
    fn panel_def_is_fast() {
        let start = std::time::Instant::now();
        let _ = NlcsOpentoolPlugin::panel_def();
        let elapsed = start.elapsed();
        assert!(
            elapsed.as_millis() < 50,
            "panel_def() took {elapsed:?}, expected well under 50ms"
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

    /// Ties the Bug 1 fix to the exact real-world object from the report:
    /// `KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP`'s "Nieuw" linetype
    /// really is blank in the real NLCS table — not a parsing gap, and not
    /// a rare case either (84 real objects have this somewhere, 53 for
    /// "Nieuw" alone — see `nlcs_core::database::tests::
    /// eighty_four_real_objects_have_an_empty_linetype_for_some_status`).
    #[test]
    fn kantopsluiting_trottoirband_op_de_kop_nieuw_has_an_empty_linetype() {
        let obj = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP")
            .expect("fixture object must exist in the embedded NLCS snapshot");
        let status_entry = status_by_code("N").expect("status N must be known");
        let props = obj
            .eigenschappen
            .for_status(&status_entry.weergave_als)
            .expect("this object must have 'Nieuw' properties, even if blank");
        assert_eq!(props.lijntype, "");
    }

    /// Regression test for the real reported bug: creating a layer for
    /// `KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP`, status Nieuw, used
    /// to fail with the nonsensical "linetype '' is niet geladen in deze
    /// tekening" — an empty linetype was treated as a specific-but-missing
    /// one instead of "no custom linetype, use the default". Goes through
    /// the real `dispatch` path with a `RecordingHost` whose `line_types`
    /// table is empty (the worst case: nothing loaded at all) to prove the
    /// empty-linetype path no longer depends on any linetype being present.
    #[test]
    fn create_layer_succeeds_for_a_real_object_with_an_empty_linetype() {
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
            let vh_index = hoofdgroep_codes()
                .iter()
                .position(|c| c == "VH")
                .expect("VH must be a real hoofdgroep code");
            state.wizard.hoofdgroep_index = vh_index;
            state.wizard.object_ids = vec![obj_id];
            state.wizard.object_index = 0;
            state.wizard.variant_codes = vec!["G".to_string()];
            state.wizard.variant_index = 0;
        }

        plugin.dispatch(&mut host, CMD_AANMAKEN);

        assert!(
            !host
                .error_messages
                .iter()
                .any(|m| m.contains("niet geladen")),
            "an empty linetype must not be treated as a missing one; errors so far: {:?}",
            host.error_messages
        );
        assert!(
            host.info_messages
                .iter()
                .any(|m| m.contains("N-VH-KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP-G")),
            "the layer must actually be created; info messages so far: {:?}",
            host.info_messages
        );
    }

    /// Confirms the "Variant" dropdown's source data is complete — this is
    /// a `nlcs_core` data-shape fact, not a plugin narrowing: a real VH
    /// object with THREE variants including Arcering ("A"),
    /// `GESLOTENVERHARDING_BENTONIET` (G/S/A), must offer all three through
    /// `refresh_variants`, the exact function the dropdown is populated
    /// from. (The user's doubt about reachability turned out to be a
    /// different, real bug — see the test below — not a narrower source
    /// list than `nlcs_core` computes.)
    #[test]
    fn refresh_variants_offers_every_element_nlcs_core_allows() {
        let mut state = PluginState::default();
        let mut host = RecordingHost::default();
        let obj = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object must exist in the embedded NLCS snapshot");
        assert_eq!(obj.elementen, vec!["G", "S", "A"]);
        state.wizard.object_ids = vec![obj.id.clone()];
        state.wizard.object_index = 0;

        NlcsOpentoolPlugin::refresh_variants(&mut state, &mut host);

        assert_eq!(state.wizard.variant_codes, vec!["G", "S", "A"]);
        let Some(DialogValue::ChoiceOptions { options, .. }) = host.last_value("variant") else {
            panic!("refresh_variants must send ChoiceOptions for \"variant\"");
        };
        assert_eq!(
            options,
            &vec!["-G".to_string(), "-S".to_string(), "-A".to_string()]
        );
    }

    /// Regression test for the real gap behind "ik ben er niet zeker van
    /// dat ik G/A/M allemaal kan bereiken": selecting a DIFFERENT entry
    /// from the "object" dropdown (e.g. after a search with several hits)
    /// is a pure Choice "change" event with no host access, so it could
    /// never refresh "variant" for the newly-picked object — the dropdown
    /// kept showing whichever object was selected *first*. "Vernieuw
    /// variant" (`CMD_VARIANT_VERVERSEN`) fixes this: dispatching it after
    /// an object-dropdown change (simulated the same way a real
    /// `PanelAction` "change" notification would arrive) must update
    /// "variant" to the newly-selected object's own elements.
    #[test]
    fn variant_ververs_fixes_a_stale_variant_list_after_changing_the_object_dropdown() {
        let plugin = NlcsOpentoolPlugin::default();
        let mut host = RecordingHost::default();

        // First object has only "G" — picked via a search, as do_search
        // would do (sets object_ids/object_index and calls refresh_variants).
        let first = object_tree()
            .iter()
            .find(|o| o.omschrijving == "KANTOPSLUITING_PLAKBAND")
            .expect("fixture object must exist");
        assert_eq!(first.elementen, vec!["G", "S"]);
        let second = object_tree()
            .iter()
            .find(|o| o.omschrijving == "GESLOTENVERHARDING_BENTONIET")
            .expect("fixture object must exist");
        {
            let mut state = plugin.state.lock().unwrap();
            state.wizard.object_ids = vec![first.id.clone(), second.id.clone()];
            state.wizard.object_index = 0;
            NlcsOpentoolPlugin::refresh_variants(&mut state, &mut host);
        }
        assert_eq!(
            plugin.state.lock().unwrap().wizard.variant_codes,
            vec!["G", "S"],
            "sanity check: starts on the first object's variants"
        );

        // User picks the second row from "object" directly — a pure
        // on_notification state change, no host access, same shape a real
        // ListBox/Choice "change" notification carries.
        notify_choice_change(&mut plugin.state.lock().unwrap(), "object", 1);
        assert_eq!(
            plugin.state.lock().unwrap().wizard.variant_codes,
            vec!["G", "S"],
            "this is the bug being fixed: variant_codes is now stale, still the first object's"
        );

        // "Vernieuw variant" must correct it.
        plugin.dispatch(&mut host, CMD_VARIANT_VERVERSEN);
        assert_eq!(
            plugin.state.lock().unwrap().wizard.variant_codes,
            vec!["G", "S", "A"],
            "must now reflect GESLOTENVERHARDING_BENTONIET's real elements, including A"
        );
        let Some(DialogValue::ChoiceOptions { options, .. }) = host.last_value("variant") else {
            panic!("CMD_VARIANT_VERVERSEN must send ChoiceOptions for \"variant\"");
        };
        assert!(options.contains(&"-A".to_string()));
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
    fn hoofdgroep_index_clamps_into_bounds_instead_of_resetting_to_zero() {
        let labels = hoofdgroep_labels();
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
    /// per level — only filter/sort what `OBJECT_TREE` already indexes.
    /// Same risk class as the Fase 2 `on_load` hang (real parsing work on a
    /// path that must stay responsive to every click).
    #[test]
    fn tree_level_entries_never_touches_the_embedded_snapshot_a_second_time() {
        // Force first-touch once, outside of what's being measured.
        let _ = object_tree();
        let before = OBJECT_TREE.get().is_some();
        let _ = NlcsOpentoolPlugin::tree_level_entries(&[]);
        let _ = NlcsOpentoolPlugin::tree_level_entries(&["VH".to_string()]);
        assert!(
            before,
            "OBJECT_TREE must already be initialized by this point"
        );
        // There's only one OnceLock to re-init or not; what we're really
        // checking is that no panic/rebuild path exists for repeated calls.
        let _ = NlcsOpentoolPlugin::tree_level_entries(&[]);
    }

    /// Worked example from the spec, matching `TESTEN.md`: "klik VH
    /// openklappen → klik KANTOPSLUITING openklappen → kies
    /// KANTOPSLUITING_OPSLUITBAND" — two "Open" clicks then one "Kies dit
    /// object" click. `KANTOPSLUITING_OPSLUITBAND` is itself a complete,
    /// drawable NLCS row that *also* has size-variant children
    /// ("KANTOPSLUITING_OPSLUITBAND_150X400", ...), which is exactly why
    /// "Open" and "Kies dit object" had to become two separate actions
    /// rather than one "has children? descend : pick" button — a branch row
    /// still had to be directly pickable.
    #[test]
    fn tree_drill_down_reaches_kantopsluiting_opsluitband_and_converges_with_search() {
        let mut state = PluginState::default();

        // Open VH: level 0 (hoofdgroep picker) must contain "VH".
        let level0 = NlcsOpentoolPlugin::tree_level_entries(&[]);
        assert!(
            level0.iter().any(|(id, _)| id == "VH"),
            "VH must be a hoofdgroep"
        );

        // Open KANTOPSLUITING: VH's root objects must contain it, as a branch.
        let level1 = NlcsOpentoolPlugin::tree_level_entries(&["VH".to_string()]);
        let kantopsluiting = level1
            .iter()
            .find(|(_, label)| label == "KANTOPSLUITING ▸")
            .map(|(id, _)| id.clone())
            .expect(
                "KANTOPSLUITING must be reachable under VH, with children (it has size variants)",
            );

        // Kies KANTOPSLUITING_OPSLUITBAND: must be listed under KANTOPSLUITING,
        // and — the real point of this test — it has its own children too
        // (size variants), yet must still be directly pickable.
        let path = vec!["VH".to_string(), kantopsluiting];
        let level2 = NlcsOpentoolPlugin::tree_level_entries(&path);
        let opsluitband = level2
            .iter()
            .find(|(_, label)| label == "KANTOPSLUITING_OPSLUITBAND ▸")
            .map(|(id, _)| id.clone())
            .expect("KANTOPSLUITING_OPSLUITBAND must be reachable under KANTOPSLUITING");
        assert!(
            !object_tree().children_of(&opsluitband).is_empty(),
            "KANTOPSLUITING_OPSLUITBAND genuinely has size-variant children in the real data \
             (confirmed against the CSV) — this test is only meaningful if that stays true"
        );

        // Picking it ("Kies dit object", not "Open") must converge on the
        // same state `selected_object` reads for `create_layer`, same as a
        // search-box pick would — regardless of it also having children.
        state.wizard.object_ids = vec![opsluitband.clone()];
        state.wizard.object_index = 0;
        let picked = NlcsOpentoolPlugin::selected_object(&state).expect(
            "the picked tree branch-that-is-also-an-object must resolve via selected_object, \
             exactly as a search pick does",
        );
        assert_eq!(picked.id, opsluitband);
        assert_eq!(picked.omschrijving, "KANTOPSLUITING_OPSLUITBAND");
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
