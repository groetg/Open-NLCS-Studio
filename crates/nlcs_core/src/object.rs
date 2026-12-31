//! `objectentabellen-verkort/5.02-Objectentabel-<HOOFDGROEP>-<naam>.csv`.
//!
//! Column layout (verified against the real header row, see
//! `docs/opencad/FASE0.md`/`DEVELOPMENT_CONTEXT.md` — do not trust this
//! comment over the `col()` lookups below, which resolve by header name):
//!
//! ```text
//! 0 hoofdgroep, 1 id_nummer, 2 omschrijving, 3 kind_van, 4 status, 5 discipline,
//! 6 lw_b, 7 kl_b, 8 kl_b_a, 9 kl_b_gd, 10 kl_b_gn, 11 kl_b_v, 12 lt_b,
//! 13 lw_n, 14 kl_n, ... 19 lt_n,
//! 20 lw_t, 21 kl_t, ... 26 lt_t,
//! 27 lw_v, 28 kl_v, ... 33 lt_v,
//! 34 element, 35 vrkl_kort
//! ```
//!
//! The `_a`/`_gd`/`_gn` colour sub-columns still are read but not
//! interpreted. The `kl_b_v`/`kl_n_v`/`kl_t_v`/`kl_v_v` columns are the
//! fill colour (`kleur vlakvulling`): a bare number is an ACI index, a
//! comma triplet is a true colour; see `properties::Vulkleur`. `status` and
//! `discipline` on most rows are a literal `*`/`**` wildcard (the object
//! applies to any status asked for via the four property-set columns, and
//! to any discipline) — this parser stores them but does not interpret
//! `*`/`**` specially beyond that.

use crate::csv;
use crate::properties::{Eigenschappen, StatusEigenschappen, Vulkleur};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct NlcsObject {
    pub hoofdgroep: String,
    pub id: String,
    /// The object's own name component, e.g. "KANTOPSLUITING_OPSLUITBAND".
    /// This is what `LayerName` uses as the `object` part of a layer name.
    pub omschrijving: String,
    /// `id` of the parent object in the hierarchy, if any.
    pub kind_van: Option<String>,
    pub status_scope: String,
    pub discipline_scope: String,
    pub eigenschappen: StatusEigenschappen,
    /// Which element/variant suffixes this object supports, e.g. `["G"]`,
    /// `["G", "S"]`, `["G", "S", "A"]`, or a text-height code like `"T25"`.
    /// `G` = geometrie, `S` = symbool, `A` = arcering (hatching), `M` =
    /// maatvoering (dimensioning) — four distinct, independent variant
    /// letters (confirmed with the user), not one superseding another.
    /// `A` is common (149 objects across the dataset carry it) because most
    /// hatched objects declare it directly; `M` is rare in this column
    /// (exactly one row, the dedicated marker object `(M)` in the universal
    /// `ZZ` hoofdgroep) because maatvoering is mostly a hoofdgroep-wide
    /// concept rather than a per-object one, not because it is a legacy or
    /// incorrect form of `A`. This field preserves the raw element string's
    /// parts verbatim.
    pub elementen: Vec<String>,
    /// NLCS `aobject`: the arcering (hatch) object group this object
    /// belongs to, e.g. `ACO-BETON` or `AGW-GROND_KLEI`. Empty when the
    /// source table has no `aobject` column (5.02) or the cell is blank.
    pub aobject: String,
}

fn parse_f64(s: &str) -> f64 {
    s.replace(',', ".").parse().unwrap_or(0.0)
}

fn parse_u16(s: &str) -> u16 {
    s.parse().unwrap_or(7) // 7 = ACI white/black, AutoCAD's own fallback
}

