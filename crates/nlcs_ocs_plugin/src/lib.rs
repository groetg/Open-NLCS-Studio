//! NLCS-Opentool plugin for Open CAD Studio (Fase 2).
//!
//! Thin UI + `HostApi` layer only — every NLCS rule (layer naming, status
//! resolution, color/linetype/lineweight, property overrides) comes from
//! `nlcs_core`. Nothing NLCS-specific is reimplemented here.
//!
//! GPL-3.0-only (see this crate's `Cargo.toml`/`LICENSE`): `ocs_plugin_api`
//! itself is GPL-3.0-only and a compiled plugin cdylib statically contains
//! its code (`docs/opencad/FASE0.md`, question 6).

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
use std::sync::OnceLock;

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
pub struct NlcsOpentoolPlugin {
    wizard: WizardState,
    /// Ring buffer of recent command-line messages for `NLCS_DIAG` (section
    /// 5.3.5: replace "send me a screenshot" with "send me this output").
    recent_messages: Vec<String>,
}

impl NlcsOpentoolPlugin {
    fn remember(&mut self, msg: String) {
        self.recent_messages.push(msg);
        if self.recent_messages.len() > 10 {
            self.recent_messages.remove(0);
        }
    }

    fn info(&mut self, host: &mut dyn HostApi, msg: &str) {
        host.push_info(msg);
        self.remember(msg.to_string());
    }

    fn error(&mut self, host: &mut dyn HostApi, msg: &str) {
        host.push_error(msg);
        self.remember(format!("FOUT: {msg}"));
    }

