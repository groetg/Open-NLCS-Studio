//! Waar een object uit een download vandaan komt: bron, soort, nummer, moment en
//! gebied, als XDATA op elk object uit BGT, Kadaster, GWSW en AHN. Een KLIC-object
//! heeft zijn eigen gegevens, zie `klic.rs`.

use super::*;
use acadrust::xdata::{ExtendedDataRecord, XDataValue};
use bgt::Gebied;
use bron::Bron;

/// Los van `OPEN_NLCS_STUDIO`: daar staat op een object al iets anders in, en het
/// venster Eigenschappen toont dit zo onder een eigen kop.
pub(super) const XDATA_HERKOMST: &str = "OPEN_NLCS_HERKOMST";

const LAAG: &str = "laag=";

/// Waaraan hetzelfde object bij een volgende download te herkennen is.
///
/// Het `id` dat PDOK zelf aan een object geeft staat er niet bij: bij het GWSW en de
/// huisnummers van het Kadaster is dat een willekeurig nummer (UUID versie 4).
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Bronobject {
    pub soort: String,
    /// Het nummer dat de bronhouder geeft; leeg als dat er niet is.
    pub nummer: String,
    /// In meters. Voor objecten zonder nummer, en voor teksten: één pand in de BGT
    /// kan meer huisnummers hebben.
    pub plek: Vec<[f64; 2]>,
}

impl Bronobject {
    pub(super) fn nieuw(soort: &str, nummer: &str, plek: &[[f64; 2]]) -> Self {
        Self {
            soort: soort.to_string(),
            nummer: nummer.to_string(),
            plek: plek.to_vec(),
        }
    }
}

/// Wat voor alle objecten uit één download gelijk is.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Download {
    bron: &'static str,
    /// Bij het AHN: uit welke versie de hoogte komt.
    versie: &'static str,
    moment: String,
    gebied: String,
}

impl Download {
    pub(super) fn nu(bron: Bron, versie: &'static str, gebied: &Gebied) -> Self {
        Self {
            bron: bron.naam(),
            versie,
            moment: bgt::nu().replace('T', " ").replace('Z', " UTC"),
            gebied: plek_tekst(&[gebied.min, gebied.max]),
        }
    }

    /// Zet de herkomst op een object dat al op zijn laag staat.
    pub(super) fn merk(&self, gemeen: &mut EntityCommon, object: &Bronobject) {
        let plek = plek_tekst(&object.plek);
        let rijen = [
            ("bron", self.bron),
            ("versie", self.versie),
            ("soort", &object.soort),
            ("nummer", &object.nummer),
            ("plek", &plek),
            ("opgehaald", &self.moment),
            ("gebied", &self.gebied),
        ];
        let mut values: Vec<XDataValue> = rijen
            .iter()
            .filter(|(_, waarde)| !waarde.is_empty())
            .map(|(sleutel, waarde)| rij(&format!("{sleutel}="), waarde))
            .collect();
        // Zo is te zien of de gebruiker het object zelf heeft verplaatst.
        values.push(rij(LAAG, &gemeen.layer));
        gemeen.extended_data.upsert_record(ExtendedDataRecord {
            application_name: XDATA_HERKOMST.to_string(),
            values,
        });
    }
}

/// Een tekst in XDATA mag 255 bytes zijn.
fn rij(sleutel: &str, waarde: &str) -> XDataValue {
    let waarde: String = waarde.chars().take(120).collect();
    XDataValue::String(format!("{sleutel}{waarde}"))
}

fn plek_tekst(punten: &[[f64; 2]]) -> String {
    let punten: Vec<String> = punten
        .iter()
        .map(|[x, y]| format!("{x:.2},{y:.2}"))
        .collect();
    punten.join(" ")
}

/// Voor een object dat in de plaats komt van een ander: wat het uit een download of
/// een KLIC-melding weet, gaat mee. Andere gegevens niet, want die verwijzen naar
/// het oude object.
pub(super) fn neem_over(van: &EntityCommon, naar: &mut EntityCommon) {
    for app in [XDATA_HERKOMST, klic::XDATA_KLIC] {
        if let Some(record) = van.extended_data.get_record(app) {
            naar.extended_data.upsert_record(record.clone());
        }
    }
}

