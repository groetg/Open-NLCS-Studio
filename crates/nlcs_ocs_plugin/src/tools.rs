//! De tools op de tabbladen Ondergrond en Tools en in het lint. Alles komt uit
//! `GROEPEN`: de eerste groep is het tabblad Ondergrond, de rest staat onder Tools. Een nieuwe tool sluit achteraan in zijn groep aan.

use super::*;
use ocs_plugin_api::dialog::{HorizontalAlign, ListTreeRow, TextStyle, VerticalAlign};

/// Het vakje met het icoon voor de naam, in pixels.
const ICOON_BREEDTE: f32 = 46.0;
const ICOON_HOOGTE: f32 = 30.0;
/// De regel van de luchtfoto: zonder en met een foto in de tekening.
pub(super) const ZONDER_FOTO: &str = "luchtfoto_downloaden";
pub(super) const MET_FOTO: &str = "luchtfoto_met_foto";
/// De knoppen naast de datum van de luchtfoto.
const PIJL_BREEDTE: f32 = 34.0;

struct Tool {
    id: &'static str,
    naam: &'static str,
    /// Wat de tool doet, onder de naam.
    uitleg: &'static str,
    icoon: &'static str,
    commando: &'static str,
}

const GROEPEN: [(&str, &str, &[Tool]); 4] = [
    (
        "ondergrond_groep",
        "Ondergrond",
        &[
            Tool {
                id: "bgt_downloaden",
                naam: "BGT",
                uitleg: "Kaart met wegen, water en gebouwen",
                icoon: bgt::ICOON_BGT,
                commando: bgt::CMD_BGT,
            },
            Tool {
                id: "kadaster_downloaden",
                naam: "Kadaster",
                uitleg: "Grenzen en perceelnummers",
                icoon: bron::ICOON_KADASTER,
                commando: bron::CMD_KADASTER,
            },
            Tool {
                id: "gwsw_downloaden",
                naam: "GWSW",
                uitleg: "Riolering met putten en strengen",
                icoon: bron::ICOON_RIOOL,
                commando: bron::CMD_RIOOL,
            },
            Tool {
                id: "klic_importeren",
                naam: "KLIC",
                uitleg: "Kabels en leidingen uit een melding",
                icoon: klic::ICOON_KLIC,
                commando: klic::CMD_KLIC,
            },
            Tool {
                id: "ahn_downloaden",
                naam: "AHN",
                uitleg: "Hoogtes als punten",
                icoon: bron::ICOON_AHN,
                commando: bron::CMD_AHN,
            },
            Tool {
                id: ZONDER_FOTO,
                naam: "Luchtfoto",
                uitleg: "Onder de tekening, van 2016 tot nu",
                icoon: bron::ICOON_FOTO,
                commando: bron::CMD_FOTO,
            },
            Tool {
                id: "ondergrond_stijl",
                naam: "Stijl BGT",
                uitleg: "Kleuren, lijnen en materialen van de BGT",
                icoon: stijl::ICOON_STIJL,
                commando: stijl::CMD_STIJL,
            },
        ],
    ),
    (
        "bewerken_groep",
        "Bewerken",
        &[
            Tool {
                id: "status_wijzigen",
                naam: "Status wijzigen",
                uitleg: "Bijvoorbeeld van Nieuw naar Bestaand",
                icoon: status::ICOON_STATUS,
                commando: status::CMD_STATUS_WIJZIGEN,
            },
            Tool {
                id: "talud_tekenen",
                naam: "Talud tekenen",
                uitleg: "Taludlijnen tussen een kruin en een teen",
                icoon: talud::ICOON_TEKENEN,
                commando: CMD_TALUD,
            },
            Tool {
                id: "taluds_bijwerken",
                naam: "Taluds bijwerken",
                uitleg: "Allemaal; voor één talud dubbelklikt u erop",
                icoon: talud::ICOON_BIJWERKEN,
                commando: CMD_TALUD_BIJWERKEN,
            },
            Tool {
                id: "arceringen_losmaken",
                naam: "Arceringen losmaken",
                uitleg: "Selecteer ze; elk vlak krijgt een eigen arcering (separate hatch)",
                icoon: arcering::ICOON_LOSMAKEN,
                commando: arcering::CMD_LOSMAKEN,
            },
        ],
    ),
    (
        "maken_groep",
        "Maken",
        &[
            Tool {
                id: "legenda_maken",
                naam: "Legenda (experimenteel)",
                uitleg: "Van een stuk situatie dat u selecteert",
                icoon: legenda::ICOON_LEGENDA,
                commando: legenda::CMD_LEGENDA,
            },
            Tool {
                id: "dwarsprofiel_vo",
                naam: "Dwarsprofiel VO (proef)",
                uitleg: "Functies, met auto, fietser en voetganger",
                icoon: dwarsprofiel::ICOON_VO,
                commando: dwarsprofiel::CMD_VO,
            },
            Tool {
                id: "dwarsprofiel_do",
                naam: "Dwarsprofiel DO (proef)",
                uitleg: "Materiaal, opbouw en maten",
                icoon: dwarsprofiel::ICOON_DO,
                commando: dwarsprofiel::CMD_DO,
            },
        ],
    ),
    (
        "controleren_groep",
        "Controleren",
        &[
            Tool {
                id: "nlcs_controle",
                naam: "NLCS-controle",
                uitleg: "Kloppen de lagen met de standaard?",
                icoon: controle::ICOON,
                commando: controle::CMD_CONTROLE,
            },
            Tool {
                id: "diagnose",
                naam: "Diagnose",
                uitleg: "Technische gegevens als er iets misgaat",
                icoon: r##"<path d="M6 4.5h12v15H6zM9 11.5l2.2 2.2L15 9"/>"##,
                commando: CMD_DIAG,
            },
        ],
    ),
];

