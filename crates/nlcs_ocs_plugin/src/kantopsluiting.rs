//! Kantopsluitingen tekenen langs trottoirs en fietspaden van een gedownloade BGT. De regels
//! staan in `nlcs_core::kantopsluiting`. De laag van een BGT-lijn zegt het
//! materiaal en niet de functie, dus elke lijn draagt zijn herkomst als XDATA.

use super::*;
use acadrust::types::Vector2;
use acadrust::xdata::{ExtendedDataRecord, XDataValue};
use nlcs_core::bgt;
use nlcs_core::kantopsluiting::{kant, kantopsluitingen, Rand};

const XDATA_BGT: &str = "BGT";
const XDATA_KANT: &str = "KANTOPSLUITING";

fn record(values: Vec<XDataValue>) -> ExtendedDataRecord {
    ExtendedDataRecord {
        application_name: talud::XDATA_APP.to_string(),
        values,
    }
}

/// De herkomst van een lijn uit de BGT.
pub(super) fn herkomst(
    [collectie, soort, plus, materiaal]: [&str; 4],
    hoogteligging: i64,
) -> ExtendedDataRecord {
    let mut values: Vec<XDataValue> = [XDATA_BGT, collectie, soort, plus, materiaal]
        .iter()
        .map(|deel| XDataValue::String(deel.to_string()))
        .collect();
    values.push(XDataValue::Integer32(hoogteligging as i32));
    record(values)
}

fn waarden(lijn: &LwPolyline) -> &[XDataValue] {
    lijn.common
        .extended_data
        .records()
        .iter()
        .find(|r| r.application_name == talud::XDATA_APP)
        .map_or(&[], |r| r.values.as_slice())
}

/// Een lijn die de plugin uit de BGT tekende.
pub(super) fn uit_bgt(entiteit: &EntityType) -> bool {
    let EntityType::LwPolyline(lijn) = entiteit else {
        return false;
    };
    matches!(waarden(lijn), [XDataValue::String(bron), _, _, _, _, _] if bron == XDATA_BGT)
}

fn rand(lijn: &LwPolyline, per_meter: f64) -> Option<Rand> {
    let [XDataValue::String(bron), XDataValue::String(collectie), XDataValue::String(soort), XDataValue::String(plus), XDataValue::String(materiaal), XDataValue::Integer32(hoogteligging)] =
        waarden(lijn)
    else {
        return None;
    };
    if bron != XDATA_BGT {
        return None;
    }
    Some(Rand {
        kant: kant(collectie, soort, plus, materiaal)?,
        hoogteligging: *hoogteligging,
        punten: lijn
            .vertices
            .iter()
            .map(|v| [v.location.x / per_meter, v.location.y / per_meter])
            .collect(),
    })
}

/// Door de plugin getekend en nog op zijn eigen laag.
fn is_getekend(lijn: &LwPolyline) -> bool {
    matches!(waarden(lijn), [XDataValue::String(soort)] if soort == XDATA_KANT)
        && LayerName::parse(&lijn.common.layer)
            .is_ok_and(|laag| laag.object == bgt::VOORKANTBAND.object)
}

