//! De twee vinkjes bij Arcering en Vlakvulling: Associatief en Los per vlak.
//!
//! Voor losse arceringen heeft OCS v2026.53 geen variabele: de keuze zit alleen
//! in zijn eigen Hatch-venster (`HatchSettings::separate` in de gepinde bron).
//! Daarom werkt de plugin de arcering zelf af zodra de host hem meldt.

use crate::annotatief::is_annotatief;
use crate::dwarsprofiel::binnen;
use crate::talud::met_bogen;
use crate::{NlcsOpentoolPlugin, PluginState};
use acadrust::entities::{BoundaryEdge, BoundaryPath, EntityType, Hatch};
use acadrust::types::{Vector2, Vector3};
use ocs_plugin_api::host::{DrawOrderPlacement, Handle, HostApi};
use std::time::Duration;

/// De ids van de vinkjes: per modus een, met dezelfde keuze erachter.
pub(crate) const ASSOCIATIEF: [&str; 2] = ["arcering_associatief", "vlakvulling_associatief"];
pub(crate) const LOS: [&str; 2] = ["arcering_los", "vlakvulling_los"];

pub(crate) const CMD_LOSMAKEN: &str = "NLCS_ARCERINGEN_LOSMAKEN";
/// Twee gearceerde vlakken met ruimte ertussen.
pub(crate) const ICOON_LOSMAKEN: &str = r##"<path d="M3.8 6H10V18H3.8ZM14 6H20.2V18H14Z"/><path stroke="#fefefe" stroke-width="1.1" d="M3.8 11L8.8 6M3.8 16L10 9.8M7.6 18L10 15.6M14 11L19 6M14 16L20.2 9.8M17.8 18L20.2 15.6"/>"##;

/// Een bewaard vinkje: `aan` of `uit` in de map met instellingen.
pub(crate) fn laad_vinkje(naam: &str, standaard: bool) -> bool {
    match std::fs::read_to_string(crate::settings_dir().join(format!("{naam}.txt"))) {
        Ok(tekst) => tekst.trim() == "aan",
        Err(_) => standaard,
    }
}

pub(crate) fn bewaar_vinkje(naam: &str, aan: bool) -> std::io::Result<()> {
    let map = crate::settings_dir();
    std::fs::create_dir_all(&map)?;
    std::fs::write(
        map.join(format!("{naam}.txt")),
        if aan { "aan" } else { "uit" },
    )
}

/// De host meldt het einde van HATCH vlak vóór de wijziging die hij maakte
/// (`OpenCADStudio::update`: `publish_command_state` gaat vóór
/// `notify_plugins_document_changed`). Dus telt nog één wijziging mee, als die
/// er meteen op volgt; na een geannuleerde HATCH komt er geen.
const NA_AFLOOP: Duration = Duration::from_secs(2);

/// Zoveel handles vanaf de start van HATCH bekijken: de arcering, eventuele
/// contouren en de tekenvolgorde.
const HANDLES: u64 = 2000;

type Ring = Vec<(f64, f64)>;

fn boog(
    midden: Vector2,
    as1: (f64, f64),
    as2: (f64, f64),
    (van, tot, linksom): (f64, f64, bool),
) -> Ring {
    // Rechtsom staat de hoek met een omgekeerd teken opgeslagen.
    let (van, mut tot) = if linksom { (van, tot) } else { (-van, -tot) };
    let rond = std::f64::consts::TAU;
    if linksom && tot <= van {
        tot += rond;
    } else if !linksom && tot >= van {
        tot -= rond;
    }
    (0..=32)
        .map(|k| {
            let (sin, cos) = (van + (tot - van) * f64::from(k) / 32.0).sin_cos();
            (
                midden.x + as1.0 * cos + as2.0 * sin,
                midden.y + as1.1 * cos + as2.1 * sin,
            )
        })
        .collect()
}

/// De omtrek van een pad als punten; bogen in stukjes.
fn ring(pad: &BoundaryPath) -> Ring {
    let mut uit = Ring::new();
    for rand in &pad.edges {
        match rand {
            BoundaryEdge::Polyline(p) => {
                let punten: Vec<_> = p.vertices.iter().map(|v| (v.x, v.y, v.z)).collect();
                uit.extend(met_bogen(&punten, true, 0.01));
            }
            BoundaryEdge::Line(l) => uit.extend([(l.start.x, l.start.y), (l.end.x, l.end.y)]),
            BoundaryEdge::CircularArc(b) => uit.extend(boog(
                b.center,
                (b.radius, 0.0),
                (0.0, b.radius),
                (b.start_angle, b.end_angle, b.counter_clockwise),
            )),
            BoundaryEdge::EllipticArc(b) => {
                let (x, y) = (b.major_axis_endpoint.x, b.major_axis_endpoint.y);
                let r = b.minor_axis_ratio;
                uit.extend(boog(
                    b.center,
                    (x, y),
                    (-y * r, x * r),
                    (b.start_angle, b.end_angle, b.counter_clockwise),
                ));
            }
            BoundaryEdge::Spline(s) => uit.extend(s.control_points.iter().map(|p| (p.x, p.y))),
        }
    }
    uit
}

