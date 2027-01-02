//! Build and parse NLCS layer names:
//! `{STATUS}[{SUBSTATUS}]-{DISCIPLINE}-{HOOFDGROEP}-{OBJECT}[-{VARIANT}[-{SCHAAL}]]`,
//! e.g. `N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G` or, with a
//! substatus and a scale, `N03-WE-VW-VERKEERSTEKEN_BORD_A-S-200`.
//!
//! **v0.7.0 — "Variant" and "Elementcode" un-conflated, after getting this
//! wrong twice.** v0.6.0 renamed this field from `variant` to `element`,
//! reasoning that `requirementscadmodels` §5.1.6 literally calls the
//! G/A/S/M/T** concept ELEMENT. That premise was correct, but the user
//! pointed out directly ("Elementcode G is niet goed") that in practice
//! these are two separate, parallel concepts for them: "Variant" (this
//! field — G/A/S/M/T18-T70) and a genuinely different "Elementcode" (the
//! Bovenaanzicht/Doorsnede/Niet-zichtbaar *view type* a drawn element has —
//! see the plugin's `weergave` field, which combines with this one: e.g.
//! `G` + Doorsnede = NLCS's real `GD` code). So this field is named
//! `variant` again, per explicit instruction, even though
//! `requirementscadmodels` itself calls the underlying concept ELEMENT —
//! that renaming direction turned out to not match how this is actually
//! used/talked about, so it's reverted rather than defended.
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
//! **SUBSTATUS and SCHAAL (v0.6.0), read from `requirementscadmodels`
//! §5.1.1/§5.1.5/§5.1.7, not assumed:**
//!
//! - §5.1.1 STATUS: *"De STATUS kan, indien nodig, worden voorzien van een
//!   SUBSTATUS in de vorm van een getal van 01-99"* (example: `N03`) — glued
//!   directly onto the status letter, no separator, so `substatus` is parsed
//!   from the *same* leading token as `status`, not a separate hyphen
//!   segment.
//! - §5.1.5 BEWERKING ("Aan ieder OBJECT of SUBOBJECT kan optioneel een
//!   BEWERKING worden toegevoegd") is, in the real NLCS object catalog,
//!   already baked into the *object's own name* where it applies (e.g.
//!   `KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN` is itself a child row in
//!   `5.02-Objectentabel-VH-verhardingen.csv`, not something this plugin
//!   assembles) — so there is no separate `bewerking` field here; it lives
//!   inside `object`, as it already did before this section was read
//!   properly.
//! - §5.1.7 SCHAAL: *"Aan het ELEMENT kan bij arcering (A), symbool (S),
//!   tekst (T), maatvoering (M) en bepaalde lijntypen optioneel een SCHAAL
//!   worden toegevoegd"* — a second, purely-numeric segment chained after
//!   the variant (e.g. `N-WE-AM-AS-T25-1000` in the spec's own example). This
//!   is not hypothetical for this project's own data: two real RVV layers in
//!   `data/eigen/rvv_borden/catalog.csv` — `N-WE-VW-VERKEERSTEKEN_BORD_A-S-200`
//!   and `B-WE-VW-VERKEERSTEKEN_BORD_ONDERBORD-S-500` — have exactly this
//!   shape. Before this correction, `parse` had no concept of SCHAAL and
//!   swallowed the whole `-S-200`/`-S-500` tail into `object`, silently
//!   misparsing both (see `parse_validated_accepts_the_real_rvv_layers_as_conformant`,
//!   corrected alongside this).
//!
//! **"Elementcode" (v0.7.0) is a plugin-side concept, not a `LayerName`
//! field.** It is the Bovenaanzicht/Doorsnede/Niet-zichtbaar *view type*
//! §5.1.6 ELEMENT's own tables describe — e.g. `G` (bovenaanzicht,
//! default), `GD` (Geometrie in Doorsnede), `GN` (Geometrie Niet
//! zichtbaar). Rather than add a second field here, the plugin computes the
//! *combined* code (`G`+Doorsnede → `"GD"`) before calling [`build`](Self::build),
//! so this module only ever sees one flat variant string — consistent with
//! how the real layer-name string itself has no separate segment for it
//! either. `VARIANT_SUFFIXES` below includes the combined `GD`/`AD`/`SD`/
//! `GN`/`SN` codes for exactly this reason: `parse` must still recognize
//! them when decomposing a real layer name that used one.
//!
//! Parsing a normal layer name is not a naive hyphen-split: some real object
//! names contain a hyphen themselves (e.g.
//! `KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN`, a real child object in
//! `5.02-Objectentabel-VH-verhardingen.csv`), so status/discipline/hoofdgroep
//! are stripped from the front positionally (lenient: any two-letter-or-more
//! uppercase token is accepted as *a* discipline or hoofdgroep, matching the
//! pre-correction behavior for hoofdgroep so it never silently changes
//! meaning for already-passing callers), and variant/schaal are stripped
//! from the back by first trying the two-segment `-{variant}-{digits}` shape
//! (more specific) and only then the one-segment `-{variant}` shape; whatever
//! remains in the middle is the object name verbatim. [`parse_validated`] is
//! the additive, strict sibling that also rejects a discipline or hoofdgroep
//! that isn't a real NLCS one.

