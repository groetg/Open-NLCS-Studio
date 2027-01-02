//! De tab Instellingen: een kaart per onderwerp. Een nieuwe instelling is een
//! regel op een bestaande kaart, of een nieuwe `kaart` in `tab`.

use super::*;
use ocs_plugin_api::dialog::TextStyle;

const ICOON_MAAT: f32 = 36.0;
pub(super) const TEKEN_MAAT: f32 = 18.0;
pub(super) const ICOON_BEDRIJF: &str = r##"<path d="M5.5 19V5.5h7.5V19M13 10h5.5v9M4 19h16M8 9h2.5M8 12.5h2.5M8 16h2.5M15.8 13v0M15.8 16v0"/>"##;
pub(super) const SCHAAL: &str = "schaal_in_laagnaam";
const UITLEG: &[u8] = include_bytes!("../assets/uitleg/bedrijfsmap.pdf");
const UITLEG_NAAM: &str = "Bedrijfsmap inrichten.pdf";

/// Een kaart met een gekleurd icoon, een kop en een regel uitleg.
pub(super) fn kaart(
    id: &str,
    titel: &str,
    uitleg: &str,
    icoon: &str,
    inhoud: Vec<DialogControl>,
) -> DialogControl {
    let tekst = |text: &str, style| DialogControl::StyledText {
        text: text.to_string(),
        style,
        align_h: None,
    };
    let mut controls = vec![DialogControl::Row {
        controls: vec![
            plaatje(
                &format!("{id}_icoon"),
                tegel_svg(icoon, &[], false, false),
                ICOON_MAAT,
            ),
            DialogControl::Sized {
                controls: vec![
                    tekst(titel, TextStyle::Heading),
                    tekst(uitleg, TextStyle::Muted),
                ],
                width: ControlWidth::Fill(1),
            },
        ],
        align_h: None,
        align_v: Some(VerticalAlign::Middle),
    }];
    controls.extend(inhoud);
    DialogControl::Fields {
        id: id.to_string(),
        title: None,
        controls,
        collapsed: false,
    }
}

/// De host rekt een plaatje uit, vandaar de vaste breedte.
pub(super) fn plaatje(id: &str, svg: String, maat: f32) -> DialogControl {
    DialogControl::Sized {
        controls: vec![DialogControl::Svg {
            id: id.to_string(),
            svg,
            height: Some(maat),
        }],
        width: ControlWidth::Fixed(maat),
    }
}

pub(super) fn knop(id: &str, label: &str, commando: Option<&str>) -> DialogControl {
    DialogControl::Button {
        id: id.to_string(),
        label: label.to_string(),
        action: commando.map(str::to_string),
        align_h: None,
        width: None,
    }
}

pub(super) fn tab() -> DialogControl {
    DialogControl::Column {
        controls: vec![versie::kaart(), bedrijfskaart(), tekenkaart()],
        align_h: None,
        align_v: None,
    }
}

/// Het teken voor een melding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Teken {
    Goed,
    LetOp,
    Neutraal,
}

const SOORTEN: [(&str, Teken); 3] = [
    ("goed", Teken::Goed),
    ("let_op", Teken::LetOp),
    ("neutraal", Teken::Neutraal),
];

pub(super) fn teken(id: &str, teken: Teken) -> DialogControl {
    let (kleur, lijn) = match teken {
        Teken::Goed => ("#2e8b57", "M7 12.5l3.5 3.5L17 8.5"),
        Teken::LetOp => ("#c25e00", "M12 6.5v6.5M12 17v0"),
        Teken::Neutraal => ("#6b7280", "M12 7v0M12 11v6.5"),
    };
    DialogControl::Svg {
        id: id.to_string(),
        height: Some(TEKEN_MAAT),
        svg: format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><circle cx="12" cy="12" r="10.5" fill="{kleur}"/><path d="{lijn}" fill="none" stroke="{HUISSTIJL_WIT}" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/></svg>"##
        ),
    }
}

/// Een melding (`{id}_melding`) met een gekleurd teken ervoor. Een tekst kan niet
/// van kleur wisselen, een plaatje wel verdwijnen (OCS v2026.53); daarom staan er
/// drie op een plek, waarvan `teken_aan` er een laat zien.
pub(super) fn meldingregel(id: &str, tekst: &str) -> DialogControl {
    let tekens = SOORTEN.map(|(soort, welk)| teken(&format!("{id}_{soort}"), welk));
    DialogControl::Row {
        controls: vec![
            DialogControl::Sized {
                controls: tekens.to_vec(),
                width: ControlWidth::Fixed(TEKEN_MAAT),
            },
            DialogControl::Sized {
                controls: vec![DialogControl::Label {
                    id: format!("{id}_melding"),
                    text: tekst.to_string(),
                    align_h: None,
                }],
                width: ControlWidth::Fill(1),
            },
        ],
        align_h: None,
        align_v: Some(VerticalAlign::Middle),
    }
}