fn oppervlak(ring: &Ring) -> f64 {
    let Some(&(ox, oy)) = ring.first() else {
        return 0.0;
    };
    // Vanaf het eerste punt: bij RD-coördinaten gaat anders precisie verloren.
    let som: f64 = (0..ring.len())
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            (a.0 - ox) * (b.1 - oy) - (b.0 - ox) * (a.1 - oy)
        })
        .sum();
    (som / 2.0).abs()
}

/// Een punt echt binnen de ring. Een hoekpunt is niet genoeg: twee vlakken
/// naast elkaar delen hun rand, en een punt op de rand kan beide kanten op.
fn punt_binnen(ring: &Ring) -> Option<(f64, f64)> {
    let mut hoogten: Vec<f64> = ring.iter().map(|p| p.1).collect();
    hoogten.sort_by(f64::total_cmp);
    let y = hoogten
        .windows(2)
        .max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])))
        .map(|w| (w[0] + w[1]) / 2.0)?;
    let mut snijpunten: Vec<f64> = (0..ring.len())
        .filter_map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            ((a.1 > y) != (b.1 > y)).then(|| (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0)
        })
        .collect();
    snijpunten.sort_by(f64::total_cmp);
    snijpunten
        .as_chunks::<2>()
        .0
        .iter()
        .max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])))
        .map(|w| ((w[0] + w[1]) / 2.0, y))
}

/// Eén arcering per los vlak; een gat blijft bij het vlak eromheen. `None`
/// als er niets te splitsen is. De eerste houdt de handle van het origineel.
pub(crate) fn gesplitst(bron: &Hatch) -> Option<Vec<Hatch>> {
    if bron.paths.len() < 2 {
        return None;
    }
    let ringen: Vec<Ring> = bron.paths.iter().map(ring).collect();
    let vlakken: Vec<f64> = ringen.iter().map(oppervlak).collect();
    let punten = ringen.iter().map(punt_binnen).collect::<Option<Vec<_>>>()?;
    let omsluit = |buiten: usize, i: usize| {
        buiten != i
            && vlakken[buiten] > vlakken[i]
            && binnen(&ringen[buiten], punten[i].0, punten[i].1)
    };
    let alle = 0..ringen.len();
    let buitenste: Vec<usize> = alle
        .clone()
        .filter(|&i| !alle.clone().any(|b| omsluit(b, i)))
        .collect();
    if buitenste.len() < 2 {
        return None;
    }
    let mut groepen: Vec<Vec<usize>> = buitenste.iter().map(|&b| vec![b]).collect();
    for i in alle.filter(|i| !buitenste.contains(i)) {
        let groep = (0..buitenste.len())
            .filter(|&g| omsluit(buitenste[g], i))
            .min_by(|&a, &b| vlakken[buitenste[a]].total_cmp(&vlakken[buitenste[b]]))?;
        groepen[groep].push(i);
    }
    let delen = groepen.into_iter().enumerate().map(|(nr, paden)| {
        let mut deel = bron.clone();
        if nr > 0 {
            deel.common.handle = Handle::NULL;
            deel.common.reactors.clear();
            deel.common.xdictionary_handle = None;
        }
        let buiten = paden[0];
        deel.paths = paden.iter().map(|&i| bron.paths[i].clone()).collect();
        deel.is_associative =
            bron.is_associative && deel.paths.iter().any(|p| !p.boundary_handles.is_empty());
        deel.seed_points
            .retain(|p| binnen(&ringen[buiten], p.x, p.y));
        if deel.seed_points.is_empty() && !bron.seed_points.is_empty() {
            deel.seed_points = vec![Vector2::new(punten[buiten].0, punten[buiten].1)];
        }
        deel
    });
    Some(delen.collect())
}