    fn panel_def() -> PanelDef {
        PanelDef::new(PANEL_ID, "NLCS laag kiezen")
            .with_style(PanelStyle::Form)
            .with_width(360.0)
            .with_command("NLCS_LAAG")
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
                options: hoofdgroep_labels(),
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
                action: None,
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
                action: None,
                align_h: None,
                width: None,
            })
            .with_control(DialogControl::Label {
                id: "resultaat".to_string(),
                text: String::new(),
                align_h: None,
            })
    }

    fn handle_panel_action(
        &mut self,
        host: &mut dyn HostApi,
        control_id: &str,
        action: &str,
        value: Option<DialogValue>,
    ) {
        match (control_id, action, value) {
            ("status", "change", Some(DialogValue::Choice { index, .. })) => {
                self.wizard.status_index = index;
            }
            ("hoofdgroep", "change", Some(DialogValue::Choice { index, .. })) => {
                self.wizard.hoofdgroep_index = index;
            }
            ("zoek", "change", Some(DialogValue::Text(text))) => {
                self.wizard.search_text = text;
            }
            ("zoeken", "click", _) => self.do_search(host),
            ("object", "change", Some(DialogValue::Choice { index, .. })) => {
                self.wizard.object_index = index;
                self.refresh_variants(host);
            }
            ("variant", "change", Some(DialogValue::Choice { index, .. })) => {
                self.wizard.variant_index = index;
            }
            ("aanmaken", "click", _) => self.create_layer(host),
            _ => {}
        }
    }

    fn do_search(&mut self, host: &mut dyn HostApi) {
        let hoofdgroep = hoofdgroep_codes()
            .get(self.wizard.hoofdgroep_index)
            .cloned()
            .unwrap_or_default();
        let needle = self.wizard.search_text.trim().to_string();
        let mut hits: Vec<_> = object_tree()
            .search(&needle)
            .into_iter()
            .filter(|o| hoofdgroep.is_empty() || o.hoofdgroep == hoofdgroep)
            .collect();
        hits.sort_by(|a, b| a.omschrijving.cmp(&b.omschrijving));
        hits.truncate(50);

        if hits.is_empty() {
            self.wizard.object_ids.clear();
            let mut values = HashMap::new();
            values.insert(
                "object".to_string(),
                DialogValue::ChoiceOptions {
                    options: vec!["(geen objecten gevonden)".to_string()],
                    selected_index: 0,
                },
            );
            host.update_panel(PANEL_ID, values);
            self.info(
                host,
                &format!("NLCS laag kiezen: geen objecten gevonden voor '{needle}'."),
            );
            return;
        }

        self.wizard.object_ids = hits.iter().map(|o| o.id.clone()).collect();
        self.wizard.object_index = 0;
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
        self.refresh_variants(host);
        self.info(
            host,
            &format!(
                "NLCS laag kiezen: {} object(en) gevonden voor '{needle}'.",
                hits.len()
            ),
        );
    }

    fn selected_object(&self) -> Option<&'static nlcs_core::object::NlcsObject> {
        let id = self.wizard.object_ids.get(self.wizard.object_index)?;
        object_tree().get(id)
    }

    fn refresh_variants(&mut self, host: &mut dyn HostApi) {
        let Some(obj) = self.selected_object() else {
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
        self.wizard.variant_codes = codes;
        self.wizard.variant_index = 0;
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

    fn create_layer(&mut self, host: &mut dyn HostApi) {
        let Some((status_label, status_code)) = STATUS_UI.get(self.wizard.status_index) else {
            self.error(host, "NLCS laag kiezen: geen status gekozen.");
            return;
        };
        let Some(hoofdgroep) = hoofdgroep_codes()
            .get(self.wizard.hoofdgroep_index)
            .cloned()
        else {
            self.error(host, "NLCS laag kiezen: geen hoofdgroep gekozen.");
            return;
        };
        let Some(obj) = self.selected_object() else {
            self.error(host, "NLCS laag kiezen: eerst een object zoeken en kiezen.");
            return;
        };
        let variant = self
            .wizard
            .variant_codes
            .get(self.wizard.variant_index)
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
            self.error(
                host,
                &format!("NLCS laag kiezen: onbekende status '{status_code}'."),
            );
            return;
        };
        let Some(nlcs_default) = obj.eigenschappen.for_status(&status_entry.weergave_als) else {
            self.error(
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
            self.error(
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
        self.info(host, &msg);

        let mut values = HashMap::new();
        values.insert("resultaat".to_string(), DialogValue::Text(msg));
        host.update_panel(PANEL_ID, values);
    }

    fn diag_text(&self, host: &mut dyn HostApi) -> String {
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
        if self.recent_messages.is_empty() {
            lines.push("  (nog geen meldingen deze sessie)".to_string());
        } else {
            for m in &self.recent_messages {
                lines.push(format!("  {m}"));
            }
        }
        let _ = host; // reserved for a future host-side detail (e.g. document path)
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
                    tools: vec![RibbonItem::LargeTool(ToolDef {
                        id: "NLCS_LAAG",
                        label: "NLCS laag kiezen",
                        icon: IconKind::Glyph("L"),
                        event: ModuleEvent::Command("NLCS_LAAG".to_string()),
                    })],
                },
                RibbonGroup {
                    title: "Controle",
                    tools: vec![RibbonItem::LargeTool(ToolDef {
                        id: "NLCS_DIAG",
                        label: "NLCS diagnose",
                        icon: IconKind::Glyph("?"),
                        event: ModuleEvent::Command("NLCS_DIAG".to_string()),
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
        // dispatch takes &self, not &mut self (see ocs_plugin_api::host::BuiltinPlugin),
        // so the two commands that only toggle UI or read-only report state go
        // through here; anything touching `self.wizard`/`self.recent_messages`
        // happens in `on_notification_with_host` and needs &mut self there instead.
        match cmd {
            "NLCS_LAAG" => {
                host.toggle_panel(PANEL_ID, Some(true));
                true
            }
            "NLCS_DIAG" => {
                let text = self.diag_text(host);
                host.push_info(&text);
                true
            }
            _ => false,
        }
    }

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
            value,
        } = notification
        {
            if panel_id == PANEL_ID {
                self.handle_panel_action(host, &control_id, &action, value);
            }
        }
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
