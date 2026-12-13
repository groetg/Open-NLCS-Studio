//! Build and parse NLCS layer names: `{STATUS}-{HOOFDGROEP}-{OBJECT}[-{VARIANT}]`,
//! e.g. `B-VH-KANTOPSLUITING_OPSLUITBAND-G`.
//!
//! Parsing is not a naive hyphen-split: some real object names contain a
//! hyphen themselves (e.g. `KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN`, a
//! real child object in `5.02-Objectentabel-VH-verhardingen.csv`), so the
//! status and hoofdgroep are stripped from the front against known code
//! lists, and the variant is stripped from the back against a known suffix
//! list; whatever remains in the middle is the object name verbatim.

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
}