/// Een cirkel is in OCS een contour van twee bogen, maar `update_entity` weigert
/// een polylijn met minder dan drie punten (`validate_hatch_paths`). Halveer de
/// bogen dan; de vorm blijft gelijk.
fn halveer_bogen(hatch: &mut Hatch) {
    for rand in hatch.paths.iter_mut().flat_map(|pad| &mut pad.edges) {
        let BoundaryEdge::Polyline(lijn) = rand else {
            continue;
        };
        if lijn.vertices.len() != 2 {
            continue;
        }
        let [a, b] = [lijn.vertices[0], lijn.vertices[1]];
        lijn.vertices = [(a, b), (b, a)]
            .into_iter()
            .flat_map(|(van, naar)| {
                let (dx, dy) = (naar.x - van.x, naar.y - van.y);
                let half = (van.z.atan() / 2.0).tan();
                [
                    Vector3::new(van.x, van.y, half),
                    Vector3::new(
                        van.x + (dx + van.z * dy) / 2.0,
                        van.y + (dy - van.z * dx) / 2.0,
                        half,
                    ),
                ]
            })
            .collect();
    }
}

/// Zonder koppeling met de contour, net als de host zelf doet.
fn maak_los(hatch: &mut Hatch) {
    hatch.is_associative = false;
    for pad in &mut hatch.paths {
        pad.boundary_handles.clear();
    }
}

enum Mislukt {
    /// Er is niets veranderd.
    Arcering,
    /// De arceringen zijn er, maar liggen misschien over de lijnen.
    Volgorde(String),
}

/// Zet de delen in de tekening: het eerste op de plek van het origineel, de
/// rest erbij en er meteen onder.
fn leg_delen(host: &mut dyn HostApi, mut deel: Vec<Hatch>) -> Result<(), Mislukt> {
    let aantal = deel.len();
    let mut eerste = deel.remove(0);
    halveer_bogen(&mut eerste);
    let origineel = eerste.common.handle;
    let erbij = host.add_entities(
        deel.into_iter()
            .map(|h| EntityType::Hatch(Box::new(h)))
            .collect(),
    );
    let gelukt = erbij.len() + 1 == aantal
        && erbij.iter().all(|h| !h.is_null())
        && host.update_entity(EntityType::Hatch(Box::new(eerste)));
    if !gelukt {
        for handle in erbij.into_iter().filter(|h| !h.is_null()) {
            host.remove_entity(handle);
        }
        return Err(Mislukt::Arcering);
    }
    if erbij.is_empty() {
        return Ok(());
    }
    // Nieuw komt bovenaan te liggen, dus over de lijnen heen.
    host.set_draw_order(&erbij, DrawOrderPlacement::Under(vec![origineel]))
        .map_err(Mislukt::Volgorde)
}

impl NlcsOpentoolPlugin {
    /// Werkt af wat HATCH net heeft gemaakt: splitsen bij Los per vlak, en
    /// losmaken van de contour als Associatief uitstaat. Dat losmaken doet de
    /// plugin zelf, want met HPASSOC 0 legt de host de arcering boven op de
    /// lijnen (`apply_hatch_commit_options`: "achter de contour" kan dan niet).
    /// Hoort bij dezelfde stap: één keer ongedaan maken haalt alles weg.
    pub(crate) fn werk_nieuwe_arcering_af(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        (tab, versie): (u64, u64),
        nieuw: &[Handle],
    ) {
        if state.wizard.hatch_los_tab != Some(tab) {
            return;
        }
        if let Some(klaar) = state.wizard.hatch_los_klaar.take() {
            state.wizard.hatch_los_tab = None;
            if klaar.elapsed() > NA_AFLOOP {
                return;
            }
        }
        let (los, associatief) = (state.wizard.arcering_los, state.wizard.arcering_associatief);
        if associatief && !los {
            return;
        }
        // Verandert de tekenvolgorde mee, dan noemt de melding geen objecten
        // (`full_refresh_required`). Kijk dan naar alles van na de start.
        let vanaf = state.wizard.hatch_los_vanaf;
        let sinds_start: Vec<Handle>;
        let nieuw = if nieuw.is_empty() {
            sinds_start = (vanaf..vanaf + HANDLES).map(Handle::from).collect();
            &sinds_start
        } else {
            nieuw
        };
        let arceringen = match host.entities_batch(nieuw) {
            Ok(gevonden) => gevonden,
            Err(err) => {
                Self::error(
                    state,
                    host,
                    &format!("NLCS arcering: afwerken mislukt: {err}"),
                );
                return;
            }
        };
        let delen: Vec<Vec<Hatch>> = arceringen
            .into_iter()
            .flatten()
            .filter_map(|e| match e {
                EntityType::Hatch(hatch) => {
                    let mut delen = los.then(|| gesplitst(&hatch)).flatten();
                    if !associatief && hatch.is_associative {
                        delen = Some(delen.unwrap_or_else(|| vec![*hatch]));
                        delen.iter_mut().flatten().for_each(maak_los);
                    }
                    delen
                }
                _ => None,
            })
            .collect();
        if delen.is_empty() {
            return;
        }
        host.begin_undo_group_joining("NLCS arcering", tab, versie);
        for deel in delen {
            let aantal = deel.len();
            match leg_delen(host, deel) {
                Err(Mislukt::Arcering) => Self::error(
                    state,
                    host,
                    "NLCS arcering: Associatief en Los per vlak zijn niet toegepast op deze arcering.",
                ),
                Err(Mislukt::Volgorde(err)) => {
                    Self::error(state, host, &format!("NLCS arcering: tekenvolgorde: {err}"));
                }
                Ok(()) if aantal > 1 => Self::info(
                    state,
                    host,
                    &format!("NLCS arcering: {aantal} losse arceringen gemaakt."),
                ),
                Ok(()) => {}
            }
        }
        host.end_undo_group();
    }

