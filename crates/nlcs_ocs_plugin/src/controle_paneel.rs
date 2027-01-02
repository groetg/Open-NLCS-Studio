//! Het paneel van de NLCS-controle: gekleurde groepen die open- en dichtklappen.
//! Er is hoogstens één groep en één regel tegelijk open, zodat het overzicht ook
//! bij honderden bevindingen op één scherm past.

use super::controle::*;
use super::controle_voorstel::Voorstel;
use super::instellingen::plaatje;
use super::*;
use ocs_plugin_api::dialog::{RowIcon, TextStyle};

/// Klapt een groep of een regel open of dicht, met het nummer erachter.
pub(super) const GROEP: &str = "controle_groep_";
pub(super) const REGEL: &str = "controle_regel_";
/// Zoveel regels toont een groep; een langere lijst werkt niet prettig.
const MAX_REGELS: usize = 200;
const TEGEL: f32 = 28.0;

/// De volgorde is die van het werk: wat op een laag staat, is pas te controleren
/// als de laagnaam goed is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Groep {
    Namen,
    Lagen,
    Lijnen,
    Tekst,
    Mag,
    Over,
}

impl Groep {
    pub(super) const ALLE: [Self; 6] = [
        Self::Namen,
        Self::Lagen,
        Self::Lijnen,
        Self::Tekst,
        Self::Mag,
        Self::Over,
    ];

    pub(super) fn van(bevinding: &Bevinding) -> Self {
        if bevinding.soort == Soort::Afwijking {
            return Self::Mag;
        }
        match bevinding.punt {
            Punt::Laagnaam | Punt::Algemeen => Self::Namen,
            Punt::Element | Punt::Symbool => Self::Lagen,
            Punt::Kleur | Punt::Lijntype | Punt::Lijndikte | Punt::VolgensLaag => Self::Lijnen,
            Punt::Teksthoogte | Punt::Stijlnaam | Punt::Lettertype | Punt::Schaal => {
                Self::Tekst
            }
        }
    }

    fn naam(self) -> &'static str {
        match self {
            Self::Namen => "Laagnamen",
            Self::Lagen => "Op de verkeerde laag",
            Self::Lijnen => "Lijnen en kleuren",
            Self::Tekst => "Tekst en stijlen",
            Self::Mag => "Mag, maar wijkt af",
            Self::Over => "Niet gecontroleerd",
        }
    }

    /// De kleuren van de hoofdgroepen op opennlcs.studio (`website/index.html`),
    /// en het grijs van de tekst daar.
    fn kleur(self) -> &'static str {
        match self {
            Self::Namen => "#e5533d",
            Self::Lagen => "#9a62c9",
            Self::Lijnen => "#2f86d6",
            Self::Tekst => "#1aa5a5",
            Self::Mag => HUISSTIJL_GEEL,
            Self::Over => "#4f626a",
        }
    }

    fn lijnen(self) -> &'static str {
        match self {
            Self::Namen => "M4 6h9l6 6-6 6H4zM8 12h.01",
            Self::Lagen => "M12 4l8 4.500-8 4.500-8-4.500zM4 13.500l8 4.500 8-4.500",
            Self::Lijnen => "M4 7h16M4 12h10M4 17h16",
            Self::Tekst => "M6 6h12M12 6v12",
            Self::Mag => "M6 12.500l4 4L18 8",
            Self::Over => "M12 7v6M12 17h.01",
        }
    }
}

/// Een gekleurd vlakje met een pictogram; groen met een vinkje als het klaar is.
fn tegel(groep: Groep, klaar: bool) -> DialogControl {
    let (vlak, lijnen) = match klaar {
        true => ("#2f9e62", Groep::Mag.lijnen()),
        false => (groep.kleur(), groep.lijnen()),
    };
    let lijn = match vlak == HUISSTIJL_GEEL {
        true => HUISSTIJL_GROEN,
        false => HUISSTIJL_WIT,
    };
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><rect width="24" height="24" rx="5" fill="{vlak}"/><path d="{lijnen}" fill="none" stroke="{lijn}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></svg>"##
    );
    plaatje(&format!("controle_tegel_{}", groep as usize), svg, TEGEL)
}

/// Hoe de groepen zich verhouden, als gekleurde balk.
fn balk(aantallen: &[(Groep, usize)]) -> Option<DialogControl> {
    const BREED: f64 = 430.0;
    let vol: Vec<_> = aantallen.iter().filter(|(_, n)| *n > 0).collect();
    let totaal: usize = vol.iter().map(|(_, n)| n).sum();
    if totaal == 0 {
        return None;
    }
    // Ook een enkele fout moet te zien zijn.
    let breedte = |n: usize| (n as f64 / totaal as f64 * BREED).max(10.0);
    let som: f64 = vol.iter().map(|(_, n)| breedte(*n)).sum();
    let mut x = 0.0;
    let mut vlakken = String::new();
    for (groep, n) in vol {
        let b = breedte(*n) / som * BREED;
        let kleur = groep.kleur();
        vlakken += &format!(
            r##"<rect x="{x:.1}" width="{:.1}" height="10" rx="2" fill="{kleur}"/>"##,
            b - 2.0
        );
        x += b;
    }
    Some(DialogControl::Svg {
        id: "controle_balk".to_string(),
        svg: format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {BREED} 10">{vlakken}</svg>"##
        ),
        height: None,
    })
}

