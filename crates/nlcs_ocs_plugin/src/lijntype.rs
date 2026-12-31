//! Het lijntype van de laag kiezen uit een venster met getekende lijnen.
//!
//! Een keuzelijst van de host is even breed als haar veld en toont alleen tekst.
//! Daarom staan de lijntypen als plaatjes in een `Popup`, met de naam klein
//! ernaast. Een `ImageButton` kan zijn plaatje niet wisselen, dus er is een knop
//! per lijntype; `update_panel` bepaalt welke te zien zijn.

use super::*;

pub(super) const POPUP: &str = "eigenschap_lt_popup";
pub(super) const LABEL: &str = "eigenschap_lt_label";
pub(super) const NU: &str = "lijntype_nu";
const ZOEK: &str = "lijntype_zoek";
const VORIGE: &str = "lijntype_vorige";
const VOLGENDE: &str = "lijntype_volgende";
/// Meer past er niet boven of onder het veld in het venster van de stijl.
pub(super) const PER_PAGINA_KORT: usize = 5;
const VELD_HOOGTE: f32 = 28.0;
const POPUP_BREEDTE: f32 = 520.0;
/// Goed te zien op een lichte en op een donkere achtergrond.
const LIJN: &str = "#35a7f2";
const NAAM: &str = "#9ca6ae";

/// Waar de lijst staat: het zoekwoord en de pagina.
#[derive(Clone, Debug)]
pub(super) struct Lijst {
    zoek: String,
    pagina: usize,
    per_pagina: usize,
}

impl Lijst {
    pub(super) fn nieuw(per_pagina: usize) -> Self {
        Self {
            zoek: String::new(),
            pagina: 0,
            per_pagina,
        }
    }
}

impl Default for Lijst {
    fn default() -> Self {
        Self::nieuw(12)
    }
}

/// Vet en met gangbare lettertypen: dunne kleine letters vallen als plaatje weg.
const LETTER: &str = r#"font-family="Inter, Noto Sans, DejaVu Sans, Segoe UI, Arial, Helvetica, sans-serif" font-weight="600""#;

