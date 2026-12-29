//! De taludroutine in de tekening: kruin en teen lezen, het talud als blok
//! plaatsen en het opnieuw maken als de lijnen zijn gewijzigd. Het rekenwerk
//! staat in `nlcs_core::talud`.
//!
//! Het blok onthoudt in XDATA welke lijnen erbij horen. Bijwerken maakt een
//! nieuw blok en haalt het oude weg: `update_entity` van de host weigert een
//! andere bloknaam (`validate_entity_mutation`, v2026.52).

use super::*;
use acadrust::types::{Matrix3, Vector2};
use acadrust::xdata::{ExtendedDataRecord, XDataValue};
use nlcs_core::talud::{bereken, Lijn, Talud};
use ocs_plugin_api::host::document::entities::{Polyline3D, Spline};
use std::f64::consts::TAU;

pub(super) const CMD_TALUD: &str = "NLCS_TALUD";
pub(super) const CMD_TALUD_BIJWERKEN: &str = "NLCS_TALUD_BIJWERKEN";
/// De regel in het rechtermuismenu van een talud, zie `declarations`.
pub(super) const MENU_TALUD_BIJWERKEN: &str = "talud_bijwerken";
pub(super) const XDATA_APP: &str = "OPEN_NLCS_STUDIO";
const XDATA_SOORT: &str = "TALUD";
const BLOK_PREFIX: &str = "NLCS_TALUD_";
const KNOP_HOOGTE: f32 = 40.0;
/// Kruin en teen in geel, met om en om een lange en een korte taludlijn.
const ICOON_TEKENEN: &str = r##"<path stroke="#fefefe" stroke-width="1.1" d="M7.6 6L4.6 18M12 6V18M16.4 6L19.4 18M9.8 6L9 12M14.2 6L15 12"/><path d="M6.5 6H17.5M3.8 18.3H20.2"/>"##;
/// Hetzelfde talud, met een ronde pijl op de plek waar het opnieuw komt.
const ICOON_BIJWERKEN: &str = r##"<path stroke="#fefefe" stroke-width="1.1" d="M7.6 6L4.6 18M9.8 6L9 12M12 6V9"/><path d="M6.5 6H17.5M3.8 18.3H7.6"/><path stroke-width="1.8" d="M19.8 15.8A4.2 4.2 0 1 1 17.9 12.3"/><path d="M19.4 10.2V13.2H16.4Z" fill="#ffd23f" stroke-width="0.8"/>"##;
/// Vertex van een vloeiende polylijn die zelf niet op de lijn ligt.
const STUURPUNT: u8 = 16;

/// Wat `TaludCommando` van de gebruiker heeft gehoord.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct TaludOpdracht {
    pub kruin: Handle,
    pub teen: Handle,
    /// In meters.
    pub afstand: f64,
    /// Kruin en teen op hun NLCS-laag zetten.
    pub op_laag: bool,
}

/// Of dit blok een talud van deze tool is.
pub(super) fn is_talud(insert: &Insert) -> bool {
    Herkomst::van(insert).is_some()
}

/// Vraagt de afstand en laat daarna de kruin en de teen aanwijzen.
pub(super) struct TaludCommando {
    pub keuze: Arc<Mutex<Option<Aangewezen>>>,
    /// De afstand en of de lijnen op hun laag moeten; leeg tot de dialoog klaar is.
    pub instelling: Option<(f64, bool)>,
    pub kruin: Option<Handle>,
}

impl InteractiveCommand for TaludCommando {
    fn prompt(&self) -> String {
        match (self.instelling, self.kruin) {
            (None, _) => "NLCS talud: kies de afstand tussen de taludlijnen",
            (_, None) => "NLCS talud: klik de kruin (de hoge kant)",
            _ => "NLCS talud: klik de teen (de lage kant)",
        }
        .to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        if self.instelling.is_some() {
            return None;
        }
        Some(
            DialogDef::new("Talud tekenen")
                .submit_label("Verder")
                .cancel_label("Annuleren")
                .with_control(DialogControl::Number {
                    id: "talud_afstand".to_string(),
                    label: "Afstand tussen de taludlijnen (m)".to_string(),
                    default: 1.0,
                    min: Some(0.01),
                    max: None,
                    step: Some(0.5),
                })
                .with_control(DialogControl::Checkbox {
                    id: "talud_op_laag".to_string(),
                    label: "Kruin en teen op de NLCS-laag zetten".to_string(),
                    default: true,
                })
                .with_control(DialogControl::InfoText {
                    text: "Klik na Verder eerst de kruin (hoog) en dan de teen (laag).".to_string(),
                    align_h: None,
                }),
        )
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(velden) = antwoord else {
            return CommandStep::Cancel;
        };
        let afstand = match velden.get("talud_afstand") {
            Some(DialogValue::Number(getal)) => *getal,
            _ => 1.0,
        };
        let op_laag = !matches!(velden.get("talud_op_laag"), Some(DialogValue::Bool(false)));
        self.instelling = Some((afstand, op_laag));
        CommandStep::NeedPoint
    }

