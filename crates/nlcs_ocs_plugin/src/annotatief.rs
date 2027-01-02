//! Welke objecten schalen mee met de annotatieschaal? Dezelfde regels als de host
//! (`ocs_model/src/entities/annotative.rs`, v2026.53); de plugin-API geeft dit niet.

use super::*;
use acadrust::tables::BlockRecord;
use acadrust::xdata::{ExtendedData, XDataValue};
use acadrust::CadDocument;

/// De stijlen die de plugin bij Annotatief maakt, hebben dit in hun naam.
pub(super) fn stijl_is_annotatief(stijl: &str) -> bool {
    stijl.to_uppercase().contains("ANNOTATIEF")
}

fn vlag(data: &ExtendedData) -> Option<bool> {
    let waarden = data.get_record("AcadAnnotative")?.values.iter();
    waarden
        .filter_map(|waarde| match waarde {
            XDataValue::Integer16(aan) => Some(*aan != 0),
            _ => None,
        })
        .next_back()
}

fn blokvlag(doc: &CadDocument, blok: &BlockRecord) -> Option<bool> {
    doc.object_xdata(blok.handle).and_then(vlag).or_else(|| {
        let begin = doc.get_entity(blok.block_entity_handle)?;
        vlag(&begin.common().extended_data)
    })
}

/// Een dynamisch blok heeft vaak een naamloze kopie; dan telt het blok waar die
/// van komt.
fn symboolvlag(doc: &CadDocument, insert: &Insert) -> Option<bool> {
    let blok = doc.block_records.get(&insert.block_name);
    blok.and_then(|blok| blokvlag(doc, blok)).or_else(|| {
        let bron = doc.dynamic_definition_for_insert(insert.common.handle)?;
        let bron = doc.block_records.iter().find(|blok| blok.handle == bron)?;
        blokvlag(doc, bron)
    })
}

/// Of er bij het object minstens een annotatieschaal is vastgelegd.
fn heeft_schalen(doc: &CadDocument, gemeen: &EntityCommon) -> bool {
    let lijst = |handle| match doc.objects.get(&handle) {
        Some(ObjectType::Dictionary(lijst)) => Some(lijst),
        _ => None,
    };
    gemeen
        .xdictionary_handle
        .and_then(lijst)
        .and_then(|d| lijst(d.get("AcDbContextDataManager")?))
        .and_then(|d| lijst(d.get("ACDB_ANNOTATIONSCALES")?))
        .is_some_and(|schalen| !schalen.entries.is_empty())
}

pub(super) fn is_annotatief(doc: &CadDocument, entiteit: &EntityType) -> bool {
    let gemeen = entiteit.common();
    let eigen = vlag(&gemeen.extended_data).or_else(|| match entiteit {
        EntityType::Insert(insert) => symboolvlag(doc, insert),
        _ => None,
    });
    // Een uitdrukkelijk "nee" gaat voor schalen die zijn blijven staan.
    if let Some(aan) = eigen {
        return aan;
    }
    heeft_schalen(doc, gemeen)
        || match entiteit {
            EntityType::Text(tekst) => stijl_is_annotatief(&tekst.style),
            EntityType::MText(tekst) => tekst.is_annotative || stijl_is_annotatief(&tekst.style),
            EntityType::MultiLeader(leader) => leader.enable_annotation_scale,
            EntityType::Dimension(maat) => {
                let stijl = &maat.base().style_name;
                let tabel = doc.dim_styles.get(stijl);
                stijl_is_annotatief(stijl) || tabel.is_some_and(|stijl| stijl.annotative)
            }
            _ => false,
        }
}

