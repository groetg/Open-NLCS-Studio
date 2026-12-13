//! NLCS-conformance checks, grounded in the "Eisen aan de
//! software-implementatie" (`requirementssoftware`) checklist read in Fase 0
//! (see `docs/opencad/FASE0.md`). Implements the two checklist rows that are
//! unambiguous from the real data; the `X-XX-AL` rule from the same
//! checklist is intentionally **not** implemented yet — see the note below.

use crate::layer_name::{LayerName, LayerNameError};
use crate::properties::Eigenschappen;
use crate::status::StatusTable;

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum ConformanceIssue {
    /// The layer name itself does not follow `{STATUS}-{HOOFDGROEP}-{OBJECT}[-{VARIANT}]`.
    NietNlcsLaagnaam(String),
    /// The drawn color differs from what the status's expected properties say.
    AfwijkendeKleur { verwacht: u16, gevonden: u16 },
    /// The drawn lineweight is thinner or thicker than expected. Per the
    /// requirementssoftware checklist this is explicitly ALLOWED, not an
    /// error: "een lijndikte dikker of dunner hoeft niet te worden vermeld
    /// omdat dit is toegestaan." Kept as an informational variant, not a
    /// hard failure.
    AfwijkendeLijndikteToegestaan { verwacht: f64, gevonden: f64 },
    /// The drawn linetype differs from what the status's expected properties say.
    AfwijkendLijntype { verwacht: String, gevonden: String },
}

/// Parse a layer name and report whether it follows the NLCS grammar.
pub fn check_layer_name(name: &str) -> Result<LayerName, LayerNameError> {
    LayerName::parse(name)
}

/// Compare a layer's actual color/linetype (and, informationally, lineweight)
/// against what the object's table-declared properties say for `status`.
///
/// `status` is the raw code on the layer (e.g. `"R"`), resolved to which
/// property set actually applies via `StatusTable::weergave_als` (so an `R`-
/// layer is checked against the object's `nieuw`/`_n` properties, per NLCS's
/// own rule that a revision layer displays as new work).
pub fn check_properties(
    status_table: &StatusTable,
    status: &str,
    expected_by_status: &crate::properties::StatusEigenschappen,
    found: &Eigenschappen,
) -> Result<Vec<ConformanceIssue>, String> {
    let status_entry = status_table
        .get(status)
        .ok_or_else(|| format!("unknown NLCS status code '{status}'"))?;
    let expected = expected_by_status
        .for_status(&status_entry.weergave_als)
        .ok_or_else(|| {
            format!(
                "status '{status}' resolves to weergave_als '{}', which has no property set",
                status_entry.weergave_als
            )
        })?;

    let mut issues = Vec::new();
    if expected.kleur != found.kleur {
        issues.push(ConformanceIssue::AfwijkendeKleur {
            verwacht: expected.kleur,
            gevonden: found.kleur,
        });
    }
    if (expected.lijndikte - found.lijndikte).abs() > f64::EPSILON {
        issues.push(ConformanceIssue::AfwijkendeLijndikteToegestaan {
            verwacht: expected.lijndikte,
            gevonden: found.lijndikte,
        });
    }
    if !expected.lijntype.eq_ignore_ascii_case(&found.lijntype) {
        issues.push(ConformanceIssue::AfwijkendLijntype {
            verwacht: expected.lijntype.clone(),
            gevonden: found.lijntype.clone(),
        });
    }
    Ok(issues)
}

// NOTE on the `X-XX-AL` rule from the requirementssoftware checklist
// ("Toepassing lagen X-XX-AL"): status X may only combine with discipline
// XX, discipline XX only with hoofdgroep AL. This does not fit the
// `{STATUS}-{HOOFDGROEP}-{OBJECT}` layer-name grammar implemented here at
// all — "XX" in that rule is a *discipline* code, which never appears in a
// layer name built by `LayerName`. Implementing this check would require
// guessing what kind of layer or naming convention the rule actually
// describes, which the opdracht explicitly forbids ("Verzin geen regels").
// Left for a later fase once this is clarified against the full normative
// NLCS 5.0 spec PDF (not yet read in Fase 0/1) rather than the
// requirementssoftware summary alone.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::properties::StatusEigenschappen;

    fn status_table() -> StatusTable {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/publicatie/5.02-statussen.csv"
        );
        StatusTable::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    fn props(kleur: u16, lijndikte: f64, lijntype: &str) -> Eigenschappen {
        Eigenschappen {
            kleur,
            lijndikte,
            lijntype: lijntype.to_string(),
        }
    }

    #[test]
    fn revisie_is_checked_against_nieuw_properties() {
        let expected = StatusEigenschappen {
            bestaand: props(10, 0.18, "CONTINUOUS"),
            nieuw: props(1, 0.35, "CONTINUOUS"),
            tijdelijk: props(2, 0.25, "CONTINUOUS"),
            vervallen: props(3, 0.25, "ZZ-HIDDEN-SO"),
        };
        // A layer drawn with "nieuw" properties, but under status code "R".
        let found = props(1, 0.35, "CONTINUOUS");
        let issues = check_properties(&status_table(), "R", &expected, &found).unwrap();
        assert!(
            issues.is_empty(),
            "R should be checked against nieuw, not bestaand: {issues:?}"
        );
    }

    #[test]
    fn wrong_color_is_flagged() {
        let expected = StatusEigenschappen {
            bestaand: props(10, 0.18, "CONTINUOUS"),
            nieuw: props(1, 0.35, "CONTINUOUS"),
            tijdelijk: props(2, 0.25, "CONTINUOUS"),
            vervallen: props(3, 0.25, "ZZ-HIDDEN-SO"),
        };
        let found = props(5, 0.18, "CONTINUOUS");
        let issues = check_properties(&status_table(), "B", &expected, &found).unwrap();
        assert_eq!(
            issues,
            vec![ConformanceIssue::AfwijkendeKleur {
                verwacht: 10,
                gevonden: 5
            }]
        );
    }

    #[test]
    fn thinner_lineweight_is_reported_but_allowed() {
        let expected = StatusEigenschappen {
            bestaand: props(10, 0.18, "CONTINUOUS"),
            nieuw: props(1, 0.35, "CONTINUOUS"),
            tijdelijk: props(2, 0.25, "CONTINUOUS"),
            vervallen: props(3, 0.25, "ZZ-HIDDEN-SO"),
        };
        let found = props(10, 0.13, "CONTINUOUS");
        let issues = check_properties(&status_table(), "B", &expected, &found).unwrap();
        assert_eq!(
            issues,
            vec![ConformanceIssue::AfwijkendeLijndikteToegestaan {
                verwacht: 0.18,
                gevonden: 0.13
            }]
        );
    }
}