    fn needs_object_pick(&self) -> bool {
        self.instelling.is_some()
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        let Some((afstand, op_laag)) = self.instelling else {
            return CommandStep::NeedPoint;
        };
        if handle.is_null() || self.kruin == Some(handle) {
            return CommandStep::NeedPoint;
        }
        let Some(kruin) = self.kruin else {
            self.kruin = Some(handle);
            return CommandStep::NeedPoint;
        };
        *self.keuze.lock().unwrap() = Some(Aangewezen::Talud(TaludOpdracht {
            kruin,
            teen: handle,
            afstand,
            op_laag,
        }));
        CommandStep::Done
    }

    fn on_object_pick_ref(&mut self, pick: ocs_plugin_api::host::ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// Wat een geplaatst talud over zichzelf onthoudt.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Herkomst {
    /// Het blok zelf. Bij een kopie klopt dit niet meer.
    zelf: Handle,
    kruin: Handle,
    teen: Handle,
    /// In tekeningeenheden.
    afstand: f64,
}

impl Herkomst {
    fn record(self) -> ExtendedDataRecord {
        ExtendedDataRecord {
            application_name: XDATA_APP.to_string(),
            values: vec![
                XDataValue::String(XDATA_SOORT.to_string()),
                XDataValue::Handle(self.zelf),
                XDataValue::Handle(self.kruin),
                XDataValue::Handle(self.teen),
                XDataValue::Real(self.afstand),
            ],
        }
    }

    fn van(insert: &Insert) -> Option<Self> {
        let records = insert.common.extended_data.records();
        let record = records.iter().find(|r| r.application_name == XDATA_APP)?;
        match record.values.as_slice() {
            [XDataValue::String(soort), XDataValue::Handle(zelf), XDataValue::Handle(kruin), XDataValue::Handle(teen), XDataValue::Real(afstand)]
                if soort == XDATA_SOORT =>
            {
                Some(Self {
                    zelf: *zelf,
                    kruin: *kruin,
                    teen: *teen,
                    afstand: *afstand,
                })
            }
            _ => None,
        }
    }
}

/// In hoeveel stukken een boog moet om binnen `marge` van de echte boog te
/// blijven.
fn boogstukken(straal: f64, hoek: f64, marge: f64) -> usize {
    let stap = 2.0 * (1.0 - (marge / straal).min(0.5)).acos();
    ((hoek.abs() / stap).ceil() as usize).clamp(4, 4000)
}

/// De punten van een polylijn met bogen (`bulge`), in het vlak van de polylijn.
fn met_bogen(hoekpunten: &[(f64, f64, f64)], gesloten: bool, marge: f64) -> Vec<(f64, f64)> {
    let mut uit = Vec::new();
    for (i, &(x, y, bulge)) in hoekpunten.iter().enumerate() {
        uit.push((x, y));
        let volgende = match hoekpunten.get(i + 1) {
            Some(punt) => *punt,
            None if gesloten => hoekpunten[0],
            None => break,
        };
        let (dx, dy) = (volgende.0 - x, volgende.1 - y);
        let koorde = dx.hypot(dy);
        if bulge.abs() < 1e-9 || koorde < 1e-12 {
            continue;
        }
        // De bulge is de tangens van een kwart van de booghoek.
        let hoek = 4.0 * bulge.atan();
        let f = (1.0 - bulge * bulge) / (4.0 * bulge);
        let (cx, cy) = (x + dx / 2.0 - dy * f, y + dy / 2.0 + dx * f);
        let n = boogstukken((x - cx).hypot(y - cy), hoek, marge);
        for k in 1..n {
            let (sin, cos) = (hoek * k as f64 / n as f64).sin_cos();
            let (rx, ry) = (x - cx, y - cy);
            uit.push((cx + rx * cos - ry * sin, cy + rx * sin + ry * cos));
        }
    }
    uit
}

/// Een punt op een NURBS-kromme (de Boor), met gewichten.
fn de_boor(graad: usize, knopen: &[f64], punten: &[[f64; 4]], u: f64) -> Vector3 {
    let mut vak = graad;
    while vak + 1 < punten.len() && u >= knopen[vak + 1] {
        vak += 1;
    }
    let mut d: Vec<[f64; 4]> = punten[vak - graad..=vak].to_vec();
    for r in 1..=graad {
        for j in (r..=graad).rev() {
            let i = j + vak - graad;
            let breedte = knopen[i + graad + 1 - r] - knopen[i];
            let a = if breedte.abs() < 1e-15 {
                0.0
            } else {
                (u - knopen[i]) / breedte
            };
            let vorige = d[j - 1];
            for (nu, vorig) in d[j].iter_mut().zip(vorige) {
                *nu = vorig * (1.0 - a) + *nu * a;
            }
        }
    }
    let [x, y, z, w] = d[graad];
    Vector3::new(x / w, y / w, z / w)
}

/// De punten van een spline. Zonder stuurpunten loopt hij vloeiend door zijn
/// `fit_points`, zoals de host hem tekent.
fn splinepunten(spline: &Spline, afstand: f64) -> Vec<Vector3> {
    let aantal = |punten: &[Vector3]| {
        let lengte: f64 = punten.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        ((lengte / (afstand * 0.1)) as usize).clamp(punten.len() * 16, 8000)
    };
    let stuur = &spline.control_points;
    let graad = usize::try_from(spline.degree).unwrap_or(3).max(1);
    if stuur.len() > graad {
        let knopen = if spline.knots.len() == stuur.len() + graad + 1 {
            spline.knots.clone()
        } else {
            Spline::generate_clamped_knots(graad, stuur.len())
        };
        let gewogen: Vec<[f64; 4]> = stuur
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let w = if spline.weights.len() == stuur.len() {
                    spline.weights[i]
                } else {
                    1.0
                };
                [p.x * w, p.y * w, p.z * w, w]
            })
            .collect();
        let (van, tot) = (knopen[graad], knopen[stuur.len()]);
        let n = aantal(stuur);
        return (0..=n)
            .map(|i| {
                de_boor(
                    graad,
                    &knopen,
                    &gewogen,
                    van + (tot - van) * i as f64 / n as f64,
                )
            })
            .collect();
    }
    let mut q = spline.fit_points.clone();
    q.dedup_by(|a, b| (*a - *b).length() < 1e-9);
    if q.len() < 3 {
        return q;
    }
    // Kubische spline door de punten: per punt de richting `m`, zo dat de
    // kromming doorloopt (Thomas-algoritme).
    let laatste = q.len() - 1;
    let h: Vec<f64> = q
        .windows(2)
        .map(|w| {
            let d = (w[1] - w[0]).length();
            match spline.knot_parameterization {
                1 => d.sqrt(),
                2 => 1.0,
                _ => d,
            }
        })
        .collect();
    let helling: Vec<Vector3> = (0..laatste)
        .map(|i| (q[i + 1] - q[i]) * (1.0 / h[i]))
        .collect();
    let koorde: f64 = q.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let snelheid = koorde / h.iter().sum::<f64>();
    let einde = |richting: Vector3, helling: Vector3| {
        if richting.length() < 1e-12 {
            (2.0, 1.0, helling * 3.0)
        } else {
            (1.0, 0.0, richting.normalize() * snelheid)
        }
    };
    let (mut boven, mut m) = (vec![0.0; q.len()], vec![Vector3::ZERO; q.len()]);
    let (diag, naast, rechts) = einde(spline.begin_tangent, helling[0]);
    boven[0] = naast / diag;
    m[0] = rechts * (1.0 / diag);
    for i in 1..=laatste {
        let (onder, diag, naast, rechts) = if i == laatste {
            let (diag, onder, rechts) = einde(spline.end_tangent, helling[i - 1]);
            (onder, diag, 0.0, rechts)
        } else {
            (
                h[i],
                2.0 * (h[i - 1] + h[i]),
                h[i - 1],
                (helling[i - 1] * h[i] + helling[i] * h[i - 1]) * 3.0,
            )
        };
        let deler = diag - onder * boven[i - 1];
        boven[i] = naast / deler;
        m[i] = (rechts - m[i - 1] * onder) * (1.0 / deler);
    }
    for i in (0..laatste).rev() {
        m[i] = m[i] - m[i + 1] * boven[i];
    }
    let per_stuk = aantal(&q).div_ceil(laatste);
    let mut uit = vec![q[0]];
    for i in 0..laatste {
        for k in 1..=per_stuk {
            let t = k as f64 / per_stuk as f64;
            let (t2, t3) = (t * t, t * t * t);
            uit.push(
                q[i] * (2.0 * t3 - 3.0 * t2 + 1.0)
                    + m[i] * (h[i] * (t3 - 2.0 * t2 + t))
                    + q[i + 1] * (3.0 * t2 - 2.0 * t3)
                    + m[i + 1] * (h[i] * (t3 - t2)),
            );
        }
    }
    uit
}