pub(super) fn teken_aan(id: &str, aan: Teken) -> [(String, DialogValue); 3] {
    SOORTEN.map(|(soort, teken)| (format!("{id}_{soort}"), DialogValue::Visible(teken == aan)))
}

fn bedrijfskaart() -> DialogControl {
    kaart(
        "bedrijf_groep",
        "Bedrijfsmap",
        "Afspraken die voor iedereen in het bedrijf gelden",
        ICOON_BEDRIJF,
        vec![
            DialogControl::FolderPicker {
                id: "bedrijfsmap".to_string(),
                label: "Map".to_string(),
                default_path: String::new(),
            },
            DialogControl::Row {
                controls: vec![
                    knop("bedrijf_gebruiken", "Gebruiken", None),
                    knop("bedrijf_bijwerken", "Bijwerken", None),
                    knop("bedrijf_inrichten", "Inrichten", None),
                ],
                align_h: None,
                align_v: None,
            },
            meldingregel("bedrijf", GEEN_BEDRIJFSMAP),
            DialogControl::StyledButton {
                id: "bedrijf_uitleg".to_string(),
                label: "Uitleg: zo richt u de bedrijfsmap in (PDF)".to_string(),
                style: ButtonStyle::Primary,
                action: None,
                align_h: None,
                width: None,
            },
        ],
    )
}

fn tekenkaart() -> DialogControl {
    kaart(
        "instellingen_groep",
        "Tekenen",
        "Uw eigen voorkeuren",
        r##"<path d="M5 7.5h14M5 12h14M5 16.5h14"/><path d="M9 6v3M15 10.5v3M8 15v3" stroke-width="2.6"/>"##,
        vec![
            knop(
                "instellingen_open",
                "Vakdisciplines en eenheden...",
                Some(CMD_INSTELLINGEN),
            ),
            knop(
                "legendastijl_open",
                "Stijl van de legenda...",
                Some(legendastijl::CMD_LEGENDA_STIJL),
            ),
            DialogControl::Checkbox {
                id: SCHAAL.to_string(),
                label: "Schaal in de laagnaam, zoals -M-200".to_string(),
                default: false,
            },
        ],
    )
}

/// Welk teken er naast de melding staat: een vinkje als de map in gebruik is,
/// een uitroepteken als er iets te doen is, en anders een i.
pub(super) fn tekens(melding: &str) -> [(String, DialogValue); 3] {
    let teken = if melding.starts_with(BEDRIJF_IN_GEBRUIK) {
        Teken::Goed
    } else if [GEEN_BEDRIJFSMAP, BEDRIJF_BEZIG].contains(&melding) {
        Teken::Neutraal
    } else {
        Teken::LetOp
    };
    teken_aan("bedrijf", teken)
}

/// Zet de uitleg in de map met instellingen en opent hem in het programma dat
/// de computer voor PDF's gebruikt. De plugin-API kan zelf niets openen.
pub(super) fn open_uitleg() -> Result<PathBuf, String> {
    let map = settings_dir();
    let pad = map.join(UITLEG_NAAM);
    // Niet opnieuw schrijven: een PDF die open staat is op Windows vergrendeld.
    if std::fs::read(&pad).ok().as_deref() != Some(UITLEG) {
        std::fs::create_dir_all(&map)
            .and_then(|()| std::fs::write(&pad, UITLEG))
            .map_err(|e| format!("De uitleg kon niet worden bewaard: {e}."))?;
    }
    open_bestand(&pad).map_err(|e| {
        format!(
            "De uitleg kon niet worden geopend ({e}). U vindt hem hier: {}",
            pad.display()
        )
    })?;
    Ok(pad)
}

#[cfg(test)]
fn open_bestand(_pad: &Path) -> std::io::Result<()> {
    Ok(())
}

#[cfg(not(test))]
fn open_bestand(pad: &Path) -> std::io::Result<()> {
    let programma = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut kind = std::process::Command::new(programma)
        .arg(pad)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()?;
    // Wachten ruimt het proces op; xdg-open kan blijven lopen tot de PDF dicht is.
    std::thread::spawn(move || kind.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn het_teken_past_bij_de_melding() {
        let aan = |melding: &str| {
            tekens(melding).map(|(_, waarde)| matches!(waarde, DialogValue::Visible(true)))
        };
        assert_eq!(aan(GEEN_BEDRIJFSMAP), [false, false, true]);
        assert_eq!(aan(BEDRIJF_BEZIG), [false, false, true]);
        assert_eq!(aan("In gebruik: 1 object."), [true, false, false]);
        assert_eq!(aan("Deze map is niet te vinden."), [false, true, false]);
    }

    #[test]
    fn de_uitleg_is_een_pdf_en_komt_bij_de_instellingen() {
        assert!(UITLEG.starts_with(b"%PDF-"));
        let pad = open_uitleg().unwrap();
        assert_eq!(std::fs::read(&pad).unwrap(), UITLEG);
        let _ = std::fs::remove_dir_all(settings_dir());
    }
}
