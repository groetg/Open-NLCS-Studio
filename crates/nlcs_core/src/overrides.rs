//! Layer property overrides. NLCS explicitly permits deviating from a
//! table-default property (the requirementssoftware checklist read in
//! Fase 0 says so for lineweight: "een lijndikte dikker of dunner hoeft
//! niet te worden vermeld omdat dit is toegestaan"). The user wants this
//! for color too, under three conditions: the deviation must be obviously
//! visible, easy to reset, and remembered. This module distinguishes a
//! **recorded** override (the user intentionally chose this, fine) from an
//! **unrecorded** deviation (found but never declared anywhere — a real
//! problem for Fase 4's `NLCS_CHECK` to flag) — see `check_with_overrides`.
//!
//! Two scopes, precedence **per-drawing > global > NLCS default**:
//! - [`GlobalOverrideStore`]: a personal preference applying to every new
//!   drawing, persisted on disk as JSON (no new dependency — `nlcs_core`
//!   already depends on `serde_json`). Path resolution (XDG config dir vs
//!   `%APPDATA%`) is **not** done here: callers inject the path, so unit
//!   tests never touch a real OS config directory. `tools/nlcs_zoek`
//!   resolves the actual path for the CLI.
//! - [`PerDrawingOverrides`]: an in-memory map only. Reading/writing this
//!   from a live drawing's XDATA (so it survives a DWG save/reopen) is
//!   Fase 2+ plugin work — out of scope here.

use crate::layer_name::zonder_schaal;
use crate::properties::Eigenschappen;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum EffectiveSource {
    NlcsDefault,
    Global,
    PerDrawing,
}

/// A recorded, partial property override: any field left `None` falls
/// through to the next-lower precedence (global, then the NLCS default).
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PropertyOverride {
    pub kleur: Option<u16>,
    pub lijndikte: Option<f64>,
    pub lijntype: Option<String>,
}

impl PropertyOverride {
    pub fn is_empty(&self) -> bool {
        self.kleur.is_none() && self.lijndikte.is_none() && self.lijntype.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct EffectiveField<T> {
    pub value: T,
    pub source: EffectiveSource,
}

/// The fully resolved properties for one layer, with per-field provenance —
/// needed because an override can set just one field (e.g. only `kleur`)
/// and leave the others to fall through.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct EffectiveProperties {
    pub kleur: EffectiveField<u16>,
    pub lijndikte: EffectiveField<f64>,
    pub lijntype: EffectiveField<String>,
}

impl EffectiveProperties {
    pub fn as_eigenschappen(&self) -> Eigenschappen {
        Eigenschappen {
            kleur: self.kleur.value,
            lijndikte: self.lijndikte.value,
            lijntype: self.lijntype.value.clone(),
            vulkleur: None,
        }
    }