fn rij(controls: Vec<DialogControl>) -> DialogControl {
    DialogControl::Row {
        controls,
        align_h: None,
        align_v: Some(VerticalAlign::Middle),
    }
}

fn naast(plaatje: DialogControl, controls: Vec<DialogControl>) -> DialogControl {
    rij(vec![
        plaatje,
        DialogControl::Sized {
            controls,
            width: ControlWidth::Fill(1),
        },
    ])
}

/// Onder een regel, ingesprongen tot onder de tekst van de groep.
fn ingesprongen(controls: Vec<DialogControl>) -> DialogControl {
    naast(
        DialogControl::Sized {
            controls: Vec::new(),
            width: ControlWidth::Fixed(TEGEL),
        },
        controls,
    )
}

pub(super) fn paneel(uitslag: &Uitslag) -> PanelDef {
    let bevindingen = &uitslag.bevindingen;
    let telt = |groep| {
        let in_groep = bevindingen.iter().filter(|b| Groep::van(b) == groep);
        in_groep.count()
    };
    let over = uitslag.overgeslagen.regels();
    let (kop, stijl) = samenvatting(bevindingen, uitslag.lagen);
    let logo = plaatje("controle_logo", logo_svg(), 36.0);
    let mut paneel = leeg_paneel().with_control(naast(logo, vec![tekst(kop, stijl)]));
    let aantallen: Vec<_> = Groep::ALLE[..5].iter().map(|g| (*g, telt(*g))).collect();
    if let Some(balk) = balk(&aantallen) {
        paneel = paneel.with_control(balk);
    }
    paneel = paneel.with_control(DialogControl::Choice {
        id: KEUZE.to_string(),
        label: "Controleren volgens".to_string(),
        options: versie::VERSIES.iter().map(|v| v.naam.to_string()).collect(),
        default_index: uitslag.versie,
    });
    let alles = uitslag.voorstellen.iter().filter(|v| is_zeker(v)).count();
    if alles > 0 {
        paneel = paneel
            .with_control(knop(
                format!("{LOS_OP}alles"),
                match alles {
                    1 => "Los 1 fout op".to_string(),
                    n => format!("Los {n} fouten in één keer op"),
                },
                ButtonStyle::Primary,
            ))
            .with_control(tekst(
                "Zoals voorgesteld bij elke fout. Terugdraaien kan met Ctrl+Z.".to_string(),
                TextStyle::Muted,
            ));
    }
    if uitslag.lagen > 0 {
        for (i, groep) in Groep::ALLE.into_iter().enumerate() {
            let n = match groep {
                Groep::Over => over.len(),
                _ => telt(groep),
            };
            if n == 0 && matches!(groep, Groep::Mag | Groep::Over) {
                continue;
            }
            let open = n > 0 && uitslag.groep == Some(groep);
            let regel = DialogControl::ListRow {
                id: format!("{GROEP}{i}"),
                title: groep.naam().to_string(),
                detail: None,
                detail_style: TextStyle::Normal,
                mark: None,
                note: Some(match n {
                    0 => "in orde".to_string(),
                    n => n.to_string(),
                }),
                button: None,
                icon: None,
                tree: ListTreeRow {
                    depth: 0,
                    expanded: (n > 0).then_some(open),
                },
                heads_group: true,
            };
            paneel = paneel.with_control(naast(tegel(groep, n == 0), vec![regel]));
            if open && groep == Groep::Over {
                let regels = over.iter();
                let regels = regels.map(|r| tekst(hoofdletter(r), TextStyle::Muted));
                paneel = paneel.with_control(ingesprongen(regels.collect()));
            } else if open {
                // In een blok: regels die op elkaar volgen sluiten dan aan.
                paneel = paneel.with_control(ingesprongen(groep_regels(uitslag, groep)));
            }
        }
    }
    if uitslag.voorstellen.iter().any(Option::is_some) {
        paneel = paneel.with_footer(knop(
            TOON_ALLES.to_string(),
            "Alle lagen weer tonen".to_string(),
            ButtonStyle::Normal,
        ));
    }
    let mut onder = Vec::new();
    if uitslag.lagen > 0 {
        onder.push(knop(
            RAPPORT.to_string(),
            "Rapport opslaan (PDF)".to_string(),
            ButtonStyle::Normal,
        ));
    }
    onder.push(DialogControl::Button {
        id: "controle_opnieuw".to_string(),
        label: "Opnieuw controleren".to_string(),
        action: Some(CMD_CONTROLE.to_string()),
        align_h: None,
        width: None,
    });
    paneel.with_footer(rij(onder))
}