/// De lijn als punten in wereldcoördinaten; bogen in korte stukjes.
pub(super) fn als_lijn(entiteit: &EntityType, afstand: f64) -> Result<Lijn, String> {
    let marge = afstand * 0.002;
    // Een gespiegeld object heeft zijn eigen assenstelsel.
    let wereld = |normaal: Vector3, x: f64, y: f64, z: f64| {
        Matrix3::arbitrary_axis(normaal) * Vector3::new(x, y, z)
    };
    let cirkel = |midden: Vector3, straal: f64, normaal: Vector3, van: f64, hoek: f64| {
        let n = boogstukken(straal, hoek, marge);
        (0..=n)
            .map(|i| {
                let (sin, cos) = (van + hoek * i as f64 / n as f64).sin_cos();
                wereld(
                    normaal,
                    midden.x + straal * cos,
                    midden.y + straal * sin,
                    midden.z,
                )
            })
            .collect::<Vec<_>>()
    };
    let stuurpunt = |vlaggen: u8| vlaggen & STUURPUNT != 0;
    let (mut punten, mut gesloten): (Vec<Vector3>, bool) = match entiteit {
        EntityType::Line(lijn) => (vec![lijn.start, lijn.end], false),
        EntityType::Arc(boog) => (
            cirkel(
                boog.center,
                boog.radius,
                boog.normal,
                boog.start_angle,
                boog.sweep_angle(),
            ),
            false,
        ),
        EntityType::Circle(c) => (cirkel(c.center, c.radius, c.normal, 0.0, TAU), true),
        EntityType::Ellipse(e) => {
            let hoek = match (e.end_parameter - e.start_parameter).rem_euclid(TAU) {
                rest if rest < 1e-9 => TAU,
                rest => rest,
            };
            let korte_as = e.normal.normalize().cross(&e.major_axis) * e.minor_axis_ratio;
            let n = boogstukken(e.major_axis.length(), hoek, marge);
            let punten = (0..=n).map(|i| {
                let (sin, cos) = (e.start_parameter + hoek * i as f64 / n as f64).sin_cos();
                e.center + e.major_axis * cos + korte_as * sin
            });
            (punten.collect(), false)
        }
        EntityType::LwPolyline(p) => {
            let hoekpunten: Vec<_> = p
                .vertices
                .iter()
                .map(|v| (v.location.x, v.location.y, v.bulge))
                .collect();
            let punten = met_bogen(&hoekpunten, p.is_closed, marge);
            (
                punten
                    .into_iter()
                    .map(|(x, y)| wereld(p.normal, x, y, p.elevation))
                    .collect(),
                p.is_closed,
            )
        }
        EntityType::Polyline2D(p) => {
            let hoekpunten: Vec<_> = p
                .vertices
                .iter()
                .filter(|v| !stuurpunt(v.flags.bits()))
                .map(|v| (v.location.x, v.location.y, v.bulge))
                .collect();
            let punten = met_bogen(&hoekpunten, p.is_closed(), marge);
            (
                punten
                    .into_iter()
                    .map(|(x, y)| wereld(p.normal, x, y, p.elevation))
                    .collect(),
                p.is_closed(),
            )
        }
        EntityType::Polyline(p) => (
            p.vertices
                .iter()
                .filter(|v| !stuurpunt(v.flags.bits()))
                .map(|v| v.location)
                .collect(),
            p.is_closed(),
        ),
        EntityType::Polyline3D(p) => (
            p.vertices
                .iter()
                .filter(|v| v.flags & i32::from(STUURPUNT) == 0)
                .map(|v| v.position)
                .collect(),
            p.is_closed(),
        ),
        EntityType::Spline(s) => (splinepunten(s, afstand), s.flags.closed),
        _ => {
            return Err(
                "kies voor de kruin en de teen een lijn, polylijn, boog, cirkel, ellips of \
                 spline."
                    .to_string(),
            )
        }
    };
    if let [eerste, .., laatste] = punten.as_slice() {
        if punten.len() > 3 && (*eerste - *laatste).length() < afstand * 1e-4 {
            gesloten = true;
            punten.pop();
        }
    }
    Ok(Lijn {
        punten: punten.iter().map(|p| [p.x, p.y, p.z]).collect(),
        gesloten,
    })
}

