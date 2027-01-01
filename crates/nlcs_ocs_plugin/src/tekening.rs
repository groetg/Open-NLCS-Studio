//! Een tekening die eerst helemaal berekend wordt en dan in één keer in de
//! tekening van de gebruiker komt: de lagen erbij, en alles in één undo-stap.
//! Gebruikt door de legenda en de dwarsdoorsnede.

use super::*;
use acadrust::entities::{
    BoundaryEdge, BoundaryPath, Hatch, HatchPattern, HatchPatternLine, PolylineEdge, Text,
    TextHorizontalAlignment, TextVerticalAlignment,
};
use acadrust::types::Vector2;

/// Breedte van de tekens spatie t/m ~ in NLCS-ISO.ttf, in twintigsten van de
/// teksthoogte.
#[rustfmt::skip]
const TEKENBREEDTE: [u8; 95] = [
    12, 6, 12, 18, 14, 22, 18, 7, 8, 8, 16, 14, 7, 14, 6, 14, 14, 10, 14,
    14, 16, 14, 14, 14, 14, 14, 6, 7, 14, 14, 14, 14, 22, 18, 16, 14, 16, 14,
    14, 16, 16, 6, 12, 16, 14, 18, 16, 16, 16, 16, 16, 16, 16, 16, 18, 22, 18,
    18, 16, 8, 14, 8, 12, 18, 10, 14, 14, 12, 14, 14, 12, 14, 14, 6, 6, 14,
    8, 18, 14, 14, 14, 14, 12, 14, 12, 14, 14, 18, 14, 14, 14, 10, 6, 10, 14,
];

/// Breedte van een regel tekst in NLCS-ISO.
pub(super) fn tekstbreedte(regel: &str, hoogte: f64) -> f64 {
    // Een vaste spatie (die niet afbreekt) is even breed als een gewone.
    let teken = |c: char| {
        TEKENBREEDTE
            .get((c as usize).wrapping_sub(32))
            .copied()
            .unwrap_or(14)
    };
    let regel = regel.replace("%%c", "O").replace('\u{a0}', " ");
    regel.chars().map(|c| f64::from(teken(c))).sum::<f64>() / 20.0 * hoogte
}

/// Leest een arcering uit de NLCS-bibliotheek, op `schaal`.
pub(super) fn nlcs_patroon(naam: &str, schaal: f64) -> Result<HatchPattern, String> {
    let pad = patterns_dir().join(format!("{naam}.pat"));
    let regels = std::fs::read_to_string(&pad)
        .ok()
        .and_then(|inhoud| parse_pat_definition(&inhoud, naam))
        .ok_or_else(|| {
            format!("de arcering {naam} staat niet in de NLCS-bibliotheek op deze computer.")
        })?;
    let mut patroon = HatchPattern::new(naam);
    for regel in regels {
        let hoek = f64::from(regel.angle_deg).to_radians();
        let (dx, dy) = (f64::from(regel.dx), f64::from(regel.dy));
        patroon.add_line(HatchPatternLine {
            angle: hoek,
            base_point: Vector2::new(f64::from(regel.x0), f64::from(regel.y0)),
            // In een .pat staat de verschuiving langs en dwars op de lijn.
            offset: Vector2::new(
                dx * hoek.cos() - dy * hoek.sin(),
                dx * hoek.sin() + dy * hoek.cos(),
            ),
            dash_lengths: regel.dashes.iter().map(|d| f64::from(*d)).collect(),
        });
    }
    patroon.update(Vector2::ZERO, 0.0, schaal);
    Ok(patroon)
}

/// De rand van een arcering, met rechte stukken tussen de hoekpunten.
pub(super) fn randen(hatch: &Hatch) -> Vec<Vec<(f64, f64)>> {
    let pad = |pad: &BoundaryPath| {
        let mut punten = Vec::new();
        for rand in &pad.edges {
            match rand {
                BoundaryEdge::Polyline(p) => punten.extend(p.vertices.iter().map(|v| (v.x, v.y))),
                BoundaryEdge::Line(l) => punten.push((l.start.x, l.start.y)),
                BoundaryEdge::CircularArc(b) => punten.push((
                    b.center.x + b.radius * b.start_angle.cos(),
                    b.center.y + b.radius * b.start_angle.sin(),
                )),
                _ => {}
            }
        }
        punten
    };
    hatch
        .paths
        .iter()
        .map(pad)
        .filter(|p| p.len() > 2)
        .collect()
}

/// Een rand van een arcering door deze punten.
pub(super) fn randpad(punten: &[(f64, f64)], buitenste: bool) -> BoundaryPath {
    let mut pad = if buitenste {
        BoundaryPath::external()
    } else {
        BoundaryPath::new()
    };
    pad.flags.set_polyline(true);
    let punten = punten.iter().map(|p| Vector2::new(p.0, p.1)).collect();
    pad.add_edge(BoundaryEdge::Polyline(PolylineEdge::new(punten, true)));
    pad
}

/// Objecten met hun laag, op volgorde: wat eerst komt, ligt onder.
pub(super) struct Tekening {
    /// Meters per millimeter op papier; 0,05 bij 1:50.
    pub schaal: f64,
    /// De stijl voor teksten van 2,5 mm.
    pub tekststijl: String,
    pub objecten: Vec<EntityType>,
}

