//! Layer presentation properties (color/lineweight/linetype) as the NLCS
//! object tables give them per status group (`_b`, `_n`, `_t`, `_v` column
//! suffixes — see `object.rs`).

/// A colour from an NLCS property-table cell. Both forms occur: a bare
/// number is an AutoCAD Color Index (`253`), while a comma triple is a
/// true colour (`254,254,254`). They are deliberately kept distinct --
/// `253` is not the same colour as RGB `(253, 253, 253)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Vulkleur {
    /// AutoCAD Color Index.
    Aci(u8),
    /// True colour (red, green, blue).
    Rgb(u8, u8, u8),
}

impl Vulkleur {
    /// Parses an NLCS table cell. Returns `None` for an empty or malformed
    /// value; all values in the 5.2 object tables are valid ACI or RGB.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        if text.contains(',') {
            let mut parts = text.split(',');
            let r = parts.next()?.trim().parse::<u8>().ok()?;
            let g = parts.next()?.trim().parse::<u8>().ok()?;
            let b = parts.next()?.trim().parse::<u8>().ok()?;
            if parts.next().is_some() {
                return None;
            }
            Some(Self::Rgb(r, g, b))
        } else {
            text.parse::<u8>().ok().map(Self::Aci)
        }
    }
}

impl std::fmt::Display for Vulkleur {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Aci(index) => write!(f, "ACI {index}"),
            Self::Rgb(r, g, b) => write!(f, "RGB {r},{g},{b}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Eigenschappen {
    /// ACI color index for the contour (`kl_*` columns).
    pub kleur: u16,
    /// Lineweight in millimetres, e.g. 0.18, 0.25, 0.35.
    pub lijndikte: f64,
    /// Linetype name, e.g. "CONTINUOUS", or a named NLCS linetype such as
    /// "ZZ-HIDDEN-SO" (see `5.02-lijntypes.csv`).
    pub lijntype: String,
    /// Fill colour (`kl_*_v`) for this status, used by the separate `-V`
    /// layer. This is a layer property, not the contour (`kl_*`) colour.
    #[serde(default)]
    pub vulkleur: Option<Vulkleur>,
}

impl Eigenschappen {
    /// Deze eigenschappen voor een laag met `element` achteraan. De objecttabel
    /// geldt voor geometrie in aanzicht (G) en voor vlakvulling; voor de rest
    /// staat de lijndikte of het lijntype vast (Formele Beschrijving NLCS 5.0,
    /// tabel in §3.5.9). `status` is de code uit de laagnaam.
    pub fn voor_element(&self, element: &str, status: &str) -> Self {
        /// De lijngroep van §3.5.2, van dun naar dik.
        const PENNEN: [f64; 7] = [0.13, 0.18, 0.25, 0.35, 0.50, 0.70, 1.00];
        let pen = PENNEN
            .iter()
            .position(|pen| (pen - self.lijndikte).abs() < 0.001);
        let bestaand = status == "B";
        let dikte = match element {
            "A" | "AD" | "O" | "M" | "T18" => Some(0.18),
            "S" if bestaand => Some(0.18),
            "S" | "SV" | "T25" => Some(0.25),
            "SN" if bestaand => Some(0.13),
            "SN" => Some(0.18),
            "T35" => Some(0.35),
            "T50" => Some(0.50),
            "T70" => Some(0.70),
            "GD" => pen.and_then(|pen| PENNEN.get(pen + 1)).copied(),
            "GN" => pen.and_then(|pen| PENNEN.get(pen.checked_sub(1)?)).copied(),
            _ => None,
        };
        let lijntype = match element {
            "" | "G" => None,
            "GN" | "SN" => Some("ZZ-HIDDEN-SO"),
            _ => Some("CONTINUOUS"),
        };
        Self {
            lijndikte: dikte.unwrap_or(self.lijndikte),
            lijntype: lijntype.unwrap_or(&self.lijntype).to_string(),
            ..self.clone()
        }
    }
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