/// Parse one objectentabellen-verkort CSV file's contents.
pub fn parse_object_table(contents: &str) -> Result<Vec<NlcsObject>, crate::NlcsError> {
    let (header, rows) = csv::parse_document(contents)
        .ok_or_else(|| crate::NlcsError::EmptyDocument("objectentabel".into()))?;
    let col = |name: &str| {
        header
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| crate::NlcsError::MissingColumn("objectentabel".into(), name.into()))
    };

    let i_hoofdgroep = col("hoofdgroep")?;
    let i_id = col("id_nummer")?;
    let i_omschrijving = col("omschrijving")?;
    let i_kind_van = col("kind_van")?;
    let i_status = col("status")?;
    let i_discipline = col("discipline")?;
    let i_lw_b = col("lw_b")?;
    let i_kl_b = col("kl_b")?;
    let i_kl_b_v = col("kl_b_v")?;
    let i_lt_b = col("lt_b")?;
    let i_lw_n = col("lw_n")?;
    let i_kl_n = col("kl_n")?;
    let i_kl_n_v = col("kl_n_v")?;
    let i_lt_n = col("lt_n")?;
    let i_lw_t = col("lw_t")?;
    let i_kl_t = col("kl_t")?;
    let i_kl_t_v = col("kl_t_v")?;
    let i_lt_t = col("lt_t")?;
    let i_lw_v = col("lw_v")?;
    let i_kl_v = col("kl_v")?;
    let i_kl_v_v = col("kl_v_v")?;
    let i_lt_v = col("lt_v")?;
    let i_element = col("element")?;
    let i_aobject = header.iter().position(|h| h == "aobject");

    let mut objects = Vec::with_capacity(rows.len());
    for row in rows {
        let get = |i: usize| row.get(i).cloned().unwrap_or_default();
        if get(i_id).is_empty() {
            continue;
        }
        let kind_van = get(i_kind_van);
        let element = get(i_element);
        objects.push(NlcsObject {
            hoofdgroep: get(i_hoofdgroep),
            id: get(i_id),
            omschrijving: get(i_omschrijving),
            kind_van: if kind_van.is_empty() {
                None
            } else {
                Some(kind_van)
            },
            status_scope: get(i_status),
            discipline_scope: get(i_discipline),
            eigenschappen: StatusEigenschappen {
                bestaand: Eigenschappen {
                    kleur: parse_u16(&get(i_kl_b)),
                    lijndikte: parse_f64(&get(i_lw_b)),
                    lijntype: get(i_lt_b),
                    vulkleur: Vulkleur::parse(&get(i_kl_b_v)),
                },
                nieuw: Eigenschappen {
                    kleur: parse_u16(&get(i_kl_n)),
                    lijndikte: parse_f64(&get(i_lw_n)),
                    lijntype: get(i_lt_n),
                    vulkleur: Vulkleur::parse(&get(i_kl_n_v)),
                },
                tijdelijk: Eigenschappen {
                    kleur: parse_u16(&get(i_kl_t)),
                    lijndikte: parse_f64(&get(i_lw_t)),
                    lijntype: get(i_lt_t),
                    vulkleur: Vulkleur::parse(&get(i_kl_t_v)),
                },
                vervallen: Eigenschappen {
                    kleur: parse_u16(&get(i_kl_v)),
                    lijndikte: parse_f64(&get(i_lw_v)),
                    lijntype: get(i_lt_v),
                    vulkleur: Vulkleur::parse(&get(i_kl_v_v)),
                },
            },
            // In 5.0.2 is dit bij 103 objecten leeg, met wel een kleur en een
            // lijntype. In 5.2 staat bij elk object een element, bijna altijd G.
            elementen: if element.is_empty() {
                vec!["G".to_string()]
            } else {
                element.split('/').map(str::to_string).collect()
            },
            aobject: i_aobject
                .and_then(|i| row.get(i).cloned())
                .unwrap_or_default(),
        });
    }
    Ok(objects)
}

/// All NLCS objects across every discipline's object table, indexed for the
/// `kind_van` hierarchy and for substring search.
#[derive(Debug, Clone, Default)]
pub struct ObjectTree {
    by_id: BTreeMap<String, NlcsObject>,
    children: BTreeMap<String, Vec<String>>,
}

impl ObjectTree {
    pub fn from_objects(objects: Vec<NlcsObject>) -> Self {
        let mut by_id = BTreeMap::new();
        let mut children: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for obj in objects {
            if let Some(parent) = &obj.kind_van {
                children
                    .entry(parent.clone())
                    .or_default()
                    .push(obj.id.clone());
            }
            by_id.insert(obj.id.clone(), obj);
        }
        Self { by_id, children }
    }

    pub fn get(&self, id: &str) -> Option<&NlcsObject> {
        self.by_id.get(id)
    }

    pub fn children_of(&self, id: &str) -> Vec<&NlcsObject> {
        self.children
            .get(id)
            .map(|ids| ids.iter().filter_map(|i| self.by_id.get(i)).collect())
            .unwrap_or_default()
    }

    /// Objects whose parent id does not resolve to a known object in this tree
    /// (either no `kind_van`, or a `kind_van` pointing outside this file/hoofdgroep).
    pub fn roots(&self) -> Vec<&NlcsObject> {
        self.by_id
            .values()
            .filter(|o| match &o.kind_van {
                None => true,
                Some(parent) => !self.by_id.contains_key(parent),
            })
            .collect()
    }

    /// Case-insensitive substring search over `omschrijving`, as the
    /// `NLCS_LAAG` object picker's search field should behave
    /// (`"opsluit"` must find `KANTOPSLUITING_OPSLUITBAND` and its children).
    pub fn search(&self, needle: &str) -> Vec<&NlcsObject> {
        let needle = needle.to_lowercase();
        self.by_id
            .values()
            .filter(|o| o.omschrijving.to_lowercase().contains(&needle))
            .collect()
    }

    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &NlcsObject> {
        self.by_id.values()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vh_csv() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/objectentabellen/objecten-VH-5-2.csv"
        );
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn parses_known_object_with_correct_columns() {
        let objects = parse_object_table(&vh_csv()).unwrap();
        let obj = objects
            .iter()
            .find(|o| o.id == "2482")
            .expect("GESLOTENVERHARDING_BENTONIET (id 2482) must exist");
        assert_eq!(obj.omschrijving, "GESLOTENVERHARDING_BENTONIET");
        assert_eq!(obj.kind_van.as_deref(), Some("3342"));
        assert_eq!(obj.eigenschappen.bestaand.lijndikte, 0.18);
        assert_eq!(obj.eigenschappen.bestaand.kleur, 10);
        assert_eq!(obj.eigenschappen.bestaand.lijntype, "CONTINUOUS");
        assert_eq!(
            obj.eigenschappen.bestaand.vulkleur,
            Some(Vulkleur::Aci(254))
        );
        assert_eq!(obj.eigenschappen.nieuw.lijndikte, 0.35);
        // lt_v for this object is a named NLCS linetype, not "CONTINUOUS".
        assert_eq!(obj.eigenschappen.vervallen.lijntype, "V-CONTINUOUS-SO");
        assert_eq!(obj.elementen, vec!["G", "S", "A"]);
    }

