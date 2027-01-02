//! Waar het kaartvenster van `bgt.rs` gegevens haalt: BGT, Kadaster, GWSW, AHN
//! en luchtfoto's.
//! De BGT tekent zichzelf; van Kadaster en GWSW maakt dit bestand losse delen
//! op NLCS-lagen, `ahn.rs` maakt de hoogtes en
//! `luchtfoto.rs` de foto's.

use super::*;
use acadrust::entities::{
    Mesh, MeshFace, MultiLeader, MultiLeaderPropertyOverrideFlags, TextAlignmentType,
    TextAttachmentPointType, TextAttachmentType,
};
use acadrust::objects::ObjectType;
use acadrust::types::Vector2;
use bgt::{haal_json, lees_vorm, Gebied, Lagen, Vorm};
use herkomst::Bronobject;
use nlcs_core::bgt as kern;
use nlcs_core::kolk::Wegranden;
use nlcs_core::riool::{self, Aansluitingen, Lichaam, Maat, Stelsel};
use serde_json::Value;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use strengen::{Gegevens, PutGegevens, StrengGegevens};

pub(super) const CMD_KADASTER: &str = "NLCS_KADASTER_DOWNLOADEN";
pub(super) const CMD_RIOOL: &str = "NLCS_GWSW_DOWNLOADEN";
pub(super) const CMD_AHN: &str = "NLCS_AHN_DOWNLOADEN";
pub(super) const CMD_FOTO: &str = "NLCS_LUCHTFOTO_DOWNLOADEN";
/// Percelen met een pijl naar beneden.
pub(super) const ICOON_KADASTER: &str = r##"<path d="M20 11V4H4V20H12M4 11H20M11 4V11M14 11V13"/><path stroke="#5fbf5f" d="M17.5 13.5V20.5M14.6 17.8L17.5 20.7L20.4 17.8"/>"##;
/// Twee putten met een buis ertussen.
pub(super) const ICOON_RIOOL: &str = r##"<circle cx="6" cy="7" r="3"/><circle cx="18" cy="7" r="3"/><path d="M9 6H15M9 8H15M6 10V20"/><path stroke="#5fbf5f" d="M17.5 13.5V20.5M14.6 17.8L17.5 20.7L20.4 17.8"/>"##;
/// Een helling met hoogtepunten.
pub(super) const ICOON_AHN: &str = r##"<path d="M3 19L8 11L12 14L20 4M3 19H12"/><circle cx="8" cy="11" r="1.4"/><circle cx="12" cy="14" r="1.4"/><path stroke="#5fbf5f" d="M17.5 13.5V20.5M14.6 17.8L17.5 20.7L20.4 17.8"/>"##;
/// Een foto met een landschap.
pub(super) const ICOON_FOTO: &str = r##"<path d="M20 11V4H4V20H12M4 16L9 10.5L13 15"/><circle cx="15.5" cy="8.5" r="1.6"/><path stroke="#5fbf5f" d="M17.5 13.5V20.5M14.6 17.8L17.5 20.7L20.4 17.8"/>"##;

const KADASTER_API: &str = "https://api.pdok.nl/kadaster/brk-kadastrale-kaart/ogc/v1/collections";
const GWSW_API: &str = "https://service.pdok.nl/rioned/beheerstedelijkwater/wfs/v1_0\
     ?service=WFS&version=2.0.0&request=GetFeature&outputFormat=application/json\
     &srsName=EPSG:28992";
const BLADZIJDE: usize = 1000;
/// Rioolgegevens staan in 2,5 mm en putnummers in 3,5 mm; `Vraag::letter` is 1,8.
const RIOOLTEKST: f64 = 2.5 / 1.8;
const PUTNUMMER: f64 = 3.5 / 2.5;
/// Het vlakke stukje van een leader voor de tekst, in letterhoogtes.
const AANLOOP: f64 = 0.6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Bron {
    #[default]
    Bgt,
    Kadaster,
    Riool,
    Ahn,
    Foto,
}

/// Wat er onder de kaart gekozen is, op volgorde van `Bron::velden`. Een vinkje
/// is 0 of 1, een lijst het nummer van de rij.
pub(super) type Keuzes = [usize; 3];

pub(super) const KEUZE_IDS: [&str; 3] = ["bron_keuze_1", "bron_keuze_2", "bron_keuze_3"];

impl Bron {
    pub(super) fn van_commando(commando: &str) -> Option<Self> {
        Some(match commando {
            bgt::CMD_BGT => Bron::Bgt,
            CMD_KADASTER => Bron::Kadaster,
            CMD_RIOOL => Bron::Riool,
            CMD_AHN => Bron::Ahn,
            CMD_FOTO => Bron::Foto,
            _ => return None,
        })
    }

    pub(super) fn naam(self) -> &'static str {
        match self {
            Bron::Bgt => "BGT",
            Bron::Kadaster => "Kadaster",
            Bron::Riool => "GWSW",
            Bron::Ahn => "AHN",
            Bron::Foto => "Luchtfoto",
        }
    }

    pub(super) fn titel(self) -> &'static str {
        match self {
            Bron::Bgt => "BGT downloaden",
            Bron::Kadaster => "Kadaster downloaden",
            Bron::Riool => "GWSW downloaden",
            Bron::Ahn => "AHN downloaden",
            Bron::Foto => "Luchtfoto downloaden",
        }
    }

    fn pad(self) -> PathBuf {
        settings_dir().join(format!("{}-keuzes.txt", self.naam().to_lowercase()))
    }

    /// De laatste keuzes van de gebruiker, ook na een herstart.
    pub(super) fn bewaard(self) -> Keuzes {
        if self == Bron::Bgt {
            return [usize::from(ondergrond::vlakken_bij_download()), 0, 0];
        }
        let tekst = std::fs::read_to_string(self.pad()).unwrap_or_default();
        self.lees_bewaard(&tekst)
    }

    fn lees_bewaard(self, tekst: &str) -> Keuzes {
        let mut keuzes = match self {
            Bron::Bgt | Bron::Kadaster | Bron::Foto => [0; 3],
            Bron::Riool => [1, 0, 0],
            Bron::Ahn => [0, ahn::EERSTE_AFSTAND, 0],
        };
        let aantallen = match self {
            Bron::Bgt => [2, 1, 1],
            Bron::Kadaster => [2, 2, 2],
            Bron::Riool => [2, 2, 1],
            Bron::Ahn => [ahn::VERSIES.len(), ahn::AFSTANDEN.len(), 2],
            Bron::Foto => [luchtfoto::JAREN.len(), 2, 1],
        };
        for (i, deel) in tekst.split_whitespace().take(3).enumerate() {
            if let Some(waarde) = deel.parse().ok().filter(|w| *w < aantallen[i]) {
                keuzes[i] = waarde;
            }
        }
        keuzes
    }

    /// Lukt het bewaren niet, dan geldt de keuze alleen nu.
    pub(super) fn onthoud(self, keuzes: Keuzes) {
        if self == Bron::Bgt {
            let _ = ondergrond::onthoud_vlakken(keuzes[0] == 1);
            return;
        }
        let [a, b, c] = keuzes;
        let _ = std::fs::create_dir_all(settings_dir());
        let _ = std::fs::write(self.pad(), format!("{a} {b} {c}\n"));
    }

    /// De keuzes onder de kaart.
    pub(super) fn velden(self) -> Vec<DialogControl> {
        let nu = self.bewaard();
        let vink = |label: &str| DialogControl::Checkbox {
            id: KEUZE_IDS[0].to_string(),
            label: label.to_string(),
            default: nu[0] == 1,
        };
        let rondjes = |i: usize, label: &str, opties: [&str; 2]| DialogControl::RadioGroup {
            id: KEUZE_IDS[i].to_string(),
            label: label.to_string(),
            options: opties.map(str::to_string).to_vec(),
            default_index: nu[i],
            horizontal: true,
        };
        let lijst = |i: usize, label: &str, options: Vec<String>| DialogControl::Choice {
            id: KEUZE_IDS[i].to_string(),
            label: label.to_string(),
            options,
            default_index: nu[i],
        };
        match self {
            Bron::Bgt => vec![vink("Ook gevulde vlakken in de kleuren van PDOK")],
            Bron::Kadaster => vec![
                vink("Ook bebouwing, straatnamen en huisnummers (die zitten ook in de BGT)"),
                rondjes(
                    1,
                    "Perceelnummers",
                    [
                        "Verkort, zoals D 3052",
                        "Volledig met kadastrale gemeente, zoals HHG00 D 3052",
                    ],
                ),
                rondjes(
                    2,
                    "Perceelgrenzen",
                    ["Gesloten polylijn per perceel", "Losse lijnen"],
                ),
            ],
            Bron::Riool => vec![
                vink("Ook putnummers, hoogtes, stroomrichting en gegevens van de leidingen"),
                rondjes(
                    1,
                    "Tekenen in",
                    ["2D", "3D, op hoogte en met de echte maat"],
                ),
            ],
            Bron::Ahn => vec![DialogControl::Row {
                controls: vec![
                    lijst(
                        0,
                        "Versie",
                        ahn::VERSIES.iter().map(|v| v.label.to_string()).collect(),
                    ),
                    lijst(
                        1,
                        "Afstand tussen de punten",
                        ahn::AFSTANDEN
                            .iter()
                            .map(|m| format!("{m} meter"))
                            .collect(),
                    ),
                    rondjes(2, "Hoogtes", ["Vast raster", "Zelf aanklikken"]),
                ],
                align_h: None,
                align_v: None,
            }],
            Bron::Foto => vec![DialogControl::Row {
                controls: vec![
                    lijst(
                        0,
                        "Jaar",
                        luchtfoto::JAREN.map(|(jaar, _)| jaar.to_string()).to_vec(),
                    ),
                    rondjes(
                        1,
                        "Pixels van",
                        ["8 cm (tot 640 x 640 meter)", "25 cm (tot 4 km²)"],
                    ),
                ],
                align_h: None,
                align_v: None,
            }],
        }
    }

    /// Waarom een gebied niet kan bij deze keuzes.
    pub(super) fn bezwaar(self, gebied: &Gebied, keuzes: Keuzes) -> Option<String> {
        match self {
            Bron::Ahn => ahn::bezwaar(gebied, keuzes),
            Bron::Foto => luchtfoto::bezwaar(gebied, keuzes),
            Bron::Bgt | Bron::Kadaster | Bron::Riool => None,
        }
    }

    pub(super) fn lees(self, velden: &HashMap<String, DialogValue>) -> Keuzes {
        let mut keuzes = self.bewaard();
        for (i, id) in KEUZE_IDS.iter().enumerate() {
            match velden.get(*id) {
                Some(DialogValue::Bool(aan)) => keuzes[i] = usize::from(*aan),
                Some(DialogValue::Choice { index, .. }) => keuzes[i] = *index,
                _ => {}
            }
        }
        keuzes
    }
}