/// The six NLCS status codes (see `status.rs` — the opdracht's summary only
/// listed five, missing `X`).
pub const STATUS_CODES: [&str; 6] = ["N", "B", "V", "T", "X", "R"];

/// Object-type ("variant") suffixes and text-height suffixes seen in the
/// real `element` column (`object.rs`), used to strip a variant off the end
/// of a layer name. `G` = geometrie, `S` = symbool, `A` = arcering
/// (hatching), `M` = maatvoering (dimensioning) — four distinct, independent
/// variants (confirmed with the user), each kept as its own entry here; `A`
/// is not a replacement for `M` or vice versa, they are just unevenly
/// represented in the real `element` column (see `object.rs`). `V`
/// (Vlakvulling) and `O` (Oppervlak) are the two remaining plain
/// "bovenaanzicht" codes from `requirementscadmodels` §5.1.6's own table,
/// not yet exposed through the plugin UI but real NLCS codes all the same.
/// `GD`/`AD`/`SD` (Geometrie/Arcering/Symbool in Doorsnede) and `GN`/`SN`
/// (idem, Niet zichtbaar) are the plugin-side "Elementcode" view-type
/// combined with a base variant — see the module doc comment's "Elementcode"
/// section for why those live here as flat strings rather than as a second
/// `LayerName` field.
pub const VARIANT_SUFFIXES: [&str; 16] = [
    "G", "S", "A", "M", "V", "O", "GD", "AD", "SD", "GN", "SN", "T18", "T25", "T30", "T35",
    "T50", /* T70 below */
];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LayerName {
    pub status: String,
    /// `requirementscadmodels` §5.1.1: *"De STATUS kan, indien nodig, worden
    /// voorzien van een SUBSTATUS in de vorm van een getal van 01-99"*
    /// (e.g. `N03`) — glued directly onto `status` with no separator when
    /// present, so it is parsed from the same leading token, not a separate
    /// hyphen segment. `None` means no substatus was given, matching the
    /// vast majority of real layer names.
    pub substatus: Option<u8>,
    pub discipline: String,
    pub hoofdgroep: String,
    pub object: String,
    /// The G/A/S/M/T** suffix — what `requirementscadmodels` §5.1.6 calls
    /// ELEMENT, but named `variant` here per explicit instruction after a
    /// v0.6.0 rename to `element` turned out to conflate two things the
    /// user treats as separate (see the module doc comment's "Elementcode"
    /// section).
    pub variant: Option<String>,
    /// NLCS's own SCHAAL code (§5.1.7): a purely-numeric segment that may
    /// only be present when `variant` also is. `None` for the large
    /// majority of layers that don't need one.
    pub schaal: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LayerNameError {
    #[error("layer name '{0}' does not start with a known NLCS status code")]
    UnknownStatus(String),
    #[error(
        "layer name '{name}' has a substatus '{raw}' that is not a two-digit number from 01-99"
    )]
    InvalidSubstatus { name: String, raw: String },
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
    #[allow(clippy::too_many_arguments)]
    pub fn build(
        status: &str,
        substatus: Option<u8>,
        discipline: &str,
        hoofdgroep: &str,
        object: &str,
        variant: Option<&str>,
        schaal: Option<&str>,
    ) -> Self {
        Self {
            status: status.to_string(),
            substatus,
            discipline: discipline.to_string(),
            hoofdgroep: hoofdgroep.to_string(),
            object: object.to_string(),
            variant: variant.map(str::to_string),
            schaal: schaal.map(str::to_string),
        }
    }

    pub fn to_layer_string(&self) -> String {
        let status = match self.substatus {
            Some(n) => format!("{}{n:02}", self.status),
            None => self.status.clone(),
        };
        match (&self.variant, &self.schaal) {
            (Some(v), Some(s)) => format!(
                "{status}-{}-{}-{}-{v}-{s}",
                self.discipline, self.hoofdgroep, self.object
            ),
            (Some(v), None) => format!(
                "{status}-{}-{}-{}-{v}",
                self.discipline, self.hoofdgroep, self.object
            ),
            (None, _) => format!(
                "{status}-{}-{}-{}",
                self.discipline, self.hoofdgroep, self.object
            ),
        }
    }

    pub fn parse(name: &str) -> Result<Self, LayerNameError> {
        let (status_token, rest) = name
            .split_once('-')
            .ok_or_else(|| LayerNameError::UnknownStatus(name.to_string()))?;
        // The substatus (§5.1.1) is glued onto the status letter itself
        // ("N03"), not hyphen-separated, so it has to be split off the same
        // token rather than read as its own segment.
        let (status, substatus) = if STATUS_CODES.contains(&status_token) {
            (status_token, None)
        } else if status_token.len() == 3 {
            let (letter, digits) = status_token.split_at(1);
            if STATUS_CODES.contains(&letter) && digits.chars().all(|c| c.is_ascii_digit()) {
                let n: u8 = digits.parse().unwrap_or(0);
                if n == 0 {
                    return Err(LayerNameError::InvalidSubstatus {
                        name: name.to_string(),
                        raw: status_token.to_string(),
                    });
                }
                (letter, Some(n))
            } else {
                return Err(LayerNameError::UnknownStatus(name.to_string()));
            }
        } else {
            return Err(LayerNameError::UnknownStatus(name.to_string()));
        };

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

        let base = Self {
            status: status.to_string(),
            substatus,
            discipline: discipline.to_string(),
            hoofdgroep: hoofdgroep.to_string(),
            object: String::new(),
            variant: None,
            schaal: None,
        };

        // "T70" is checked separately from VARIANT_SUFFIXES because it was
        // found in the real data (see object.rs) after VARIANT_SUFFIXES was
        // first written.
        let all_variants: Vec<&str> = VARIANT_SUFFIXES.iter().copied().chain(["T70"]).collect();

        // Try the more specific two-segment "-{variant}-{digits}" shape
        // first (§5.1.7 SCHAAL) — e.g. the real
        // `N-WE-VW-VERKEERSTEKEN_BORD_A-S-200` — before falling back to a
        // bare variant with no schaal, so a trailing scale number is never
        // left stuck inside `object`.
        for variant in &all_variants {
            let marker = format!("-{variant}-");
            if let Some(idx) = rest.rfind(&marker) {
                let object_part = &rest[..idx];
                let schaal_part = &rest[idx + marker.len()..];
                if !object_part.is_empty()
                    && !schaal_part.is_empty()
                    && schaal_part.chars().all(|c| c.is_ascii_digit())
                {
                    return Ok(Self {
                        object: object_part.to_string(),
                        variant: Some(variant.to_string()),
                        schaal: Some(schaal_part.to_string()),
                        ..base
                    });
                }
            }
        }

        // Then a bare trailing variant, no schaal.
        for variant in &all_variants {
            if let Some(object) = rest.strip_suffix(&format!("-{variant}")) {
                if !object.is_empty() {
                    return Ok(Self {
                        object: object.to_string(),
                        variant: Some(variant.to_string()),
                        ..base
                    });
                }
            }
        }

        Ok(Self {
            object: rest.to_string(),
            ..base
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

/// `M-200`: wat er voor de schaal staat, en de schaal (§5.1.7).
pub fn splits_schaal(tekst: &str) -> Option<(&str, &str)> {
    let (voor, schaal) = tekst.rsplit_once('-')?;
    let getal = !schaal.is_empty() && schaal.chars().all(|c| c.is_ascii_digit());
    getal.then_some((voor, schaal))
}

/// De laagnaam zonder schaal. Afspraken over een laag gelden voor elke schaal.
pub fn zonder_schaal(laagnaam: &str) -> &str {
    splits_schaal(laagnaam).map_or(laagnaam, |(voor, _)| voor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schaal_van_de_laagnaam_af() {
        assert_eq!(zonder_schaal("N-WE-VH-GOOT-S-200"), "N-WE-VH-GOOT-S");
        assert_eq!(zonder_schaal("N-WE-VH-GOOT_100X200-G"), "N-WE-VH-GOOT_100X200-G");
        assert_eq!(splits_schaal("M-"), None);
    }

    #[test]
    fn builds_the_documented_example() {
        let layer = LayerName::build(
            "B",
            None,
            "WE",
            "VH",
            "KANTOPSLUITING_OPSLUITBAND",
            Some("G"),
            None,
        );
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
            None,
            "WE",
            "VH",
            "KANTOPSLUITING_TROTTOIRBAND_130X150_250",
            Some("G"),
            None,
        );
        let s = built.to_layer_string();
        assert_eq!(s, "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G");
        let parsed = LayerName::parse(&s).unwrap();
        assert_eq!(parsed, built);
        assert_eq!(parsed.status, "N");
        assert_eq!(parsed.substatus, None);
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
            let built =
                LayerName::build(status, None, discipline, hoofdgroep, object, variant, None);
            let s = built.to_layer_string();
            let parsed = LayerName::parse(&s).unwrap();
            assert_eq!(parsed, built, "round-trip failed for {s}");
        }
    }

    /// Per `requirementscadmodels` §5.1.1, a substatus is glued directly
    /// onto the status letter ("N03"), not hyphen-separated — must still
    /// round-trip through both `build`/`to_layer_string` and `parse`.
    #[test]
    fn substatus_round_trips_glued_onto_the_status_letter() {
        let built = LayerName::build(
            "N",
            Some(3),
            "WE",
            "VH",
            "KANTOPSLUITING_OPSLUITBAND",
            Some("G"),
            None,
        );
        let s = built.to_layer_string();
        assert_eq!(s, "N03-WE-VH-KANTOPSLUITING_OPSLUITBAND-G");
        let parsed = LayerName::parse(&s).unwrap();
        assert_eq!(parsed, built);
        assert_eq!(parsed.status, "N");
        assert_eq!(parsed.substatus, Some(3));
    }

    #[test]
    fn substatus_00_is_rejected_substatus_99_is_accepted() {
        // The spec gives the range as 01-99 explicitly - 00 is not a valid
        // substatus even though it parses as two digits.
        assert!(matches!(
            LayerName::parse("N00-WE-VH-ASFALT-G"),
            Err(LayerNameError::InvalidSubstatus { .. })
        ));
        let parsed = LayerName::parse("N99-WE-VH-ASFALT-G").unwrap();
        assert_eq!(parsed.substatus, Some(99));
    }

    /// `requirementscadmodels` §5.1.7: SCHAAL is a second, purely-numeric
    /// segment that may only follow an ELEMENT - e.g. the spec's own
    /// example shape, mirrored here with real NLCS codes.
    #[test]
    fn schaal_round_trips_after_a_variant() {
        let built = LayerName::build(
            "N",
            None,
            "WE",
            "VW",
            "VERKEERSTEKEN_BORD_A",
            Some("S"),
            Some("200"),
        );
        let s = built.to_layer_string();
        assert_eq!(s, "N-WE-VW-VERKEERSTEKEN_BORD_A-S-200");
        let parsed = LayerName::parse(&s).unwrap();
        assert_eq!(parsed, built);
        assert_eq!(parsed.object, "VERKEERSTEKEN_BORD_A");
        assert_eq!(parsed.variant.as_deref(), Some("S"));
        assert_eq!(parsed.schaal.as_deref(), Some("200"));
    }

    #[test]
    fn arcering_and_maatvoering_round_trip_as_distinct_variants() {
        // -A (arcering/hatching) and -M (maatvoering/dimensioning) must each
        // round-trip to their own variant, never to each other.
        let arcering = LayerName::build(
            "B",
            None,
            "WE",
            "VH",
            "GESLOTENVERHARDING_BENTONIET",
            Some("A"),
            None,
        );
        let s = arcering.to_layer_string();
        assert_eq!(s, "B-WE-VH-GESLOTENVERHARDING_BENTONIET-A");
        let parsed = LayerName::parse(&s).unwrap();
        assert_eq!(parsed.variant.as_deref(), Some("A"));
        assert_eq!(parsed, arcering);

        let maatvoering = LayerName::build("N", None, "WE", "ZZ", "(M)", Some("M"), None);
        let s = maatvoering.to_layer_string();
        assert_eq!(s, "N-WE-ZZ-(M)-M");
        let parsed = LayerName::parse(&s).unwrap();
        assert_eq!(parsed.variant.as_deref(), Some("M"));
        assert_eq!(parsed, maatvoering);

        assert_ne!(arcering.variant, maatvoering.variant);
    }

    /// The plugin-side "Elementcode" (Doorsnede/Niet-zichtbaar) combines
    /// with a base variant into one of §5.1.6's own combined codes (`GD`,
    /// `AD`, `SD`, `GN`, `SN`) before reaching `LayerName` at all — this
    /// module just needs to parse the result back correctly, the same way
    /// it parses a plain `G`/`A`/`S`.
    #[test]
    fn combined_doorsnede_and_niet_zichtbaar_variants_round_trip() {
        for combined in ["GD", "AD", "SD", "GN", "SN"] {
            let built = LayerName::build(
                "N",
                None,
                "WE",
                "VH",
                "KANTOPSLUITING_OPSLUITBAND",
                Some(combined),
                None,
            );
            let s = built.to_layer_string();
            assert_eq!(s, format!("N-WE-VH-KANTOPSLUITING_OPSLUITBAND-{combined}"));
            let parsed = LayerName::parse(&s).unwrap();
            assert_eq!(parsed, built, "round-trip failed for {s}");
            assert_eq!(parsed.variant.as_deref(), Some(combined));
        }
    }

    /// `V` (Vlakvulling) and `O` (Oppervlak) are real, independent
    /// `requirementscadmodels` §5.1.6 "bovenaanzicht" codes, not aliases of
    /// `A` (Arcering) — confirmed against the spec's own table before
    /// adding them, not assumed.
    #[test]
    fn vlakvulling_and_oppervlak_round_trip_as_their_own_variants() {
        for v in ["V", "O"] {
            let built = LayerName::build("N", None, "WE", "VH", "ASFALT", Some(v), None);
            let s = built.to_layer_string();
            let parsed = LayerName::parse(&s).unwrap();
            assert_eq!(parsed.variant.as_deref(), Some(v));
            assert_eq!(parsed, built);
        }
    }

    #[test]
    fn parses_object_name_that_itself_contains_a_hyphen() {
        // Real child object: id 2408 in 5.02-Objectentabel-VH-verhardingen.csv,
        // kind_van 2397 (KANTOPSLUITING_OPSLUITBAND). The hyphenated
        // "-OPNIEUW STELLEN" suffix is `requirementscadmodels` §5.1.5's
        // BEWERKING, already baked into this real child object's own name
        // in the NLCS object catalog - not a separate field this module
        // parses out (see the module doc comment).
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
            "/../../data/nlcs/tabellen/disciplines-5-2.csv"
        );
        crate::discipline::DisciplineTable::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    fn hoofdgroepen() -> crate::discipline::HoofdgroepTable {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/hoofdgroepen-5-2.csv"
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
        //
        // The two "-S-200"/"-S-500" cases are themselves a second
        // correction (v0.6.0): before SCHAAL (§5.1.7) was modeled, these
        // were misparsed as a bare object with no variant at all, the whole
        // "-S-200"/"-S-500" tail swallowed into `object` — see the module
        // doc comment.
        for (s, discipline, hoofdgroep, object, variant, schaal) in [
            (
                "N-WE-IE-VERKEERSTEKEN_BORD_S",
                "WE",
                "IE",
                "VERKEERSTEKEN_BORD_S",
                None,
                None,
            ),
            (
                "N-WE-VW-VERKEERSTEKEN_BORD_A-S-200",
                "WE",
                "VW",
                "VERKEERSTEKEN_BORD_A",
                Some("S"),
                Some("200"),
            ),
            (
                "N-WE-IE-VERKEERSTEKEN_BORD_KLEUR_WIT-S",
                "WE",
                "IE",
                "VERKEERSTEKEN_BORD_KLEUR_WIT",
                Some("S"),
                None,
            ),
            (
                "B-WE-VW-VERKEERSTEKEN_BORD_ONDERBORD-S-500",
                "WE",
                "VW",
                "VERKEERSTEKEN_BORD_ONDERBORD",
                Some("S"),
                Some("500"),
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
            assert_eq!(parsed.schaal.as_deref(), schaal, "schaal mismatch for {s}");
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
