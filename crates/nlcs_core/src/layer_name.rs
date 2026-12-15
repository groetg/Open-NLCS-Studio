//! Build and parse NLCS layer names:
//! `{STATUS}-{DISCIPLINE}-{HOOFDGROEP}-{OBJECT}[-{VARIANT}]`, e.g.
//! `N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G`.
//!
//! **Corrected grammar (v0.5.0) — this project previously got this wrong.**
//! An earlier round concluded DISCIPLINE was not a real layer-name segment,
//! based on `functionalspecification`'s "Objectgerichte laagnamen" section
//! (`https://nl-digigo.github.io/NLCS/functionalspecification/reviewversies/CR-NLCS_functionalspecification-20241017.html`),
//! which is simply silent on discipline — not an explicit statement that no
//! discipline segment exists. The real grammar is spelled out in a
//! different, more detailed document,
//! `https://nl-digigo.github.io/NLCS/requirementscadmodels/reviewversies/CR-NLCS_requirementscadmodels-20241017.html`
//! ("DISCIPLINE in NLCS Layer-Naming Structure"): "Laagnamen worden
//! opgebouwd uit deelcodes, afkomstig uit verschillende, gestandaardiseerde
//! tabellen in een vaste volgorde", sequence **STATUS – DISCIPLINE –
//! HOOFDGROEP – OBJECT – [SUBOBJECT] – [BEWERKING] – ELEMENT – [SCHAAL]** —
//! DISCIPLINE is a literal, non-optional segment, positioned right after
//! STATUS. Confirmed against two independent real examples from the user's
//! own drawings, not just the spec text: `N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G`
//! and the `RVV_borden.dwg` layers below.
//!
//! This reverses the earlier "non-conformant legacy layer name" conclusion
//! about `RVV_borden.dwg` (`data/eigen/rvv_borden/catalog.csv`): strings
//! like `N-WE-IE-VERKEERSTEKEN_BORD_S` are **fully conformant** — `N`=status,
//! `WE`=discipline ("wegen", a real code in `5.02_disciplines.csv`),
//! `IE`=hoofdgroep, `VERKEERSTEKEN_BORD_S`=object (the `_S` is joined with an
//! underscore, not a hyphen, so it is not a separate variant segment here —
//! contrast `N-WE-IE-VERKEERSTEKEN_BORD_KLEUR_WIT-S`, a different real
//! catalog entry, where a hyphenated `-S` *is* stripped as the variant). The
//! earlier framing (treating the 4-segment shape as
//! non-conformant because `VERKEERSTEKEN_BORD`'s hoofdgroep in the object
//! table is `VW`, not `IE`) mis-attributed a real, valid discipline segment
//! to a hoofdgroep mismatch. See `eigen.rs` for the corrected analysis.
//!
//! The `X-XX-AL` rule is a separate, narrower constraint that remains
//! correct and unaffected by this correction: discipline `XX` ("onafhankelijk
//! van discipline") may only combine with hoofdgroep `AL`, and conversely
//! `AL` may only combine with status `X` and discipline `XX` — per the same
//! `requirementscadmodels` document: *"De DISCIPLINE 'XX' mag alleen worden
//! toegepast in combinatie met de hoofdgroep 'AL'"* / *"De HOOFDGROEP 'AL'
//! mag alleen worden toegepast in combinatie met de STATUS 'X' en DISCIPLINE
//! 'XX'"*. This is about which *combinations* are valid, not about layer-name
//! string shape, and is additionally confirmed against the real `AL`
//! (Algemeen) object table's own `status_scope`/`discipline_scope` columns
//! (`object.rs`) — see `conformance::check_al_scope_rule`.
//!
//! Parsing a normal layer name is not a naive hyphen-split: some real object
//! names contain a hyphen themselves (e.g.
//! `KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN`, a real child object in
//! `5.02-Objectentabel-VH-verhardingen.csv`), so status/discipline/hoofdgroep
//! are stripped from the front positionally (lenient: any two-letter-or-more
//! uppercase token is accepted as *a* discipline or hoofdgroep, matching the
//! pre-correction behavior for hoofdgroep so it never silently changes
//! meaning for already-passing callers), and the variant is stripped from
//! the back against a known suffix list; whatever remains in the middle is
//! the object name verbatim. [`parse_validated`] is the additive, strict
//! sibling that also rejects a discipline or hoofdgroep that isn't a real
//! NLCS one.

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
    pub discipline: String,
    pub hoofdgroep: String,
    pub object: String,
    pub variant: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LayerNameError {
    #[error("layer name '{0}' does not start with a known NLCS status code")]
    UnknownStatus(String),
    #[error("layer name '{0}' does not have a discipline after the status")]
    MissingDiscipline(String),
    #[error("layer name '{0}' does not have a hoofdgroep after the discipline")]
    MissingHoofdgroep(String),
    #[error("layer name '{0}' has no object name left after status, discipline and hoofdgroep")]
    EmptyObject(String),
    #[error("layer name '{name}' names '{discipline}' as its discipline, which is not a real NLCS discipline code")]
    UnknownDiscipline { name: String, discipline: String },
    #[error("layer name '{name}' names '{hoofdgroep}' as its hoofdgroep, which is not a real NLCS hoofdgroep")]
    UnknownHoofdgroep { name: String, hoofdgroep: String },
}