/// Een los onderdeel van de tekening. `objecten` gaat van precies naar algemeen;
/// het eerste dat de NLCS kent, geldt. Alles in meters.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Deel {
    pub hoofdgroep: &'static str,
    pub objecten: Vec<String>,
    /// De hoogte van een lijn, symbool of tekst; een lichaam heeft zijn eigen hoogte.
    pub z: f64,
    pub wat: Wat,
    /// Het object in de bron waar dit bij hoort.
    pub bronobject: Bronobject,
    /// Bij riolering: de streng of put waar dit bij hoort.
    pub groep: Option<String>,
    /// Alleen op het hoofdonderdeel van een groep.
    pub gegevens: Option<Gegevens>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Wat {
    Lijn {
        punten: Vec<[f64; 2]>,
        gesloten: bool,
    },
    Symbool {
        naam: &'static str,
        punt: [f64; 2],
        hoek: f64,
    },
    /// Met het midden op `punt`; de hoek linksom in radialen.
    Tekst {
        element: &'static str,
        tekst: String,
        punt: [f64; 2],
        hoek: f64,
    },
    /// Een leader die van `begin` (de put) naar `knik` loopt, met het nummer boven
    /// de streep en de hoogte eronder.
    Leader {
        nummer: Option<String>,
        hoogte: Option<String>,
        begin: [f64; 2],
        knik: [f64; 2],
    },
    Lichaam(Lichaam),
}

impl Deel {
    fn nieuw(hoofdgroep: &'static str, object: &str, wat: Wat) -> Self {
        Self {
            hoofdgroep,
            objecten: vec![object.to_string()],
            z: 0.0,
            wat,
            bronobject: Bronobject::default(),
            groep: None,
            gegevens: None,
        }
    }
}

/// Uit een download: wat er getekend moet worden.
pub(super) struct BronOpdracht {
    pub bron: Bron,
    pub gebied: Gebied,
    delen: Vec<Deel>,
    /// Wel opgehaald, maar in een andere vorm getekend.
    pub niet_getekend: Vec<Bronobject>,
    /// Bij riolering: de strengen gaan mee als een put verschuift.
    net: Option<strengen::Net>,
    schaal_index: usize,
    /// Wat de gebruiker moet weten over de gegevens zelf.
    opmerking: Option<String>,
}

/// Voert `haal` voor elke soort tegelijk uit; de eerste fout geldt voor alles.
pub(super) fn tegelijk<S: Copy + Send, T: Send>(
    soorten: &[S],
    haal: impl Fn(S) -> Result<T, String> + Sync,
) -> Result<Vec<T>, String> {
    std::thread::scope(|taken| {
        let haal = &haal;
        let lopend: Vec<_> = soorten
            .iter()
            .map(|soort| {
                let soort = *soort;
                taken.spawn(move || haal(soort))
            })
            .collect();
        lopend
            .into_iter()
            .map(|taak| {
                taak.join()
                    .unwrap_or_else(|_| Err("onverwachte fout".to_string()))
            })
            .collect()
    })
}

fn tekst_van(velden: &Value, naam: &str) -> String {
    match velden.get(naam) {
        Some(Value::String(tekst)) => tekst.trim().to_string(),
        Some(Value::Number(getal)) => getal.to_string(),
        _ => String::new(),
    }
}

fn getal_van(velden: &Value, naam: &str) -> Option<f64> {
    match velden.get(naam)? {
        Value::Number(getal) => getal.as_f64(),
        Value::String(tekst) => tekst.trim().parse().ok(),
        _ => None,
    }
}

pub(super) fn mislukt(reden: &str) -> String {
    format!(
        "Het downloaden is niet gelukt: {reden}. Controleer de internetverbinding en probeer het \
         nog eens."
    )
}

/// Alles wat de andere bronnen nodig hebben.
pub(super) struct Vraag<'a> {
    pub bron: Bron,
    pub gebied: Gebied,
    pub keuzes: Keuzes,
    pub schaal_index: usize,
    /// De hoogte van de kleinste tekst, in meters.
    pub letter: f64,
    /// Waar luchtfoto's komen.
    pub map: PathBuf,
    pub stop: &'a AtomicBool,
}

impl Vraag<'_> {
    /// Haalt de gegevens op, op een achtergrondtaak.
    pub(super) fn haal(&self) -> Result<Aangewezen, String> {
        let mut niet_getekend = Vec::new();
        let (delen, opmerking) = match self.bron {
            Bron::Ahn => return ahn::haal(self),
            Bron::Foto => return luchtfoto::haal(self),
            Bron::Kadaster => {
                let (delen, rest) = self.haal_kadaster()?;
                niet_getekend = rest;
                (delen, None)
            }
            Bron::Riool => self.haal_riool()?,
            Bron::Bgt => return Err("De BGT gaat niet langs deze weg.".to_string()),
        };
        Ok(Aangewezen::Bron(Box::new(BronOpdracht {
            bron: self.bron,
            gebied: self.gebied,
            delen,
            niet_getekend,
            net: (self.bron == Bron::Riool).then(|| {
                strengen::Net::nieuw(
                    self.keuzes[0] == 1,
                    self.keuzes[1] == 1,
                    self.letter * RIOOLTEKST,
                    self.schaal_index,
                )
            }),
            schaal_index: self.schaal_index,
            opmerking,
        })))
    }

    pub(super) fn mislukt(&self, reden: &str) -> String {
        mislukt(reden)
    }

    fn haal_kadaster(&self) -> Result<(Vec<Deel>, Vec<Bronobject>), String> {
        let mut soorten = vec!["perceel", "kadastralegrens"];
        if self.keuzes[0] == 1 {
            soorten.extend(["bebouwing", "openbareruimtenaam", "nummeraanduidingreeks"]);
        }
        let mut binnen = tegelijk(&soorten, |soort| {
            let adres = bgt::eerste_adres(KADASTER_API, soort, &self.gebied);
            bgt::haal_bladzijden(adres, self.stop)
        })
        .map_err(|e| self.mislukt(&e))?
        .into_iter();
        let mut volgende = || binnen.next().unwrap_or_default();
        let percelen = volgende();
        let mut delen = kadaster_delen(&percelen, &volgende(), self.letter, self.keuzes[1] == 1);
        let niet_getekend = if self.keuzes[2] == 0 {
            als_gesloten_percelen(&mut delen, &percelen)
        } else {
            Vec::new()
        };
        for (soort, objecten) in soorten[2..].iter().zip(binnen) {
            delen.extend(objecten.iter().flat_map(|f| kadaster_extra(soort, f)));
        }
        if delen.is_empty() {
            return Err("In dit gebied staan geen kadastrale gegevens.".to_string());
        }
        Ok((delen, niet_getekend))
    }

    fn haal_riool(&self) -> Result<(Vec<Deel>, Option<String>), String> {
        const SOORTEN: [&str; 7] = [
            "BeheerLeiding",
            "AansluitingLeiding",
            // De bijzondere putten eerst: die staan ook als gewone put in de lijst.
            "BeheerLozing",
            "BeheerPomp",
            "BeheerBouwwerk",
            "BeheerPut",
            "AansluitingPunt",
        ];
        let binnen =
            tegelijk(&SOORTEN, |soort| self.haal_gwsw(soort)).map_err(|e| self.mislukt(&e))?;
        let mut riool = Riool::uit(&binnen);
        if riool.leidingen.is_empty() && riool.punten.is_empty() {
            return Err(self.geen_riool());
        }
        let kolken = riool.punten.iter().any(|put| put.soort.ends_with("olk"));
        if kolken {
            // Zonder wegen liggen de kolken recht; daar hoeft de download niet op te
            // stranden.
            let randen = bgt::haal_wegranden(&self.gebied, self.stop);
            riool.randen = randen.unwrap_or_default();
        }
        Ok(riool.delen(
            self.keuzes[0] == 1,
            self.keuzes[1] == 1,
            self.letter * RIOOLTEKST,
        ))
    }

    fn haal_gwsw(&self, soort: &str) -> Result<Vec<Value>, String> {
        let ([x0, y0], [x1, y1]) = (self.gebied.min, self.gebied.max);
        let mut uit = Vec::new();
        while !self.stop.load(Ordering::Relaxed) {
            let adres = format!(
                "{GWSW_API}&typeNames=beheerstedelijkwater:{soort}&count={BLADZIJDE}\
                 &startIndex={}&bbox={x0},{y0},{x1},{y1},EPSG:28992",
                uit.len()
            );
            let mut antwoord = haal_json(&adres)?;
            let Some(Value::Array(nieuw)) = antwoord.get_mut("features").map(Value::take) else {
                return Err("onverwacht antwoord".to_string());
            };
            let vol = nieuw.len() >= BLADZIJDE;
            uit.extend(nieuw);
            if !vol {
                break;
            }
        }
        Ok(uit)
    }

    /// Een lege tekening lijkt een fout van de plugin, dus zeg waar het aan ligt.
    fn geen_riool(&self) -> String {
        let [x, y] = self.gebied.midden();
        let gemeente = haal_json(&format!(
            "{}/reverse?X={x}&Y={y}&type=gemeente&fl=gemeentenaam&rows=1",
            bgt::LOCATIES
        ))
        .ok()
        .and_then(|antwoord| {
            let naam = antwoord.pointer("/response/docs/0/gemeentenaam")?;
            Some(format!(" (gemeente {})", naam.as_str()?))
        })
        .unwrap_or_default();
        format!(
            "Voor dit gebied{gemeente} zijn geen rioolgegevens beschikbaar in het GWSW. \
             Niet elke gemeente levert die gegevens aan. De plugin werkt dus gewoon; er valt \
             hier niets te downloaden. Vraag de rioolgegevens op bij de gemeente, of kies een \
             ander gebied."
        )
    }
}