    /// Whether any field came from a recorded override rather than the pure
    /// NLCS default — "aangepast" in the UI sense.
    pub fn is_overridden(&self) -> bool {
        self.kleur.source != EffectiveSource::NlcsDefault
            || self.lijndikte.source != EffectiveSource::NlcsDefault
            || self.lijntype.source != EffectiveSource::NlcsDefault
    }
}

/// Merge the NLCS default, a global override and a per-drawing override
/// into one effective property set, per field, with precedence
/// per-drawing > global > default.
pub fn effective_properties(
    nlcs_default: &Eigenschappen,
    global: Option<&PropertyOverride>,
    per_drawing: Option<&PropertyOverride>,
) -> EffectiveProperties {
    fn pick<T>(default: T, global: Option<T>, per_drawing: Option<T>) -> EffectiveField<T> {
        if let Some(v) = per_drawing {
            EffectiveField {
                value: v,
                source: EffectiveSource::PerDrawing,
            }
        } else if let Some(v) = global {
            EffectiveField {
                value: v,
                source: EffectiveSource::Global,
            }
        } else {
            EffectiveField {
                value: default,
                source: EffectiveSource::NlcsDefault,
            }
        }
    }

    EffectiveProperties {
        kleur: pick(
            nlcs_default.kleur,
            global.and_then(|g| g.kleur),
            per_drawing.and_then(|p| p.kleur),
        ),
        lijndikte: pick(
            nlcs_default.lijndikte,
            global.and_then(|g| g.lijndikte),
            per_drawing.and_then(|p| p.lijndikte),
        ),
        lijntype: pick(
            nlcs_default.lijntype.clone(),
            global.and_then(|g| g.lijntype.clone()),
            per_drawing.and_then(|p| p.lijntype.clone()),
        ),
    }
}

/// The verdict `NLCS_CHECK` (Fase 4) needs: a layer's actual drawn
/// properties compared against what's expected once recorded overrides are
/// taken into account.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum PropertyCheckResult {
    /// Matches the pure NLCS default exactly.
    NlcsConform,
    /// Does not match the NLCS default, but matches a recorded override
    /// exactly — an intentional, declared deviation. Not a problem; a UI
    /// should still show it as "aangepast" (point 1 of the user's
    /// requirement: visibly different from default).
    OverriddenAsRecorded { properties: EffectiveProperties },
    /// Does not match the NLCS default AND does not match any recorded
    /// override — a real, undeclared deviation `NLCS_CHECK` must flag.
    UnrecordedDeviation {
        expected: EffectiveProperties,
        found: Eigenschappen,
    },
}

pub fn check_with_overrides(
    nlcs_default: &Eigenschappen,
    global: Option<&PropertyOverride>,
    per_drawing: Option<&PropertyOverride>,
    found: &Eigenschappen,
) -> PropertyCheckResult {
    let effective = effective_properties(nlcs_default, global, per_drawing);
    if &effective.as_eigenschappen() == found {
        if effective.is_overridden() {
            PropertyCheckResult::OverriddenAsRecorded {
                properties: effective,
            }
        } else {
            PropertyCheckResult::NlcsConform
        }
    } else {
        PropertyCheckResult::UnrecordedDeviation {
            expected: effective,
            found: found.clone(),
        }
    }
}

/// A global, on-disk, personal-preference override store: one
/// [`PropertyOverride`] per layer name, applying to every new drawing unless
/// a per-drawing override takes precedence.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GlobalOverrideStore {
    #[serde(default)]
    overrides: HashMap<String, PropertyOverride>,
    /// Per laag of die niet geplot wordt. Apart van `overrides`, want de NLCS
    /// kent geen ploteigenschap: dit is geen afwijking van een standaard.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    niet_plotten: HashMap<String, bool>,
}

/// Een keuze geldt voor de laag in elke schaal: `-A-200` leest en schrijft `-A`.
impl GlobalOverrideStore {
    /// A missing file is not an error — it just means no overrides are
    /// recorded yet.
    pub fn load(path: &Path) -> Result<Self, crate::NlcsError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let contents = std::fs::read_to_string(path)
            .map_err(|e| crate::NlcsError::Io(path.display().to_string(), e.to_string()))?;
        serde_json::from_str(&contents)
            .map_err(|e| crate::NlcsError::Io(path.display().to_string(), e.to_string()))
    }

    pub fn save(&self, path: &Path) -> Result<(), crate::NlcsError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| crate::NlcsError::Io(parent.display().to_string(), e.to_string()))?;
        }
        let json =
            serde_json::to_string_pretty(self).expect("GlobalOverrideStore always serializes");
        std::fs::write(path, json)
            .map_err(|e| crate::NlcsError::Io(path.display().to_string(), e.to_string()))
    }

    pub fn get(&self, layer_name: &str) -> Option<&PropertyOverride> {
        self.overrides.get(zonder_schaal(layer_name))
    }

    pub fn set(&mut self, layer_name: &str, override_: PropertyOverride) {
        self.overrides.insert(zonder_schaal(layer_name).to_string(), override_);
    }

    /// Reset a layer back to the pure NLCS default by removing its recorded
    /// override. Returns whether an override existed.
    pub fn reset_to_default(&mut self, layer_name: &str) -> bool {
        self.overrides.remove(zonder_schaal(layer_name)).is_some()
    }

    /// De keuze "niet plotten" voor een laag, of `None` als die nooit is gemaakt.
    pub fn niet_plotten(&self, layer_name: &str) -> Option<bool> {
        self.niet_plotten.get(zonder_schaal(layer_name)).copied()
    }

    pub fn zet_niet_plotten(&mut self, layer_name: &str, niet: bool) {
        self.niet_plotten.insert(zonder_schaal(layer_name).to_string(), niet);
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &PropertyOverride)> {
        self.overrides.iter().map(|(k, v)| (k.as_str(), v))
    }

    pub fn len(&self) -> usize {
        self.overrides.len()
    }

    pub fn is_empty(&self) -> bool {
        self.overrides.is_empty()
    }
}

