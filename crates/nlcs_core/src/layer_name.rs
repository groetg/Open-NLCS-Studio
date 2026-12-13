//! Build and parse NLCS layer names: `{STATUS}-{HOOFDGROEP}-{OBJECT}[-{VARIANT}]`,
//! e.g. `B-VH-KANTOPSLUITING_OPSLUITBAND-G`.
//!
//! **Grammar, now verified against the normative spec, not inferred from two
//! examples** (`docs/functionalspecification/5-2/2.md`, section
//! "Objectgerichte laagnamen": "voor in principe ieder te onderscheiden
//! object een afzonderlijke laag... met in de laagnaam informatie waarmee
//! het objecttype gedefinieerd wordt" — one layer per object type, built
//! from that object's own identity). There is **no general, optional
//! discipline segment** in ordinary per-object layer names. The two
//! `N-WE-IE-...`/`N-WE-VW-...` strings found in `RVV_borden.dwg`
//! (`data/eigen/rvv_borden/catalog.csv`) that looked like a 4-segment
//! `{STATUS}-{DISCIPLINE}-{HOOFDGROEP}-{OBJECT}` pattern are **not** a valid
//! NLCS grammar variant: cross-checked against the real object table,
//! `VERKEERSTEKEN_BORD` exists under hoofdgroep **`VW`**
//! (`5.02-Objectentabel-VW-VerkeersmaatregelenWeg.csv`, id 2638), not `IE`,
//! and NLCS has no hoofdgroep `WE` at all (`WE` is a *discipline* code,
//! "wegen", in `5.02_disciplines.csv`) — so `N-WE-IE-VERKEERSTEKEN_BORD_S`
//! is simply a **non-conformant, legacy layer name** from the user's own
//! pre-existing office DWG, not a second valid grammar. NLCS explicitly
//! permits such deviations (`docs/functionalspecification/5-2/4.md`,
//! section "VW Verkeerskunde Wegen": verkeersborden traditionally share one
//! layer per sign *category* rather than one per object type, and "Het
//! staat de gebruikers en softwareleveranciers vrij om elk bord op een
//! aparte laag te plaatsen conform de NLCS-laagnaamopbouw" — conformant
//! per-object layering is optional, not mandatory, for signs). The earlier
//! framing in this codebase (crediting these strings with a hidden 4-segment
//! grammar) was an unverified inference from too small a sample and has been
//! corrected — see `DEVELOPMENT_CONTEXT.md`.
//!
//! The previously-unresolved `X-XX-AL` checklist rule
//! (`docs/requirementssoftware/5-2/h/1.md`) is **unrelated** to this and must
//! not be conflated with it: it is not about layer-name string shape at all.
//! It validates the `status`/`discipline` *scope* columns an object-table row
//! itself carries (`object.rs`'s `status_scope`/`discipline_scope` fields,
//! columns 4/5 of an objectentabel) — confirmed against the real `AL`
//! (Algemeen) object table, where every row with `status_scope == "X"` also
//! has `discipline_scope == "XX"` (e.g. `TEKENBLAD`, `TITELBLOK`,
//! `VERWIJZING`, `LEGENDA` — generic, drawing-furniture-style objects that
//! apply regardless of status or discipline), and only `AL` rows use that
//! combination. See `conformance::check_al_scope_rule`.
//!
//! Parsing a normal layer name is not a naive hyphen-split: some real object
//! names contain a hyphen themselves (e.g.
//! `KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN`, a real child object in
//! `5.02-Objectentabel-VH-verhardingen.csv`), so the status and hoofdgroep
//! are stripped from the front against known code lists, and the variant is
//! stripped from the back against a known suffix list; whatever remains in
//! the middle is the object name verbatim. `parse` stays lenient (any
//! two-letter-or-more uppercase token is accepted as *a* hoofdgroep, matching
//! its existing behavior and tests) so it never silently changes meaning for
//! already-passing callers; [`parse_validated`] is the new, additive, strict
//! sibling that also rejects a hoofdgroep that isn't a real NLCS one —
//! exactly the check that would have caught `N-WE-IE-...` as non-conformant
//! instead of silently mis-decomposing it.

/// The six NLCS status codes (see `status.rs` — the opdracht's summary only
/// listed five, missing `X`).
pub const STATUS_CODES: [&str; 6] = ["N", "B", "V", "T", "X", "R"];