    #[test]
    fn fill_colour_parser_keeps_aci_and_rgb_forms_apart() {
        assert_eq!(Vulkleur::parse("253"), Some(Vulkleur::Aci(253)));
        assert_eq!(
            Vulkleur::parse("254, 254, 254"),
            Some(Vulkleur::Rgb(254, 254, 254))
        );
        assert_eq!(Vulkleur::parse(""), None);
        assert_eq!(Vulkleur::parse("254,254"), None);
        assert_eq!(Vulkleur::parse("7").unwrap().to_string(), "ACI 7");
        assert_eq!(
            Vulkleur::parse("254,254,254").unwrap().to_string(),
            "RGB 254,254,254"
        );
    }

    #[test]
    fn weg_heeft_de_nlcs_vulkleuren_voor_bestaand_nieuw_tijdelijk_en_vervallen() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/objectentabellen/objecten-OG-5-2.csv"
        );
        let objects = parse_object_table(&std::fs::read_to_string(path).unwrap()).unwrap();
        let weg = objects
            .iter()
            .find(|o| o.omschrijving == "WEG")
            .expect("WEG must exist in the OG object table");
        assert_eq!(
            weg.eigenschappen.bestaand.vulkleur,
            Some(Vulkleur::Rgb(254, 254, 254))
        );
        assert_eq!(weg.eigenschappen.nieuw.vulkleur, Some(Vulkleur::Aci(253)));
        assert_eq!(
            weg.eigenschappen.tijdelijk.vulkleur,
            Some(Vulkleur::Aci(253))
        );
        assert_eq!(
            weg.eigenschappen.vervallen.vulkleur,
            Some(Vulkleur::Aci(253))
        );
    }

    #[test]
    fn opsluit_search_finds_kantopsluiting_and_its_children() {
        let objects = parse_object_table(&vh_csv()).unwrap();
        let tree = ObjectTree::from_objects(objects);
        let hits = tree.search("opsluit");
        assert!(hits
            .iter()
            .any(|o| o.omschrijving == "KANTOPSLUITING_OPSLUITBAND"));

        let parent = tree.get("2397").unwrap();
        assert_eq!(parent.omschrijving, "KANTOPSLUITING_OPSLUITBAND");
        let children = tree.children_of("2397");
        let names: Vec<_> = children.iter().map(|c| c.omschrijving.as_str()).collect();
        assert!(names.contains(&"KANTOPSLUITING_OPSLUITBAND_150X250"));
        assert!(names.contains(&"KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN"));
        // DEVELOPMENT_CONTEXT.md's own example list only names 10 of these
        // (it says "including", and omits _120X250); the real data has 11
        // children in total.
        assert_eq!(children.len(), 11);
    }

    #[test]
    fn arcering_element_a_is_common_in_vh() {
        // "A" (arcering/hatching) is a common, first-class element letter —
        // 149 objects across the whole dataset carry it, not a stand-in for
        // "M". This test pins that on just the VH table so a future data
        // update that changes this is noticed.
        let objects = parse_object_table(&vh_csv()).unwrap();
        let has_a = objects.iter().any(|o| o.elementen.iter().any(|e| e == "A"));
        assert!(has_a, "expected at least one object with element 'A' in VH");
    }

    fn zz_csv() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/objectentabellen/objecten-ZZ-5-2.csv"
        );
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn maatvoering_element_m_is_its_own_distinct_variant() {
        // "M" (maatvoering/dimensioning) is rare as a per-object element —
        // exactly one row in the whole dataset, the dedicated marker object
        // "(M)" (id 2699) in the universal ZZ hoofdgroep — but it is a
        // distinct, legitimate variant in its own right, not a typo or
        // legacy form of "A" (arcering). Confirmed with the user: A and M
        // mean different things (hatching vs. dimensioning) and both are
        // first-class.
        let objects = parse_object_table(&zz_csv()).unwrap();
        let marker = objects
            .iter()
            .find(|o| o.id == "2699")
            .expect("the (M) marker object (id 2699) must exist in ZZ");
        assert_eq!(marker.omschrijving, "(M)");
        assert_eq!(marker.elementen, vec!["M"]);
    }
}