/// De vormen uit `NLCS.SHX` in een vak van -1 tot 1 (y omlaag), nagetekend en
/// vereenvoudigd. De SHX zelf zit niet in de NLCS-publicatie.
fn vorm_pad(naam: &str) -> Option<String> {
    const CIRKEL: &str = "M-1 0A1 1 0 0 1 1 0A1 1 0 0 1 -1 0Z";
    const RUIT: &str = "M-1 0L0 -.8L1 0L0 .8Z";
    const BLOK: &str = "M-1 -.4H1V.4H-1Z";
    const ZESKANT: &str = "M-1 0L-.5 -.4H.5L1 0L.5 .4H-.5Z";
    const RUITEN: &str = "M-1 0L-.5 -.5L.5 .5L1 0L.5 -.5L-.5 .5ZM-.5 -.5V.5M.5 -.5V.5";
    let naam = naam.to_uppercase();
    let (basis, extra) = match naam.as_str() {
        "VERWIJDEREN2" => ("M-1 .7L.3 -.7M-.3 .7L1 -.7", ""),
        "CIRKEL" | "CIRC" | "REFLECT1" => (CIRKEL, ""),
        "DRIEHOEK" => ("M-1 1L0 -1L1 1Z", ""),
        "DRIEH" => ("M-.8 0L.8 -1V1Z", ""),
        "FLASH" => ("M-.4 -1L.5 0H-.5L.4 1", ""),
        "KRUISJE" | "MARK" => ("M-1 0H1M0 -1V1", ""),
        "V" => ("M-1 -1L0 1L1 -1", ""),
        "STEPBARRIER" => (RUIT, ""),
        "STEPBARRIER-S" => (RUIT, "M0 -.8V.8"),
        "STEPBARRIER-B" => (RUIT, "M-1 0H1"),
        "STEPBARRIER-BV" => (RUIT, "M-1 0H1M-.4 0A.4 .4 0 0 1 .4 0A.4 .4 0 0 1 -.4 0Z"),
        "SLIBFORM" => (RUIT, "M-1 0H1M-.5 -.4L.5 .4M-.5 .4L.5 -.4"),
        "VERT" | "VERTIKAAL" => ("M0 -1V1", ""),
        "MAAIVELD" => ("M-1 -.5H1M-1 .3L-.5 -.5M-.3 .3L.2 -.5M.4 .3L.9 -.5", ""),
        "GELEIDERAIL-A" => (BLOK, ""),
        "F2M40080" => (BLOK, "M0 -.4V.4"),
        "VLP1Z13360" => (BLOK, "M-.35 -.4V.4M.35 -.4V.4"),
        "VLP1Z26760" => (BLOK, "M-1 0H1"),
        "VLP1ZC13360" => (BLOK, "M-1 -.4L1 .4M-1 .4L1 -.4"),
        "VLP2Z13380" => (BLOK, "M-1 .4L1 -.4"),
        "VLP2Z26780" => (BLOK, "M-.5 -.4V.4M0 -.4V.4M.5 -.4V.4M-1 .1H-.5M0 0H.5"),
        "VLP2ZC13380" => (BLOK, "M-1 0H1M0 -.4V.4"),
        "GELEIDERAIL-K" => (ZESKANT, ""),
        "F2DL40080" => (ZESKANT, "M-.5 -.4V.4M.5 -.4V.4"),
        "VLP1DL13360" => (ZESKANT, "M-.5 -.4L.5 .4M-.5 .4L.5 -.4"),
        "VLP1LV13360" => (ZESKANT, "M-1 0H1M0 -.4V.4"),
        "VLP1R13360" => (ZESKANT, "M-1 0H1"),
        "VLP2DL13380" => (ZESKANT, "M-.5 .4L.5 -.4"),
        "VLP2R13380" => (ZESKANT, "M0 -.4V.4"),
        "SAFEGUARD" => (RUITEN, ""),
        "VARIOGUARD" => (RUITEN, "M-1 0H1"),
        "VECUSEC" => (RUITEN, "M-.75 .25L-.5 0M.5 0L.75 -.25"),
        "BESCHOEIING" | "DUB3" | "DUB5" => ("M-1 -.3H1M-1 .3H1", ""),
        "GELEIDEBARRIER" => ("M-1 -.15H1M-1 .15H1", ""),
        "GELEIDERAIL" => ("M-1 .1V.3L1 0V.2", ""),
        "ZAAGSNEDE1" => ("M-1 .4L0 -.4L1 .4", ""),
        "ZZ" => ("M-.5 0L-.2 -1L.2 1L.5 0", ""),
        "HAAG1" | "HAAG3" | "SLOOP" => {
            ("M-1 .3L-.6 -.6L-.2 .6L.2 -.6L.6 .6L1 -.2", "")
        }
        "HAAG2" | "WGOLF" | "TRILLING" => ("M-1 0Q-.5 -1.4 0 0T1 0", ""),
        "SCHUIM" => ("M-1 0Q-.5 -1.4 0 0T1 0M-1 0H1", ""),
        "GRONDWATER" | "WATERSCHAPSGOLF" => {
            ("M-1 -.4Q-.5 -1.2 0 -.4T1 -.4M-1 .5Q-.5 -.3 0 .5T1 .5", "")
        }
        "WATERLIJN" => ("M-1 -.4H1M-.7 0H.7M-.35 .4H.35", ""),
        "LICHT" => (
            "M-.4 0A.4 .4 0 0 1 .4 0A.4 .4 0 0 1 -.4 0Z",
            "M0 -1V-.6M0 1V.6M-.9 -.6L-.5 -.35M.9 -.6L.5 -.35M-.9 .6L-.5 .35M.9 .6L.5 .35",
        ),
        "STERRETJE" => ("M-1 0H1M0 -1V1M-.7 -.7L.7 .7M-.7 .7L.7 -.7", ""),
        "RMGZ" => ("M-1 0H1M-.7 -.7L.7 .7M-.7 .7L.7 -.7", ""),
        "STER1A" => ("M-.6 .9L0 -1L.6 .9L-1 -.3H1Z", ""),
        "LED" | "BBG" => (CIRKEL, "M-.5 0A.5 .5 0 0 1 .5 0A.5 .5 0 0 1 -.5 0Z"),
        "CIRKEL_HALF" => ("M-1 .5A1 1 0 0 1 1 .5", ""),
        "PLANTSOEN" => ("M-1 -.6A1 1 0 0 1 .6 .8", ""),
        "WOLK" => (
            "M-.7 .5A.4 .4 0 0 1 -.7 -.2A.5 .5 0 0 1 .1 -.5A.5 .5 0 0 1 .8 -.1A.35 .35 0 0 1 .7 .5Z",
            "",
        ),
        "GELUID" => ("M-1 -.3H-.5L0 -.9V.9L-.5 .3H-1ZM.4 -.5Q.7 0 .4 .5M.7 -.8Q1.2 0 .7 .8", ""),
        "STRALING" => (
            "M-.2 0A.2 .2 0 0 1 .2 0A.2 .2 0 0 1 -.2 0Z",
            "M-.3 -.2L-.9 -.2L-.6 -.8ZM.3 -.2L.9 -.2L.6 -.8ZM0 .4L-.4 1H.4Z",
        ),
        "EXPLOSIEF" => (
            "M-1 .3A.65 .65 0 0 1 .3 .3A.65 .65 0 0 1 -1 .3Z",
            "M.1 -.2L.5 -.7M.7 -1V-.6M.5 -.8H1",
        ),
        "GEUR" => ("M-.6 -1H.6V0L.3 .5H-.3L-.6 0Z", "M-.3 -.5H-.1M.1 -.5H.3M-.3 .8H.3"),
        "SGZ" => ("M-1 0Q0 -1.2 1 0Q0 1.2 -1 0Z", "M0 -.3V.3"),
        "VKGZ" => ("M.7 -.9Q-.7 -1.2 -.7 0T.7 .9M-1 -.2H.3M-1 .2H.3", ""),
        "B20-10V" | "ARCHEOLOGIE" => ("M-1 -.6H1V.6H-1Z", "M-.5 -.3H.5V.3H-.5Z"),
        "BLOK5-V" => ("M-.5 -1H-1V-.5M.5 -1H1V-.5M-1 .5V1H-.5M1 .5V1H.5", ""),
        "UGG" => ("M-1 -.8V.8H1V-.8", ""),
        "TGF1" => ("M-1 -.4H0V.4H1", ""),
        _ => return None,
    };
    Some(format!("{basis}{extra}"))
}