/// Grenzen en perceelnummers. Een grens tussen twee secties of kadastrale
/// gemeenten heeft in de NLCS een eigen laag. `volledig`: met de code van de
/// kadastrale gemeente ervoor, zoals in de Basisregistratie Kadaster.
fn kadaster_delen(percelen: &[Value], grenzen: &[Value], letter: f64, volledig: bool) -> Vec<Deel> {
    let mut delen = Vec::new();
    let mut secties: HashMap<String, (String, String)> = HashMap::new();
    for perceel in percelen {
        let Some(velden) = perceel.get("properties") else {
            continue;
        };
        let van = delen.len();
        let sectie = tekst_van(velden, "sectie");
        let id = tekst_van(velden, "identificatie_lokaal_id");
        let bronobject = Bronobject::nieuw("perceel", &id, &[]);
        secties.insert(
            id,
            (
                tekst_van(velden, "kadastrale_gemeente_code"),
                sectie.clone(),
            ),
        );
        let nummer = tekst_van(velden, "perceelnummer");
        let gemeente = if volledig {
            tekst_van(velden, "akr_kadastrale_gemeente_code_waarde")
        } else {
            String::new()
        };
        let getal = |naam| getal_van(velden, naam);
        let (Some(x), Some(y)) = (
            getal("perceelnummer_plaatscoordinaat_x"),
            getal("perceelnummer_plaatscoordinaat_y"),
        ) else {
            continue;
        };
        // Past het nummer niet in het perceel, dan staat het ernaast met een lijn.
        let [dx, dy] = ["x", "y"].map(|as_| {
            getal_van(velden, &format!("perceelnummer_verschuiving_delta_{as_}")).unwrap_or(0.0)
        });
        let punt = [x + dx, y + dy];
        let afstand = dx.hypot(dy);
        if afstand > 2.0 * letter {
            let deel = 1.0 - letter / afstand;
            delen.push(Deel::nieuw(
                "KG",
                "KADASTRAAL",
                Wat::Lijn {
                    punten: vec![[x, y], [x + dx * deel, y + dy * deel]],
                    gesloten: false,
                },
            ));
        }
        // Het Kadaster draait rechtsom.
        let hoek = -getal("perceelnummer_rotatie").unwrap_or(0.0).to_radians();
        delen.push(Deel::nieuw(
            "KG",
            "KADASTRAAL",
            Wat::Tekst {
                element: "T18",
                tekst: format!("{gemeente} {sectie} {nummer}").trim().to_string(),
                punt,
                hoek,
            },
        ));
        for deel in &mut delen[van..] {
            deel.bronobject.clone_from(&bronobject);
        }
    }
    for grens in grenzen {
        let (Some(velden), Some(Vorm::Lijnen(lijnen))) = (
            grens.get("properties"),
            grens.get("geometry").and_then(lees_vorm),
        ) else {
            continue;
        };
        let [links, rechts] = ["links", "rechts"].map(|kant| {
            secties.get(&tekst_van(
                velden,
                &format!("perceel_{kant}_identificatie_lokaal_id"),
            ))
        });
        let object = match (links, rechts) {
            (Some(links), Some(rechts)) if links != rechts => "GRENS_SECTIE",
            _ => "GRENS_PERCEEL",
        };
        let id = tekst_van(velden, "identificatie_lokaal_id");
        let bronobject = Bronobject::nieuw("kadastralegrens", &id, &[]);
        delen.extend(lijnen.into_iter().map(|punten| {
            let wat = Wat::Lijn {
                punten,
                gesloten: false,
            };
            Deel {
                bronobject: bronobject.clone(),
                ..Deel::nieuw("KG", object, wat)
            }
        }));
    }
    delen
}

/// Zet per perceel een gesloten lijn neer in plaats van de losse perceelgrenzen. Een
/// sectiegrens blijft er als lijn bij, want die heeft een eigen laag. Geeft de grenzen
/// die er nu niet meer zijn.
fn als_gesloten_percelen(delen: &mut Vec<Deel>, percelen: &[Value]) -> Vec<Bronobject> {
    let omtrekken = percelen.iter().flat_map(|perceel| {
        let id = perceel
            .get("properties")
            .map(|velden| tekst_van(velden, "identificatie_lokaal_id"))
            .unwrap_or_default();
        let vlakken = match perceel.get("geometry").and_then(lees_vorm) {
            Some(Vorm::Vlakken(vlakken)) => vlakken,
            _ => Vec::new(),
        };
        vlakken.into_iter().flatten().map(move |punten| {
            let wat = Wat::Lijn {
                punten,
                gesloten: true,
            };
            Deel {
                bronobject: Bronobject::nieuw("perceel", &id, &[]),
                ..Deel::nieuw("KG", "GRENS_PERCEEL", wat)
            }
        })
    });
    let omtrekken: Vec<Deel> = omtrekken.collect();
    let (los, rest): (Vec<Deel>, Vec<Deel>) = std::mem::take(delen).into_iter().partition(|deel| {
        deel.bronobject.soort == "kadastralegrens" && deel.objecten[0] == "GRENS_PERCEEL"
    });
    *delen = omtrekken;
    delen.extend(rest);
    los.into_iter().map(|deel| deel.bronobject).collect()
}

/// De topografie op de kadastrale kaart, die ook in de BGT zit.
fn kadaster_extra(soort: &str, feature: &Value) -> Vec<Deel> {
    let (Some(velden), Some(vorm)) = (
        feature.get("properties"),
        feature.get("geometry").and_then(lees_vorm),
    ) else {
        return Vec::new();
    };
    // Huisnummers hebben geen nummer van het Kadaster; daar telt de plek.
    let id = tekst_van(velden, "identificatie_lokaal_id");
    match vorm {
        Vorm::Vlakken(vlakken) => vlakken
            .into_iter()
            .flatten()
            .map(|punten| {
                let wat = Wat::Lijn {
                    punten,
                    gesloten: true,
                };
                Deel {
                    bronobject: Bronobject::nieuw(soort, &id, &[]),
                    ..Deel::nieuw("KG", "KADASTRAAL_BEBOUWING", wat)
                }
            })
            .collect(),
        Vorm::Punten(punten) => {
            let (object, element) = if soort == "openbareruimtenaam" {
                (kern::STRAATNAAM, "T35")
            } else {
                (kern::HUISNUMMER, "T18")
            };
            let hoek = -getal_van(velden, "hoek").unwrap_or(0.0).to_radians();
            punten
                .into_iter()
                .map(|punt| {
                    let wat = Wat::Tekst {
                        element,
                        tekst: tekst_van(velden, "tekst"),
                        punt,
                        hoek,
                    };
                    Deel {
                        bronobject: Bronobject::nieuw(soort, &id, &[punt]),
                        ..Deel::nieuw("OG", object, wat)
                    }
                })
                .collect()
        }
        Vorm::Lijnen(_) => Vec::new(),
    }
}

/// Een leiding uit het GWSW. De lijn loopt van begin- naar eindpunt; zo is
/// nagegaan bij Dijk en Waard, Zwolle, Breda en Utrecht.
pub(super) struct Leiding {
    /// Het nummer van de gemeente; leeg bij aansluitleidingen en als het ontbreekt.
    pub nummer: String,
    pub soort: String,
    pub stelsel: Stelsel,
    pub materiaal: String,
    pub maat: Maat,
    pub bob: [Option<f64>; 2],
    pub lijnen: Vec<Vec<[f64; 2]>>,
}

pub(super) struct Put {
    /// Het nummer van de gemeente, niet het putnummer; kan leeg zijn.
    pub nummer: String,
    pub soort: String,
    pub stelsel: Stelsel,
    pub naam: String,
    pub punt: [f64; 2],
    pub maaiveld: Option<f64>,
    pub maat: [f64; 2],
    pub vorm: String,
}

#[derive(Default)]
struct Riool {
    leidingen: Vec<Leiding>,
    punten: Vec<Put>,
    aansluitingen: Aansluitingen,
    randen: Wegranden,
}

/// De naam uit een webadres als `http://data.gwsw.nl/1.6/totaal/GemengdRiool`.
fn gwsw_naam(velden: &Value, veld: &str) -> String {
    let adres = tekst_van(velden, veld);
    adres.rsplit('/').next().unwrap_or_default().to_string()
}

fn sleutel(punt: [f64; 2]) -> [i64; 2] {
    punt.map(|w| (w * 100.0).round() as i64)
}

/// Stukken die op elkaar aansluiten, worden één lijn.
fn rijg_aaneen(lijnen: Vec<Vec<[f64; 2]>>) -> Vec<Vec<[f64; 2]>> {
    let mut uit: Vec<Vec<[f64; 2]>> = Vec::new();
    for lijn in lijnen.into_iter().filter(|lijn| lijn.len() > 1) {
        match uit.last_mut() {
            Some(vorige) if vorige.last().map(|p| sleutel(*p)) == Some(sleutel(lijn[0])) => {
                vorige.extend(lijn.into_iter().skip(1));
            }
            _ => uit.push(lijn),
        }
    }
    uit
}

impl Riool {
    /// `binnen` in de volgorde van `SOORTEN` in `haal_riool`.
    fn uit(binnen: &[Vec<Value>]) -> Self {
        let mut riool = Self::default();
        let mut gehad = HashSet::new();
        for feature in binnen.iter().take(2).flatten() {
            let (Some(velden), Some(Vorm::Lijnen(lijnen))) = (
                feature.get("properties"),
                feature.get("geometry").and_then(lees_vorm),
            ) else {
                continue;
            };
            let lijnen = rijg_aaneen(lijnen);
            let (Some(begin), Some(eind)) = (
                lijnen.first().and_then(|l| l.first()).copied(),
                lijnen.last().and_then(|l| l.last()).copied(),
            ) else {
                continue;
            };
            let soort = gwsw_naam(velden, "type");
            // Sommige leidingen zijn door twee partijen aangeleverd.
            if !gehad.insert((soort.clone(), sleutel(begin), sleutel(eind))) {
                continue;
            }
            let stelsel = Stelsel::van(&soort, &gwsw_naam(velden, "stelseltype"));
            let bob = ["bobBeginpuntLeiding", "bobEindpuntLeiding"]
                .map(|veld| riool::hoogte(getal_van(velden, veld)));
            let maat = |veld| getal_van(velden, veld).unwrap_or(0.0);
            riool.aansluitingen.voeg_toe(begin, stelsel, bob[0]);
            riool.aansluitingen.voeg_toe(eind, stelsel, bob[1]);
            riool.leidingen.push(Leiding {
                nummer: tekst_van(velden, "uri"),
                stelsel,
                materiaal: gwsw_naam(velden, "materiaalLeiding"),
                maat: Maat {
                    vorm: gwsw_naam(velden, "vormLeiding"),
                    breedte: maat("breedteLeiding"),
                    hoogte: maat("hoogteLeiding"),
                    wand: maat("wanddikte"),
                },
                bob,
                lijnen,
                soort,
            });
        }
        let mut plekken: HashMap<[i64; 2], usize> = HashMap::new();
        for feature in binnen.iter().skip(2).flatten() {
            let (Some(velden), Some(Vorm::Punten(punten))) = (
                feature.get("properties"),
                feature.get("geometry").and_then(lees_vorm),
            ) else {
                continue;
            };
            let maat = |veld| getal_van(velden, veld).unwrap_or(0.0);
            let maaiveld = riool::hoogte(getal_van(velden, "maaiveldhoogte"));
            let maten = [maat("breedtePut"), maat("lengtePut")];
            for punt in punten {
                let index = *plekken.entry(sleutel(punt)).or_insert_with(|| {
                    let soort = gwsw_naam(velden, "type");
                    let eigen = Stelsel::van(&soort, &gwsw_naam(velden, "stelseltype"));
                    // De leidingen zeggen meer dan het stelsel: "Rioolstelsel" is alles.
                    let stelsel = riool
                        .aansluitingen
                        .stelsel(punt)
                        .filter(|stelsel| *stelsel != Stelsel::Overig)
                        .unwrap_or(eigen);
                    riool.punten.push(Put {
                        nummer: tekst_van(velden, "uri"),
                        soort,
                        stelsel,
                        naam: tekst_van(velden, "naam"),
                        punt,
                        maaiveld: None,
                        maat: [0.0; 2],
                        vorm: String::new(),
                    });
                    riool.punten.len() - 1
                });
                // Een overstort of pomp heeft zijn maten in de lijst met putten.
                let put = &mut riool.punten[index];
                put.maaiveld = put.maaiveld.or(maaiveld);
                if put.nummer.is_empty() {
                    put.nummer = tekst_van(velden, "uri");
                }
                if put.naam.is_empty() {
                    put.naam = tekst_van(velden, "naam");
                }
                if put.maat[0] == 0.0 && maten[0] != 0.0 {
                    put.maat = maten;
                    put.vorm = gwsw_naam(velden, "vormPut");
                }
            }
        }
        riool
    }

