//! Eigen objecten: een extra niveau onder een NLCS-object, bijvoorbeeld
//! `KANTOPSLUITING_TROTTOIRBAND_130X150_250`, of een nieuw object direct onder een
//! hoofdgroep, bijvoorbeeld `BGT` in OG. De functionele specificatie
//! (§3.4.1) staat eigen objecten toe en de eisen aan software vragen erom, met
//! "een laagnaam die aansluit op de standaard". Ze staan los van de officiële
//! tabellen en zijn herkenbaar aan [`NlcsObject::is_eigen`].

use crate::object::{NlcsObject, ObjectTree};
use crate::properties::StatusEigenschappen;
use crate::NlcsError;
use std::path::Path;

/// Begin van het id van een eigen object. Officiële ids zijn getallen.
const ID_BEGIN: &str = "eigen:";
/// De objectentabel heeft een kolom `object` en vijf kolommen `subobject`.
const MAX_NIVEAUS: usize = 6;

/// Zoals het bewaard wordt. Op naam en niet op id, want ids horen bij een
/// NLCS-versie.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EigenObject {
    pub hoofdgroep: String,
    /// De volledige naam: die van het object erboven, `_` en het eigen deel.
    pub object: String,
    /// Alleen bij een object direct onder een hoofdgroep; een subobject erft ze.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eigenschappen: Option<StatusEigenschappen>,
}

/// Het eigen deel van een naam, in hoofdletters, of waarom het niet mag.
fn naamdeel(deel: &str, voorbeeld: &str) -> Result<String, String> {
    let deel = deel.trim().to_uppercase();
    if deel.is_empty() {
        return Err(format!("vul een naam in, bijvoorbeeld {voorbeeld}."));
    }
    // `-` en `_` scheiden de delen van een laagnaam.
    if let Some(teken) = deel
        .chars()
        .find(|c| !(c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | '+')))
    {
        return Err(format!(
            "het teken '{teken}' mag niet in de naam. Gebruik letters, cijfers, spatie, punt of plus."
        ));
    }
    Ok(deel)
}

impl EigenObject {
    /// Een nieuw niveau `deel` onder `ouder`, of waarom dat niet kan.
    pub fn onder(ouder: &NlcsObject, deel: &str) -> Result<Self, String> {
        let deel = naamdeel(deel, "250")?;
        if ouder.hoofdgroep == "ZZ" {
            return Err("onder een algemeen object van ZZ kan geen eigen subobject.".to_string());
        }
        if ouder.omschrijving.contains('-') {
            return Err(format!(
                "'{}' eindigt op een bewerking; daar kan geen subobject achter. Kies het object erboven.",
                ouder.omschrijving
            ));
        }
        let object = format!("{}_{deel}", ouder.omschrijving);
        if object.split('_').count() > MAX_NIVEAUS {
            return Err("een object mag hoogstens vijf subobjecten diep zijn.".to_string());
        }
        Ok(Self {
            hoofdgroep: ouder.hoofdgroep.clone(),
            object,
            eigenschappen: None,
        })
    }

    /// Een nieuw object direct onder een hoofdgroep.
    pub fn in_hoofdgroep(
        hoofdgroep: &str,
        naam: &str,
        eigenschappen: StatusEigenschappen,
    ) -> Result<Self, String> {
        if hoofdgroep == "ZZ" {
            return Err("ZZ is geen hoofdgroep om op te tekenen.".to_string());
        }
        Ok(Self {
            hoofdgroep: hoofdgroep.to_string(),
            object: naamdeel(naam, "BGT")?,
            eigenschappen: Some(eigenschappen),
        })
    }

    /// Het object voor de boom, als het direct onder een hoofdgroep hangt.
    fn als_hoofdobject(&self) -> Option<NlcsObject> {
        let geldig =
            Self::in_hoofdgroep(&self.hoofdgroep, &self.object, self.eigenschappen.clone()?)
                .ok()?;
        Some(NlcsObject {
            id: geldig.id(),
            hoofdgroep: geldig.hoofdgroep,
            omschrijving: geldig.object,
            kind_van: None,
            status_scope: "*".to_string(),
            discipline_scope: "**".to_string(),
            eigenschappen: geldig.eigenschappen?,
            elementen: vec!["G".to_string()],
            aobject: String::new(),
        })
    }

