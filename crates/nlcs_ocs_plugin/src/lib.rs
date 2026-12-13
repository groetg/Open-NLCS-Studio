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
}

#[derive(Default)]
struct PluginState {
    wizard: WizardState,
    /// Ring buffer of recent command-line messages for `NLCS_DIAG` (section
    /// 5.3.5: replace "send me a screenshot" with "send me this output").
    recent_messages: Vec<String>,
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
            .with_control(DialogControl::Text {
                id: "zoek".to_string(),
                label: "Zoek object".to_string(),
                default: String::new(),
            })
            .with_control(DialogControl::Button {
                id: "zoeken".to_string(),
                label: "Zoek".to_string(),
                action: Some(CMD_ZOEKEN.to_string()),
                align_h: None,
                width: None,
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
            _ => {}
        }
    }

    fn do_search(state: &mut PluginState, host: &mut dyn HostApi) {
        let hoofdgroep = hoofdgroep_codes()
            .get(state.wizard.hoofdgroep_index)
            .cloned()
            .unwrap_or_default();
        let needle = state.wizard.search_text.trim().to_string();
        let mut hits: Vec<_> = object_tree()
            .search(&needle)
            .into_iter()
            .filter(|o| hoofdgroep.is_empty() || o.hoofdgroep == hoofdgroep)
            .collect();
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

        let already_existed = host
            .add_layer(LayerConfig {
                name: layer_name.clone(),
                color: Some(color),
                linetype: Some(effective.lijntype.value.clone()),
                lineweight: Some(lineweight),
                off: None,
                frozen: None,
                locked: None,
                plottable: None,
                transparency: None,
                description: None,
            })
            .is_none();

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

fn hoofdgroep_labels() -> Vec<String> {
    let names: HashMap<&str, &str> = snapshot()
        .hoofdgroepen
        .iter()
        .map(|h| (h.afkorting.as_str(), h.naam.as_str()))
        .collect();
    hoofdgroep_codes()
        .iter()
        .map(|code| {
            format!(
                "{code} — {}",
                names.get(code.as_str()).copied().unwrap_or("?")
            )
        })
        .collect()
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
                // snapshot cannot block the host's init handshake.
                let mut values = HashMap::new();
                values.insert(
                    "hoofdgroep".to_string(),
                    DialogValue::ChoiceOptions {
                        options: hoofdgroep_labels(),
                        selected_index: 0,
                    },
                );
                host.update_panel(PANEL_ID, values);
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