/// De tools van een groep die deze gebruiker te zien krijgt.
fn zichtbaar(tools: &'static [Tool]) -> impl Iterator<Item = &'static Tool> {
    let proef = dwarsprofiel::aan();
    tools.iter().filter(move |t| {
        proef || ![dwarsprofiel::CMD_VO, dwarsprofiel::CMD_DO].contains(&t.commando)
    })
}

/// Een klik op een regel geeft de id door, geen commando.
pub(super) fn commando_van(id: &str) -> Option<&'static str> {
    let id = if id == MET_FOTO { ZONDER_FOTO } else { id };
    GROEPEN
        .iter()
        .flat_map(|(_, _, tools)| zichtbaar(tools))
        .find(|tool| tool.id == id)
        .map(|tool| tool.commando)
}

fn vast(breedte: f32, control: DialogControl) -> DialogControl {
    DialogControl::Sized {
        controls: vec![control],
        width: ControlWidth::Fixed(breedte),
    }
}

/// Onder de naam van de luchtfoto: van wanneer hij is, met een jaar terug en een
/// jaar verder ernaast. `NlcsOpentoolPlugin::toon_foto` vult het in.
fn fotojaren() -> DialogControl {
    let pijl = |id: &str, label: &str, commando: &str| {
        vast(
            PIJL_BREEDTE,
            DialogControl::Button {
                id: id.to_string(),
                label: label.to_string(),
                action: Some(commando.to_string()),
                align_h: Some(HorizontalAlign::Center),
                width: Some(PIJL_BREEDTE),
            },
        )
    };
    DialogControl::Row {
        controls: vec![
            pijl(luchtfoto::OUDER, "◀", luchtfoto::CMD_OUDER),
            pijl(luchtfoto::NIEUWER, "▶", luchtfoto::CMD_NIEUWER),
            DialogControl::Sized {
                controls: vec![DialogControl::Label {
                    id: luchtfoto::DATUM.to_string(),
                    text: String::new(),
                    align_h: None,
                }],
                width: ControlWidth::Fill(1),
            },
        ],
        align_h: None,
        align_v: Some(VerticalAlign::Middle),
    }
}

fn regel(tool: &Tool) -> DialogControl {
    let naamregel = |id: &str, uitleg: Option<&str>| DialogControl::ListRow {
        id: id.to_string(),
        title: tool.naam.to_string(),
        detail: uitleg.map(str::to_string),
        detail_style: TextStyle::Muted,
        mark: None,
        note: None,
        button: None,
        icon: None,
        tree: ListTreeRow::default(),
        heads_group: false,
    };
    let mut tekst = vec![naamregel(tool.id, Some(tool.uitleg))];
    if tool.commando == bron::CMD_FOTO {
        // Staat er een foto, dan komen de datum en de pijlen op de plek van de uitleg.
        tekst.push(naamregel(MET_FOTO, None));
        tekst.push(fotojaren());
    }
    DialogControl::Row {
        controls: vec![
            vast(
                ICOON_BREEDTE,
                DialogControl::ImageButton {
                    id: format!("{}_icoon", tool.id),
                    label: None,
                    svg: tegel_svg(tool.icoon, &[], false, false),
                    height: Some(ICOON_HOOGTE),
                    action: Some(tool.commando.to_string()),
                },
            ),
            DialogControl::Sized {
                controls: tekst,
                width: ControlWidth::Fill(1),
            },
        ],
        align_h: None,
        align_v: Some(VerticalAlign::Top),
    }
}