enum Deel<'a> {
    Streep(f64),
    Vorm { naam: &'a str, x: f64, draai: f64 },
}

/// Ontleedt het patroon achter `A,` van een `.lin`-regel.
fn delen(patroon: &str) -> Vec<Deel<'_>> {
    let mut uit = Vec::new();
    let mut rest = patroon.trim();
    while !rest.is_empty() {
        let na = if let Some((vorm, na)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            let mut velden = vorm.split(',').map(str::trim);
            let naam = velden.next().unwrap_or_default();
            let (mut x, mut draai) = (0.0, 0.0);
            for (sleutel, waarde) in velden.filter_map(|veld| veld.split_once('=')) {
                let waarde = waarde.trim().parse().unwrap_or(0.0);
                match sleutel.trim() {
                    "x" | "X" => x = waarde,
                    "r" | "R" => draai = waarde,
                    _ => {}
                }
            }
            uit.push(Deel::Vorm { naam, x, draai });
            na
        } else {
            let (getal, na) = rest.split_once(',').unwrap_or((rest, ""));
            if let Ok(lengte) = getal.trim().parse() {
                uit.push(Deel::Streep(lengte));
            }
            na
        };
        rest = na.trim_start_matches([',', ' ']);
    }
    uit
}

/// De lijn van `van` tot `tot` op hoogte `y`: strepen op schaal, en elke vorm
/// even groot zodat hij leesbaar blijft.
fn lijn_svg(patroon: &str, van: f64, tot: f64, y: f64) -> String {
    let delen = delen(patroon);
    let periode: f64 = delen
        .iter()
        .map(|deel| match deel {
            Deel::Streep(lengte) => lengte.abs(),
            Deel::Vorm { .. } => 0.0,
        })
        .sum();
    let vormen = delen
        .iter()
        .filter(|deel| matches!(deel, Deel::Vorm { .. }))
        .count() as f64;
    // Minstens anderhalve herhaling in beeld, en genoeg ruimte per vorm.
    let schaal = if periode > 0.0 {
        ((tot - van) / (periode * 1.5))
            .clamp(0.8, 4.0)
            .max((vormen * 13.0 / periode).min(12.0))
    } else {
        1.0
    };
    let (mut strepen, mut los) = (String::new(), String::new());
    let mut nu = van;
    while nu < tot {
        for deel in &delen {
            match deel {
                Deel::Streep(lengte) => {
                    let eind = (nu + lengte.abs() * schaal).min(tot);
                    if *lengte >= 0.0 && nu < tot {
                        // Lengte nul is een punt.
                        strepen += &format!("M{nu:.1} {y}H{:.1}", eind.max(nu + 1.0));
                    }
                    nu += lengte.abs() * schaal;
                }
                Deel::Vorm { naam, x, draai } => {
                    let midden = nu + x * schaal;
                    if midden < van || midden > tot - 6.0 {
                        continue;
                    }
                    if let Some(tekst) = naam.strip_prefix('"') {
                        los += &format!(
                            r#"<text x="{midden:.1}" y="{:.1}" font-size="9" fill="{LIJN}" {LETTER}>{}</text>"#,
                            y + 3.2,
                            tekst.trim_end_matches('"')
                        );
                    } else if let Some(pad) = vorm_pad(naam) {
                        los += &format!(
                            r#"<path d="{pad}" transform="translate({midden:.1} {y}) rotate({}) scale(5)" stroke-width=".24"/>"#,
                            -draai
                        );
                    }
                }
            }
        }
        if periode <= 0.0 {
            break;
        }
    }
    format!(
        r#"<g fill="none" stroke="{LIJN}"><path d="{strepen}" stroke-width="2"/></g><g fill="none" stroke="{LIJN}">{}</g>"#,
        los.replace("<text ", r#"<text stroke="none" "#)
    )
}

/// Een regel in de lijst: de lijn links, de naam klein rechts.
fn regel_svg(naam: &str, patroon: &str) -> String {
    let grootte = if naam.len() > 34 { 8.5 } else { 10.5 };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 490 20" width="490" height="20">{}<text x="262" y="13.5" font-size="{grootte}" fill="{NAAM}" {LETTER}>{naam}</text></svg>"#,
        lijn_svg(patroon, 2.0, 248.0, 10.0)
    )
}