/// Alles onder een open groep, per punt van de checklist.
fn groep_regels(uitslag: &Uitslag, groep: Groep) -> Vec<DialogControl> {
    let mut uit = Vec::new();
    let hier: Vec<_> = uitslag
        .bevindingen
        .iter()
        .enumerate()
        .filter(|(_, b)| Groep::van(b) == groep)
        .collect();
    let mut vorige = None;
    for (i, bevinding) in hier.iter().take(MAX_REGELS) {
        let punt = bevinding.punt;
        if vorige != Some(punt) {
            if punt.naam() != groep.naam() {
                uit.push(tekst(punt.naam().to_string(), TextStyle::Strong));
            }
            uit.push(tekst(
                punt.regel(bevinding.soort).to_string(),
                TextStyle::Muted,
            ));
            let zeker = hier.iter().filter(|(i, b)| {
                b.punt == punt && uitslag.voorstellen.get(*i).is_some_and(is_zeker)
            });
            let n = zeker.count();
            if n > 1 {
                let plek = Punt::ALLE.iter().position(|p| *p == punt).unwrap_or(0);
                uit.push(knop(
                    format!("{LOS_OP}punt_{plek}"),
                    format!("Los deze {n} op"),
                    ButtonStyle::Normal,
                ));
            }
            vorige = Some(punt);
        }
        uit.extend(bevinding_regel(uitslag, *i, bevinding));
    }
    if let Some(rest) = hier.len().checked_sub(MAX_REGELS).filter(|n| *n > 0) {
        uit.push(tekst(
            format!("En nog {rest}. Los eerst op wat hierboven staat."),
            TextStyle::Muted,
        ));
    }
    uit
}

/// Een bevinding, met daaronder de knoppen als de regel open is.
fn bevinding_regel(uitslag: &Uitslag, i: usize, bevinding: &Bevinding) -> Vec<DialogControl> {
    let voorstel = uitslag.voorstellen.get(i).and_then(Option::as_ref);
    let klapt = bevinding.soort == Soort::Fout || voorstel.is_some();
    let open = klapt && uitslag.regel == Some(i);
    let regel = DialogControl::ListRow {
        // Zonder knoppen eronder brengt een klik het object meteen in beeld.
        id: match klapt {
            true => format!("{REGEL}{i}"),
            false => format!("bevinding_{i}"),
        },
        title: bevinding.laag.clone(),
        detail: Some(bevinding.tekst.clone()),
        detail_style: TextStyle::Normal,
        mark: None,
        note: None,
        button: (!klapt).then(|| format!("Toon {}", objecten(bevinding.handles.len()))),
        icon: (!klapt).then_some(RowIcon::ZoomTo),
        tree: ListTreeRow {
            depth: 0,
            expanded: klapt.then_some(open),
        },
        heads_group: false,
    };
    let mut uit = vec![regel];
    if !open {
        return uit;
    }
    match voorstel {
        Some(Voorstel::Keuze {
            opties,
            gekozen,
            schatting,
            onbekend,
            inhoud,
        }) => {
            let label = match (opties.len(), schatting) {
                _ if bevinding.soort == Soort::Afwijking => "Beter op (mag ook zo blijven)",
                (1, _) => "Geen schatting mogelijk, kies zelf",
                _ if *onbekend => "Onderwerp onbekend, dus een algemene laag",
                (_, true) => "Hoort waarschijnlijk op (schatting)",
                _ => "Hoort op",
            };
            if !inhoud.is_empty() {
                uit.push(tekst(format!("Erop staat: {inhoud}"), TextStyle::Muted));
            }
            uit.push(DialogControl::Choice {
                id: format!("{NAAR}{i}"),
                label: label.to_string(),
                options: opties.iter().map(|(_, naam)| naam.clone()).collect(),
                default_index: *gekozen,
            });
        }
        Some(voorstel) => uit.push(tekst(format!("→ {}", voorstel.tekst()), TextStyle::Normal)),
        None => {}
    }
    let mut knoppen = Vec::new();
    if !bevinding.handles.is_empty() {
        knoppen.push(knop(
            format!("bevinding_{i}"),
            "Zoom".to_string(),
            ButtonStyle::Normal,
        ));
        knoppen.push(knop(
            format!("{ISOLEER}{i}"),
            "Isoleer laag".to_string(),
            ButtonStyle::Normal,
        ));
    }
    if let Some(label) = voorstel.and_then(Voorstel::knop) {
        knoppen.push(knop(
            format!("{LOS_OP}{i}"),
            label.to_string(),
            ButtonStyle::Primary,
        ));
    }
    if !knoppen.is_empty() {
        uit.push(rij(knoppen));
    }
    uit
}