/// Hoe een annotatief object in een melding heet.
pub(super) fn omschrijving(entiteit: &EntityType) -> &'static str {
    match entiteit {
        EntityType::Dimension(_) => "annotatieve maat",
        EntityType::Text(_) | EntityType::MText(_) => "annotatieve tekst",
        EntityType::Hatch(_) => "annotatieve arcering",
        EntityType::Insert(_) => "annotatief symbool",
        EntityType::MultiLeader(_) => "annotatieve aanpijling",
        _ => "annotatief object",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acadrust::objects::Dictionary;
    use acadrust::xdata::ExtendedDataRecord;
    use controle::{Punt, Soort};

    fn record(aan: bool) -> ExtendedDataRecord {
        ExtendedDataRecord {
            application_name: "AcadAnnotative".to_string(),
            values: vec![
                XDataValue::String("AnnotativeData".to_string()),
                XDataValue::Integer16(1),
                XDataValue::Integer16(i16::from(aan)),
            ],
        }
    }

    /// Hangt een annotatieschaal aan het object, zoals AutoCAD en de host dat doen.
    fn geef_schaal(doc: &mut CadDocument, handle: Handle) {
        let eigen = doc.ensure_extension_dictionary(handle);
        let mut vorige = eigen;
        for naam in ["AcDbContextDataManager", "ACDB_ANNOTATIONSCALES", "*A1"] {
            let mut lijst = Dictionary::new();
            lijst.handle = doc.allocate_handle();
            lijst.owner = vorige;
            let nieuw = lijst.handle;
            doc.objects.insert(nieuw, ObjectType::Dictionary(lijst));
            if let Some(ObjectType::Dictionary(d)) = doc.objects.get_mut(&vorige) {
                d.add_entry(naam, nieuw);
            }
            vorige = nieuw;
        }
    }

    /// Elk soort annotatief object op een laag met een schaal is een fout, en de
    /// controle stelt dezelfde laag zonder schaal voor.
    #[test]
    fn annotatief_op_een_laag_met_schaal_is_fout() {
        let maak = |laag: &str, annotatief: bool| {
            let mut doc = CadDocument::new();
            doc.layers.add(acadrust::tables::Layer::new(laag)).unwrap();
            let element = laag.trim_end_matches("-200").rsplit('-').next().unwrap();
            let mut entiteit = match element {
                "S" => {
                    doc.block_records.add(BlockRecord::new("SVH-KOLK")).unwrap();
                    EntityType::Insert(Insert::new("SVH-KOLK", Vector3::ZERO))
                }
                "A" => EntityType::Hatch(Box::default()),
                "M" => EntityType::Dimension(Box::new(acadrust::entities::Dimension::Linear(
                    Default::default(),
                ))),
                _ => EntityType::Text(acadrust::entities::Text::new()),
            };
            entiteit.common_mut().layer = laag.to_string();
            if annotatief && element == "S" {
                entiteit.common_mut().extended_data.add_record(record(true));
            }
            let handle = doc.add_entity(entiteit).unwrap();
            if annotatief && element != "S" {
                geef_schaal(&mut doc, handle);
            }
            let eigen = GlobalOverrideStore::default();
            let (bevindingen, ..) = controle::controleer(&doc, &eigen);
            let voorstellen = controle_voorstel::voorstellen(&doc, &eigen, &bevindingen);
            let plek = bevindingen.iter().position(|b| b.punt == Punt::Schaal)?;
            assert_eq!(bevindingen[plek].soort, Soort::Fout);
            let voorstel = voorstellen[plek].clone().unwrap();
            assert!(voorstel.zeker());
            Some(voorstel.actief().tekst())
        };
        for kaal in [
            "N-WE-VH-KOLK-S",
            "N-WE-VH-GOOT-A",
            "N-WE-VH-GOOT-M",
            "N-WE-VH-GOOT-T25",
        ] {
            let laag = format!("{kaal}-200");
            let voorstel = maak(&laag, true).unwrap_or_else(|| panic!("{laag}"));
            assert!(
                voorstel.contains(kaal) && !voorstel.contains(&laag),
                "{voorstel}"
            );
            assert_eq!(maak(&laag, false), None, "{laag}");
            assert_eq!(maak(kaal, true), None, "{kaal}");
        }
    }

    #[test]
    fn blok_zegt_of_het_symbool_annotatief_is() {
        let mut doc = CadDocument::new();
        doc.block_records.add(BlockRecord::new("B")).unwrap();
        let handle = doc
            .add_entity(EntityType::Insert(Insert::new("B", Vector3::ZERO)))
            .unwrap();
        let is = |doc: &CadDocument| is_annotatief(doc, doc.get_entity(handle).unwrap());
        assert!(!is(&doc));
        geef_schaal(&mut doc, handle);
        assert!(is(&doc));
        // Het blok zelf zegt nee: dan tellen oude schalen niet meer.
        let blok = doc.block_records.get("B").unwrap().handle;
        doc.set_object_xdata_record(blok, record(false));
        assert!(!is(&doc));
    }
}