    /// Met wat er al geselecteerd is, en anders laat het de gebruiker kiezen.
    pub(crate) fn start_losmaken(state: &mut PluginState, host: &mut dyn HostApi) {
        *state.wizard.aangewezen.lock().unwrap() = None;
        let gekozen = host.selection();
        let doc = host.document();
        let is_arcering = |h: &Handle| matches!(doc.get_entity(*h), Some(EntityType::Hatch(_)));
        if gekozen.iter().any(is_arcering) {
            return Self::maak_arceringen_los(state, host, &gekozen);
        }
        let _ = host.set_selection(&[]);
        host.start_interactive(Box::new(crate::SelectieKiezer {
            vraag: "NLCS arceringen losmaken: selecteer de arceringen en druk op Enter. ALL \
                    kiest alles"
                .to_string(),
            klaar: Box::new(crate::Aangewezen::ArceringenLos),
            direct: false,
            gekozen: Vec::new(),
            keuze: std::sync::Arc::clone(&state.wizard.aangewezen),
        }));
    }

    /// Geeft elk vlak van de gekozen arceringen zijn eigen arcering; andere objecten
    /// tellen niet mee. Eén stap voor Ongedaan maken.
    pub(crate) fn maak_arceringen_los(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        gekozen: &[Handle],
    ) {
        let mut arceringen = 0;
        let (mut delen, mut op_slot, mut annotatief) = (Vec::new(), 0, 0);
        {
            let doc = host.document();
            for entiteit in gekozen.iter().filter_map(|h| doc.get_entity(*h)) {
                let EntityType::Hatch(hatch) = entiteit else {
                    continue;
                };
                arceringen += 1;
                let Some(los) = gesplitst(hatch) else {
                    continue;
                };
                let laag = doc.layers.get(&hatch.common.layer);
                if laag.is_some_and(|laag| laag.flags.locked) {
                    op_slot += 1;
                } else if is_annotatief(doc, entiteit) {
                    // De schalen hangen aan het origineel; de andere delen zouden
                    // die kwijtraken.
                    annotatief += 1;
                } else {
                    delen.push(los);
                }
            }
        }
        let (mut van, mut naar, mut mislukt, mut volgorde) = (0, 0, 0, None);
        if !delen.is_empty() {
            host.begin_undo_group("NLCS arceringen los per vlak");
            for deel in delen {
                let aantal = deel.len();
                match leg_delen(host, deel) {
                    Err(Mislukt::Arcering) => {
                        mislukt += 1;
                        continue;
                    }
                    Err(Mislukt::Volgorde(err)) => volgorde = Some(err),
                    Ok(()) => {}
                }
                van += 1;
                naar += aantal;
            }
            host.end_undo_group();
        }
        let mut melding = match van {
            0 => "NLCS arceringen: niets losgemaakt.".to_string(),
            1 => format!("NLCS arceringen: 1 arcering is nu {naar} losse arceringen."),
            _ => format!("NLCS arceringen: {van} arceringen zijn nu {naar} losse arceringen."),
        };
        if arceringen == 0 {
            melding.push_str(" Er zit geen arcering in de selectie.");
        } else if van + op_slot + annotatief + mislukt == 0 {
            melding.push_str(" Elk vlak heeft al een eigen arcering.");
        }
        for (aantal, reden) in [
            (op_slot, "de laag staat op slot"),
            (annotatief, "annotatief"),
        ] {
            if aantal > 0 {
                melding.push_str(&format!(" {aantal} overgeslagen: {reden}."));
            }
        }
        Self::info(state, host, &melding);
        if mislukt > 0 {
            let fout = format!("NLCS arceringen: {mislukt} niet gelukt; die zijn niet veranderd.");
            Self::error(state, host, &fout);
        }
        if let Some(err) = volgorde {
            Self::error(
                state,
                host,
                &format!("NLCS arceringen: tekenvolgorde: {err}"),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acadrust::entities::PolylineEdge;

    fn blok(x: f64, y: f64, b: f64, h: f64, bron: u64) -> BoundaryPath {
        let mut pad = BoundaryPath::external();
        pad.add_edge(BoundaryEdge::Polyline(PolylineEdge::new(
            [(x, y), (x + b, y), (x + b, y + h), (x, y + h)]
                .map(|(x, y)| Vector2::new(x, y))
                .to_vec(),
            true,
        )));
        pad.add_boundary_handle(Handle::from(bron));
        pad
    }

    fn arcering(paden: Vec<BoundaryPath>) -> Hatch {
        let mut hatch = Hatch::new();
        hatch.common.handle = Handle::from(99);
        hatch.is_associative = true;
        hatch.paths = paden;
        hatch
    }

    #[test]
    fn gat_blijft_bij_zijn_eigen_vlak() {
        // Aangrenzende vlakken in RD, met een gat in het tweede.
        let (x, y) = (187_000.0, 428_000.0);
        let delen = gesplitst(&arcering(vec![
            blok(x, y, 10.0, 0.1, 1),
            blok(x, y + 0.1, 10.0, 5.0, 2),
            blok(x + 2.0, y + 2.0, 1.0, 1.0, 3),
        ]))
        .unwrap();
        let bronnen: Vec<Vec<u64>> = delen
            .iter()
            .map(|d| {
                d.paths
                    .iter()
                    .map(|p| p.boundary_handles[0].value())
                    .collect()
            })
            .collect();
        assert_eq!(bronnen, vec![vec![1], vec![2, 3]]);
        assert_eq!(delen[0].common.handle, Handle::from(99));
        assert!(delen[1].common.handle.is_null());
        assert!(delen.iter().all(|d| d.is_associative));
    }

    #[test]
    fn een_vlak_met_gaten_wordt_niet_gesplitst() {
        assert!(gesplitst(&arcering(vec![blok(0.0, 0.0, 9.0, 9.0, 1)])).is_none());
        assert!(gesplitst(&arcering(vec![
            blok(1.0, 1.0, 1.0, 1.0, 1),
            blok(0.0, 0.0, 9.0, 9.0, 2),
            blok(4.0, 4.0, 1.0, 1.0, 3),
        ]))
        .is_none());
    }

    #[test]
    fn cirkel_van_twee_bogen_houdt_zijn_vorm() {
        let mut lijn = PolylineEdge::new(Vec::new(), true);
        lijn.add_vertex(Vector2::new(17.0, 5.0), 1.0);
        lijn.add_vertex(Vector2::new(13.0, 5.0), 1.0);
        let mut pad = BoundaryPath::external();
        pad.add_edge(BoundaryEdge::Polyline(lijn));
        let mut hatch = arcering(vec![pad]);
        halveer_bogen(&mut hatch);
        let BoundaryEdge::Polyline(lijn) = &hatch.paths[0].edges[0] else {
            panic!("polylijn");
        };
        assert_eq!(lijn.vertices.len(), 4);
        assert!((lijn.vertices[1].y - 7.0).abs() < 1e-9 && (lijn.vertices[3].y - 3.0).abs() < 1e-9);
        for (x, y) in ring(&hatch.paths[0]) {
            assert!(((x - 15.0).hypot(y - 5.0) - 2.0).abs() < 1e-9);
        }
    }

    #[test]
    fn boog_rechtsom_loopt_van_begin_naar_eind() {
        // 90 naar 270 graden rechtsom staat opgeslagen als 270 en 90.
        let graad = f64::to_radians;
        let punten = boog(
            Vector2::new(0.0, 0.0),
            (1.0, 0.0),
            (0.0, 1.0),
            (graad(270.0), graad(90.0), false),
        );
        let (begin, midden, eind) = (punten[0], punten[16], punten[32]);
        assert!((begin.1 - 1.0).abs() < 1e-9 && (eind.1 + 1.0).abs() < 1e-9);
        assert!((midden.0 - 1.0).abs() < 1e-9);
    }
}