/// Een berekend talud, met de lijnen waar het bij hoort.
struct Berekend {
    talud: Talud,
    kruin: EntityType,
    teen: EntityType,
    afstand: f64,
    /// "kruin" of "teen" als die overal op 0 ligt en de ander niet.
    op_nul: Option<&'static str>,
}

fn bereken_tussen(
    host: &dyn HostApi,
    kruin: Handle,
    teen: Handle,
    afstand: f64,
) -> Result<Berekend, String> {
    let mut gelezen = host.entities_batch(&[kruin, teen])?.into_iter();
    let (Some(Some(mut kruin)), Some(Some(mut teen))) = (gelezen.next(), gelezen.next()) else {
        return Err("de kruin of de teen bestaat niet meer.".to_string());
    };
    let (mut hoog, mut laag) = (als_lijn(&kruin, afstand)?, als_lijn(&teen, afstand)?);
    let talud = bereken(&hoog, &laag, afstand)?;
    if talud.omgewisseld {
        std::mem::swap(&mut kruin, &mut teen);
        std::mem::swap(&mut hoog, &mut laag);
    }
    let nul = |lijn: &Lijn| lijn.punten.iter().all(|p| p[2] == 0.0);
    let op_nul = match (nul(&hoog), nul(&laag)) {
        (true, false) => Some("kruin"),
        (false, true) => Some("teen"),
        _ => None,
    };
    Ok(Berekend {
        talud,
        kruin,
        teen,
        afstand,
        op_nul,
    })
}