    /// Een kolk ligt evenwijdig aan de weg, met het rooster in de rijbaan. Een
    /// trottoirkolk ligt aan de andere kant van de rand.
    fn kolkhoek(&self, put: &Put) -> f64 {
        if !put.soort.ends_with("olk") {
            return 0.0;
        }
        let hoek = self.randen.richting(put.punt).unwrap_or(0.0);
        if put.soort == "Trottoirkolk" {
            hoek + std::f64::consts::PI
        } else {
            hoek
        }
    }

    /// In 3D komt er alleen iets bij: de buizen en putten zelf. Lijnen, symbolen
    /// en teksten zijn gelijk aan 2D, maar liggen op hoogte.
    fn delen(&self, teksten: bool, drie_d: bool, letter: f64) -> (Vec<Deel>, Option<String>) {
        let mut delen = Vec::new();
        let (mut plat, mut buizen, mut zonder_tekst, mut zonder_richting) = (0, 0, 0, 0);
        let mut richting: HashMap<[i64; 2], f64> = HashMap::new();
        let mut bezet = Bezet::default();
        for lijn in self.leidingen.iter().flat_map(|leiding| &leiding.lijnen) {
            bezet.lijn(lijn);
        }
        for put in &self.punten {
            bezet.tekst(put.punt, 0.0, 2.0 * letter);
        }
        let plekken: HashMap<[i64; 2], usize> = (self.punten.iter().enumerate())
            .map(|(i, put)| (sleutel(put.punt), i))
            .collect();
        for (i, leiding) in self.leidingen.iter().enumerate() {
            for lijn in &leiding.lijnen {
                let [a, b] = [lijn[0], lijn[1]];
                let hoek = (b[1] - a[1]).atan2(b[0] - a[0]);
                richting.entry(sleutel(a)).or_insert(hoek);
                richting
                    .entry(sleutel(lijn[lijn.len() - 1]))
                    .or_insert(hoek);
            }
            let mut nieuw = leiding.delen(teksten, drie_d, letter, &mut bezet);
            // Ook de plek: niet elke leiding heeft een nummer, en twee gemeenten kunnen
            // hetzelfde nummer gebruiken.
            let einden: Vec<[f64; 2]> = [leiding.lijnen.first(), leiding.lijnen.last()]
                .into_iter()
                .flatten()
                .zip([0, 1])
                .map(|(lijn, eind)| lijn[eind * (lijn.len() - 1)])
                .collect();
            let bronobject = Bronobject::nieuw(&leiding.soort, &leiding.nummer, &einden);
            for deel in &mut nieuw.delen {
                deel.bronobject.clone_from(&bronobject);
            }
            if let [lijn] = leiding.lijnen.as_slice() {
                let putten = [lijn[0], lijn[lijn.len() - 1]]
                    .map(|punt| plekken.get(&sleutel(punt)).map(|i| format!("P{i}")));
                let mut gegevens = Some(StrengGegevens::van(leiding, lijn, putten));
                for deel in &mut nieuw.delen {
                    deel.groep = Some(format!("S{i}"));
                    if matches!(deel.wat, Wat::Lijn { .. }) {
                        deel.gegevens = gegevens.take().map(Gegevens::Streng);
                    }
                }
            }
            buizen += nieuw.buizen;
            plat += leiding.lijnen.len() - nieuw.buizen;
            zonder_tekst += usize::from(teksten && !nieuw.volledig);
            zonder_richting += usize::from(teksten && leiding.stroomt_terug().is_none());
            delen.append(&mut nieuw.delen);
        }
        let mut putten_plat = 0;
        for (i, put) in self.punten.iter().enumerate() {
            let van = delen.len();
            let (objecten, symbool) = riool::punt(&put.soort, put.stelsel);
            let onder = self.aansluitingen.bodem(put.punt).filter(|_| drie_d);
            let hoek = richting.get(&sleutel(put.punt)).copied().unwrap_or(0.0);
            let lichaam = put.lichaam(onder, hoek);
            let z = put.maaiveld.filter(|_| drie_d).map_or(0.0, |z| z + 0.01);
            putten_plat += usize::from(lichaam.is_none() && !put.soort.ends_with("olk"));
            let halve_maat = if lichaam.is_some() {
                put.maat[0].max(put.maat[1]) / 2000.0
            } else {
                0.0
            };
            if let Some(lichaam) = lichaam {
                delen.push(Deel {
                    hoofdgroep: "RI",
                    objecten: objecten.clone(),
                    z: 0.0,
                    wat: Wat::Lichaam(lichaam),
                    bronobject: Bronobject::default(),
                    groep: None,
                    gegevens: None,
                });
            }
            delen.push(Deel {
                hoofdgroep: "RI",
                objecten,
                z,
                wat: Wat::Symbool {
                    naam: symbool,
                    punt: put.punt,
                    hoek: self.kolkhoek(put),
                },
                bronobject: Bronobject::default(),
                groep: None,
                gegevens: Some(Gegevens::Put(PutGegevens::van(put, onder))),
            });
            // Kolken hebben een nummer waar in de tekening niets aan is.
            if teksten && !put.soort.ends_with("olk") {
                if let Some(mut leader) = put.leader(letter, halve_maat, &mut bezet) {
                    leader.z = z;
                    delen.push(leader);
                }
            }
            for deel in &mut delen[van..] {
                deel.groep = Some(format!("P{i}"));
                deel.bronobject = Bronobject::nieuw(&put.soort, &put.nummer, &[put.punt]);
            }
        }
        let mut opmerkingen = Vec::new();
        if drie_d && plat > 0 {
            opmerkingen.push(format!(
                "{plat} van de {} leidingen staan alleen plat in de tekening, omdat de hoogte of \
                 de maat niet bekend is.",
                plat + buizen
            ));
        }
        if drie_d && putten_plat > 0 {
            opmerkingen.push(format!(
                "{putten_plat} putten hebben alleen een symbool, omdat hun maat of diepte niet \
                 bekend is."
            ));
        }
        if zonder_richting > 0 {
            opmerkingen.push(format!(
                "Bij {zonder_richting} leidingen is de stroomrichting niet uit de BOB's af te \
                 leiden; daar staat geen pijl."
            ));
        }
        if zonder_tekst > 0 {
            opmerkingen.push(format!(
                "{zonder_tekst} leidingen zijn te kort voor alle gegevens op deze schaal."
            ));
        }
        (
            delen,
            (!opmerkingen.is_empty()).then(|| opmerkingen.join(" ")),
        )
    }
}

/// Hoe breed een tekst ongeveer is, in meters.
pub(super) fn breed(tekst: &str, letter: f64) -> f64 {
    tekst.chars().count() as f64 * letter * 0.85
}

/// Een getal zoals in een Nederlandse tekening: met een komma.
pub(super) fn met_komma(getal: f64) -> String {
    let tekst = format!("{getal:.2}").replace('.', ",");
    if tekst == "-0,00" {
        "0,00".to_string()
    } else {
        tekst
    }
}

/// Wat er van een leiding in de tekening komt.
pub(super) struct LeidingDelen {
    pub delen: Vec<Deel>,
    /// Hoeveel lijnen ook een buis hebben.
    pub buizen: usize,
    pub volledig: bool,
}

struct Labels {
    delen: Vec<Deel>,
    /// Alles wat bekend is, paste erop.
    volledig: bool,
}

impl Leiding {
    /// De lijn, in 3D de buis, en de gegevens erbij.
    pub(super) fn delen(
        &self,
        teksten: bool,
        drie_d: bool,
        letter: f64,
        bezet: &mut Bezet,
    ) -> LeidingDelen {
        let objecten = riool::leiding(&self.soort, self.stelsel, &self.materiaal);
        // Een goot ligt aan het maaiveld en is geen buis.
        let is_buis = !self.soort.to_lowercase().contains("goot");
        let hoogtes = match self.bob {
            [Some(van), Some(tot)] if drie_d && is_buis && self.lijnen.len() == 1 => {
                Some([van, tot])
            }
            _ => None,
        };
        let mut uit = LeidingDelen {
            delen: Vec::new(),
            buizen: 0,
            volledig: true,
        };
        // Bovenop de buis, zodat de lijn en de teksten van boven te zien zijn.
        let (mut z, mut opzij) = (0.0, 0.0);
        for lijn in &self.lijnen {
            let mut deel = |z, wat| {
                uit.delen.push(Deel {
                    hoofdgroep: "RI",
                    objecten: objecten.clone(),
                    z,
                    wat,
                    bronobject: Bronobject::default(),
                    groep: None,
                    gegevens: None,
                });
            };
            if let Some(lichaam) = hoogtes.and_then(|bob| riool::buis(lijn, bob, &self.maat)) {
                uit.buizen += 1;
                let toppen = lichaam.punten.iter().map(|p| p[2]);
                z = toppen.fold(f64::NEG_INFINITY, f64::max) + 0.01;
                opzij = self.maat.binnenmaat().map_or(0.0, |(b, _)| b / 2000.0);
                deel(0.0, Wat::Lichaam(lichaam));
            }
            deel(
                z,
                Wat::Lijn {
                    punten: lijn.clone(),
                    gesloten: false,
                },
            );
        }
        if teksten {
            let mut labels = self.labels(letter, opzij, bezet);
            uit.volledig = labels.volledig;
            labels.delen.iter_mut().for_each(|deel| deel.z = z);
            uit.delen.append(&mut labels.delen);
        }
        uit
    }

    fn lengte(&self) -> f64 {
        let zijden = self.lijnen.iter().flat_map(|lijn| lijn.windows(2));
        zijden.map(|z| lengte_van(z[0], z[1])).sum()
    }

    /// Of het water van het eindpunt naar het beginpunt loopt. Onbekend zonder
    /// verval, en bij een persleiding, waar de pomp de richting bepaalt.
    fn stroomt_terug(&self) -> Option<bool> {
        let [Some(begin), Some(eind)] = self.bob else {
            return None;
        };
        let vrij = !matches!(self.stelsel, Stelsel::Pers | Stelsel::Vacuum);
        (vrij && (begin - eind).abs() >= 0.001).then_some(eind > begin)
    }

    /// Materiaal en diameter.
    fn buistekst(&self) -> String {
        let materiaal = self.materiaal.replace('_', " ");
        let materiaal = match materiaal.to_lowercase().as_str() {
            "onbekend" | "nvt" => "",
            _ => materiaal.as_str(),
        };
        let maat = self.maat.tekst().map(|maat| {
            let rond = !maat.contains('x') && !self.maat.vorm.to_lowercase().contains("recht");
            format!("{}{maat}", if rond { "Ø" } else { "" })
        });
        let tekst = format!("{materiaal} {}", maat.unwrap_or_default());
        tekst.trim().to_string()
    }

    /// Strenglengte en verhang.
    fn strengtekst(&self) -> String {
        let lengte = self.lengte();
        let verhang = match self.bob {
            [Some(a), Some(b)] if (a - b).abs() >= 0.001 => {
                format!("  1:{:.0}", lengte / (a - b).abs())
            }
            [Some(_), Some(_)] => "  vlak".to_string(),
            _ => String::new(),
        };
        format!("{} m{verhang}", met_komma(lengte))
    }