/// Voor een onderdeel dat er later bij komt, zoals een tekst langs een streng. Heeft
/// de gebruiker `van` naar een andere laag gebracht, dan geldt dat ook voor `naar`.
pub(super) fn hoort_bij(van: &EntityCommon, naar: &mut EntityCommon) {
    let Some(record) = van.extended_data.get_record(XDATA_HERKOMST) else {
        return;
    };
    let mut record = record.clone();
    for waarde in &mut record.values {
        if *waarde == rij(LAAG, &van.layer) {
            *waarde = rij(LAAG, &naar.layer);
        }
    }
    naar.extended_data.upsert_record(record);
}

/// Hoe Open CAD Studio de herkomst laat zien, voor `declarations`.
pub(super) fn eigenschappen() -> serde_json::Value {
    let rijen: Vec<_> = [
        ("bron", "Bron"),
        ("versie", "Versie"),
        ("soort", "Soort"),
        ("nummer", "Nummer"),
        ("plek", "Plek"),
        ("opgehaald", "Opgehaald"),
        ("gebied", "Gebied"),
        ("laag", "Getekend op laag"),
    ]
    .iter()
    .map(|(sleutel, naam)| serde_json::json!({ "key": sleutel, "label": naam }))
    .collect();
    serde_json::json!({ "app": XDATA_HERKOMST, "title": "Herkomst", "rows": rijen })
}

/// De waarde van een rij, voor de tests.
#[cfg(test)]
pub(super) fn waarde<'a>(gemeen: &'a EntityCommon, sleutel: &str) -> Option<&'a str> {
    let record = gemeen.extended_data.get_record(XDATA_HERKOMST)?;
    record.values.iter().find_map(|waarde| match waarde {
        XDataValue::String(tekst) => tekst.strip_prefix(sleutel)?.strip_prefix('='),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lijn(laag: &str) -> EntityCommon {
        EntityCommon {
            layer: laag.to_string(),
            ..EntityCommon::default()
        }
    }

    #[test]
    fn onderdeel_erbij_volgt_de_laag_van_de_gebruiker() {
        let gebied = Gebied::rond([121_000.0, 487_000.0], 100.0, 50.0);
        let download = Download::nu(Bron::Riool, "", &gebied);
        let mut streng = lijn("B-WE-RI-GWA-G");
        download.merk(&mut streng, &Bronobject::nieuw("GemengdRiool", "R1", &[]));
        assert_eq!(waarde(&streng, "nummer"), Some("R1"));
        assert_eq!(waarde(&streng, "versie"), None);
        assert_eq!(
            waarde(&streng, "gebied"),
            Some("120950.00,486975.00 121050.00,487025.00")
        );

        let mut tekst = lijn("B-WE-RI-GWA-T25");
        hoort_bij(&streng, &mut tekst);
        assert_eq!(waarde(&tekst, "laag"), Some("B-WE-RI-GWA-T25"));
        assert_eq!(waarde(&tekst, "nummer"), Some("R1"));

        streng.layer = "V-WE-RI-GWA-G".to_string();
        let mut tekst = lijn("V-WE-RI-GWA-T25");
        hoort_bij(&streng, &mut tekst);
        assert_eq!(waarde(&tekst, "laag"), Some("B-WE-RI-GWA-G"));
    }

    #[test]
    fn vervanger_houdt_alleen_de_gegevens_uit_de_bron() {
        let mut oud = lijn("L");
        for app in [XDATA_HERKOMST, klic::XDATA_KLIC, talud::XDATA_APP] {
            oud.extended_data.add_record(ExtendedDataRecord {
                application_name: app.to_string(),
                values: vec![rij("bron=", "x")],
            });
        }
        let mut nieuw = lijn("L");
        neem_over(&oud, &mut nieuw);
        let apps = nieuw.extended_data.records().iter();
        let apps: Vec<&str> = apps.map(|r| r.application_name.as_str()).collect();
        assert_eq!(apps, [XDATA_HERKOMST, klic::XDATA_KLIC]);
    }
}