impl NlcsOpentoolPlugin {
    /// Tekent de voorkant van de band op een laag die niet geplot wordt. Lijnen
    /// van een vorige keer worden vervangen. Geeft de melding voor de gebruiker.
    pub(super) fn teken_kantopsluitingen(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        stijl: &stijl::Stijl,
    ) -> Result<String, String> {
        let per_meter = if Self::insert_units(state, host) == 4 {
            1000.0
        } else {
            1.0
        };
        let mut randen = Vec::new();
        let mut oude = Vec::new();
        let mut discipline = None;
        for entity in host.document().entities() {
            let EntityType::LwPolyline(lijn) = entity else {
                continue;
            };
            if is_getekend(lijn) {
                oude.push(lijn.common.handle);
            } else if let Some(rand) = rand(lijn, per_meter) {
                if discipline.is_none() {
                    discipline = LayerName::parse(&lijn.common.layer)
                        .ok()
                        .map(|laag| laag.discipline);
                }
                randen.push(rand);
            }
        }
        if randen.is_empty() {
            return Err(
                "Er is geen BGT met wegen of terreinen gevonden. Hebt u de BGT met een oudere versie \
                 gedownload? Download hem dan opnieuw."
                    .to_string(),
            );
        }
        let lijnen = kantopsluitingen(&randen);
        if lijnen.is_empty() {
            return Err(
                "In deze BGT is geen plek gevonden waar een kantopsluiting hoort.".to_string(),
            );
        }
        let laag = LayerName::build(
            "B",
            None,
            discipline.as_deref().unwrap_or("WE"),
            bgt::VOORKANTBAND.hoofdgroep,
            bgt::VOORKANTBAND.object,
            Some("G"),
            None,
        );
        let naam = laag.to_layer_string();
        let spec = status::spec_voor(&laag, "B").ok_or("De laag staat niet in de NLCS.")?;

        host.begin_undo_group("NLCS kantopsluitingen");
        let uitkomst = Self::zet_kantopsluitingen(state, host, spec, &lijnen, oude, per_meter);
        if uitkomst.is_ok() {
            let schaal_index = Self::ondergrond_schaal(state);
            Self::zet_stijl(state, host, stijl, stijl, schaal_index);
        }
        host.end_undo_group();
        uitkomst?;
        let meters: f64 = lijnen
            .iter()
            .flat_map(|lijn| lijn.windows(2))
            .map(|zijde| (zijde[1][0] - zijde[0][0]).hypot(zijde[1][1] - zijde[0][1]))
            .sum();
        Ok(format!(
            "{meters:.0} meter kantopsluiting getekend op laag {naam}. Dit is afgeleid uit de BGT."
        ))
    }

    fn zet_kantopsluitingen(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        spec: LayerSpec,
        lijnen: &[Vec<[f64; 2]>],
        oude: Vec<Handle>,
        per_meter: f64,
    ) -> Result<(), String> {
        let naam = spec.layer_name.clone();
        if !Self::maak_laag_van(state, host, spec, None, false) {
            return Err(format!("Laag {naam} kon niet worden gemaakt."));
        }
        // Zet de gebruiker het plotten later zelf aan, dan blijft dat zo.
        if oude.is_empty() {
            let config = LayerConfig {
                name: naam.clone(),
                plottable: Some(false),
                ..Default::default()
            };
            host.table_operation(TableOperation::LayerModify { config })
                .map_err(|e| format!("Laag {naam} kon niet op niet plotten: {e}."))?;
        }
        let nieuwe: Vec<EntityType> = lijnen
            .iter()
            .map(|punten| {
                let gesloten = punten.len() > 3 && punten.first() == punten.last();
                let punten = &punten[..punten.len() - usize::from(gesloten)];
                let punten = punten
                    .iter()
                    .map(|[x, y]| Vector2::new(x * per_meter, y * per_meter));
                let mut lijn = LwPolyline::from_points(punten.collect());
                lijn.is_closed = gesloten;
                lijn.common.layer = naam.clone();
                lijn.common
                    .extended_data
                    .add_record(record(vec![XDataValue::String(XDATA_KANT.to_string())]));
                EntityType::LwPolyline(lijn)
            })
            .collect();
        let handles = host.add_entities(nieuwe);
        let mislukt = handles.iter().filter(|h| h.is_null()).count();
        if mislukt > 0 || handles.is_empty() {
            let gelukt = handles.into_iter().filter(|h| !h.is_null()).collect();
            host.remove_entities(gelukt);
            return Err(format!(
                "De lijnen konden niet worden getekend. Is laag {naam} op slot?"
            ));
        }
        host.remove_entities(oude);
        Ok(())
    }
}