impl Tekening {
    pub fn voeg_toe(&mut self, mut e: EntityType, laag: &str) {
        let gemeen = e.common_mut();
        gemeen.layer = laag.to_string();
        gemeen.layer_handle = None;
        self.objecten.push(e);
    }
    /// Draait alles om een punt, zodat het recht staat voor wie in een gedraaid
    /// assenstelsel tekent.
    pub fn draai(&mut self, (x, y): (f64, f64), hoek: f64) {
        if hoek.abs() < 1e-9 {
            return;
        }
        let om = Vector3::new(x, y, 0.0);
        let draaiing =
            acadrust::types::Transform::from_rotation_with_origin(Vector3::UNIT_Z, hoek, om);
        for e in &mut self.objecten {
            e.as_entity_mut().apply_transform(&draaiing);
        }
    }
    /// Past het laatst getekende object aan.
    pub fn laatste(&mut self, wijzig: impl FnOnce(&mut EntityCommon)) {
        if let Some(e) = self.objecten.last_mut() {
            wijzig(e.common_mut());
        }
    }
    pub fn lijn(&mut self, laag: &str, punten: &[(f64, f64)]) {
        let l = LwPolyline::from_points(punten.iter().map(|p| Vector2::new(p.0, p.1)).collect());
        self.voeg_toe(EntityType::LwPolyline(l), laag);
    }
    /// Tekst van 2,5 mm op papier.
    pub fn tekst(&mut self, laag: &str, waarde: &str, x: f64, y: f64, midden: bool) {
        let p = Vector3::new(x, y, 0.0);
        let t = Text {
            value: waarde.into(),
            insertion_point: p,
            alignment_point: midden.then_some(p),
            height: 2.5 * self.schaal,
            style: self.tekststijl.clone(),
            horizontal_alignment: if midden {
                TextHorizontalAlignment::Center
            } else {
                TextHorizontalAlignment::Left
            },
            vertical_alignment: TextVerticalAlignment::Baseline,
            ..Text::default()
        };
        self.voeg_toe(EntityType::Text(t), laag);
    }
    pub fn vlak(
        &mut self,
        laag: &str,
        patroon: HatchPattern,
        schaal: f64,
        hoek: f64,
        vlak: [f64; 4],
    ) {
        let [x1, y1, x2, y2] = vlak;
        self.vorm(
            laag,
            patroon,
            schaal,
            hoek,
            &[&[(x1, y1), (x2, y1), (x2, y2), (x1, y2)]],
        );
    }
    /// Arcering in een vrije vorm: de buitenrand, en daarna de gaten. De lijnen
    /// van `patroon` zijn al geschaald en gedraaid; `schaal` en `hoek` leggen dat
    /// alleen vast.
    pub fn vorm(
        &mut self,
        laag: &str,
        patroon: HatchPattern,
        schaal: f64,
        hoek: f64,
        randen: &[&[(f64, f64)]],
    ) {
        let mut h = if patroon.name == "SOLID" {
            Hatch::solid()
        } else {
            Hatch::with_pattern(patroon)
        };
        h.pattern_scale = schaal;
        h.pattern_angle = hoek;
        for (i, rand) in randen.iter().enumerate() {
            h.add_path(randpad(rand, i == 0));
        }
        self.voeg_toe(EntityType::Hatch(Box::new(h)), laag);
    }
}

impl NlcsOpentoolPlugin {
    /// Zorgt dat een laag bestaat, met de eigenschappen uit de NLCS (of van het
    /// bedrijf). Een laag die er al is, blijft zoals hij is.
    pub(super) fn zorg_voor_laag(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        naam: &str,
    ) -> Result<(), String> {
        if host.document().layers.contains(naam) {
            return Ok(());
        }
        let spec = LayerName::parse(naam)
            .ok()
            .and_then(|laag| status::spec_voor(&laag, &laag.status))
            .ok_or_else(|| format!("de laag {naam} staat niet in de NLCS."))?;
        let vulling = spec.vlakvulling.then(|| {
            (
                laag_standaard(&spec).and_then(|standaard| standaard.geldt.vulkleur),
                false,
            )
        });
        if Self::maak_laag_van(state, host, spec, vulling, false) {
            Ok(())
        } else {
            Err(format!("de laag {naam} kon niet gemaakt worden."))
        }
    }

    /// Zet `tekening` in de tekening. De aanroeper opent de undo-groep.
    pub(super) fn plaats_tekening(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        mut tekening: Tekening,
    ) -> Result<Vec<Handle>, String> {
        for entiteit in &mut tekening.objecten {
            let gemeen = entiteit.common_mut();
            gemeen.layer = versie::laagnaam(&gemeen.layer);
        }
        let mut lagen: Vec<&str> = tekening
            .objecten
            .iter()
            .map(|e| e.common().layer.as_str())
            .collect();
        lagen.sort_unstable();
        lagen.dedup();
        for laag in lagen {
            Self::zorg_voor_laag(state, host, laag)?;
        }
        let aantal = tekening.objecten.len();
        let handles = host.add_entities(tekening.objecten);
        if handles.len() == aantal && handles.iter().all(|h| !h.is_null()) {
            return Ok(handles);
        }
        for handle in handles.into_iter().filter(|h| !h.is_null()) {
            host.remove_entity(handle);
        }
        Err("het tekenen is niet gelukt.".to_string())
    }

    /// Maakt een tekststijl zonder dat de gebruiker van stijl wisselt.
    pub(super) fn tekststijl_erbij(
        host: &mut dyn HostApi,
        stijl: &TekstStijl,
    ) -> Result<(), String> {
        let vorige = host.document().header.current_text_style_name.clone();
        Self::ensure_nlcs_tekststijl(stijl, host)?;
        if !vorige.is_empty() && vorige != stijl.name {
            let _ = host.table_operation(TableOperation::StyleSetCurrent {
                kind: TableStyleKind::Text,
                name: vorige,
            });
        }
        Ok(())
    }
}