/// De knop onder "Lijntype": de lijn boven, de naam klein eronder.
fn veld_svg(naam: &str, patroon: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 216 28" width="216" height="28">{}<text x="1" y="25" font-size="9" fill="{NAAM}" {LETTER}>{naam}</text><path d="M205 10H215L210 16Z" fill="{NAAM}"/></svg>"#,
        lijn_svg(patroon, 1.0, 198.0, 8.0)
    )
}

/// Elk NLCS-lijntype met zijn patroon, in de volgorde van `lijntype_namen`.
fn patronen() -> &'static [(String, String)] {
    static PATRONEN: PerVersie<Vec<(String, String)>> = PerVersie::new();
    PATRONEN.get_or_init(|| {
        let bron = NlcsOpentoolPlugin::nlcs_linetype_source();
        let blokken: HashMap<String, String> = NlcsOpentoolPlugin::split_linetype_blocks(bron)
            .into_iter()
            .filter_map(|(naam, blok)| {
                let patroon = blok.lines().find_map(|regel| regel.strip_prefix("A,"))?;
                Some((naam, patroon.to_string()))
            })
            .collect();
        lijntype_namen()
            .iter()
            .map(|naam| {
                let doorgetrokken = "10".to_string();
                let patroon = blokken.get(naam).cloned().unwrap_or(doorgetrokken);
                (naam.clone(), patroon)
            })
            .collect()
    })
}

fn knop(id: String, svg: String, height: f32) -> DialogControl {
    DialogControl::ImageButton {
        id,
        label: None,
        svg,
        height: Some(height),
        action: None,
    }
}

fn kolom(controls: Vec<DialogControl>) -> DialogControl {
    DialogControl::Column {
        controls,
        align_h: None,
        align_v: None,
    }
}

