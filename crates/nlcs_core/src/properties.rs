//! Layer presentation properties (color/lineweight/linetype) as the NLCS
//! object tables give them per status group (`_b`, `_n`, `_t`, `_v` column
//! suffixes — see `object.rs`).

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Eigenschappen {
    /// ACI color index (NLCS always uses index colors in these tables, never RGB).
    pub kleur: u16,
    /// Lineweight in millimetres, e.g. 0.18, 0.25, 0.35.
    pub lijndikte: f64,
    /// Linetype name, e.g. "CONTINUOUS", or a named NLCS linetype such as
    /// "ZZ-HIDDEN-SO" (see `5.02-lijntypes.csv`).
    pub lijntype: String,
}

/// The four property sets an NLCS object row carries, one per status group.
/// Column suffixes: `_b` = bestaand, `_n` = nieuw, `_t` = tijdelijk, `_v` =
/// vervallen/verwijderd. There is no separate `_x`/`_r` column group: status
/// `X` renders with `_b` and status `R` renders with `_n`
/// (`StatusTable::weergave_als`, see `status.rs`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StatusEigenschappen {
    pub bestaand: Eigenschappen,
    pub nieuw: Eigenschappen,
    pub tijdelijk: Eigenschappen,
    pub vervallen: Eigenschappen,
}

impl StatusEigenschappen {
    /// Pick the right property set for a status code, resolving `X`→`B` and
    /// `R`→`N` through `weergave_als`. Returns `None` for an unknown code.
    pub fn for_status(&self, weergave_als: &str) -> Option<&Eigenschappen> {
        match weergave_als {
            "B" => Some(&self.bestaand),
            "N" => Some(&self.nieuw),
            "T" => Some(&self.tijdelijk),
            "V" => Some(&self.vervallen),
            _ => None,
        }
    }
}