    /// In het midden de stroomrichting, op de streng zelf, met daarbij materiaal en
    /// diameter en strenglengte en verhang; aan de einden de BOB. Van de
    /// mogelijke plekken wint die waar de tekst het minst over iets anders valt.
    /// `opzij` is de halve breedte van een buis in 3D.
    fn labels(&self, letter: f64, opzij: f64, bezet: &mut Bezet) -> Labels {
        let mut uit = Labels {
            delen: Vec::new(),
            volledig: false,
        };
        let Some(lijn) = self.lijnen.first().filter(|_| self.lijnen.len() == 1) else {
            return uit;
        };
        let lengte = self.lengte();
        let (boven, onder) = (self.buistekst(), self.strengtekst());
        let bob = self.bob.map(|hoogte| hoogte.map(met_komma));
        let bob_breed = bob.iter().flatten().map(|b| breed(b, letter));
        // Ruimte voor het putsymbool aan het eind.
        let rand = 2.0 * letter;
        let bob_ruimte = bob_breed.fold(0.0, f64::max) + rand + 0.5 * letter;
        let midden_breed = breed(&boven, letter).max(breed(&onder, letter));
        let midden_ruimte = midden_breed + letter;
        let past_midden = lengte >= midden_ruimte + rand;
        let past_bob = lengte >= 2.0 * bob_ruimte;
        // Naast elkaar, anders elk aan een kant van de lijn.
        let naast_elkaar = lengte >= midden_ruimte + 2.0 * bob_ruimte;
        uit.volledig = naast_elkaar || (past_midden && past_bob);
        let buurt = bezet.rond(lijn, 8.0 * letter);
        let eerste = opzij + 1.2 * letter;
        let tweede = eerste + 1.5 * letter;
        let last = |tekst: &str, langs: f64, naar_boven: f64| {
            naast(lijn, langs, naar_boven).map_or(usize::MAX / 4, |(punt, hoek)| {
                buurt.last(punt, hoek, breed(tekst, letter), letter)
            })
        };
        let mut gekozen: Vec<(String, String, f64, f64)> = Vec::new();
        let mut midden = lengte / 2.0;
        // De kant waar het midden staat, als er voor de BOB maar één kant overblijft.
        let mut kant = None;
        if past_midden {
            let speling = if naast_elkaar {
                (lengte - midden_ruimte) / 2.0 - bob_ruimte
            } else {
                0.0
            };
            let schuif = [0.0, 0.33, -0.33, 0.66, -0.66, 1.0, -1.0];
            let rijen = [(eerste, -eerste), (tweede, eerste), (-eerste, -tweede)];
            let rijen = if naast_elkaar {
                &rijen[..]
            } else {
                &rijen[1..]
            };
            let plekken = rijen
                .iter()
                .flat_map(|rij| schuif.map(|deel| (*rij, lengte / 2.0 + deel * speling)));
            let beste = plekken.min_by_key(|((hoog, laag), langs)| {
                last(&boven, *langs, *hoog) + last(&onder, *langs, *laag)
            });
            if let Some(((hoog, laag), langs)) = beste {
                midden = langs;
                kant = (!naast_elkaar).then_some(hoog.signum());
                if !boven.is_empty() {
                    gekozen.push(("MATERIAAL".to_string(), boven, langs, hoog));
                }
                gekozen.push(("MATERIAAL".to_string(), onder, langs, laag));
            }
        }
        if past_bob {
            let object = match self.stelsel {
                Stelsel::Overig => "BOB".to_string(),
                stelsel => format!("{}_BOB", stelsel.naam()),
            };
            for (i, tekst) in bob.into_iter().enumerate() {
                let Some(tekst) = tekst else { continue };
                let halve_tekst = breed(&tekst, letter) / 2.0;
                let kanten = match kant {
                    Some(midden) => [-midden * eerste; 2],
                    None => [eerste, -eerste],
                };
                // Bij een kruising mag de BOB een stukje opschuiven, tot het midden.
                let tot_midden = if i == 0 { midden } else { lengte - midden };
                let bezet_midden = if kant.is_none() && past_midden {
                    midden_breed / 2.0 + 0.5 * letter
                } else {
                    0.0
                };
                let ruimte = tot_midden - bezet_midden - rand - 2.0 * halve_tekst;
                let plekken = [0.0, 1.5, 3.0, 5.0, 7.0]
                    .into_iter()
                    .map(|schuif| schuif * letter)
                    .filter(|schuif| *schuif == 0.0 || *schuif <= ruimte)
                    .flat_map(|schuif| {
                        let langs = rand + halve_tekst + schuif;
                        let langs = if i == 0 { langs } else { lengte - langs };
                        kanten.map(|kant| (langs, kant))
                    });
                let beste = plekken.min_by_key(|(langs, kant)| last(&tekst, *langs, *kant));
                if let Some((langs, kant)) = beste {
                    gekozen.push((object.clone(), tekst, langs, kant));
                }
            }
        }
        for (object, tekst, langs, naar_boven) in gekozen {
            if let Some((punt, hoek)) = naast(lijn, langs, naar_boven) {
                bezet.tekst(punt, hoek, breed(&tekst, letter));
                let wat = Wat::Tekst {
                    element: "T25",
                    tekst,
                    punt,
                    hoek,
                };
                uit.delen.push(Deel::nieuw("RI", &object, wat));
            }
        }
        // Naast een buis in 3D staat de pijl voorbij de teksten in het midden.
        let pijl = match opzij > 0.0 && past_midden {
            true => (midden + midden_breed / 2.0 + 1.5 * letter).min(lengte - rand),
            false => midden,
        };
        // De pijl is 5 mm op papier, een letter 2,5.
        if let (Some(terug), true) = (self.stroomt_terug(), lengte >= 5.0 * letter) {
            if let Some((mut punt, hoek)) = op_lijn(lijn, pijl) {
                if opzij > 0.0 {
                    // Op een buis van dezelfde kleur is de pijl niet te zien.
                    let naast = opzij + 0.6 * letter;
                    punt[0] += hoek.sin() * naast;
                    punt[1] -= hoek.cos() * naast;
                }
                let draai = if terug { std::f64::consts::PI } else { 0.0 };
                uit.delen.push(Deel {
                    bronobject: Bronobject::default(),
                    hoofdgroep: "RI",
                    objecten: vec![
                        format!("{}_STROMINGSRICHTING", self.stelsel.naam()),
                        "OVERIG_STROMINGSRICHTING".to_string(),
                    ],
                    z: 0.0,
                    wat: Wat::Symbool {
                        naam: "SRI-STROOMRICHTING-SO",
                        punt,
                        hoek: hoek + draai,
                    },
                    groep: None,
                    gegevens: None,
                });
            }
        }
        uit
    }
}

/// Waar al iets staat: leidingen, en de hartlijnen van teksten.
#[derive(Default)]
pub(super) struct Bezet {
    lijnen: Vec<[[f64; 2]; 2]>,
    teksten: Vec<[[f64; 2]; 2]>,
}

impl Bezet {
    pub(super) fn lijn(&mut self, punten: &[[f64; 2]]) {
        self.lijnen.extend(punten.windows(2).map(|z| [z[0], z[1]]));
    }

    pub(super) fn tekst(&mut self, [x, y]: [f64; 2], hoek: f64, breed: f64) {
        let (dy, dx) = hoek.sin_cos();
        let half = breed / 2.0;
        self.teksten.push([
            [x - dx * half, y - dy * half],
            [x + dx * half, y + dy * half],
        ]);
    }

    /// Alleen wat binnen `ver` meter van de punten ligt; dat scheelt rekenen.
    fn rond(&self, punten: &[[f64; 2]], ver: f64) -> Self {
        let rand = |i: usize| {
            let waarden = punten.iter().map(|p| p[i]);
            waarden.fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], w| {
                [a.min(w), b.max(w)]
            })
        };
        let ([x0, x1], [y0, y1]) = (rand(0), rand(1));
        let (min, max) = ([x0 - ver, y0 - ver], [x1 + ver, y1 + ver]);
        let dichtbij = |lijst: &[[[f64; 2]; 2]]| -> Vec<_> {
            let raakt = |z: &&[[f64; 2]; 2]| raakt_vak(z, min, max);
            lijst.iter().filter(raakt).copied().collect()
        };
        Self {
            lijnen: dichtbij(&self.lijnen),
            teksten: dichtbij(&self.teksten),
        }
    }

    /// Hoe erg een tekst hier in de weg staat. Door een andere tekst heen is
    /// onleesbaar; over een leiding heen is minder erg.
    fn last(&self, [x, y]: [f64; 2], hoek: f64, breed: f64, letter: f64) -> usize {
        let (sin, cos) = hoek.sin_cos();
        let plat = |[px, py]: [f64; 2]| {
            let (dx, dy) = (px - x, py - y);
            [dx * cos + dy * sin, dy * cos - dx * sin]
        };
        let raakt = |lijst: &[[[f64; 2]; 2]], extra: f64| {
            let max = [breed / 2.0 + extra - 0.4 * letter, 0.5 * letter + extra];
            let min = max.map(|m| -m);
            let lijst = lijst.iter().map(|z| z.map(plat));
            lijst.filter(|z| raakt_vak(z, min, max)).count()
        };
        4 * raakt(&self.teksten, 0.7 * letter) + 2 * raakt(&self.lijnen, 0.15 * letter)
    }

    fn kruist(&self, lijn: [[f64; 2]; 2]) -> usize {
        let kant = |a: [f64; 2], b: [f64; 2], p: [f64; 2]| {
            (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
        };
        let [a, b] = lijn;
        let kruist = |[c, d]: &&[[f64; 2]; 2]| {
            kant(a, b, *c) * kant(a, b, *d) < 0.0 && kant(*c, *d, a) * kant(*c, *d, b) < 0.0
        };
        let teksten = self.teksten.iter().filter(kruist).count();
        3 * teksten + self.lijnen.iter().filter(kruist).count()
    }
}

/// Of een lijnstuk door een rechthoek loopt.
fn raakt_vak([a, b]: &[[f64; 2]; 2], min: [f64; 2], max: [f64; 2]) -> bool {
    let (mut van, mut tot) = (0.0f64, 1.0f64);
    for i in 0..2 {
        let d = b[i] - a[i];
        if d.abs() < 1e-9 {
            if a[i] < min[i] || a[i] > max[i] {
                return false;
            }
            continue;
        }
        let (t0, t1) = ((min[i] - a[i]) / d, (max[i] - a[i]) / d);
        van = van.max(t0.min(t1));
        tot = tot.min(t0.max(t1));
    }
    van <= tot
}

/// Een regel tekst bij een put: de letterhoogte, de breedte, en hoe ver het midden
/// boven of onder de streep ligt.
type Regel = (f64, f64, f64);

/// Het midden van een regel, vanaf de knik van de put af.
fn regelmidden(
    [kx, ky]: [f64; 2],
    links: bool,
    letter: f64,
    (_, breedte, hoog): Regel,
) -> [f64; 2] {
    let langs = AANLOOP * letter + breedte / 2.0;
    [if links { kx - langs } else { kx + langs }, ky + hoog]
}