/// Per-drawing overrides: in-memory only in Fase 1. Reading/writing this
/// from a live drawing's XDATA is Fase 2+ plugin work.
#[derive(Debug, Clone, Default)]
pub struct PerDrawingOverrides {
    overrides: HashMap<String, PropertyOverride>,
}

impl PerDrawingOverrides {
    pub fn get(&self, layer_name: &str) -> Option<&PropertyOverride> {
        self.overrides.get(layer_name)
    }

    pub fn set(&mut self, layer_name: &str, override_: PropertyOverride) {
        self.overrides.insert(layer_name.to_string(), override_);
    }

    pub fn reset_to_default(&mut self, layer_name: &str) -> bool {
        self.overrides.remove(layer_name).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keuze_geldt_voor_elke_schaal() {
        let mut store = GlobalOverrideStore::default();
        let rood = PropertyOverride {
            kleur: Some(1),
            ..Default::default()
        };
        store.set("N-WE-VH-GOOT-A-200", rood.clone());
        store.zet_niet_plotten("N-WE-VH-GOOT-A", true);
        assert_eq!(store.get("N-WE-VH-GOOT-A"), Some(&rood));
        assert_eq!(store.get("N-WE-VH-GOOT-A-500"), Some(&rood));
        assert_eq!(store.niet_plotten("N-WE-VH-GOOT-A-200"), Some(true));
        assert!(store.reset_to_default("N-WE-VH-GOOT-A-500"));
        assert!(store.is_empty());
    }

    fn default_props() -> Eigenschappen {
        Eigenschappen {
            kleur: 7,
            lijndikte: 0.25,
            lijntype: "CONTINUOUS".to_string(),
            vulkleur: None,
        }
    }

    #[test]
    fn no_override_falls_through_to_nlcs_default() {
        let effective = effective_properties(&default_props(), None, None);
        assert_eq!(
            effective.kleur,
            EffectiveField {
                value: 7,
                source: EffectiveSource::NlcsDefault
            }
        );
        assert!(!effective.is_overridden());
    }

    #[test]
    fn global_only_override_applies() {
        let global = PropertyOverride {
            kleur: Some(3),
            lijndikte: None,
            lijntype: None,
        };
        let effective = effective_properties(&default_props(), Some(&global), None);
        assert_eq!(
            effective.kleur,
            EffectiveField {
                value: 3,
                source: EffectiveSource::Global
            }
        );
        // lijndikte/lijntype weren't set in the override, so they fall through.
        assert_eq!(
            effective.lijndikte,
            EffectiveField {
                value: 0.25,
                source: EffectiveSource::NlcsDefault
            }
        );
        assert!(effective.is_overridden());
    }

    #[test]
    fn per_drawing_wins_over_global() {
        let global = PropertyOverride {
            kleur: Some(3),
            ..Default::default()
        };
        let per_drawing = PropertyOverride {
            kleur: Some(5),
            ..Default::default()
        };
        let effective = effective_properties(&default_props(), Some(&global), Some(&per_drawing));
        assert_eq!(
            effective.kleur,
            EffectiveField {
                value: 5,
                source: EffectiveSource::PerDrawing
            }
        );
    }

    #[test]
    fn per_drawing_falls_back_to_global_for_unset_fields() {
        let global = PropertyOverride {
            kleur: Some(3),
            lijntype: Some("ZZ-HIDDEN-SO".into()),
            ..Default::default()
        };
        let per_drawing = PropertyOverride {
            kleur: Some(5),
            ..Default::default()
        }; // only overrides kleur
        let effective = effective_properties(&default_props(), Some(&global), Some(&per_drawing));
        assert_eq!(
            effective.kleur,
            EffectiveField {
                value: 5,
                source: EffectiveSource::PerDrawing
            }
        );
        assert_eq!(
            effective.lijntype,
            EffectiveField {
                value: "ZZ-HIDDEN-SO".to_string(),
                source: EffectiveSource::Global
            }
        );
    }

    #[test]
    fn conforming_layer_is_not_flagged() {
        let found = default_props();
        let result = check_with_overrides(&default_props(), None, None, &found);
        assert_eq!(result, PropertyCheckResult::NlcsConform);
    }

    #[test]
    fn recorded_override_is_not_an_unrecorded_deviation() {
        let global = PropertyOverride {
            kleur: Some(3),
            ..Default::default()
        };
        let found = Eigenschappen {
            kleur: 3,
            ..default_props()
        };
        let result = check_with_overrides(&default_props(), Some(&global), None, &found);
        match result {
            PropertyCheckResult::OverriddenAsRecorded { properties } => {
                assert_eq!(properties.kleur.value, 3);
                assert_eq!(properties.kleur.source, EffectiveSource::Global);
            }
            other => panic!("expected OverriddenAsRecorded, got {other:?}"),
        }
    }

    #[test]
    fn unrecorded_deviation_is_distinguished_from_recorded_override() {
        // Same drawn color as the "recorded" test above, but with NO
        // override on record anywhere: this must be flagged, not excused.
        let found = Eigenschappen {
            kleur: 3,
            ..default_props()
        };
        let result = check_with_overrides(&default_props(), None, None, &found);
        match result {
            PropertyCheckResult::UnrecordedDeviation { expected, found: f } => {
                assert_eq!(expected.kleur.value, 7); // the pure NLCS default
                assert_eq!(f.kleur, 3);
            }
            other => panic!("expected UnrecordedDeviation, got {other:?}"),
        }
    }

    #[test]
    fn global_store_reset_to_default_round_trips() {
        let mut store = GlobalOverrideStore::default();
        assert!(store.get("B-VH-ASFALT-G").is_none());

        store.set(
            "B-VH-ASFALT-G",
            PropertyOverride {
                kleur: Some(3),
                ..Default::default()
            },
        );
        assert_eq!(store.get("B-VH-ASFALT-G").unwrap().kleur, Some(3));

        let existed = store.reset_to_default("B-VH-ASFALT-G");
        assert!(existed);
        assert!(store.get("B-VH-ASFALT-G").is_none());

        let existed_again = store.reset_to_default("B-VH-ASFALT-G");
        assert!(
            !existed_again,
            "resetting an already-default layer reports nothing existed"
        );
    }

    #[test]
    fn global_store_save_and_load_round_trip_on_disk() {
        let path = std::env::temp_dir().join(format!(
            "nlcs_core_override_test_{}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);

        let mut store = GlobalOverrideStore::default();
        store.set(
            "B-VH-ASFALT-G",
            PropertyOverride {
                kleur: Some(3),
                lijndikte: Some(0.5),
                lijntype: None,
            },
        );
        store.save(&path).unwrap();

        let loaded = GlobalOverrideStore::load(&path).unwrap();
        assert_eq!(loaded.get("B-VH-ASFALT-G").unwrap().kleur, Some(3));
        assert_eq!(loaded.get("B-VH-ASFALT-G").unwrap().lijndikte, Some(0.5));

        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn missing_file_loads_as_empty_store_not_an_error() {
        let path = std::env::temp_dir().join(format!(
            "nlcs_core_override_missing_{}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let store = GlobalOverrideStore::load(&path).unwrap();
        assert!(store.is_empty());
    }
}