impl NlcsOpentoolPlugin {
    pub(super) fn tools_tab() -> DialogControl {
        // Elk in een kolom, zodat ze even breed zijn; zie `GEOMETRIE_KNOPPEN`.
        let knop = |id: &str, label: &str, icoon: &str, commando: &str| DialogControl::Column {
            controls: vec![DialogControl::ImageButton {
                id: id.to_string(),
                label: Some(label.to_string()),
                svg: tegel_svg(icoon, &[], false, false),
                height: Some(KNOP_HOOGTE),
                action: Some(commando.to_string()),
            }],
            align_h: None,
            align_v: None,
        };
        DialogControl::Column {
            controls: vec![
                DialogControl::Fields {
                    id: "ondergrond_groep".to_string(),
                    title: Some("Ondergrond".to_string()),
                    controls: vec![
                        DialogControl::Row {
                            controls: vec![
                                knop(
                                    "bgt_downloaden",
                                    "BGT downloaden",
                                    bgt::ICOON_BGT,
                                    bgt::CMD_BGT,
                                ),
                                knop(
                                    "ondergrond_stijl",
                                    "Stijl van de BGT",
                                    stijl::ICOON_STIJL,
                                    stijl::CMD_STIJL,
                                ),
                            ],
                            align_h: None,
                            align_v: None,
                        },
                        DialogControl::Row {
                            controls: vec![
                                knop(
                                    "kadaster_downloaden",
                                    "Kadaster",
                                    bron::ICOON_KADASTER,
                                    bron::CMD_KADASTER,
                                ),
                                knop("gwsw_downloaden", "GWSW", bron::ICOON_RIOOL, bron::CMD_RIOOL),
                                knop("ahn_downloaden", "AHN", bron::ICOON_AHN, bron::CMD_AHN),
                            ],
                            align_h: None,
                            align_v: None,
                        },
                        knop(
                            "luchtfoto_downloaden",
                            "Luchtfoto",
                            bron::ICOON_FOTO,
                            bron::CMD_FOTO,
                        ),
                        DialogControl::Label {
                            id: luchtfoto::DATUM.to_string(),
                            text: String::new(),
                            align_h: Some(ocs_plugin_api::dialog::HorizontalAlign::Center),
                        },
                        DialogControl::Row {
                            controls: [
                                (luchtfoto::OUDER, "◀ Ouder", luchtfoto::CMD_OUDER),
                                (luchtfoto::NIEUWER, "Nieuwer ▶", luchtfoto::CMD_NIEUWER),
                            ]
                            .map(|(id, label, commando)| DialogControl::Button {
                                id: id.to_string(),
                                label: label.to_string(),
                                action: Some(commando.to_string()),
                                align_h: Some(ocs_plugin_api::dialog::HorizontalAlign::Center),
                                width: None,
                            })
                            .to_vec(),
                            align_h: Some(ocs_plugin_api::dialog::HorizontalAlign::Center),
                            align_v: None,
                        },
                        DialogControl::InfoText {
                            text: "Kies een gebied op de kaart; het resultaat komt meteen in de \
                               tekening. Kadaster: grenzen en perceelnummers. GWSW: riolering. \
                               AHN: hoogtes. Luchtfoto: onder de tekening."
                                .to_string(),
                            align_h: None,
                        },
                    ],
                    collapsed: false,
                },
                DialogControl::Fields {
                    id: "status_groep".to_string(),
                    title: Some("Status".to_string()),
                    controls: vec![
                        knop(
                            "status_wijzigen",
                            "Status wijzigen",
                            status::ICOON_STATUS,
                            status::CMD_STATUS_WIJZIGEN,
                        ),
                        DialogControl::InfoText {
                            text:
                                "Kies van welke naar welke status, bijvoorbeeld van Nieuw naar Bestaand. Selecteer \
                                 daarna de objecten en druk op Enter."
                                    .to_string(),
                            align_h: None,
                        },
                    ],
                    collapsed: false,
                },
                DialogControl::Fields {
                    id: "talud_groep".to_string(),
                    title: Some("Talud".to_string()),
                    controls: vec![
                        DialogControl::InfoText {
                            text: "Tekent taludlijnen tussen een kruin en een teen. Liggen die op \
                               hoogte, dan worden het 3D-lijnen van hoog naar laag."
                                .to_string(),
                            align_h: None,
                        },
                        DialogControl::Row {
                            controls: vec![
                                knop("talud_tekenen", "Talud tekenen", ICOON_TEKENEN, CMD_TALUD),
                                knop(
                                    "taluds_bijwerken",
                                    "Alles bijwerken",
                                    ICOON_BIJWERKEN,
                                    CMD_TALUD_BIJWERKEN,
                                ),
                            ],
                            align_h: None,
                            align_v: None,
                        },
                        DialogControl::InfoText {
                            text: "Kruin of teen gewijzigd? Dubbelklik op het talud om het bij te \
                               werken."
                                .to_string(),
                            align_h: None,
                        },
                    ],
                    collapsed: false,
                },
            ],
            align_h: None,
            align_v: None,
        }
    }

    pub(super) fn start_talud(state: &PluginState, host: &mut dyn HostApi) {
        *state.wizard.aangewezen.lock().unwrap() = None;
        host.start_interactive(Box::new(TaludCommando {
            keuze: Arc::clone(&state.wizard.aangewezen),
            instelling: None,
            kruin: None,
        }));
    }