impl Put {
    /// Alleen met een bekende bodem, dekselhoogte en maat.
    pub(super) fn lichaam(&self, onder: Option<f64>, hoek: f64) -> Option<Lichaam> {
        riool::put(
            self.punt,
            onder?,
            self.maaiveld?,
            self.maat,
            &self.vorm,
            hoek,
        )
    }

    fn nummer(&self) -> Option<String> {
        let naam = self.naam.as_str();
        (!matches!(naam, "" | ":")).then(|| naam.to_string())
    }

    fn regels(&self, letter: f64) -> Vec<Regel> {
        let regel = |tekst: &Option<String>, letter: f64, omhoog: f64| {
            let tekst = tekst.as_ref()?;
            Some((letter, breed(tekst, letter), omhoog * letter))
        };
        let (nummer, hoogte) = (self.nummer(), self.maaiveld.map(met_komma));
        match nummer {
            Some(_) => [
                regel(&nummer, PUTNUMMER * letter, 0.7),
                regel(&hoogte, letter, -1.1),
            ],
            None => [regel(&hoogte, letter, 0.7), None],
        }
        .into_iter()
        .flatten()
        .collect()
    }

    /// Houdt de plek van een leader vrij.
    pub(super) fn bezet_leader(
        &self,
        [begin, knik]: [[f64; 2]; 2],
        links: bool,
        letter: f64,
        bezet: &mut Bezet,
    ) {
        for regel in self.regels(letter) {
            bezet.tekst(regelmidden(knik, links, letter, regel), 0.0, regel.1);
        }
        bezet.lijn(&[begin, knik]);
    }

    /// Een leader vanaf de put, op de plek waar de teksten het minst over iets
    /// anders heen vallen.
    fn leader(&self, letter: f64, halve_maat: f64, bezet: &mut Bezet) -> Option<Deel> {
        let (nummer, hoogte) = (self.nummer(), self.maaiveld.map(met_komma));
        let regels = self.regels(letter);
        if regels.is_empty() {
            return None;
        }
        let [x, y] = self.punt;
        // Het putsymbool is 4 mm op papier.
        let straal = letter.max(halve_maat);
        let plekken = |ver: f64, graden: f64| {
            let (sin, cos) = graden.to_radians().sin_cos();
            let begin = [x + straal * cos, y + straal * sin];
            let ver = straal + ver * letter;
            (begin, [x + ver * cos, y + ver * sin])
        };
        const HOEKEN: [f64; 16] = [
            45.0, 135.0, -45.0, -135.0, 70.0, 110.0, -70.0, -110.0, 25.0, 155.0, -25.0, -155.0,
            5.0, 175.0, -5.0, -175.0,
        ];
        let buurt = bezet.rond(&[self.punt], 40.0 * letter);
        let kandidaten = [3.0, 5.0, 8.0, 12.0, 17.0]
            .into_iter()
            .flat_map(|ver| HOEKEN.map(|graden| plekken(ver, graden)));
        let (begin, knik) = kandidaten.min_by_key(|(begin, knik)| {
            let teksten = regels.iter().map(|regel| {
                let midden = regelmidden(*knik, knik[0] < x, letter, *regel);
                buurt.last(midden, 0.0, regel.1, regel.0)
            });
            teksten.sum::<usize>() + buurt.kruist([*begin, *knik])
        })?;
        self.bezet_leader([begin, knik], knik[0] < x, letter, bezet);
        let object = if nummer.is_some() {
            "PUTNUMMER"
        } else {
            "PUTDEKSELNIVEAU"
        };
        let wat = Wat::Leader {
            nummer,
            hoogte,
            begin,
            knik,
        };
        let object = format!("{}_{object}", self.stelsel.naam());
        Some(Deel::nieuw("RI", &object, wat))
    }
}

