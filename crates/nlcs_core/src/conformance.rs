//! NLCS-conformance checks, grounded in the "Eisen aan de
//! software-implementatie" (`requirementssoftware`) checklist read in Fase 0
//! (see `docs/opencad/FASE0.md`).

use crate::layer_name::{LayerName, LayerNameError};
use crate::object::NlcsObject;
use crate::properties::Eigenschappen;
use crate::status::StatusTable;

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum ConformanceIssue {
    /// The layer name itself does not follow
    /// `{STATUS}[{SUBSTATUS}]-{DISCIPLINE}-{HOOFDGROEP}-{OBJECT}[-{VARIANT}[-{SCHAAL}]]`.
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

/// One violation of the `X-XX-AL` scope rule (see [`check_al_scope_rule`]).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum AlScopeIssue {
    /// `status_scope == "X"` but `discipline_scope != "XX"`.
    XZonderXx { discipline_scope: String },
    /// `discipline_scope == "XX"` but `hoofdgroep != "AL"`.
    XxZonderAl { hoofdgroep: String },
    /// `hoofdgroep == "AL"` but `status_scope != "X"` or `discipline_scope != "XX"`.
    AlZonderXXx {
        status_scope: String,
        discipline_scope: String,
    },
}

/// The `X-XX-AL` rule, now citable from the actual normative text —
/// `requirementscadmodels`
/// (`https://nl-digigo.github.io/NLCS/requirementscadmodels/reviewversies/CR-NLCS_requirementscadmodels-20241017.html`):
/// *"De DISCIPLINE 'XX' mag alleen worden toegepast in combinatie met de
/// hoofdgroep 'AL'"* and *"De HOOFDGROEP 'AL' mag alleen worden toegepast in
/// combinatie met de STATUS 'X' en DISCIPLINE 'XX'"* — status "X"
/// (onafhankelijk van status/fase) may only combine with discipline "XX"
/// (onafhankelijk van discipline); discipline "XX" may only combine with
/// hoofdgroep "AL" (Algemeen); hoofdgroep "AL" may only combine with status
/// "X" and discipline "XX".
///
/// This is **not** about layer-name string shape (contrast with
/// `layer_name.rs`'s `{STATUS}-{DISCIPLINE}-{HOOFDGROEP}-{OBJECT}` grammar,
/// a different, unrelated check). It validates the
/// `status_scope`/`discipline_scope` columns an object-table row carries
/// (`object.rs`, objectentabel columns 4/5) against the row's own
/// `hoofdgroep`. Confirmed against the real `AL` (Algemeen) object table:
/// every row with `status_scope == "X"` also has `discipline_scope == "XX"`
/// (e.g. `TEKENBLAD`, `TITELBLOK`, `VERWIJZING`, `LEGENDA`), and no
/// non-`AL` hoofdgroep uses that combination.
pub fn check_al_scope_rule(object: &NlcsObject) -> Vec<AlScopeIssue> {
    let mut issues = Vec::new();
    let is_x = object.status_scope == "X";
    let is_xx = object.discipline_scope == "XX";
    let is_al = object.hoofdgroep == "AL";

    if is_x && !is_xx {
        issues.push(AlScopeIssue::XZonderXx {
            discipline_scope: object.discipline_scope.clone(),
        });
    }
    if is_xx && !is_al {
        issues.push(AlScopeIssue::XxZonderAl {
            hoofdgroep: object.hoofdgroep.clone(),
        });
    }
    if is_al && !(is_x && is_xx) {
        issues.push(AlScopeIssue::AlZonderXXx {
            status_scope: object.status_scope.clone(),
            discipline_scope: object.discipline_scope.clone(),
        });
    }
    issues
}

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

    fn al_csv() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/publicatie/objectentabellen-verkort/5.02-Objectentabel-AL-Algemeen.csv"
        );
        std::fs::read_to_string(path).unwrap()
    }

    fn vh_csv() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/publicatie/objectentabellen-verkort/5.02-Objectentabel-VH-verhardingen.csv"
        );
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn every_real_al_object_satisfies_the_x_xx_al_rule() {
        let objects = crate::object::parse_object_table(&al_csv()).unwrap();
        assert_eq!(objects.len(), 33, "expected all 33 real AL objects");
        for obj in &objects {
            let issues = check_al_scope_rule(obj);
            assert!(
                issues.is_empty(),
                "AL object {} unexpectedly violates the rule: {issues:?}",
                obj.omschrijving
            );
        }
    }

    #[test]
    fn ordinary_non_al_objects_satisfy_the_rule_too() {
        // VH objects use status_scope "*" / discipline_scope "**", never
        // "X"/"XX", so none of the three implications are triggered.
        let objects = crate::object::parse_object_table(&vh_csv()).unwrap();
        for obj in &objects {
            let issues = check_al_scope_rule(obj);
            assert!(
                issues.is_empty(),
                "VH object {} unexpectedly violates the rule: {issues:?}",
                obj.omschrijving
            );
        }
    }

    #[test]
    fn detects_an_invented_violation_in_each_direction() {
        fn obj(hoofdgroep: &str, status_scope: &str, discipline_scope: &str) -> NlcsObject {
            NlcsObject {
                hoofdgroep: hoofdgroep.to_string(),
                id: "0".to_string(),
                omschrijving: "TEST".to_string(),
                kind_van: None,
                status_scope: status_scope.to_string(),
                discipline_scope: discipline_scope.to_string(),
                eigenschappen: crate::properties::StatusEigenschappen {
                    bestaand: props(7, 0.25, "CONTINUOUS"),
                    nieuw: props(7, 0.25, "CONTINUOUS"),
                    tijdelijk: props(7, 0.25, "CONTINUOUS"),
                    vervallen: props(7, 0.25, "CONTINUOUS"),
                },
                elementen: vec![],
            }
        }

        assert_eq!(
            check_al_scope_rule(&obj("ZZ", "X", "**")),
            vec![AlScopeIssue::XZonderXx {
                discipline_scope: "**".to_string()
            }]
        );
        assert_eq!(
            check_al_scope_rule(&obj("ZZ", "*", "XX")),
            vec![AlScopeIssue::XxZonderAl {
                hoofdgroep: "ZZ".to_string()
            }]
        );
        assert_eq!(
            check_al_scope_rule(&obj("AL", "*", "**")),
            vec![AlScopeIssue::AlZonderXXx {
                status_scope: "*".to_string(),
                discipline_scope: "**".to_string()
            }]
        );
        assert!(check_al_scope_rule(&obj("AL", "X", "XX")).is_empty());
        assert!(check_al_scope_rule(&obj("VH", "*", "**")).is_empty());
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