fn tekstknop(id: &str, label: &str) -> DialogControl {
    DialogControl::Button {
        id: id.to_string(),
        label: label.to_string(),
        action: None,
        align_h: None,
        width: None,
    }
}

/// Het veld "Lijntype" met zijn venster.
pub(super) fn veld() -> DialogControl {
    let label = |id: &str, tekst: &str| DialogControl::Label {
        id: id.to_string(),
        text: tekst.to_string(),
        align_h: None,
    };
    let mut nu = vec![
        knop(
            "lt_nu_leeg".to_string(),
            veld_svg("tekeningstandaard", ""),
            VELD_HOOGTE,
        ),
        knop(
            "lt_nu_anders".to_string(),
            veld_svg("geen NLCS-lijntype", ""),
            VELD_HOOGTE,
        ),
    ];
    let mut keuze = vec![knop(
        "lt_kies_leeg".to_string(),
        regel_svg("tekeningstandaard", ""),
        20.0,
    )];
    for (i, (naam, patroon)) in patronen().iter().enumerate() {
        nu.push(knop(
            format!("lt_nu_{i}"),
            veld_svg(naam, patroon),
            VELD_HOOGTE,
        ));
        keuze.push(knop(format!("lt_kies_{i}"), regel_svg(naam, patroon), 20.0));
    }
    kolom(vec![
        label(LABEL, "Lijntype"),
        DialogControl::Popup {
            id: POPUP.to_string(),
            width: Some(POPUP_BREEDTE),
            controls: vec![
                kolom(nu),
                DialogControl::Text {
                    id: ZOEK.to_string(),
                    label: "Zoek lijntype".to_string(),
                    default: String::new(),
                },
                kolom(keuze),
                DialogControl::Row {
                    controls: vec![
                        tekstknop(VORIGE, "Vorige"),
                        label("lijntype_stand", ""),
                        tekstknop(VOLGENDE, "Volgende"),
                    ],
                    align_h: None,
                    align_v: None,
                },
                label(NU, ""),
            ],
        },
    ])
}

/// Welke knop het lijntype van de laag toont; zonder laag geen naam.
pub(super) fn toon_huidig(naam: Option<&str>, vrij: bool) -> Vec<(String, DialogValue)> {
    let naam = naam.map(str::trim);
    let plek = naam.and_then(|naam| {
        patronen()
            .iter()
            .position(|(n, _)| n.eq_ignore_ascii_case(naam))
    });
    let leeg = naam.is_none_or(str::is_empty);
    let mut uit: Vec<(String, DialogValue)> = (0..patronen().len())
        .map(|i| (format!("lt_nu_{i}"), DialogValue::Visible(plek == Some(i))))
        .collect();
    uit.push(("lt_nu_leeg".to_string(), DialogValue::Visible(leeg)));
    let anders = plek.is_none() && !leeg;
    uit.push(("lt_nu_anders".to_string(), DialogValue::Visible(anders)));
    uit.push((format!("{POPUP}:enabled"), DialogValue::Enabled(vrij)));
    uit
}

/// Wat een gebeurtenis in het venster oplevert.
pub(super) enum Uitkomst {
    /// Nieuwe waarden voor de lijst.
    Lijst(HashMap<String, DialogValue>),
    /// Het gekozen lijntype; leeg is de tekeningstandaard.
    Gekozen(String),
}

/// Een gebeurtenis in het venster; `None` als die hier niet hoort.
pub(super) fn in_venster(
    lijst: &mut Lijst,
    typen: &Keuzes<String>,
    vervallen: bool,
    control_id: &str,
    action: &str,
    value: Option<&DialogValue>,
) -> Option<Uitkomst> {
    let mut leegmaken = false;
    match (control_id, action, value) {
        // Een paneel meldt het openen als "change", een venster als "toggle".
        (POPUP, "change" | "toggle", Some(DialogValue::Bool(true))) => {
            *lijst = Lijst::nieuw(lijst.per_pagina);
            leegmaken = true;
        }
        (ZOEK, "change", Some(DialogValue::Text(tekst))) => {
            lijst.zoek.clone_from(tekst);
            lijst.pagina = 0;
        }
        (VORIGE, "click", _) => lijst.pagina = lijst.pagina.saturating_sub(1),
        (VOLGENDE, "click", _) => lijst.pagina += 1,
        (id, "click", _) => {
            let naam = match id.strip_prefix("lt_kies_")?.parse::<usize>() {
                Ok(i) => patronen().get(i).map_or("", |(naam, _)| naam),
                Err(_) => "",
            };
            return Some(Uitkomst::Gekozen(naam.to_string()));
        }
        _ => return None,
    }
    Some(Uitkomst::Lijst(lijst_waarden(
        lijst, typen, vervallen, leegmaken,
    )))
}