    /// Zorgt dat de laag van een taludobject bestaat en geeft de naam. Status en
    /// vakdiscipline komen uit `zoals`, of anders uit het paneel.
    fn talud_laag(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        object: &str,
        element: &str,
        zoals: Option<&LayerName>,
    ) -> Option<String> {
        let obj = object_tree()
            .iter()
            .find(|obj| obj.hoofdgroep == "GW" && obj.omschrijving == object)?;
        let bewaard = state.wizard.clone();
        if let Some(laag) = zoals {
            if let Some(index) = STATUS_UI.iter().position(|(_, code)| *code == laag.status) {
                state.wizard.status_index = index;
            }
            if let Some(index) = discipline_codes()
                .iter()
                .position(|code| *code == laag.discipline)
            {
                state.wizard.discipline_index = index;
            }
            state.wizard.substatus_value = laag.substatus.map_or(0.0, f64::from);
        }
        state.wizard.active_mode = Some(if element == "S" {
            DrawMode::Symbolen
        } else {
            DrawMode::Geometrie
        });
        state.wizard.weergave_index = 0;
        Self::select_object_for_restore(state, obj);
        state.wizard.variant_index = state
            .wizard
            .variant_codes
            .iter()
            .position(|code| code == element)
            .unwrap_or(0);
        let laag = Self::maak_laag(state, host, false)
            .then(|| Self::compose_layer(state).ok())
            .flatten()
            .map(|spec| spec.layer_name);
        state.wizard = bewaard;
        laag
    }

    /// Zet het talud als blok in de tekening. `oud` is het blok dat het vervangt.
    /// `Err(None)`: de melding staat er al.
    fn plaats_talud(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        berekend: &Berekend,
        oud: Option<&Insert>,
    ) -> Result<Handle, Option<String>> {
        let zoals = oud
            .and_then(|insert| LayerName::parse(&insert.common.layer).ok())
            .filter(|laag| laag.hoofdgroep == "GW" && laag.object == "TALUD");
        let mut laag = |host: &mut dyn HostApi, object: &str, element: &str| {
            Self::talud_laag(state, host, object, element, zoals.as_ref()).ok_or(None)
        };
        let bloklaag = laag(host, "TALUD", "S")?;
        let lang = laag(host, "TALUDARCERING_LANG", "G")?;
        let kort = laag(host, "TALUDARCERING_KORT", "G")?;

        // De lijnen krijgen hier al blokcoördinaten en `BlockCreate` basispunt 0:
        // de host verschuift ze met het basispunt én bewaart dat bij het blok.
        let lijnen = &berekend.talud.lijnen;
        let nul = lijnen.first().ok_or(None)?.van;
        let entiteiten: Vec<EntityType> = lijnen
            .iter()
            .map(|lijn| {
                let laagnaam = if lijn.lang { &lang } else { &kort };
                let [van, naar] =
                    [lijn.van, lijn.naar].map(|p| [p[0] - nul[0], p[1] - nul[1], p[2]]);
                let mut entiteit = if berekend.talud.is_3d {
                    let punten = [van, naar].map(|p| Vector3::new(p[0], p[1], p[2]));
                    EntityType::Polyline3D(Polyline3D::from_points(punten.to_vec()))
                } else {
                    let punten = [van, naar].map(|p| Vector2::new(p[0], p[1]));
                    let mut lijn = LwPolyline::from_points(punten.to_vec());
                    lijn.elevation = van[2];
                    EntityType::LwPolyline(lijn)
                };
                entiteit.common_mut().layer = laagnaam.clone();
                entiteit
            })
            .collect();

        let naam = (1..)
            .map(|n| format!("{BLOK_PREFIX}{n}"))
            .find(|naam| host.document().block_records.get(naam).is_none())
            .ok_or(None)?;
        let ruim_op = |host: &mut dyn HostApi, handles: &[Handle]| {
            for handle in handles.iter().filter(|h| !h.is_null()) {
                host.remove_entity(*handle);
            }
        };
        let aantal = entiteiten.len();
        let handles = host.add_entities(entiteiten);
        if handles.len() != aantal || handles.iter().any(|h| h.is_null()) {
            ruim_op(host, &handles);
            return Err(Some("de lijnen konden niet getekend worden.".to_string()));
        }
        if let Err(fout) = host.table_operation(TableOperation::BlockCreate {
            name: naam.clone(),
            entities: handles.clone(),
            base_point: [0.0; 3],
            erase_originals: true,
            description: Some("Open NLCS Studio talud".to_string()),
        }) {
            ruim_op(host, &handles);
            return Err(Some(format!("het blok kon niet gemaakt worden: {fout}")));
        }
        let mut insert = Insert::new(naam.clone(), Vector3::new(nul[0], nul[1], 0.0));
        insert.common.layer = bloklaag;
        let geplaatst = host
            .add_entities(vec![EntityType::Insert(insert)])
            .first()
            .copied()
            .unwrap_or(Handle::NULL);
        let herkomst = Herkomst {
            zelf: geplaatst,
            kruin: berekend.kruin.common().handle,
            teen: berekend.teen.common().handle,
            afstand: berekend.afstand,
        };
        // Een oud talud op een gesloten laag blijft staan; dan ook geen nieuw.
        let gelukt = !geplaatst.is_null()
            && host.write_record(geplaatst, herkomst.record())
            && oud.is_none_or(|oud| host.remove_entity(oud.common.handle));
        if !gelukt {
            ruim_op(host, &[geplaatst]);
            let _ = host.table_operation(TableOperation::BlockDelete { name: naam });
            return Err(Some(
                "het talud kon niet geplaatst worden. Is de laag op slot?".to_string(),
            ));
        }
        if let Some(oud) = oud.filter(|oud| oud.block_name.starts_with(BLOK_PREFIX)) {
            // Geweigerd zolang een kopie het blok nog gebruikt; dat hoort zo.
            let _ = host.table_operation(TableOperation::BlockDelete {
                name: oud.block_name.clone(),
            });
        }
        Ok(geplaatst)
    }