pub(super) fn lengte_van(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// Het punt op `langs` meter vanaf het begin, met de richting van de lijn daar.
fn op_lijn(lijn: &[[f64; 2]], mut langs: f64) -> Option<([f64; 2], f64)> {
    for zijde in lijn.windows(2) {
        let [a, b] = [zijde[0], zijde[1]];
        let lengte = lengte_van(a, b);
        if lengte < 1e-6 {
            continue;
        }
        if langs > lengte {
            langs -= lengte;
            continue;
        }
        let punt = [0, 1].map(|i| a[i] + (b[i] - a[i]) * langs / lengte);
        return Some((punt, (b[1] - a[1]).atan2(b[0] - a[0])));
    }
    None
}

/// Dezelfde richting, of een halve slag gedraaid als tekst anders op zijn kop staat.
fn leesbaar(hoek: f64) -> f64 {
    use std::f64::consts::{FRAC_PI_2, PI};
    if hoek > FRAC_PI_2 + 1e-9 {
        hoek - PI
    } else if hoek <= -FRAC_PI_2 + 1e-9 {
        hoek + PI
    } else {
        hoek
    }
}

/// Een plek `naar_boven` meter boven de lijn, met een hoek waarbij de tekst niet
/// op zijn kop staat.
fn naast(lijn: &[[f64; 2]], langs: f64, naar_boven: f64) -> Option<([f64; 2], f64)> {
    let ([x, y], hoek) = op_lijn(lijn, langs)?;
    let hoek = leesbaar(hoek);
    let (sin, cos) = hoek.sin_cos();
    Some(([x - sin * naar_boven, y + cos * naar_boven], hoek))
}

/// Een leader als één object: de tekst is met de grepen te verplaatsen en de lijn
/// gaat mee. `letter` is de hoogte van de onderste regel in tekeneenheden.
fn als_leader(
    [nummer, hoogte]: [Option<String>; 2],
    [begin, knik]: [Vector3; 2],
    letter: f64,
    laag: &str,
) -> MultiLeader {
    use MultiLeaderPropertyOverrideFlags as Afwijking;
    // Tekens die in een MTEXT een opdracht zijn.
    let schoon = |tekst: String| {
        tekst
            .replace('\\', "\\\\")
            .replace('{', "\\{")
            .replace('}', "\\}")
    };
    let eerste = if nummer.is_some() { PUTNUMMER } else { 1.0 };
    let nummer = nummer.map(|n| format!("{{\\H{PUTNUMMER}x;{}}}", schoon(n)));
    let tekst: Vec<String> = nummer.into_iter().chain(hoogte.map(schoon)).collect();
    let links = knik.x < begin.x;
    let kant = if links { -1.0 } else { 1.0 };
    let aanloop = AANLOOP * letter;
    let einde = Vector3::new(knik.x + kant * aanloop, knik.y, knik.z);
    // De bovenste regel staat een vijfde letter boven de streep.
    let plek = Vector3::new(einde.x, einde.y + 1.2 * eerste * letter, einde.z);
    let mut leader = MultiLeader::with_text(&tekst.join("\\P"), plek, vec![begin]);
    leader.common.layer = laag.to_string();
    leader.line_color = Color::ByLayer;
    leader.text_color = Color::ByLayer;
    leader.text_height = letter;
    leader.dogleg_length = aanloop;
    leader.arrowhead_size = 0.0;
    let streep = TextAttachmentType::BottomOfTopLineUnderlineBottomLine;
    leader.text_left_attachment = streep;
    leader.text_right_attachment = streep;
    let (hoek, uitlijning) = if links {
        (TextAttachmentPointType::TopRight, TextAlignmentType::Right)
    } else {
        (TextAttachmentPointType::TopLeft, TextAlignmentType::Left)
    };
    leader.text_attachment_point = hoek;
    leader.text_alignment = uitlijning;
    leader.property_override_flags = Afwijking::LINE_COLOR
        | Afwijking::ENABLE_LANDING
        | Afwijking::LANDING_GAP
        | Afwijking::ENABLE_DOGLEG
        | Afwijking::LANDING_DISTANCE
        | Afwijking::ARROWHEAD_SIZE
        | Afwijking::TEXT_STYLE
        | Afwijking::TEXT_LEFT_ATTACHMENT
        | Afwijking::TEXT_RIGHT_ATTACHMENT
        | Afwijking::TEXT_ALIGNMENT
        | Afwijking::TEXT_COLOR
        | Afwijking::TEXT_HEIGHT;
    let context = &mut leader.context;
    context.text_height = letter;
    context.text_color = Color::ByLayer;
    context.text_left_attachment = streep;
    context.text_right_attachment = streep;
    context.text_attachment_point = hoek;
    context.text_alignment = uitlijning;
    context.text_direction = Vector3::new(1.0, 0.0, 0.0);
    context.arrowhead_size = 0.0;
    context.landing_gap = 0.0;
    context.content_base_point = einde;
    context.base_point = einde;
    if let Some(wortel) = context.leader_roots.first_mut() {
        wortel.connection_point = knik;
        wortel.direction = Vector3::new(kant, 0.0, 0.0);
        wortel.landing_distance = aanloop;
    }
    leader
}

fn als_mesh(lichaam: &Lichaam, per_meter: f64, laag: &str) -> Mesh {
    let mut mesh = Mesh::new();
    mesh.common.layer = laag.to_string();
    mesh.vertices = lichaam
        .punten
        .iter()
        .map(|[x, y, z]| Vector3::new(x * per_meter, y * per_meter, z * per_meter))
        .collect();
    mesh.faces = lichaam.vlakken.iter().cloned().map(MeshFace::new).collect();
    mesh.compute_edges();
    mesh
}

/// Een melding die niet te missen is.
pub(super) struct Melding {
    pub titel: String,
    pub tekst: String,
    /// Als tekstvak, zodat de gebruiker de tekst kan kopiëren.
    pub kopieerbaar: bool,
}

impl Melding {
    /// Zo hoog als de hele tekst: een tekstvak van de host heeft geen
    /// schuifbalk, het venster eromheen wel.
    fn regels(&self) -> u16 {
        /// Ruim gerekend; er passen er ongeveer honderd op een regel.
        const TEKENS: usize = 85;
        let regels = self
            .tekst
            .lines()
            .map(|regel| regel.chars().count().div_ceil(TEKENS).max(1))
            .sum::<usize>();
        u16::try_from(regels + 1).unwrap_or(u16::MAX)
    }
}

impl InteractiveCommand for Melding {
    fn prompt(&self) -> String {
        format!("NLCS: {}", self.titel)
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        Some(
            DialogDef::new(self.titel.as_str())
                .submit_label("Sluiten")
                .cancel_label("")
                .width(if self.kopieerbaar { 700.0 } else { 480.0 })
                .with_control(if self.kopieerbaar {
                    DialogControl::TextArea {
                        id: "melding_tekst".to_string(),
                        label: String::new(),
                        default: self.tekst.clone(),
                        lines: self.regels(),
                    }
                } else {
                    DialogControl::InfoText {
                        text: self.tekst.clone(),
                        align_h: None,
                    }
                }),
        )
    }

    fn on_dialog_response(&mut self, _antwoord: DialogResponse) -> CommandStep {
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// Naam, schaal en attributen van een geladen symbool.
type Blok = (String, f64, Vec<AttributeEntity>);

/// Maakt van losse delen echte objecten in de tekening, met hun laag, blok en
/// tekststijl.
pub(super) struct Tekenaar {
    lagen: Lagen,
    symbolen: Vec<SymbolEntry>,
    units: i16,
    schaal_index: usize,
    pub per_meter: f64,
    blokken: HashMap<&'static str, Option<Blok>>,
    stijlen: HashMap<&'static str, Option<TekstStijl>>,
}

impl Tekenaar {
    pub(super) fn nieuw(lagen: Lagen, units: i16, schaal_index: usize) -> Self {
        Self {
            lagen,
            symbolen: alle_symbolen(),
            units,
            schaal_index,
            per_meter: if units == 4 { 1000.0 } else { 1.0 },
            blokken: HashMap::new(),
            stijlen: HashMap::new(),
        }
    }

    fn stijl_voor(&mut self, host: &mut dyn HostApi, element: &'static str) -> Option<TekstStijl> {
        let (units, schaal_index) = (self.units, self.schaal_index);
        let stijl = self.stijlen.entry(element).or_insert_with(|| {
            let hoogte = TEKST_HOOGTE_OPTIES.iter().position(|o| o.code == element)?;
            tekst_stijl_voor(units, schaal_index, hoogte, false)
                .filter(|stijl| NlcsOpentoolPlugin::ensure_nlcs_tekststijl(stijl, host).is_ok())
        });
        stijl.clone()
    }

    pub(super) fn entiteit(
        &mut self,
        state: &mut PluginState,
        host: &mut dyn HostApi,
        deel: Deel,
    ) -> Option<EntityType> {
        let per_meter = self.per_meter;
        let z = deel.z * per_meter;
        let op_plek = |[x, y]: [f64; 2]| Vector3::new(x * per_meter, y * per_meter, z);
        let element = match &deel.wat {
            Wat::Lijn { .. } | Wat::Lichaam(_) => "G",
            Wat::Symbool { .. } => "S",
            Wat::Tekst { element, .. } => element,
            Wat::Leader { nummer: None, .. } => "T25",
            Wat::Leader { .. } => "T35",
        };
        let laag = deel.objecten.iter().find_map(|object| {
            let plek = (deel.hoofdgroep, object.as_str());
            self.lagen.laag(state, host, plek, element, None)
        })?;
        Some(match deel.wat {
            Wat::Lijn { punten, gesloten } => {
                let mut lijn = if gesloten {
                    LwPolyline::from_points(bgt::rand(&punten, per_meter))
                } else {
                    let punten = punten
                        .iter()
                        .map(|[x, y]| Vector2::new(x * per_meter, y * per_meter));
                    LwPolyline::from_points(punten.collect())
                };
                lijn.is_closed = gesloten;
                lijn.elevation = z;
                lijn.common.layer = laag;
                EntityType::LwPolyline(lijn)
            }
            Wat::Lichaam(lichaam) => EntityType::Mesh(als_mesh(&lichaam, per_meter, &laag)),
            Wat::Leader {
                nummer,
                hoogte,
                begin,
                knik,
            } => {
                let stijl = self.stijl_voor(host, "T25");
                let letter = stijl.as_ref().map_or(0.5 * per_meter, |s| s.height_units());
                let mut leader = als_leader(
                    [nummer, hoogte],
                    [op_plek(begin), op_plek(knik)],
                    letter,
                    &laag,
                );
                let doc = host.document();
                leader.text_style_handle = stijl
                    .and_then(|stijl| doc.text_styles.get(&stijl.name))
                    .map(|stijl| stijl.handle);
                leader.context.text_style_handle = leader.text_style_handle;
                leader.style_handle = doc.objects.values().find_map(|object| match object {
                    ObjectType::MultiLeaderStyle(stijl) => Some(stijl.handle),
                    _ => None,
                });
                EntityType::MultiLeader(Box::new(leader))
            }
            Wat::Symbool { naam, punt, hoek } => {
                let blok = self.blokken.entry(naam).or_insert_with(|| {
                    NlcsOpentoolPlugin::ondergrondblok(
                        host,
                        naam,
                        &self.symbolen,
                        self.units,
                        self.schaal_index,
                    )
                });
                let Some((blok, factor, _)) = blok else {
                    return None;
                };
                let mut insert =
                    Insert::new(blok.clone(), op_plek(punt)).with_uniform_scale(*factor);
                insert.rotation = hoek;
                insert.common.layer = laag;
                EntityType::Insert(insert)
            }
            Wat::Tekst {
                tekst,
                punt,
                hoek,
                element,
            } => {
                let stijl = self.stijl_voor(host, element);
                let mut tekst = ondergrond::tekst(&tekst, op_plek(punt), hoek, &laag);
                if let Some(stijl) = stijl {
                    tekst.style = stijl.name.clone();
                    tekst.height = stijl.height_units();
                }
                EntityType::Text(tekst)
            }
        })
    }
}

impl NlcsOpentoolPlugin {
    /// Een download zonder resultaat: een venster, want een regel in de
    /// opdrachtregel valt niet op als de tekening leeg blijft.
    pub(super) fn download_mislukt(state: &mut PluginState, host: &mut dyn HostApi, reden: String) {
        let bron = state.wizard.bron;
        Self::info(state, host, &format!("NLCS {}: {reden}", bron.naam()));
        host.start_interactive(Box::new(Melding {
            titel: bron.titel().to_string(),
            tekst: reden,
            kopieerbaar: false,
        }));
    }

    pub(super) fn teken_bron(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opdracht: BronOpdracht,
    ) {
        let BronOpdracht {
            bron,
            gebied,
            delen,
            net,
            schaal_index,
            opmerking,
            ..
        } = opdracht;
        host.begin_undo_group(&format!("NLCS {}", bron.titel()));
        let units = Self::insert_units(state, host);
        let mut tekenaar = Tekenaar::nieuw(Lagen::nieuw(state), units, schaal_index);
        let per_meter = tekenaar.per_meter;
        let aantal = delen.len();
        let namen = delen.iter().any(|deel| deel.hoofdgroep == "OG");
        let mut getekend = Vec::new();
        let download = herkomst::Download::nu(bron, "", &gebied);
        for mut deel in delen {
            let (groep, gegevens) = (deel.groep.take(), deel.gegevens.take());
            let bronobject = std::mem::take(&mut deel.bronobject);
            if let Some(mut entiteit) = tekenaar.entiteit(state, host, deel) {
                download.merk(entiteit.common_mut(), &bronobject);
                dubbel::leg_plek_vast(std::slice::from_mut(&mut entiteit), per_meter);
                getekend.push(strengen::Getekend {
                    entiteit,
                    groep,
                    gegevens,
                });
            }
        }
        let gelukt = match net {
            Some(net) => net.teken(host, getekend),
            None => {
                let entiteiten = getekend.into_iter().map(|g| g.entiteit).collect();
                let handles = host.add_entities(entiteiten);
                handles.iter().filter(|handle| !handle.is_null()).count()
            }
        };
        if namen {
            // Straatnamen en huisnummers volgen de stijl van de BGT.
            let stijl = stijl::Stijl::laad();
            Self::pas_opmaak_toe(state, host, &stijl, &stijl, None, schaal_index);
        }
        if Self::sluit_import(state, host, gelukt == aantal).is_none() {
            return;
        }
        host.execute_command(&gebied.zoomopdracht(per_meter));
        let herkomst = match bron {
            Bron::Riool => "GWSW, Stichting RIONED via PDOK",
            _ => "Kadastrale kaart, Kadaster via PDOK",
        };
        let mut melding = format!(
            "NLCS {}: {gelukt} onderdelen in de tekening gezet. Bron: {herkomst}.",
            bron.naam()
        );
        if let Some(opmerking) = opmerking {
            melding = format!("{melding} {opmerking}");
        }
        Self::info(state, host, &melding);
        if gelukt < aantal {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS {}: {} onderdelen konden niet worden getekend.",
                    bron.naam(),
                    aantal - gelukt
                ),
            );
        }
    }
}

#[cfg(test)]
pub(super) fn proefriool(drie_d: bool) -> BronOpdracht {
    let feature = |soort: &str, geometrie: Value, extra: Value| {
        let mut velden = extra;
        velden["type"] = Value::from(format!("http://data.gwsw.nl/1.6/totaal/{soort}"));
        serde_json::json!({ "properties": velden, "geometry": geometrie })
    };
    let [x, y] = [121_000.0, 487_000.0];
    let leiding = |dy: f64, bob: Value| {
        feature(
            "GemengdRiool",
            serde_json::json!({ "type": "MultiLineString",
                "coordinates": [[[x, y + dy], [x + 40.0, y + dy]]] }),
            serde_json::json!({ "breedteLeiding": 400, "hoogteLeiding": "",
                "materiaalLeiding": "http://data.gwsw.nl/1.5/totaal/Beton",
                "vormLeiding": "x/Rond", "bobBeginpuntLeiding": bob,
                "bobEindpuntLeiding": -1.6 }),
        )
    };
    let punt = serde_json::json!({ "type": "MultiPoint", "coordinates": [[x, y]] });
    let put = serde_json::json!({ "naam": "P12", "maaiveldhoogte": 0.8, "breedtePut": 800,
        "lengtePut": 800, "vormPut": "x/Rond",
        "stelseltype": "http://data.gwsw.nl/1.6/totaal/Rioolstelsel" });
    let riool = Riool::uit(&[
        vec![
            leiding(0.0, Value::from(-1.5)),
            leiding(0.0, Value::from(-1.5)),
            leiding(9.0, Value::from("")),
        ],
        vec![],
        vec![feature(
            "ExterneOverstortput",
            punt.clone(),
            serde_json::json!({}),
        )],
        vec![],
        vec![],
        vec![feature("Inspectieput", punt, put)],
        vec![],
    ]);
    let (delen, opmerking) = riool.delen(true, drie_d, 0.5);
    let schaal_index = SCHAAL_UI
        .iter()
        .position(|(_, n)| *n == Some("200"))
        .unwrap();
    BronOpdracht {
        bron: Bron::Riool,
        gebied: Gebied::rond([x, y], 100.0, 100.0),
        delen,
        niet_getekend: Vec::new(),
        net: Some(strengen::Net::nieuw(true, drie_d, 0.5, schaal_index)),
        schaal_index,
        opmerking,
    }
}

/// Twee percelen naast elkaar, het tweede in een andere sectie en met een gat. De
/// buitengrens van het tweede steekt buiten het gebied.
#[cfg(test)]
pub(super) fn proefkadaster(gesloten: bool) -> BronOpdracht {
    let [x, y] = [121_000.0, 487_000.0];
    let ring = |[a, b, c, d]: [f64; 4]| {
        serde_json::json!([
            [x + a, y + b],
            [x + c, y + b],
            [x + c, y + d],
            [x + a, y + d],
            [x + a, y + b]
        ])
    };
    let perceel = |id: &str, sectie: &str, plek: f64, ringen: Value| {
        serde_json::json!({
            "properties": { "identificatie_lokaal_id": id, "sectie": sectie, "perceelnummer": 12,
                "perceelnummer_plaatscoordinaat_x": x + plek,
                "perceelnummer_plaatscoordinaat_y": y + 5.0 },
            "geometry": { "type": "MultiPolygon", "coordinates": [ringen] } })
    };
    let grens = |id: &str, links: &str, rechts: &str, punten: Value| {
        serde_json::json!({
            "properties": { "identificatie_lokaal_id": id,
                "perceel_links_identificatie_lokaal_id": links,
                "perceel_rechts_identificatie_lokaal_id": rechts },
            "geometry": { "type": "LineString", "coordinates": punten } })
    };
    let percelen = [
        perceel(
            "1",
            "B",
            5.0,
            serde_json::json!([ring([0.0, 0.0, 10.0, 10.0])]),
        ),
        perceel(
            "2",
            "C",
            15.0,
            serde_json::json!([ring([10.0, 0.0, 90.0, 10.0]), ring([20.0, 2.0, 24.0, 6.0])]),
        ),
    ];
    let grenzen = [
        grens(
            "g1",
            "1",
            "2",
            serde_json::json!([[x + 10.0, y], [x + 10.0, y + 10.0]]),
        ),
        grens(
            "g2",
            "1",
            "",
            serde_json::json!([[x + 10.0, y], [x, y], [x, y + 10.0], [x + 10.0, y + 10.0]]),
        ),
        grens(
            "g3",
            "2",
            "",
            serde_json::json!([
                [x + 10.0, y],
                [x + 90.0, y],
                [x + 90.0, y + 10.0],
                [x + 10.0, y + 10.0]
            ]),
        ),
        grens("g4", "2", "3", ring([20.0, 2.0, 24.0, 6.0])),
    ];
    let mut delen = kadaster_delen(&percelen, &grenzen, 0.36, false);
    let niet_getekend = if gesloten {
        als_gesloten_percelen(&mut delen, &percelen)
    } else {
        Vec::new()
    };
    BronOpdracht {
        bron: Bron::Kadaster,
        delen,
        niet_getekend,
        net: None,
        opmerking: None,
        ..proefriool(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keuzes_blijven_binnen_de_lijst() {
        assert_eq!(Bron::Riool.lees_bewaard("0 1 0"), [0, 1, 0]);
        assert_eq!(Bron::Riool.lees_bewaard("7 x"), [1, 0, 0]);
        assert_eq!(Bron::Ahn.lees_bewaard("")[1], ahn::EERSTE_AFSTAND);
        for bron in [
            Bron::Bgt,
            Bron::Kadaster,
            Bron::Riool,
            Bron::Ahn,
            Bron::Foto,
        ] {
            assert!(!bron.velden().is_empty() && bron.titel().starts_with(bron.naam()));
        }
    }

    /// Elk perceel een eigen gesloten lijn, met zijn gaten; van de losse grenzen blijft
    /// alleen die tussen twee secties.
    #[test]
    fn percelen_als_gesloten_lijn() {
        let opdracht = proefkadaster(true);
        let lijnen: Vec<(&str, &str, bool, usize)> = opdracht
            .delen
            .iter()
            .filter_map(|deel| match &deel.wat {
                Wat::Lijn { punten, gesloten } => Some((
                    deel.objecten[0].as_str(),
                    deel.bronobject.nummer.as_str(),
                    *gesloten,
                    punten.len(),
                )),
                _ => None,
            })
            .collect();
        let goed = [
            ("GRENS_PERCEEL", "1", true, 5),
            ("GRENS_PERCEEL", "2", true, 5),
            ("GRENS_PERCEEL", "2", true, 5),
            ("GRENS_SECTIE", "g1", false, 2),
        ];
        assert_eq!(lijnen, goed);
        let weg: Vec<&str> = opdracht
            .niet_getekend
            .iter()
            .map(|b| b.nummer.as_str())
            .collect();
        assert_eq!(weg, ["g2", "g3", "g4"]);
        assert_eq!(Bron::Kadaster.lees_bewaard("1 1"), [1, 1, 0]);
        assert_eq!(Bron::Kadaster.lees_bewaard("0 1 1"), [0, 1, 1]);
    }

    /// Een huisnummer heeft bij het Kadaster geen nummer; daar telt de plek.
    #[test]
    fn kadaster_houdt_de_nummers_van_de_bron() {
        let perceel = serde_json::json!({ "properties": {
            "identificatie_lokaal_id": "77", "sectie": "B", "perceelnummer": 12,
            "perceelnummer_plaatscoordinaat_x": 100.0,
            "perceelnummer_plaatscoordinaat_y": 50.0,
            "perceelnummer_verschuiving_delta_x": 9.0 } });
        let grens = serde_json::json!({
            "properties": { "identificatie_lokaal_id": "88" },
            "geometry": { "type": "LineString", "coordinates": [[0, 0], [5, 0]] } });
        let delen = kadaster_delen(&[perceel], &[grens], 0.36, false);
        let nummers: Vec<(&str, &str)> = delen
            .iter()
            .map(|d| (d.bronobject.soort.as_str(), d.bronobject.nummer.as_str()))
            .collect();
        // Het nummer en zijn lijn horen bij hetzelfde perceel.
        let goed = [
            ("perceel", "77"),
            ("perceel", "77"),
            ("kadastralegrens", "88"),
        ];
        assert_eq!(nummers, goed);

        let huis = serde_json::json!({
            "properties": { "tekst": "3A", "hoek": 0.0 },
            "geometry": { "type": "Point", "coordinates": [5.0, 6.0] } });
        let delen = kadaster_extra("nummeraanduidingreeks", &huis);
        let goed = Bronobject::nieuw("nummeraanduidingreeks", "", &[[5.0, 6.0]]);
        assert_eq!(delen[0].bronobject, goed);
    }

    #[test]
    fn perceelgrens_sectiegrens_en_nummer() {
        let perceel = |id: &str, sectie: &str, delta: f64| {
            serde_json::json!({ "properties": {
                "identificatie_lokaal_id": id, "kadastrale_gemeente_code": "214",
                "akr_kadastrale_gemeente_code_waarde": "HHG00",
                "sectie": sectie, "perceelnummer": 12, "perceelnummer_rotatie": 30.0,
                "perceelnummer_plaatscoordinaat_x": 100.0,
                "perceelnummer_plaatscoordinaat_y": 50.0,
                "perceelnummer_verschuiving_delta_x": delta,
                "perceelnummer_verschuiving_delta_y": 0 } })
        };
        let grens = |links: &str, rechts: &str| {
            serde_json::json!({ "properties": {
                "perceel_links_identificatie_lokaal_id": links,
                "perceel_rechts_identificatie_lokaal_id": rechts },
                "geometry": { "type": "LineString", "coordinates": [[0, 0], [5, 0]] } })
        };
        let delen = kadaster_delen(
            &[
                perceel("1", "B", 0.0),
                perceel("2", "B", 9.0),
                perceel("3", "F", 0.0),
            ],
            &[grens("1", "2"), grens("2", "3"), grens("3", "weg")],
            0.36,
            false,
        );
        let volledig = kadaster_delen(&[perceel("1", "B", 0.0)], &[], 0.36, true);
        assert!(matches!(&volledig[0].wat, Wat::Tekst { tekst, .. } if tekst == "HHG00 B 12"));
        let objecten: Vec<&str> = delen.iter().map(|d| d.objecten[0].as_str()).collect();
        assert_eq!(
            objecten[4..],
            ["GRENS_PERCEEL", "GRENS_SECTIE", "GRENS_PERCEEL"]
        );
        let Wat::Tekst { tekst, hoek, .. } = &delen[0].wat else {
            panic!("{delen:?}")
        };
        assert_eq!(tekst, "B 12");
        assert!((hoek.to_degrees() + 30.0).abs() < 1e-9);
        // Alleen het verschoven nummer krijgt een lijn.
        assert!(matches!(delen[1].wat, Wat::Lijn { .. }));
        assert!(matches!(&delen[2].wat, Wat::Tekst { punt, .. } if punt[0] == 109.0));
    }

    #[test]
    fn tekst_langs_een_leiding_staat_nooit_op_zijn_kop() {
        let ([x, y], hoek) = naast(&[[10.0, 0.0], [0.0, 0.0]], 2.0, 0.5).unwrap();
        assert!((x - 8.0).abs() < 1e-9 && (y - 0.5).abs() < 1e-9 && hoek.abs() < 1e-9);
        let omlaag = naast(&[[0.0, 5.0], [0.0, 0.0]], 2.0, 0.5).unwrap();
        assert!((omlaag.1 - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        assert!(naast(&[[0.0, 0.0], [1.0, 0.0]], 2.0, 0.5).is_none());
    }

    /// Het label mag niet over de leidingen of een ander label heen vallen.
    #[test]
    fn putlabel_zoekt_een_vrije_plek() {
        let put = Put {
            nummer: String::new(),
            soort: "Inspectieput".to_string(),
            stelsel: Stelsel::Gwa,
            naam: "P12".to_string(),
            punt: [0.0, 0.0],
            maaiveld: Some(-0.8),
            maat: [0.0; 2],
            vorm: String::new(),
        };
        let mut bezet = Bezet::default();
        bezet.lijn(&[[0.0, 0.0], [20.0, 20.0]]);
        bezet.lijn(&[[0.0, 0.0], [-20.0, 20.0]]);
        let mut leader = || put.leader(0.36, 0.0, &mut bezet).unwrap();
        let (eerste, tweede) = (leader(), leader());
        let plek = |deel: &Deel| match &deel.wat {
            Wat::Leader { knik, .. } => *knik,
            anders => panic!("{anders:?}"),
        };
        assert!(plek(&eerste)[1] < 0.0);
        assert_ne!(plek(&eerste), plek(&tweede));
        assert!(matches!(&eerste.wat, Wat::Leader { hoogte: Some(h), .. } if h == "-0,80"));
    }

    #[test]
    fn stroomrichting_volgt_het_verval() {
        let leiding = |bob, lengte: f64| Leiding {
            nummer: String::new(),
            soort: "GemengdRiool".to_string(),
            stelsel: Stelsel::Gwa,
            materiaal: "Beton".to_string(),
            maat: Maat {
                breedte: 400.0,
                ..Maat::default()
            },
            bob,
            lijnen: vec![vec![[0.0, 0.0], [lengte, 0.0]]],
        };
        let pijl = |l: &Leiding| {
            l.labels(0.36, 0.0, &mut Bezet::default())
                .delen
                .iter()
                .find_map(|d| match d.wat {
                    Wat::Symbool { hoek, .. } => Some(hoek),
                    _ => None,
                })
        };
        let heen = leiding([Some(-2.0), Some(-2.1)], 40.0);
        assert_eq!(pijl(&heen), Some(0.0));
        assert_eq!(heen.strengtekst(), "40,00 m  1:400");
        let terug = leiding([Some(-2.1), Some(-2.0)], 40.0);
        assert_eq!(pijl(&terug), Some(std::f64::consts::PI));
        assert_eq!(pijl(&leiding([Some(-2.0), Some(-2.0)], 40.0)), None);
        assert_eq!(pijl(&leiding([None, Some(-2.0)], 40.0)), None);
        // Op een korte leiding staan de teksten boven elkaar, of ze vervallen.
        assert_eq!(
            leiding([Some(-2.0), Some(-2.1)], 7.0)
                .labels(0.36, 0.0, &mut Bezet::default())
                .delen
                .len(),
            5
        );
        assert!(
            !leiding([Some(-2.0), Some(-2.1)], 2.0)
                .labels(0.36, 0.0, &mut Bezet::default())
                .volledig
        );
    }
}