/// Een gebeurtenis in het venster van het paneel. `true` als die hier hoort.
pub(super) fn gebeurtenis(
    state: &mut PluginState,
    host: &mut dyn HostApi,
    control_id: &str,
    action: &str,
    value: Option<&DialogValue>,
    path: &Path,
) -> bool {
    let is_van_ons =
        [POPUP, ZOEK, VORIGE, VOLGENDE].contains(&control_id) || control_id.starts_with("lt_kies_");
    let Some((typen, laag)) = is_van_ons.then(|| keuzes(state, host, path)).flatten() else {
        return is_van_ons;
    };
    let lijst = &mut state.wizard.lijntype_lijst;
    let vervallen = laag.starts_with('V');
    match in_venster(lijst, &typen, vervallen, control_id, action, value) {
        Some(Uitkomst::Lijst(waarden)) => {
            host.update_panel(PANEL_ID, waarden);
        }
        Some(Uitkomst::Gekozen(naam)) => {
            let dicht = DialogValue::Bool(false);
            host.update_panel(PANEL_ID, HashMap::from([(POPUP.to_string(), dicht)]));
            kies(state, host, &naam, path);
        }
        None => return false,
    }
    true
}

fn keuzes(
    state: &PluginState,
    host: &dyn HostApi,
    path: &Path,
) -> Option<(Keuzes<String>, String)> {
    let spec = NlcsOpentoolPlugin::compose_layer(state).ok()?;
    let beeld = NlcsOpentoolPlugin::laag_beeld(host, &spec, path);
    let (_, typen, _) = NlcsOpentoolPlugin::lijn_keuzes(&spec, &beeld.store)?;
    Some((typen, spec.layer_name))
}

fn kies(state: &mut PluginState, host: &mut dyn HostApi, naam: &str, path: &Path) {
    let index = keuzes(state, host, path).and_then(|(typen, _)| {
        typen
            .waarden
            .iter()
            .position(|n| n.trim().eq_ignore_ascii_case(naam))
    });
    if let Some(index) = index {
        let welke = Eigenschap::Lijntype;
        NlcsOpentoolPlugin::eigenschap_lijn_gekozen(state, host, welke, index, path);
    }
}

/// Alle treffers van `zoek`; elk woord telt mee. Lijntypen voor vervallen (`V-`)
/// staan er alleen bij die status, en dan vooraan. De standaard en wat nu geldt
/// staan er altijd.
fn treffers(typen: &Keuzes<String>, zoek: &str, vervallen: bool) -> Vec<String> {
    let zoek = zoek.to_uppercase();
    let past = |naam: &str| {
        let tekst = if naam.trim().is_empty() {
            "TEKENINGSTANDAARD".to_string()
        } else {
            naam.to_uppercase()
        };
        zoek.split_whitespace().all(|woord| tekst.contains(woord))
    };
    let is_v = |naam: &str| naam.to_uppercase().starts_with("V-");
    let mut uit: Vec<(usize, &String)> = typen
        .waarden
        .iter()
        .enumerate()
        .filter(|(i, naam)| *i == 0 || *i == typen.gekozen || vervallen || !is_v(naam))
        .filter(|(_, naam)| past(naam))
        .collect();
    if vervallen {
        uit.sort_by_key(|(i, naam)| *i != 0 && !is_v(naam));
    }
    uit.into_iter().map(|(_, naam)| naam.clone()).collect()
}