impl LayerName {
    pub fn build(
        status: &str,
        discipline: &str,
        hoofdgroep: &str,
        object: &str,
        variant: Option<&str>,
    ) -> Self {
        Self {
            status: status.to_string(),
            discipline: discipline.to_string(),
            hoofdgroep: hoofdgroep.to_string(),
            object: object.to_string(),
            variant: variant.map(str::to_string),
        }
    }

    pub fn to_layer_string(&self) -> String {
        match &self.variant {
            Some(v) => format!(
                "{}-{}-{}-{}-{}",
                self.status, self.discipline, self.hoofdgroep, self.object, v
            ),
            None => format!(
                "{}-{}-{}-{}",
                self.status, self.discipline, self.hoofdgroep, self.object
            ),
        }
    }

    pub fn parse(name: &str) -> Result<Self, LayerNameError> {
        let (status, rest) = name
            .split_once('-')
            .ok_or_else(|| LayerNameError::UnknownStatus(name.to_string()))?;
        if !STATUS_CODES.contains(&status) {
            return Err(LayerNameError::UnknownStatus(name.to_string()));
        }

        let (discipline, rest) = rest
            .split_once('-')
            .ok_or_else(|| LayerNameError::MissingDiscipline(name.to_string()))?;
        if discipline.is_empty() || !discipline.chars().all(|c| c.is_ascii_uppercase()) {
            return Err(LayerNameError::MissingDiscipline(name.to_string()));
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
                        discipline: discipline.to_string(),
                        hoofdgroep: hoofdgroep.to_string(),
                        object: object.to_string(),
                        variant: Some(variant.to_string()),
                    });
                }
            }
        }

        Ok(Self {
            status: status.to_string(),
            discipline: discipline.to_string(),
            hoofdgroep: hoofdgroep.to_string(),
            object: rest.to_string(),
            variant: None,
        })
    }

    /// Like [`parse`](Self::parse), but additionally rejects a discipline or
    /// hoofdgroep that isn't a real one in `disciplines`/`hoofdgroepen`. Use
    /// this when the caller cares whether a string is a genuinely
    /// NLCS-conformant layer name (e.g. the `eigen` symbol libraries) rather
    /// than just lenient-parseable. Deliberately does NOT enforce the
    /// `X-XX-AL` pairing rule (discipline `XX`/hoofdgroep `AL` must combine
    /// with each other and with status `X`) — that is a different kind of
    /// check, about whether a *combination* is valid, not whether each
    /// segment individually names a real code; see
    /// `conformance::check_al_scope_rule` for that, and the OCS plugin's
    /// `create_layer` for where it's enforced at layer-creation time.
    pub fn parse_validated(
        name: &str,
        disciplines: &crate::discipline::DisciplineTable,
        hoofdgroepen: &crate::discipline::HoofdgroepTable,
    ) -> Result<Self, LayerNameError> {
        let layer = Self::parse(name)?;
        if disciplines.get(&layer.discipline).is_none() {
            return Err(LayerNameError::UnknownDiscipline {
                name: name.to_string(),
                discipline: layer.discipline,
            });
        }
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
        let layer = LayerName::build("B", "WE", "VH", "KANTOPSLUITING_OPSLUITBAND", Some("G"));
        assert_eq!(
            layer.to_layer_string(),
            "B-WE-VH-KANTOPSLUITING_OPSLUITBAND-G"
        );
    }

    /// The user's own real example, given verbatim while resolving the
    /// discipline-grammar question: "Een concreet voorbeeld van een
    /// laagnaam uit een willekeurige tekening:
    /// N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G. Het is dus Status
    /// - Discipline - Hoofdgroep." Must both build and parse correctly.
    #[test]
    fn builds_and_parses_the_users_own_real_example() {
        let built = LayerName::build(
            "N",
            "WE",
            "VH",
            "KANTOPSLUITING_TROTTOIRBAND_130X150_250",
            Some("G"),
        );
        let s = built.to_layer_string();
        assert_eq!(s, "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G");
        let parsed = LayerName::parse(&s).unwrap();
        assert_eq!(parsed, built);
        assert_eq!(parsed.status, "N");
        assert_eq!(parsed.discipline, "WE");
        assert_eq!(parsed.hoofdgroep, "VH");
        assert_eq!(parsed.object, "KANTOPSLUITING_TROTTOIRBAND_130X150_250");
        assert_eq!(parsed.variant.as_deref(), Some("G"));
    }

    #[test]
    fn round_trips_simple_names() {
        for (status, discipline, hoofdgroep, object, variant) in [
            ("N", "WE", "RI", "RIOOLBUIS", Some("G")),
            ("V", "WA", "KW", "BRUG", None),
            ("X", "XX", "AL", "TEKENBLAD_A0", Some("S")),
            ("R", "WE", "VH", "ASFALT", Some("T25")),
        ] {
            let built = LayerName::build(status, discipline, hoofdgroep, object, variant);
            let s = built.to_layer_string();
            let parsed = LayerName::parse(&s).unwrap();
            assert_eq!(parsed, built, "round-trip failed for {s}");
        }
    }

    #[test]
    fn arcering_and_maatvoering_round_trip_as_distinct_variants() {
        // -A (arcering/hatching) and -M (maatvoering/dimensioning) must each
        // round-trip to their own variant, never to each other.
        let arcering = LayerName::build("B", "WE", "VH", "GESLOTENVERHARDING_BENTONIET", Some("A"));
        let s = arcering.to_layer_string();
        assert_eq!(s, "B-WE-VH-GESLOTENVERHARDING_BENTONIET-A");
        let parsed = LayerName::parse(&s).unwrap();
        assert_eq!(parsed.variant.as_deref(), Some("A"));
        assert_eq!(parsed, arcering);

        let maatvoering = LayerName::build("N", "WE", "ZZ", "(M)", Some("M"));
        let s = maatvoering.to_layer_string();
        assert_eq!(s, "N-WE-ZZ-(M)-M");
        let parsed = LayerName::parse(&s).unwrap();
        assert_eq!(parsed.variant.as_deref(), Some("M"));
        assert_eq!(parsed, maatvoering);

        assert_ne!(arcering.variant, maatvoering.variant);
    }

    #[test]
    fn parses_object_name_that_itself_contains_a_hyphen() {
        // Real child object: id 2408 in 5.02-Objectentabel-VH-verhardingen.csv,
        // kind_van 2397 (KANTOPSLUITING_OPSLUITBAND).
        let s = "B-WE-VH-KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN-G";
        let parsed = LayerName::parse(s).unwrap();
        assert_eq!(parsed.status, "B");
        assert_eq!(parsed.discipline, "WE");
        assert_eq!(parsed.hoofdgroep, "VH");
        assert_eq!(parsed.object, "KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN");
        assert_eq!(parsed.variant.as_deref(), Some("G"));
    }

    #[test]
    fn rejects_unknown_status() {
        assert!(matches!(
            LayerName::parse("Q-WE-VH-ASFALT-G"),
            Err(LayerNameError::UnknownStatus(_))
        ));
    }

    #[test]
    fn rejects_too_short_name() {
        assert!(LayerName::parse("B-WE-VH").is_err());
        assert!(LayerName::parse("B-WE").is_err());
        assert!(LayerName::parse("B").is_err());
    }

    fn disciplines() -> crate::discipline::DisciplineTable {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/publicatie/5.02_disciplines.csv"
        );
        crate::discipline::DisciplineTable::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    fn hoofdgroepen() -> crate::discipline::HoofdgroepTable {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/publicatie/5.02_hoofdgroepen.csv"
        );
        crate::discipline::HoofdgroepTable::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn parses_the_real_rvv_layer_correctly_now_that_discipline_is_a_real_segment() {
        // Corrected finding (v0.5.0): this is a fully conformant 4-segment
        // layer name, not a misdecomposed 3-segment one — see the module
        // doc comment for how that was resolved. Object is
        // "VERKEERSTEKEN_BORD_S" with no separate variant: the trailing "_S"
        // is joined with an underscore, not a hyphen, so the variant-suffix
        // stripping (which only matches "-G"/"-S"/.../"-T70") does not
        // apply — contrast the hyphenated case below.
        let parsed = LayerName::parse("N-WE-IE-VERKEERSTEKEN_BORD_S").unwrap();
        assert_eq!(parsed.status, "N");
        assert_eq!(parsed.discipline, "WE");
        assert_eq!(parsed.hoofdgroep, "IE");
        assert_eq!(parsed.object, "VERKEERSTEKEN_BORD_S");
        assert_eq!(parsed.variant, None);
    }

    #[test]
    fn parse_validated_accepts_the_real_rvv_layers_as_conformant() {
        // All four real layer strings found in
        // data/eigen/rvv_borden/catalog.csv (confirmed via the catalog
        // itself: every one of its 602 entries uses discipline "WE", with
        // hoofdgroep "IE" or "VW" — see eigen.rs). Corrected from the
        // earlier (wrong) conclusion that these were non-conformant.
        for (s, discipline, hoofdgroep, object, variant) in [
            (
                "N-WE-IE-VERKEERSTEKEN_BORD_S",
                "WE",
                "IE",
                "VERKEERSTEKEN_BORD_S",
                None,
            ),
            (
                "N-WE-VW-VERKEERSTEKEN_BORD_A-S-200",
                "WE",
                "VW",
                "VERKEERSTEKEN_BORD_A-S-200",
                None,
            ),
            (
                "N-WE-IE-VERKEERSTEKEN_BORD_KLEUR_WIT-S",
                "WE",
                "IE",
                "VERKEERSTEKEN_BORD_KLEUR_WIT",
                Some("S"),
            ),
            (
                "B-WE-VW-VERKEERSTEKEN_BORD_ONDERBORD-S-500",
                "WE",
                "VW",
                "VERKEERSTEKEN_BORD_ONDERBORD-S-500",
                None,
            ),
        ] {
            let parsed = LayerName::parse_validated(s, &disciplines(), &hoofdgroepen())
                .unwrap_or_else(|e| panic!("expected {s} to validate, got {e:?}"));
            assert_eq!(parsed.discipline, discipline, "discipline mismatch for {s}");
            assert_eq!(parsed.hoofdgroep, hoofdgroep, "hoofdgroep mismatch for {s}");
            assert_eq!(parsed.object, object, "object mismatch for {s}");
            assert_eq!(
                parsed.variant.as_deref(),
                variant,
                "variant mismatch for {s}"
            );
        }
    }

    #[test]
    fn parse_validated_rejects_an_unknown_discipline_code() {
        // "ZZ" is a real hoofdgroep ("Diversen") but not one of the 10 real
        // discipline codes in 5.02_disciplines.csv — using it as a
        // discipline must be rejected, same as an unknown hoofdgroep is.
        let err = LayerName::parse_validated("N-ZZ-VH-ASFALT-G", &disciplines(), &hoofdgroepen())
            .unwrap_err();
        assert!(
            matches!(&err, LayerNameError::UnknownDiscipline { discipline, .. } if discipline == "ZZ"),
            "expected UnknownDiscipline('ZZ'), got {err:?}"
        );
    }

    #[test]
    fn parse_validated_still_accepts_ordinary_conformant_layers() {
        // Make sure the corrected grammar doesn't regress any previously-valid shape.
        for s in [
            "B-WE-VH-KANTOPSLUITING_OPSLUITBAND-G",
            "B-WE-VH-KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN-G",
            "N-WE-ZZ-(M)-M",
            "X-XX-AL-TEKENBLAD",
        ] {
            assert!(
                LayerName::parse_validated(s, &disciplines(), &hoofdgroepen()).is_ok(),
                "expected {s} to validate"
            );
        }
    }
}