    pub(super) fn maak_talud(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opdracht: TaludOpdracht,
    ) {
        let per_meter = if Self::insert_units(state, host) == 4 {
            1000.0
        } else {
            1.0
        };
        let berekend = match bereken_tussen(
            host,
            opdracht.kruin,
            opdracht.teen,
            opdracht.afstand * per_meter,
        ) {
            Ok(berekend) => berekend,
            Err(fout) => return Self::error(state, host, &format!("NLCS talud: {fout}")),
        };
        host.begin_undo_group("NLCS talud");
        let uitkomst = Self::plaats_talud(state, host, &berekend, None);
        let mut op_slot = false;
        if uitkomst.is_ok() && opdracht.op_laag {
            for (lijn, object) in [
                (&berekend.kruin, "TALUD_KRUIN"),
                (&berekend.teen, "TALUD_TEEN"),
            ] {
                // Wat al op een NLCS-laag ligt, zoals een insteek, blijft daar.
                if LayerName::parse(&lijn.common().layer).is_ok() {
                    continue;
                }
                if let Some(laag) = Self::talud_laag(state, host, object, "G", None) {
                    let mut lijn = lijn.clone();
                    lijn.common_mut().layer = laag;
                    op_slot |= !host.update_entity(lijn);
                }
            }
        }
        host.end_undo_group();
        match uitkomst {
            Ok(_) => {
                let talud = &berekend.talud;
                let mut melding = format!(
                    "NLCS talud: {} {} getekend.",
                    talud.lijnen.len(),
                    if talud.is_3d {
                        "3D-taludlijnen"
                    } else {
                        "taludlijnen"
                    }
                );
                if talud.omgewisseld {
                    melding.push_str(
                        " De tweede lijn ligt hoger dan de eerste; die is als kruin gebruikt.",
                    );
                }
                if talud.zonder_teen > 0 {
                    melding.push_str(&format!(
                        " Op {} plekken ligt geen teen tegenover de kruin; daar staat geen lijn.",
                        talud.zonder_teen
                    ));
                }
                if let Some(naam) = berekend.op_nul {
                    melding.push_str(&format!(" Let op: de {naam} ligt overal op hoogte 0."));
                }
                if op_slot {
                    melding.push_str(" De kruin of teen kon niet op de NLCS-laag gezet worden.");
                }
                Self::info(state, host, &melding);
            }
            Err(Some(fout)) => Self::error(state, host, &format!("NLCS talud: {fout}")),
            Err(None) => {}
        }
    }