/// Object-type ("element") suffixes and text-height suffixes seen in the
/// real `element` column (`object.rs`), used to strip a variant off the end
/// of a layer name. `G` = geometrie, `S` = symbool, `A` = arcering
/// (hatching), `M` = maatvoering (dimensioning) — four distinct, independent
/// variants (confirmed with the user), each kept as its own entry here; `A`
/// is not a replacement for `M` or vice versa, they are just unevenly
/// represented in the real `element` column (see `object.rs`).
pub const VARIANT_SUFFIXES: [&str; 9] = [
    "G", "S", "A", "M", "T18", "T25", "T30", "T35", "T50", /* T70 below */
];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LayerName {
    pub status: String,
    pub hoofdgroep: String,
    pub object: String,
    pub variant: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LayerNameError {
    #[error("layer name '{0}' does not start with a known NLCS status code")]
    UnknownStatus(String),
    #[error("layer name '{0}' does not have a hoofdgroep after the status")]
    MissingHoofdgroep(String),
    #[error("layer name '{0}' has no object name left after status and hoofdgroep")]
    EmptyObject(String),
    #[error("layer name '{name}' names '{hoofdgroep}' as its hoofdgroep, which is not a real NLCS hoofdgroep (it may be a discipline code, or a non-conformant/legacy layer name)")]
    UnknownHoofdgroep { name: String, hoofdgroep: String },
}

impl LayerName {
    pub fn build(status: &str, hoofdgroep: &str, object: &str, variant: Option<&str>) -> Self {
        Self {
            status: status.to_string(),
            hoofdgroep: hoofdgroep.to_string(),
            object: object.to_string(),
            variant: variant.map(str::to_string),
        }
    }

    pub fn to_layer_string(&self) -> String {
        match &self.variant {
            Some(v) => format!("{}-{}-{}-{}", self.status, self.hoofdgroep, self.object, v),
            None => format!("{}-{}-{}", self.status, self.hoofdgroep, self.object),
        }
    }

    pub fn parse(name: &str) -> Result<Self, LayerNameError> {
        let (status, rest) = name
            .split_once('-')
            .ok_or_else(|| LayerNameError::UnknownStatus(name.to_string()))?;
        if !STATUS_CODES.contains(&status) {
            return Err(LayerNameError::UnknownStatus(name.to_string()));
        }

        let (hoofdgroep, rest) = rest
            .split_once('-')
            .ok_or_else(|| LayerNameError::MissingHoofdgroep(name.to_string()))?;
        if hoofdgroep.is_empty() || !hoofdgroep.chars().all(|c| c.is_ascii_uppercase()) {
            return Err(LayerNameError::MissingHoofdgroep(name.to_string()));
        }

        if rest.is_empty() {
            return Err(LayerNameError::EmptyObject(name.to_string()));
        }

        // Try to strip a known variant suffix off the end. "T70" is checked
        // separately from VARIANT_SUFFIXES because it was found in the real
        // data (see object.rs) after VARIANT_SUFFIXES was first written.
        let all_variants: Vec<&str> = VARIANT_SUFFIXES.iter().copied().chain(["T70"]).collect();
        for variant in &all_variants {
            if let Some(object) = rest.strip_suffix(&format!("-{variant}")) {
                if !object.is_empty() {
                    return Ok(Self {
                        status: status.to_string(),
                        hoofdgroep: hoofdgroep.to_string(),
                        object: object.to_string(),
                        variant: Some(variant.to_string()),
                    });
                }
            }
        }

        Ok(Self {
            status: status.to_string(),
            hoofdgroep: hoofdgroep.to_string(),
            object: rest.to_string(),
            variant: None,
        })
    }

    /// Like [`parse`](Self::parse), but additionally rejects a hoofdgroep
    /// that isn't a real one in `hoofdgroepen`. Use this when the caller
    /// cares whether a string is a genuinely NLCS-conformant layer name
    /// (e.g. the `eigen` symbol libraries) rather than just lenient-parseable.
    pub fn parse_validated(
        name: &str,
        hoofdgroepen: &crate::discipline::HoofdgroepTable,
    ) -> Result<Self, LayerNameError> {
        let layer = Self::parse(name)?;
        if hoofdgroepen.get(&layer.hoofdgroep).is_none() {
            return Err(LayerNameError::UnknownHoofdgroep {
                name: name.to_string(),
                hoofdgroep: layer.hoofdgroep,
            });
        }
        Ok(layer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_documented_example() {
        let layer = LayerName::build("B", "VH", "KANTOPSLUITING_OPSLUITBAND", Some("G"));
        assert_eq!(layer.to_layer_string(), "B-VH-KANTOPSLUITING_OPSLUITBAND-G");
    }

    #[test]
    fn round_trips_simple_names() {
        for (status, hoofdgroep, object, variant) in [
            ("N", "RI", "RIOOLBUIS", Some("G")),
            ("V", "KW", "BRUG", None),
            ("X", "AL", "TEKENBLAD_A0", Some("S")),
            ("R", "VH", "ASFALT", Some("T25")),
        ] {
            let built = LayerName::build(status, hoofdgroep, object, variant);
            let s = built.to_layer_string();
            let parsed = LayerName::parse(&s).unwrap();
            assert_eq!(parsed, built, "round-trip failed for {s}");
        }
    }

    #[test]
    fn arcering_and_maatvoering_round_trip_as_distinct_variants() {
        // -A (arcering/hatching) and -M (maatvoering/dimensioning) must each
        // round-trip to their own variant, never to each other.
        let arcering = LayerName::build("B", "VH", "GESLOTENVERHARDING_BENTONIET", Some("A"));
        let s = arcering.to_layer_string();
        assert_eq!(s, "B-VH-GESLOTENVERHARDING_BENTONIET-A");
        let parsed = LayerName::parse(&s).unwrap();
        assert_eq!(parsed.variant.as_deref(), Some("A"));
        assert_eq!(parsed, arcering);

        let maatvoering = LayerName::build("N", "ZZ", "(M)", Some("M"));
        let s = maatvoering.to_layer_string();
        assert_eq!(s, "N-ZZ-(M)-M");
        let parsed = LayerName::parse(&s).unwrap();
        assert_eq!(parsed.variant.as_deref(), Some("M"));
        assert_eq!(parsed, maatvoering);

        assert_ne!(arcering.variant, maatvoering.variant);
    }

    #[test]
    fn parses_object_name_that_itself_contains_a_hyphen() {
        // Real child object: id 2408 in 5.02-Objectentabel-VH-verhardingen.csv,
        // kind_van 2397 (KANTOPSLUITING_OPSLUITBAND).
        let s = "B-VH-KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN-G";
        let parsed = LayerName::parse(s).unwrap();
        assert_eq!(parsed.status, "B");
        assert_eq!(parsed.hoofdgroep, "VH");
        assert_eq!(parsed.object, "KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN");
        assert_eq!(parsed.variant.as_deref(), Some("G"));
    }

    #[test]
    fn rejects_unknown_status() {
        assert!(matches!(
            LayerName::parse("Q-VH-ASFALT-G"),
            Err(LayerNameError::UnknownStatus(_))
        ));
    }

    #[test]
    fn rejects_too_short_name() {
        assert!(LayerName::parse("B-VH").is_err());
        assert!(LayerName::parse("B").is_err());
    }

    fn hoofdgroepen() -> crate::discipline::HoofdgroepTable {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/publicatie/5.02_hoofdgroepen.csv"
        );
        crate::discipline::HoofdgroepTable::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn parse_lenient_still_misdecomposes_the_real_rvv_layer() {
        // Documents current, UNCHANGED lenient behavior for backward
        // compatibility: parse() alone cannot tell "WE" (a discipline) from
        // a real hoofdgroep, so it still absorbs the true hoofdgroep into
        // the object name. This is why parse_validated exists.
        let parsed = LayerName::parse("N-WE-IE-VERKEERSTEKEN_BORD_S").unwrap();
        assert_eq!(parsed.hoofdgroep, "WE");
        assert_eq!(parsed.object, "IE-VERKEERSTEKEN_BORD_S");
    }

    #[test]
    fn parse_validated_rejects_the_real_rvv_layers_as_non_conformant() {
        // Both real layer strings found in data/eigen/rvv_borden/catalog.csv.
        for s in [
            "N-WE-IE-VERKEERSTEKEN_BORD_S",
            "N-WE-VW-VERKEERSTEKEN_BORD_A-S-200",
            "N-WE-IE-VERKEERSTEKEN_BORD_KLEUR_WIT-S",
            "B-WE-VW-VERKEERSTEKEN_BORD_ONDERBORD-S-500",
        ] {
            let err = LayerName::parse_validated(s, &hoofdgroepen()).unwrap_err();
            assert!(
                matches!(&err, LayerNameError::UnknownHoofdgroep { hoofdgroep, .. } if hoofdgroep == "WE"),
                "expected UnknownHoofdgroep('WE') for {s}, got {err:?}"
            );
        }
    }

    #[test]
    fn parse_validated_accepts_the_real_correct_layer_for_verkeersteken_bord() {
        // VERKEERSTEKEN_BORD's real hoofdgroep is VW (id 2638 in
        // 5.02-Objectentabel-VW-VerkeersmaatregelenWeg.csv), not IE — the
        // conformant layer name looks like this, not like the RVV DWG's own.
        let s = "B-VW-VERKEERSTEKEN_BORD-S";
        let parsed = LayerName::parse_validated(s, &hoofdgroepen()).unwrap();
        assert_eq!(parsed.hoofdgroep, "VW");
        assert_eq!(parsed.object, "VERKEERSTEKEN_BORD");
        assert_eq!(parsed.variant.as_deref(), Some("S"));
    }

    #[test]
    fn parse_validated_still_accepts_ordinary_conformant_layers() {
        // Make sure the new validation doesn't regress any previously-valid shape.
        for s in [
            "B-VH-KANTOPSLUITING_OPSLUITBAND-G",
            "B-VH-KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN-G",
            "N-ZZ-(M)-M",
            "X-AL-TEKENBLAD",
        ] {
            assert!(
                LayerName::parse_validated(s, &hoofdgroepen()).is_ok(),
                "expected {s} to validate"
            );
        }
    }
}