fn lijst_waarden(
    lijst: &mut Lijst,
    typen: &Keuzes<String>,
    vervallen: bool,
    leegmaken: bool,
) -> HashMap<String, DialogValue> {
    let namen = treffers(typen, &lijst.zoek, vervallen);
    let paginas = namen.len().div_ceil(lijst.per_pagina).max(1);
    lijst.pagina = lijst.pagina.min(paginas - 1);
    let begin = lijst.pagina * lijst.per_pagina;
    let eind = (begin + lijst.per_pagina).min(namen.len());
    let hier = &namen[begin..eind];
    let toont = |naam: &str| hier.iter().any(|n| n.trim().eq_ignore_ascii_case(naam));

    let mut values: HashMap<String, DialogValue> = patronen()
        .iter()
        .enumerate()
        .map(|(i, (naam, _))| (format!("lt_kies_{i}"), DialogValue::Visible(toont(naam))))
        .collect();
    let mut zet = |id: &str, waarde| values.insert(id.to_string(), waarde);
    zet("lt_kies_leeg", DialogValue::Visible(toont("")));
    zet(VORIGE, DialogValue::Enabled(lijst.pagina > 0));
    zet(VOLGENDE, DialogValue::Enabled(lijst.pagina + 1 < paginas));
    let stand = match namen.len() {
        0 => "Niets gevonden".to_string(),
        totaal => format!("{} - {eind} van {totaal}", begin + 1),
    };
    zet("lijntype_stand", DialogValue::Text(stand));
    let naam = |i: usize| match typen.waarden[i].trim() {
        "" => "tekeningstandaard",
        naam => naam,
    };
    let bron = if typen.bedrijf { "Bedrijf" } else { "NLCS" };
    let nu = format!("Nu: {}   ({bron}: {})", naam(typen.gekozen), naam(0));
    zet(NU, DialogValue::Text(nu));
    if leegmaken {
        zet(ZOEK, DialogValue::Text(String::new()));
    }
    values
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elke_vorm_in_de_nlcs_is_getekend() {
        for (naam, patroon) in patronen() {
            for deel in delen(patroon) {
                if let Deel::Vorm { naam: vorm, .. } = deel {
                    let bekend = vorm.starts_with('"') || vorm_pad(vorm).is_some();
                    assert!(bekend, "{naam}: {vorm}");
                }
            }
        }
    }

    #[test]
    fn strepen_staan_op_schaal() {
        // Periode 16, dus schaal 4: streep 40, gat 8, streep 8, gat 8.
        let svg = lijn_svg("10,-2,2,-2", 0.0, 100.0, 5.0);
        assert!(
            svg.contains("M0.0 5H40.0M48.0 5H56.0M64.0 5H100.0"),
            "{svg}"
        );
        assert_eq!(patronen()[0].0, "CONTINUOUS");
    }

    #[test]
    fn zoeken_kijkt_naar_elk_woord() {
        let typen = lijntype_keuzes("VH-TROTTOIRBAND-SO", "VH-TROTTOIRBAND-SO", "VH");
        assert_eq!(treffers(&typen, "", false)[0], "VH-TROTTOIRBAND-SO");
        let gevonden = treffers(&typen, "band v-vh", true);
        assert!(!gevonden.is_empty());
        assert!(gevonden
            .iter()
            .all(|n| n.contains("BAND") && n.contains("V-VH")));
    }

    #[test]
    fn vervallen_lijntypen_alleen_bij_die_status() {
        let is_v = |naam: &String| naam.starts_with("V-");
        let typen = lijntype_keuzes("VH-TROTTOIRBAND-SO", "VH-TROTTOIRBAND-SO", "VH");
        let nieuw = treffers(&typen, "trottoirband", false);
        assert!(nieuw.len() > 1 && !nieuw.iter().any(is_v), "{nieuw:?}");
        let vervallen = treffers(&typen, "", true);
        assert!(vervallen[1].starts_with("V-VH"), "eigen hoofdgroep eerst");
        assert_eq!(vervallen.len(), typen.waarden.len());
        // Wat nu geldt blijft te zien, ook als het niet bij de status past.
        let typen = lijntype_keuzes("CONTINUOUS", "V-VH-TROTTOIRBAND-SO", "VH");
        assert!(treffers(&typen, "", false).iter().any(is_v));
    }
}