    /// Maakt taluds opnieuw uit hun kruin en teen: die in `keuze`, of alle in de
    /// tekening. De aanroeper opent de undo-groep.
    pub(super) fn werk_taluds_bij(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        keuze: Option<&[Handle]>,
    ) {
        let taluds: Vec<(Insert, Herkomst)> = {
            let doc = host.document();
            doc.entities()
                .filter_map(|entiteit| match entiteit {
                    EntityType::Insert(insert) => Some(insert),
                    _ => None,
                })
                .filter(|insert| keuze.is_none_or(|k| k.contains(&insert.common.handle)))
                // Niet in een ander blok: het nieuwe talud komt in de tekening zelf.
                .filter(|insert| {
                    doc.block_records
                        .iter()
                        .any(|r| r.handle == insert.common.owner_handle && r.is_layout())
                })
                .filter_map(|insert| Some((insert.clone(), Herkomst::van(insert)?)))
                .collect()
        };
        let (mut klaar, mut kopieen, mut fouten) = (Vec::new(), 0, Vec::new());
        for (insert, herkomst) in taluds {
            let handle = insert.common.handle;
            if herkomst.zelf != handle {
                kopieen += 1;
                continue;
            }
            let uitkomst = bereken_tussen(host, herkomst.kruin, herkomst.teen, herkomst.afstand)
                .map_err(Some)
                .and_then(|berekend| Self::plaats_talud(state, host, &berekend, Some(&insert)));
            match uitkomst {
                Ok(nieuw) => klaar.push(nieuw),
                Err(fout) => fouten.push((handle, fout)),
            }
        }
        let mut melding = match (klaar.len(), kopieen, fouten.len()) {
            (0, 0, 0) => "NLCS talud: geen taluds van deze tool gevonden.".to_string(),
            (1, ..) => "NLCS talud: 1 talud bijgewerkt.".to_string(),
            (n, ..) => format!("NLCS talud: {n} taluds bijgewerkt."),
        };
        if kopieen > 0 {
            melding.push_str(&format!(
                " {kopieen} overgeslagen: een kopie heeft geen eigen kruin en teen. Teken daar \
                 een nieuw talud."
            ));
        }
        Self::info(state, host, &melding);
        if fouten.is_empty() {
            if keuze.is_some() && !klaar.is_empty() {
                let _ = host.set_selection(&klaar);
            }
            return;
        }
        let handles: Vec<Handle> = fouten.iter().map(|(handle, _)| *handle).collect();
        let _ = host.set_selection(&handles);
        let reden = fouten.iter().find_map(|(_, fout)| fout.clone());
        Self::error(
            state,
            host,
            &format!(
                "NLCS talud: {} niet bijgewerkt en nu geselecteerd: {}",
                fouten.len(),
                reden.unwrap_or_else(|| "de laag kon niet gemaakt worden.".to_string())
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ocs_plugin_api::host::document::entities::{Arc as Boog, Ellipse};

    /// De grootste afstand van een punt tot de cirkel om (0,0) met straal `r`.
    fn afwijking(lijn: &Lijn, r: f64) -> f64 {
        lijn.punten
            .iter()
            .map(|p| (p[0].hypot(p[1]) - r).abs())
            .fold(0.0, f64::max)
    }

    #[test]
    fn bogen_worden_punten_op_de_boog() {
        // Halve cirkel als bulge: van (10,0) linksom over (0,10) naar (-10,0).
        let mut pline = LwPolyline::from_points(vec![Vector2::new(10.0, 0.0)]);
        pline.vertices[0].bulge = 1.0;
        pline.add_point(Vector2::new(-10.0, 0.0));
        pline.elevation = 3.0;
        let lijn = als_lijn(&EntityType::LwPolyline(pline.clone()), 1.0).unwrap();
        assert!(afwijking(&lijn, 10.0) < 1e-9 && lijn.punten.len() > 20);
        assert!(lijn.punten.iter().all(|p| p[1] > -1e-9 && p[2] == 3.0));
        // Gespiegeld (normaal omlaag) ligt x andersom, en de hoogte ook.
        pline.normal = Vector3::new(0.0, 0.0, -1.0);
        let lijn = als_lijn(&EntityType::LwPolyline(pline), 1.0).unwrap();
        assert!((lijn.punten[0][0] + 10.0).abs() < 1e-9 && lijn.punten[0][2] == -3.0);

        let boog = Boog::from_center_radius_angles(Vector3::ZERO, 50.0, 6.0, 0.5);
        let lijn = als_lijn(&EntityType::Arc(boog), 1.0).unwrap();
        assert!(afwijking(&lijn, 50.0) < 1e-9 && !lijn.gesloten);
        let cirkel = Circle {
            radius: 7.0,
            ..Circle::default()
        };
        let lijn = als_lijn(&EntityType::Circle(cirkel), 1.0).unwrap();
        assert!(afwijking(&lijn, 7.0) < 1e-9 && lijn.gesloten);
        let ellips = Ellipse {
            major_axis: Vector3::new(0.0, 8.0, 0.0),
            minor_axis_ratio: 0.5,
            start_parameter: 0.0,
            end_parameter: TAU,
            ..Ellipse::default()
        };
        let lijn = als_lijn(&EntityType::Ellipse(ellips), 1.0).unwrap();
        assert!(lijn.gesloten);
        for p in &lijn.punten {
            assert!(((p[0] / 4.0).powi(2) + (p[1] / 8.0).powi(2) - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn splines_met_stuurpunten_en_met_doorgaande_punten() {
        // Een kwart cirkel als rationale kromme van graad 2.
        let mut nurbs = Spline::from_control_points(
            2,
            vec![
                Vector3::new(10.0, 0.0, 0.0),
                Vector3::new(10.0, 10.0, 0.0),
                Vector3::new(0.0, 10.0, 0.0),
            ],
        );
        nurbs.weights = vec![1.0, 0.5_f64.sqrt(), 1.0];
        let lijn = als_lijn(&EntityType::Spline(nurbs), 1.0).unwrap();
        assert!(afwijking(&lijn, 10.0) < 1e-9);
        let laatste = lijn.punten.last().unwrap();
        assert!(laatste[0].abs() < 1e-9 && (laatste[1] - 10.0).abs() < 1e-9);

        // Door punten op een cirkel blijft hij dicht bij die cirkel, en gaat hij
        // door elk punt.
        let punten: Vec<Vector3> = (0..=12)
            .map(|i| {
                let hoek = f64::from(i) * 0.25;
                Vector3::new(10.0 * hoek.cos(), 10.0 * hoek.sin(), hoek)
            })
            .collect();
        let spline = Spline::from_fit_points(punten.clone());
        let lijn = als_lijn(&EntityType::Spline(spline), 1.0).unwrap();
        assert!(afwijking(&lijn, 10.0) < 0.05, "{}", afwijking(&lijn, 10.0));
        for q in punten {
            assert!(lijn
                .punten
                .iter()
                .any(|p| (Vector3::new(p[0], p[1], p[2]) - q).length() < 1e-9));
        }
    }

    #[test]
    fn herkomst_gaat_heen_en_terug() {
        let herkomst = Herkomst {
            zelf: Handle::from(7),
            kruin: Handle::from(8),
            teen: Handle::from(9),
            afstand: 2.5,
        };
        let mut insert = Insert::new("NLCS_TALUD_1", Vector3::ZERO);
        assert_eq!(Herkomst::van(&insert), None);
        insert.common.extended_data.add_record(herkomst.record());
        assert_eq!(Herkomst::van(&insert), Some(herkomst));
    }
}