    pub fn id(&self) -> String {
        format!("{ID_BEGIN}{}:{}", self.hoofdgroep, self.object)
    }
}

impl NlcsObject {
    pub fn is_eigen(&self) -> bool {
        self.id.starts_with(ID_BEGIN)
    }
}

impl ObjectTree {
    /// Zoekt een object op hoofdgroep en volledige naam.
    pub fn op_naam(&self, hoofdgroep: &str, naam: &str) -> Option<&NlcsObject> {
        self.iter()
            .find(|o| o.hoofdgroep == hoofdgroep && o.omschrijving.eq_ignore_ascii_case(naam))
    }

    /// Deze boom met de eigen objecten erbij. Elk erft alle eigenschappen van
    /// het object erboven. Bestaat de naam al officieel, of is het object
    /// erboven er niet meer, dan telt het eigen object niet mee.
    pub fn met_eigen(&self, eigen: &[EigenObject]) -> ObjectTree {
        let mut op_diepte: Vec<&EigenObject> = eigen.iter().collect();
        op_diepte.sort_by_key(|e| e.object.split('_').count());
        let mut nieuw: Vec<NlcsObject> = Vec::new();
        for e in op_diepte {
            let bekend = |naam: &str| {
                self.op_naam(&e.hoofdgroep, naam).or_else(|| {
                    nieuw.iter().find(|o| {
                        o.hoofdgroep == e.hoofdgroep && o.omschrijving.eq_ignore_ascii_case(naam)
                    })
                })
            };
            if bekend(&e.object).is_some() {
                continue;
            }
            let Some((ouder, deel)) = e.object.rsplit_once('_') else {
                nieuw.extend(e.als_hoofdobject());
                continue;
            };
            let Some(ouder) = bekend(ouder) else {
                continue;
            };
            let Ok(geldig) = EigenObject::onder(ouder, deel) else {
                continue;
            };
            let object = NlcsObject {
                id: geldig.id(),
                omschrijving: geldig.object,
                kind_van: Some(ouder.id.clone()),
                ..ouder.clone()
            };
            nieuw.push(object);
        }
        let mut alles: Vec<NlcsObject> = self.iter().cloned().collect();
        alles.extend(nieuw);
        ObjectTree::from_objects(alles)
    }
}

/// Een ontbrekend bestand betekent: nog geen eigen objecten.
pub fn laad(path: &Path) -> Result<Vec<EigenObject>, NlcsError> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let fout = |e: String| NlcsError::Io(path.display().to_string(), e);
    let inhoud = std::fs::read_to_string(path).map_err(|e| fout(e.to_string()))?;
    serde_json::from_str(&inhoud).map_err(|e| fout(e.to_string()))
}