/// Alles wat u binnenhaalt. Zonder kop, want die staat al op het tabblad.
pub(super) fn tabblad_ondergrond() -> DialogControl {
    tabblad(&GROEPEN[..1], false)
}

/// Alles waarmee u iets met de eigen tekening doet.
pub(super) fn tabblad_tools() -> DialogControl {
    tabblad(&GROEPEN[1..], true)
}

fn tabblad(groepen: &[(&str, &str, &'static [Tool])], met_kop: bool) -> DialogControl {
    DialogControl::Column {
        controls: groepen
            .iter()
            .map(|(id, titel, tools)| DialogControl::Fields {
                id: id.to_string(),
                title: met_kop.then(|| titel.to_string()),
                controls: zichtbaar(tools).map(regel).collect(),
                collapsed: false,
            })
            .collect(),
        align_h: None,
        align_v: None,
    }
}

pub(super) fn lintgroepen() -> Vec<RibbonGroup> {
    let knop = |id, label, svg| {
        RibbonItem::LargeTool(ToolDef {
            id,
            label,
            icon: lint_icoon(svg),
            event: ModuleEvent::Command(id.to_string()),
        })
    };
    let mut groepen = vec![RibbonGroup {
        title: "Laag",
        tools: vec![knop(CMD_LAAG, "NLCS laag kiezen", logo_svg())],
    }];
    groepen.extend(GROEPEN.iter().map(|(_, title, tools)| {
        RibbonGroup {
            title,
            tools: zichtbaar(tools)
                .map(|tool| {
                    let icoon = tegel_svg(tool.icoon, &[], false, false);
                    knop(tool.commando, tool.naam, icoon)
                })
                .collect(),
        }
    }));
    groepen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn het_dwarsprofiel_staat_er_alleen_met_de_proef_aan() {
        let knoppen = || {
            let lint = lintgroepen().iter().map(|g| g.tools.len()).sum::<usize>();
            let tab = format!("{:?}", tabblad_tools())
                .matches("Dwarsprofiel")
                .count();
            (lint, tab, commando_van("dwarsprofiel_vo"))
        };
        assert_eq!(knoppen(), (15, 0, None));
        std::fs::create_dir_all(settings_dir()).unwrap();
        std::fs::write(settings_dir().join("proef-dwarsprofiel.txt"), "").unwrap();
        assert_eq!(knoppen(), (17, 2, Some(dwarsprofiel::CMD_VO)));
        std::fs::remove_dir_all(settings_dir()).unwrap();
    }

    #[test]
    fn lint_en_tabblad_hebben_dezelfde_tools() {
        let groepen = lintgroepen();
        let titels: Vec<_> = groepen.iter().map(|g| g.title).collect();
        assert_eq!(
            titels,
            ["Laag", "Ondergrond", "Bewerken", "Maken", "Controleren"]
        );
        let aantal: usize = GROEPEN
            .iter()
            .map(|(_, _, tools)| zichtbaar(tools).count())
            .sum();
        assert_eq!(aantal, 14);
        for (groep, (_, _, tools)) in groepen[1..].iter().zip(&GROEPEN) {
            assert_eq!(groep.tools.len(), zichtbaar(tools).count());
            for (item, tool) in groep.tools.iter().zip(zichtbaar(tools)) {
                let RibbonItem::LargeTool(knop) = item else {
                    panic!("{} hoort een grote knop te zijn", tool.naam);
                };
                assert_eq!((knop.id, knop.label), (tool.commando, tool.naam));
                assert_eq!(commando_van(tool.id), Some(tool.commando));
            }
        }
        assert_eq!(commando_van("boom"), None);
        assert_eq!(GROEPEN[0].0, "ondergrond_groep");
    }
}
