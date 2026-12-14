//! Parser for the NLCS 5.02 CSV exports — which come in **two different
//! formats** in the submodule, discovered while writing this parser against
//! the real files rather than assuming one format throughout:
//!
//! - Most files: each row wrapped once in an extra pair of quotes, with
//!   fields inside separated by `,""`. This is a faithful Rust port of an
//!   already-debugged parsing algorithm from this project's earlier,
//!   since-removed BricsCAD/AutoLISP prototype (see `DEVELOPMENT_CONTEXT.md`:
//!   "NLCS CSV parser fixed for the quoted NLCS 5.02 export format") — not a
//!   reimplementation from first principles, to avoid reintroducing a bug
//!   already found and fixed there.
//! - `objectentabellen-verkort/5.02-Objectentabel-WH-Waterhuishouding.csv`
//!   alone: plain semicolon-delimited, unquoted CSV, with no quoting at all.
//!   Every other object table (checked: all 30 others) uses the quoted
//!   comma format. This is a genuine inconsistency in the published NLCS
//!   5.02 data, not a modeling choice — see `DEVELOPMENT_CONTEXT.md`.

/// Split one raw CSV line from an NLCS 5.02 export into its fields. Detects
/// the semicolon-delimited unquoted variant (a line not starting with `"`)
/// and falls back to that instead of assuming the quoted format everywhere.
pub fn parse_row(line: &str) -> Vec<String> {
    let line = line.trim();
    if !line.starts_with('"') {
        return line.split(';').map(str::to_string).collect();
    }
    let modified = line.replace(",\"\"", "|||");
    modified
        .split("|||")
        .map(|part| {
            let mut field = part.trim();
            while field.len() > 1 && field.starts_with('"') && field.ends_with('"') {
                field = &field[1..field.len() - 1];
            }
            while let Some(stripped) = field.strip_prefix('"') {
                field = stripped;
            }
            while let Some(stripped) = field.strip_suffix('"') {
                field = stripped;
            }
            field.replace("\"\"", "\"")
        })
        .collect()
}

/// Parse a full CSV document (including its header row) into rows of fields.
/// The header row is returned separately so callers can validate column
/// names instead of trusting hard-coded indices blindly.
pub fn parse_document(contents: &str) -> Option<(Vec<String>, Vec<Vec<String>>)> {
    let mut lines = contents.lines().filter(|l| !l.trim().is_empty());
    let header = parse_row(lines.next()?);
    let rows = lines.map(parse_row).collect();
    Some((header, rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_statussen_header() {
        let line = r#""statusURI,""id"",""status"",""omschrijving"",""weergave_als""""#;
        let fields = parse_row(line);
        assert_eq!(
            fields,
            vec!["statusURI", "id", "status", "omschrijving", "weergave_als"]
        );
    }

    #[test]
    fn parses_statussen_data_row() {
        let line = r#""http://digitalbuildingdata.tech/nlcs/def/1530e0da-0d59-4846-87fe-6e0462d7e914,""1"",""N"",""nieuw werk"",""N""""#;
        let fields = parse_row(line);
        assert_eq!(
            fields,
            vec![
                "http://digitalbuildingdata.tech/nlcs/def/1530e0da-0d59-4846-87fe-6e0462d7e914",
                "1",
                "N",
                "nieuw werk",
                "N",
            ]
        );
    }

    #[test]
    fn parses_the_semicolon_delimited_wh_object_table() {
        let line = "WH;2686;WVP_2e;2684;*;**;0.18;150;152;150;150;253;CONTINUOUS;0.35;150;152;150;150;253;CONTINUOUS;0.35;150;152;150;150;253;CONTINUOUS;0.35;150;152;150;150;253;V-CONTINUOUS-SO;G;";
        let fields = parse_row(line);
        assert_eq!(fields[0], "WH");
        assert_eq!(fields[1], "2686");
        assert_eq!(fields[2], "WVP_2e");
        assert_eq!(fields[3], "2684");
    }

    #[test]
    fn parses_row_with_empty_trailing_field() {
        // 5.02-lijnkleuren.csv ends several rows in an empty "optie" field: `...,""0"","""""`
        let line = r##""http://digitalbuildingdata.tech/nlcs/def/40a13afa-d228-461a-981f-87e23784a038,""100"",""0"",""0"",""#000000"",""0"",""0"",""0"","""""""##;
        let fields = parse_row(line);
        assert_eq!(fields.last().unwrap(), "");
    }
}