pub fn bewaar(path: &Path, eigen: &[EigenObject]) -> Result<(), NlcsError> {
    let fout = |e: String| NlcsError::Io(path.display().to_string(), e);
    if let Some(map) = path.parent() {
        std::fs::create_dir_all(map).map_err(|e| fout(e.to_string()))?;
    }
    let json = serde_json::to_string_pretty(eigen).map_err(|e| fout(e.to_string()))?;
    std::fs::write(path, json).map_err(|e| fout(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vh() -> ObjectTree {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/nlcs/tabellen/objectentabellen/objecten-VH-5-2.csv"
        );
        let csv = std::fs::read_to_string(path).unwrap();
        ObjectTree::from_objects(crate::object::parse_object_table(&csv).unwrap())
    }

    #[test]
    fn eigen_object_erft_van_het_object_erboven() {
        let boom = vh();
        let naam = "KANTOPSLUITING_TROTTOIRBAND_130X150";
        let band = boom.op_naam("VH", naam).unwrap();
        let eigen = EigenObject::onder(band, " 250 ").unwrap();
        let dieper = EigenObject {
            hoofdgroep: "VH".into(),
            object: format!("{naam}_250_GRIJS"),
            eigenschappen: None,
        };
        let wees = EigenObject {
            hoofdgroep: "VH".into(),
            object: "BESTAATNIET_1".into(),
            eigenschappen: None,
        };
        let officieel = EigenObject {
            hoofdgroep: "VH".into(),
            object: naam.into(),
            eigenschappen: None,
        };
        let nieuw = boom.met_eigen(&[dieper, wees, officieel, eigen.clone()]);
        assert_eq!(nieuw.len(), boom.len() + 2);
        let obj = nieuw.get(&eigen.id()).unwrap();
        assert!(obj.is_eigen() && !band.is_eigen());
        assert_eq!(obj.omschrijving, format!("{naam}_250"));
        assert_eq!(obj.kind_van.as_deref(), Some(band.id.as_str()));
        assert_eq!(obj.eigenschappen, band.eigenschappen);
        assert_eq!(nieuw.children_of(&obj.id).len(), 1);
    }

    #[test]
    fn eigen_object_direct_onder_een_hoofdgroep() {
        let boom = vh();
        let eigenschappen = boom.iter().next().unwrap().eigenschappen.clone();
        let nieuw =
            |naam: &str| EigenObject::in_hoofdgroep("VH", naam, eigenschappen.clone()).unwrap();
        let mijn = nieuw(" mijn band ");
        assert_eq!(mijn.object, "MIJN BAND");
        let sub = EigenObject {
            hoofdgroep: "VH".into(),
            object: "MIJN BAND_250".into(),
            eigenschappen: None,
        };
        // Een officiële naam telt niet dubbel; zonder eigenschappen kan het niet.
        let kaal = EigenObject {
            object: "KAAL".into(),
            ..sub.clone()
        };
        let met = boom.met_eigen(&[sub.clone(), mijn.clone(), kaal, nieuw("KANTOPSLUITING")]);
        assert_eq!(met.len(), boom.len() + 2);
        let obj = met.get(&mijn.id()).unwrap();
        assert!(obj.is_eigen() && obj.kind_van.is_none());
        assert_eq!(met.get(&sub.id()).unwrap().eigenschappen, eigenschappen);
        for (hoofdgroep, naam) in [("ZZ", "BGT"), ("VH", ""), ("VH", "A_B"), ("VH", "A-B")] {
            assert!(
                EigenObject::in_hoofdgroep(hoofdgroep, naam, eigenschappen.clone()).is_err(),
                "{hoofdgroep} {naam}"
            );
        }
    }

    #[test]
    fn namen_die_de_laagnaam_breken_worden_geweigerd() {
        let boom = vh();
        let naam = "KANTOPSLUITING_TROTTOIRBAND_130X150";
        let band = boom.op_naam("VH", naam).unwrap();
        for fout in ["", " ", "2-5", "2_5", "a/b", "é"] {
            assert!(EigenObject::onder(band, fout).is_err(), "{fout}");
        }
        let kop = boom.op_naam("VH", &format!("{naam}-OP DE KOP")).unwrap();
        assert!(EigenObject::onder(kop, "250").is_err());
        let mut diep = band.clone();
        diep.omschrijving = "A_B_C_D_E_F".into();
        assert!(EigenObject::onder(&diep, "G").is_err());
    }

    #[test]
    fn opslaan_en_laden() {
        let path = std::env::temp_dir().join(format!("nlcs-eigen-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        assert!(laad(&path).unwrap().is_empty());
        let eigen = vec![EigenObject {
            hoofdgroep: "VH".into(),
            object: "A_1".into(),
            eigenschappen: None,
        }];
        bewaar(&path, &eigen).unwrap();
        assert_eq!(laad(&path).unwrap(), eigen);
        std::fs::write(&path, "kapot").unwrap();
        assert!(laad(&path).is_err());
        std::fs::remove_file(&path).unwrap();
    }
}
