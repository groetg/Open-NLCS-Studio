//! Een KLIC-melding in de tekening zetten, uit de zip van het Kadaster of uit
//! een map waarin die al is uitgepakt. Wat waar komt, staat in
//! `nlcs_core::klic`; de regels staan in `docs/klic.md`.

use super::*;
use acadrust::entities::{
    AttachmentPoint, Circle, Hatch, LwVertex, MText, TextHorizontalAlignment, TextVerticalAlignment,
};
use acadrust::types::{Transparency, Vector2};
use acadrust::xdata::{ExtendedDataRecord, XDataValue};
use nlcs_core::klic::{self as kern, Levering, Onderdeel, Plek, Punt, Rol, Vorm};
use ocs_plugin_api::dialog::{DialogActionResponse, DialogEvent};
use std::io::Read;

pub(super) const CMD_KLIC: &str = "NLCS_KLIC_IMPORTEREN";

/// Eigen naam voor de gegevens uit de melding: het venster Eigenschappen toont
/// ze dan onder een eigen kop, los van wat andere tools bewaren.
pub(super) const XDATA_KLIC: &str = "OPEN_NLCS_KLIC";

pub(super) const ICOON_KLIC: &str = r##"<path d="M3 7H21"/><path stroke="#e0a030" d="M3 12H9L12 15H21"/><path stroke="#5f9fdf" d="M3 17H8L11 20H21"/><path d="M7 4V7M16 4V7"/>"##;

const BESTAND: &str = "klic_bestand";
const BEHEERDER: &str = "klic_beheerder";
const KLEUREN: &str = "klic_kleuren";
const TEKSTEN: &str = "klic_teksten";
const MELDING: &str = "klic_melding";
const UITLEG: &str = "Kies de zip van het Kadaster. Is die al uitgepakt, kies dan het bestand \
                      GI_gebiedsinformatielevering in die map.";

/// Doorzichtigheid van het vlak met een eis voorzorgsmaatregel, in procenten.
const DOORZICHTIG: f64 = 75.0;
/// Ondergrondse infrastructuur: "kabels en leidingen, bestaande situatie"
/// (`disciplines-5-2.csv`), wat er ook in het paneel gekozen is.
const DISCIPLINE: &str = "OI";
/// Straal van een hulpstuk zonder symbool en lengte van een pijl, in
/// millimeters op papier.
const ROND: f64 = 0.4;
const PIJL: f64 = 1.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Keuzes {
    beheerder: bool,
    /// De kleuren van de KLIC in plaats van die van de NLCS.
    klic_kleuren: bool,
    teksten: bool,
}

impl Keuzes {
    fn pad() -> PathBuf {
        settings_dir().join("klic-keuzes.txt")
    }

    fn lees(tekst: &str) -> Self {
        let mut delen = tekst.split_whitespace().map(|deel| deel == "1");
        Self {
            beheerder: delen.next().unwrap_or(false),
            klic_kleuren: delen.next().unwrap_or(false),
            teksten: delen.next().unwrap_or(true),
        }
    }

    fn bewaard() -> Self {
        Self::lees(&std::fs::read_to_string(Self::pad()).unwrap_or_default())
    }

    /// Lukt het bewaren niet, dan geldt de keuze alleen nu.
    fn onthoud(self) {
        let [a, b, c] = [self.beheerder, self.klic_kleuren, self.teksten].map(u8::from);
        let _ = std::fs::create_dir_all(settings_dir());
        let _ = std::fs::write(Self::pad(), format!("{a} {b} {c}"));
    }
}

fn is_levering(naam: &str) -> bool {
    let naam = naam.rsplit(['/', '\\']).next().unwrap_or(naam);
    let naam = naam.to_lowercase();
    naam.starts_with("gi_") && naam.ends_with(".xml")
}

/// Zoekt de levering in een map, en in de mappen daarin: het uitgepakte
/// bestand, en anders de zip.
fn zoek_in_map(map: &Path, diep: usize) -> Option<PathBuf> {
    let mut paden: Vec<PathBuf> = std::fs::read_dir(map)
        .ok()?
        .filter_map(|item| Some(item.ok()?.path()))
        .collect();
    paden.sort();
    let naam = |pad: &Path| {
        pad.file_name()
            .map_or(String::new(), |n| n.to_string_lossy().to_lowercase())
    };
    let mappen = || paden.iter().filter(|pad| diep > 0 && pad.is_dir());
    paden
        .iter()
        .find(|pad| is_levering(&naam(pad)))
        .cloned()
        .or_else(|| {
            mappen()
                .filter_map(|pad| zoek_in_map(pad, diep - 1))
                .find(|pad| is_levering(&naam(pad)))
        })
        .or_else(|| {
            let zip =
                |pad: &&PathBuf| naam(pad).starts_with("levering") && naam(pad).ends_with(".zip");
            paden.iter().find(zip).cloned()
        })
        .or_else(|| mappen().find_map(|pad| zoek_in_map(pad, diep - 1)))
}

fn lees_xml(pad: &Path) -> Result<String, String> {
    let als_tekst = |bytes: Vec<u8>| {
        String::from_utf8(bytes).map_err(|_| "het bestand is niet te lezen.".to_string())
    };
    let gevonden;
    let pad = if pad.is_dir() {
        gevonden = zoek_in_map(pad, 3).ok_or("in deze map staat geen KLIC-melding.")?;
        &gevonden
    } else {
        pad
    };
    let zip = pad
        .extension()
        .is_some_and(|soort| soort.eq_ignore_ascii_case("zip"));
    if !zip {
        return std::fs::read(pad)
            .map_err(|fout| format!("het bestand gaat niet open ({fout})."))
            .and_then(als_tekst);
    }
    let bestand =
        std::fs::File::open(pad).map_err(|fout| format!("de zip gaat niet open ({fout})."))?;
    let kapot = |fout| format!("de zip is niet te lezen ({fout}).");
    let mut zip = zip::ZipArchive::new(bestand).map_err(kapot)?;
    let naam = zip
        .file_names()
        .filter_map(|naam| Some(naam.ok()?.into_owned()))
        .find(|naam| is_levering(naam))
        .ok_or("in deze zip staat geen KLIC-melding.")?;
    let mut inhoud = Vec::new();
    zip.by_name(&naam)
        .map_err(kapot)?
        .read_to_end(&mut inhoud)
        .map_err(|fout| format!("de zip is niet te lezen ({fout})."))?;
    als_tekst(inhoud)
}

pub(super) struct KlicOpdracht {
    levering: Levering,
    keuzes: Keuzes,
}

impl KlicOpdracht {
    pub(super) fn meldnummer(&self) -> &str {
        &self.levering.meldnummer
    }
}

struct KlicDialoog {
    keuzes: Keuzes,
    klaar: Option<KlicOpdracht>,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl KlicDialoog {
    fn lees(&mut self, velden: &HashMap<String, DialogValue>) -> Result<(), String> {
        let aan = |id: &str, anders| match velden.get(id) {
            Some(DialogValue::Bool(aan)) => *aan,
            _ => anders,
        };
        self.keuzes = Keuzes {
            beheerder: aan(BEHEERDER, self.keuzes.beheerder),
            klic_kleuren: match velden.get(KLEUREN) {
                Some(DialogValue::Choice { index, .. }) => *index == 1,
                _ => self.keuzes.klic_kleuren,
            },
            teksten: aan(TEKSTEN, self.keuzes.teksten),
        };
        let pad = match velden.get(BESTAND) {
            Some(DialogValue::FilePath(pad) | DialogValue::Text(pad)) => pad.trim(),
            _ => "",
        };
        if pad.is_empty() {
            return Err("kies eerst een bestand.".to_string());
        }
        let levering = kern::lees(&lees_xml(Path::new(pad))?)?;
        self.keuzes.onthoud();
        self.klaar = Some(KlicOpdracht {
            levering,
            keuzes: self.keuzes,
        });
        Ok(())
    }
}

impl InteractiveCommand for KlicDialoog {
    fn prompt(&self) -> String {
        "NLCS KLIC: kies de melding".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        Some(
            DialogDef::new("KLIC importeren")
                .submit_label("Importeren")
                .cancel_label("Annuleren")
                .width(620.0)
                .with_control(DialogControl::FilePicker {
                    id: BESTAND.to_string(),
                    label: "KLIC-melding".to_string(),
                    default_path: String::new(),
                    filter_name: "KLIC-melding (zip of xml)".to_string(),
                    extensions: vec!["zip".to_string(), "xml".to_string()],
                    save: false,
                })
                .with_control(DialogControl::Label {
                    id: MELDING.to_string(),
                    text: UITLEG.to_string(),
                    align_h: None,
                })
                .with_control(DialogControl::Checkbox {
                    id: BEHEERDER.to_string(),
                    label: "Naam van de netbeheerder in de laagnaam".to_string(),
                    default: self.keuzes.beheerder,
                })
                .with_control(DialogControl::Checkbox {
                    id: TEKSTEN.to_string(),
                    label: "Maatvoering en teksten, elk op een eigen laag".to_string(),
                    default: self.keuzes.teksten,
                })
                .with_control(DialogControl::RadioGroup {
                    id: KLEUREN.to_string(),
                    label: "Kleuren".to_string(),
                    options: vec![
                        "Volgens de NLCS".to_string(),
                        "Zoals op de KLIC-kaart (RGB)".to_string(),
                    ],
                    default_index: usize::from(self.keuzes.klic_kleuren),
                    horizontal: false,
                }),
        )
    }

    fn on_dialog_action(&mut self, event: DialogEvent) -> DialogActionResponse {
        if (event.control_id.as_str(), event.action.as_str()) != ("accept", "submit") {
            return DialogActionResponse::None;
        }
        match self.lees(&event.current_values) {
            Ok(()) => DialogActionResponse::Submit,
            Err(reden) => DialogActionResponse::UpdateValues(HashMap::from([(
                MELDING.to_string(),
                DialogValue::Text(format!("Dit lukt niet: {reden}")),
            )])),
        }
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(velden) = antwoord else {
            return CommandStep::Cancel;
        };
        if self.klaar.is_none() {
            if let Err(reden) = self.lees(&velden) {
                *self.keuze.lock().unwrap() = Some(Aangewezen::KlicMislukt(reden));
                return CommandStep::Done;
            }
        }
        let opdracht = self.klaar.take().map(Box::new);
        *self.keuze.lock().unwrap() = opdracht.map(Aangewezen::Klic);
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// Hoe Open CAD Studio de gegevens laat zien, voor `declarations`.
pub(super) fn eigenschappen() -> serde_json::Value {
    let rijen: Vec<_> = kern::GEGEVENS
        .iter()
        .map(|(sleutel, naam)| serde_json::json!({ "key": sleutel, "label": naam }))
        .collect();
    serde_json::json!({ "app": XDATA_KLIC, "title": "KLIC", "rows": rijen })
}

/// De gegevens van een onderdeel als `sleutel=waarde`.
fn objectdata(levering: &Levering, onderdeel: &Onderdeel) -> ExtendedDataRecord {
    let mut rijen = Vec::new();
    let mut erbij = |sleutel: &str, waarde: &str| {
        // Een tekst in objectdata mag 255 bytes zijn.
        let waarde: String = waarde.chars().take(120).collect();
        rijen.push(XDataValue::String(format!("{sleutel}={waarde}")));
    };
    if let Some(i) = onderdeel.beheerder {
        erbij("beheerder", &levering.beheerders[i].naam);
        erbij("net", onderdeel.thema.naam());
    }
    for (sleutel, waarde) in &onderdeel.gegevens {
        erbij(sleutel, waarde);
    }
    let melding = format!("{} van {}", levering.meldnummer, levering.datum);
    erbij("melding", &melding);
    ExtendedDataRecord {
        application_name: XDATA_KLIC.to_string(),
        values: rijen,
    }
}

/// De netbeheerder van een object uit een KLIC-melding, voluit.
pub(super) fn beheerder_van(gemeen: &EntityCommon) -> Option<&str> {
    let record = gemeen.extended_data.get_record(XDATA_KLIC)?;
    record.values.iter().find_map(|waarde| match waarde {
        XDataValue::String(tekst) => tekst.strip_prefix("beheerder="),
        _ => None,
    })
}

fn element_van(onderdeel: &Onderdeel) -> &'static str {
    match (onderdeel.rol, &onderdeel.vorm) {
        (Rol::Maatvoering, _) => "M",
        (Rol::Tekst, _) => "T18",
        (Rol::Voorzorg, _) => "V",
        (
            Rol::Net,
            Vorm::Punt {
                symbool: Some(_), ..
            },
        ) => "S",
        (Rol::Net, _) => "G",
    }
}

/// De lagen van één import: elke laag wordt één keer gemaakt.
struct Lagen<'a> {
    levering: &'a Levering,
    keuzes: Keuzes,
    gemaakt: HashMap<(Option<usize>, Plek, &'static str), Option<String>>,
    /// Lagen die er al waren en dus hun eigen kleur houden.
    al_aanwezig: usize,
    /// Objecten die de NLCS niet kent.
    eigen: std::collections::BTreeSet<String>,
}

impl Lagen<'_> {
    fn laag(
        &mut self,
        state: &mut PluginState,
        host: &mut dyn HostApi,
        onderdeel: &Onderdeel,
        element: &'static str,
    ) -> Option<String> {
        let beheerder = onderdeel.beheerder.filter(|_| self.keuzes.beheerder);
        let sleutel = (beheerder, onderdeel.plek.clone(), element);
        if let Some(laag) = self.gemaakt.get(&sleutel) {
            return laag.clone();
        }
        let plek = &onderdeel.plek;
        let laagnaam = |object: &str| {
            LayerName::build(
                "B",
                None,
                DISCIPLINE,
                plek.hoofdgroep,
                object,
                Some(element),
                None,
            )
        };
        let nlcs = versie::objectnaam(
            plek.hoofdgroep,
            plek.ouder.as_ref().unwrap_or(&plek.object),
        );
        let mut object = plek.ouder.as_ref().map_or(&nlcs, |_| &plek.object).clone();
        if plek.ouder.is_some() {
            self.eigen.insert(object.clone());
        }
        let deel = beheerder.map(|i| self.levering.beheerders[i].laagdeel());
        if let Some(deel) = deel.filter(|deel| !deel.is_empty()) {
            object = format!("{object}_{deel}");
        }
        let naam = laagnaam(&object).to_layer_string();
        let bekend = laagnaam(&nlcs);
        let bestond = host.document().layers.contains(&naam);
        let gelukt = status::spec_voor(&bekend, "B").is_some_and(|spec| {
            let spec = LayerSpec {
                layer_name: naam.clone(),
                ..spec
            };
            NlcsOpentoolPlugin::maak_laag_van(state, host, spec, None, false)
        });
        if bestond {
            self.al_aanwezig += 1;
        } else if gelukt && self.keuzes.klic_kleuren {
            let [r, g, b] = onderdeel.thema.rgb();
            let _ = host.table_operation(TableOperation::LayerModify {
                config: LayerConfig {
                    name: naam.clone(),
                    color: Some(Color::from_rgb(r, g, b)),
                    ..Default::default()
                },
            });
        }
        let laag = gelukt.then_some(naam);
        self.gemaakt.insert(sleutel, laag.clone());
        laag
    }
}

type Blok = Option<(String, f64)>;

/// Maakt van een onderdeel een object in de tekening.
struct Tekenaar {
    per_meter: f64,
    /// Tekeneenheden per millimeter op papier.
    papier: f64,
    stijl: Option<TekstStijl>,
    units: i16,
    schaal_index: usize,
    symbolen: Vec<SymbolEntry>,
    blokken: HashMap<&'static str, Blok>,
}

impl Tekenaar {
    fn punt(&self, [x, y]: Punt) -> Vector2 {
        Vector2::new(x * self.per_meter, y * self.per_meter)
    }

    fn plek(&self, [x, y]: Punt) -> Vector3 {
        Vector3::new(x * self.per_meter, y * self.per_meter, 0.0)
    }

    fn ring(&self, ring: &[Punt]) -> Vec<(f64, f64)> {
        let mut punten: Vec<_> = ring
            .iter()
            .map(|p| (p[0] * self.per_meter, p[1] * self.per_meter))
            .collect();
        if punten.len() > 1 && punten.first() == punten.last() {
            punten.pop();
        }
        punten
    }

    fn omtrek(&self, ring: &[Punt]) -> EntityType {
        let punten = self.ring(ring);
        let mut lijn =
            LwPolyline::from_points(punten.iter().map(|p| Vector2::new(p.0, p.1)).collect());
        lijn.is_closed = true;
        EntityType::LwPolyline(lijn)
    }

    fn tekst(&self, tekst: &str, punt: Punt, hoek: f64, [h, v]: [f64; 2]) -> EntityType {
        let plek = self.plek(punt);
        let (stijl, hoogte) = self
            .stijl
            .as_ref()
            .map_or((String::new(), 1.8 * self.papier), |stijl| {
                (stijl.name.clone(), stijl.height_units())
            });
        let deel = |waarde: f64| usize::from(waarde > 0.25) + usize::from(waarde > 0.75);
        let regels: Vec<&str> = tekst.trim().lines().map(str::trim).collect();
        if regels.len() > 1 {
            use AttachmentPoint::*;
            let anker = [
                [BottomLeft, BottomCenter, BottomRight],
                [MiddleLeft, MiddleCenter, MiddleRight],
                [TopLeft, TopCenter, TopRight],
            ][deel(v)][deel(h)];
            let schoon = |regel: &&str| regel.replace(['\\', '{', '}'], "/");
            return EntityType::MText(Box::new(MText {
                value: regels.iter().map(schoon).collect::<Vec<_>>().join("\\P"),
                insertion_point: plek,
                height: hoogte,
                rotation: hoek,
                style: stijl,
                attachment_point: anker,
                ..MText::default()
            }));
        }
        let mut regel = ondergrond::tekst(regels.first().unwrap_or(&""), plek, hoek, "");
        regel.height = hoogte;
        if !stijl.is_empty() {
            regel.style = stijl;
        }
        regel.horizontal_alignment = [
            TextHorizontalAlignment::Left,
            TextHorizontalAlignment::Center,
            TextHorizontalAlignment::Right,
        ][deel(h)];
        regel.vertical_alignment = [
            TextVerticalAlignment::Bottom,
            TextVerticalAlignment::Middle,
            TextVerticalAlignment::Top,
        ][deel(v)];
        EntityType::Text(regel)
    }

    fn maak(&mut self, host: &mut dyn HostApi, vorm: &Vorm) -> Vec<EntityType> {
        match vorm {
            Vorm::Lijn(punten) => {
                let punten = punten.iter().map(|p| self.punt(*p)).collect();
                vec![EntityType::LwPolyline(LwPolyline::from_points(punten))]
            }
            Vorm::Vlak(ringen) => ringen.iter().map(|ring| self.omtrek(ring)).collect(),
            Vorm::Voorzorg(ringen) => {
                let mut hatch = Hatch::solid();
                for (i, ring) in ringen.iter().enumerate() {
                    hatch.add_path(tekening::randpad(&self.ring(ring), i == 0));
                }
                hatch.common.transparency = Transparency::from_percent_points(DOORZICHTIG);
                let mut uit = vec![EntityType::Hatch(Box::new(hatch))];
                uit.extend(ringen.iter().map(|ring| self.omtrek(ring)));
                uit
            }
            Vorm::Punt {
                symbool,
                punt,
                hoek,
            } => {
                let blok = symbool.and_then(|naam| {
                    self.blokken
                        .entry(naam)
                        .or_insert_with(|| {
                            NlcsOpentoolPlugin::ondergrondblok(
                                host,
                                naam,
                                &self.symbolen,
                                self.units,
                                self.schaal_index,
                            )
                            .map(|(blok, factor, _)| (blok, factor))
                        })
                        .clone()
                });
                let plek = self.plek(*punt);
                vec![match blok {
                    Some((blok, factor)) => {
                        let mut insert = Insert::new(blok, plek).with_uniform_scale(factor);
                        insert.rotation = *hoek;
                        EntityType::Insert(insert)
                    }
                    None => {
                        EntityType::Circle(Circle::from_center_radius(plek, ROND * self.papier))
                    }
                }]
            }
            Vorm::Tekst {
                tekst,
                punt,
                hoek,
                anker,
            } => vec![self.tekst(tekst, *punt, *hoek, *anker)],
            Vorm::Pijl { punt, hoek, ruimte } => {
                let lang = (PIJL * self.papier).min(*ruimte);
                let top = self.punt(*punt);
                let mut staart = LwVertex::new(Vector2::new(
                    top.x - lang * hoek.cos(),
                    top.y - lang * hoek.sin(),
                ));
                staart.start_width = lang / 3.0;
                let mut lijn = LwPolyline::from_points(Vec::new());
                lijn.vertices = vec![staart, LwVertex::new(top)];
                vec![EntityType::LwPolyline(lijn)]
            }
        }
    }
}

/// Wat er getekend is en waar de gebruiker op moet letten.
fn verslag(levering: &Levering, eigen: &[String], teksten: bool) -> String {
    let mut regels = vec![format!(
        "Melding {} van {}.",
        levering.meldnummer, levering.datum
    )];
    if !levering.compleet {
        regels.push("LET OP: volgens het Kadaster is deze levering nog niet compleet.".to_string());
    }
    let met_eis: Vec<_> = levering
        .beheerders
        .iter()
        .filter(|b| !b.voorzorg.is_empty() || !b.bestanden.is_empty())
        .collect();
    if !met_eis.is_empty() {
        regels.push("\nEIS VOORZORGSMAATREGEL, neem contact op met:".to_string());
        for beheerder in met_eis {
            let themas: Vec<_> = beheerder.voorzorg.iter().map(|t| t.naam()).collect();
            let themas = match themas.is_empty() {
                true => String::new(),
                false => format!(": {}", themas.join(", ")),
            };
            regels.push(format!("- {}{themas}", beheerder.naam));
            regels.extend(beheerder.bestanden.iter().map(|b| format!("    {b}")));
        }
    }
    regels.push("\nKabels en leidingen per netbeheerder:".to_string());
    for beheerder in &levering.beheerders {
        let mut regel = match beheerder.leidingen {
            0 => format!("- {}: geen", beheerder.naam),
            n => format!("- {}: {n}", beheerder.naam),
        };
        if beheerder.buiten_gebruik > 0 {
            regel += &format!(", waarvan {} buiten gebruik", beheerder.buiten_gebruik);
        }
        if beheerder.wees > 0 {
            regel += &format!(", waarvan {} weesleiding", beheerder.wees);
        }
        regels.push(regel);
    }
    let zonder_type: Vec<_> = levering
        .beheerders
        .iter()
        .filter(|b| b.onbekend + b.afgeleide_putten > 0)
        .collect();
    if !zonder_type.is_empty() {
        regels.push("\nPunten waarvan de netbeheerder het type niet geeft:".to_string());
        for beheerder in zonder_type {
            let mut delen = Vec::new();
            if beheerder.onbekend > 0 {
                delen.push(format!("{} op een laag met ONBEKEND", beheerder.onbekend));
            }
            if beheerder.afgeleide_putten > 0 {
                delen.push(format!(
                    "{} als put getekend, omdat er meer rioolleidingen samenkomen",
                    beheerder.afgeleide_putten
                ));
            }
            regels.push(format!("- {}: {}", beheerder.naam, delen.join("; ")));
        }
    }
    let mut niet = Vec::new();
    if levering.zonder_ligging > 0 {
        niet.push(format!(
            "- {} kabels of leidingen: de levering geeft geen ligging",
            levering.zonder_ligging
        ));
    }
    if levering.eigen_topografie > 0 {
        niet.push(format!(
            "- {} stukken topografie van een netbeheerder",
            levering.eigen_topografie
        ));
    }
    if levering.detailbestanden > 0 {
        niet.push(format!(
            "- {} plekken met een profielschets of andere pdf; die staan in de map bronnen",
            levering.detailbestanden
        ));
    }
    if !teksten {
        niet.push("- maatvoering en teksten: die staan uit".to_string());
    }
    if !niet.is_empty() {
        regels.push("\nNiet getekend:".to_string());
        regels.extend(niet);
    }
    if !eigen.is_empty() {
        regels.push(
            "\nDeze objecten staan niet in de NLCS en zijn een eigen aanvulling:".to_string(),
        );
        regels.extend(eigen.iter().map(|object| format!("- {object}")));
    }
    regels.push(
        "\nVan wie is een kabel of leiding? Selecteer hem: bij Eigenschappen staan onder KLIC de \
         netbeheerder en, als de melding die geeft, materiaal, diameter, druk en spanning."
            .to_string(),
    );
    regels.push(
        "\nDe ligging is niet exact. Een tekening vervangt de KLIC-melding en proefsleuven niet."
            .to_string(),
    );
    regels.join("\n")
}

impl NlcsOpentoolPlugin {
    pub(super) fn start_klic(state: &PluginState, host: &mut dyn HostApi) {
        *state.wizard.aangewezen.lock().unwrap() = None;
        host.start_interactive(Box::new(KlicDialoog {
            keuzes: Keuzes::bewaard(),
            klaar: None,
            keuze: Arc::clone(&state.wizard.aangewezen),
        }));
    }

    pub(super) fn teken_klic(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opdracht: KlicOpdracht,
    ) {
        let KlicOpdracht {
            mut levering,
            keuzes,
        } = opdracht;
        let mut onderdelen = std::mem::take(&mut levering.onderdelen);
        if !keuzes.teksten {
            onderdelen.retain(|o| matches!(o.rol, Rol::Net | Rol::Voorzorg));
        }
        // Wat eerst komt, ligt onder.
        onderdelen.sort_by_key(|o| match (o.rol, &o.vorm) {
            (Rol::Voorzorg, _) => 0,
            (Rol::Net, Vorm::Punt { .. }) => 2,
            (Rol::Net, _) => 1,
            _ => 3,
        });

        host.begin_undo_group("NLCS KLIC importeren");
        let units = Self::insert_units(state, host);
        let schaal_index = Self::ondergrond_schaal(state);
        let per_meter = if units == 4 { 1000.0 } else { 1.0 };
        let hoogte = TEKST_HOOGTE_OPTIES.iter().position(|o| o.code == "T18");
        let stijl = hoogte
            .and_then(|hoogte| tekst_stijl_voor(units, schaal_index, hoogte, false))
            .filter(|stijl| Self::tekststijl_erbij(host, stijl).is_ok());
        let papier = stijl
            .as_ref()
            .map_or(0.5 * per_meter / 1.8, |s| s.height_units() / 1.8);
        let mut tekenaar = Tekenaar {
            per_meter,
            papier,
            stijl,
            units,
            schaal_index,
            symbolen: alle_symbolen(),
            blokken: HashMap::new(),
        };
        let mut lagen = Lagen {
            levering: &levering,
            keuzes,
            gemaakt: HashMap::new(),
            al_aanwezig: 0,
            eigen: Default::default(),
        };
        let mut entiteiten = Vec::with_capacity(onderdelen.len());
        let mut grens: Option<[f64; 4]> = None;
        let mut mislukt = 0;
        for onderdeel in &onderdelen {
            let element = element_van(onderdeel);
            let Some(laag) = lagen.laag(state, host, onderdeel, element) else {
                mislukt += 1;
                continue;
            };
            if let (None, Vorm::Vlak(ringen)) = (onderdeel.beheerder, &onderdeel.vorm) {
                for [x, y] in ringen.iter().flatten().map(|p| p.map(|w| w * per_meter)) {
                    let [x0, y0, x1, y1] = grens.unwrap_or([x, y, x, y]);
                    grens = Some([x0.min(x), y0.min(y), x1.max(x), y1.max(y)]);
                }
            }
            // Het vlak van een voorzorgsmaatregel op V, de rand op G.
            let randlaag = match onderdeel.rol {
                Rol::Voorzorg => lagen.laag(state, host, onderdeel, "G"),
                _ => None,
            };
            let objectdata = objectdata(&levering, onderdeel);
            for mut entiteit in tekenaar.maak(host, &onderdeel.vorm) {
                let laag = match &entiteit {
                    EntityType::LwPolyline(_) => randlaag.as_ref().unwrap_or(&laag),
                    _ => &laag,
                };
                let gemeen = entiteit.common_mut();
                gemeen.layer.clone_from(laag);
                gemeen.extended_data.add_record(objectdata.clone());
                entiteiten.push(entiteit);
            }
        }
        let eigen: Vec<String> = lagen.eigen.into_iter().collect();
        let al_aanwezig = lagen.al_aanwezig;
        let aantal = entiteiten.len();
        dubbel::leg_plek_vast(&mut entiteiten, per_meter);
        let mut gelukt = 0;
        // In porties: alles in één bericht is voor een grote melding te veel.
        while !entiteiten.is_empty() {
            let rest = entiteiten.split_off(entiteiten.len().min(4000));
            let handles = host.add_entities(std::mem::replace(&mut entiteiten, rest));
            gelukt += handles.iter().filter(|handle| !handle.is_null()).count();
        }
        let volledig = mislukt == 0 && gelukt == aantal;
        let Some(vervangen) = Self::sluit_import(state, host, volledig) else {
            return;
        };
        if let Some(grens) = grens {
            host.execute_command(&super::zoomvenster(grens));
        }
        let mut tekst = verslag(&levering, &eigen, keuzes.teksten);
        if keuzes.klic_kleuren && al_aanwezig > 0 {
            tekst += &format!("\n\n{al_aanwezig} lagen bestonden al en hielden hun kleur.");
        }
        if !vervangen.is_empty() {
            tekst = format!("{vervangen}\n\n{tekst}");
        }
        let mislukt = mislukt + aantal - gelukt;
        if mislukt > 0 {
            let fout = format!("{mislukt} onderdelen konden niet worden getekend.");
            tekst = format!("LET OP: {fout}\n\n{tekst}");
            Self::error(state, host, &format!("NLCS KLIC: {fout}"));
        }
        Self::info(
            state,
            host,
            &format!(
                "NLCS KLIC: melding {}, {gelukt} onderdelen in de tekening gezet.",
                levering.meldnummer
            ),
        );
        host.start_interactive(Box::new(bron::Melding {
            titel: "KLIC geïmporteerd".to_string(),
            tekst,
            kopieerbaar: true,
        }));
    }

    pub(super) fn klic_mislukt(state: &mut PluginState, host: &mut dyn HostApi, reden: &str) {
        Self::error(state, host, &format!("NLCS KLIC: {reden}"));
    }
}

/// Een waterleiding met een tekst erbij.
#[cfg(test)]
pub(super) fn proefmelding(nummer: &str, datum: &str) -> KlicOpdracht {
    let onderdeel = |rol, vorm| Onderdeel {
        beheerder: Some(0),
        thema: kern::Thema::Water,
        plek: Plek {
            hoofdgroep: "KL",
            object: "WATER".to_string(),
            ouder: None,
        },
        rol,
        vorm,
        gegevens: Vec::new(),
    };
    let [x, y] = [121_000.0, 487_000.0];
    KlicOpdracht {
        levering: Levering {
            meldnummer: nummer.to_string(),
            datum: datum.to_string(),
            compleet: true,
            beheerders: vec![kern::Beheerder {
                naam: "Waterbedrijf".to_string(),
                ..Default::default()
            }],
            onderdelen: vec![
                onderdeel(Rol::Net, Vorm::Lijn(vec![[x, y], [x + 9.0, y + 4.0]])),
                onderdeel(Rol::Net, Vorm::Lijn(vec![[x, y + 7.0], [x + 9.0, y + 7.0]])),
            ],
            ..Default::default()
        },
        keuzes: Keuzes::lees(""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const XML: &str = "<a><GebiedsinformatieLevering id='a'/></a>";

    fn proefmap(naam: &str) -> PathBuf {
        let map = std::env::temp_dir().join(format!("nlcs-klic-{naam}-{}", std::process::id()));
        std::fs::create_dir_all(map.join("1_1")).unwrap();
        map
    }

    #[test]
    fn leest_een_zip_en_een_uitgepakte_map() {
        let map = proefmap("zip");
        let pad = map.join("Levering_1_1.zip");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&pad).unwrap());
        let opties = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        zip.start_file("1_1/LI_1.pdf", opties).unwrap();
        zip.start_file("1_1/GI_gebiedsinformatielevering_1.xml", opties)
            .unwrap();
        zip.write_all(XML.as_bytes()).unwrap();
        zip.finish().unwrap();
        assert_eq!(lees_xml(&pad).unwrap(), XML);
        assert_eq!(lees_xml(&map).unwrap(), XML);

        // Is de zip ook uitgepakt, dan gaat het uitgepakte bestand voor.
        let uitgepakt = map.join("1_1").join("GI_gebiedsinformatielevering_1.xml");
        std::fs::write(&uitgepakt, "<uitgepakt/>").unwrap();
        assert_eq!(lees_xml(&map).unwrap(), "<uitgepakt/>");
        std::fs::remove_dir_all(&map).unwrap();
        assert!(lees_xml(&map).is_err());
    }

    #[test]
    fn keuzes_blijven_bewaard() {
        let standaard = Keuzes::lees("");
        assert!(!standaard.beheerder && !standaard.klic_kleuren && standaard.teksten);
        let ander = Keuzes::lees("1 1 0");
        assert!(ander.beheerder && ander.klic_kleuren && !ander.teksten);
    }

    /// Alles waar `nlcs_core::klic` naar verwijst, moet in de tabellen staan.
    #[test]
    fn objecten_en_grenzen_staan_in_de_nlcs() {
        for (hoofdgroep, object) in [
            ("KL", "GRENS_WERK"),
            ("KL", "GRENS_ONDERZOEK"),
            ("KL", "TRACE"),
            ("KL", "WATER"),
            ("KL", "GAS_HD"),
            ("KL", "GAS_LD"),
            ("KL", "WARMTENET"),
            ("KL", "WEESLEIDING"),
            ("KL", "DATA_LOZE LEIDING"),
            ("KL", "ET_LOZE LEIDING"),
            ("KL", "DATA_KABELBUNDEL"),
            ("KL", "DATA_KABELKOKER"),
            ("RI", "HWA_KOLK"),
            ("RI", "OVERIG"),
            ("RI", "OVERIG_RIOOLPUT"),
            ("RI", "PERSLEIDING_RIOOLPUT"),
            ("RI", "DWA_RIOOLPUT"),
            ("RI", "GWA_RIOOLPUT_OVERSTORTPUT"),
            ("RI", "HWA_HULPSTUK_ONTSTOPPINGSSTUK"),
            ("RI", "OVERIG_UITLAATCONSTRUCTIE"),
            ("RI", "PERSLEIDING_UITLAATCONSTRUCTIE"),
            ("RI", "PERSLEIDING_GEMAAL"),
            ("RI", "PERSLEIDING"),
            ("RI", "DWA_RIOOLLEIDING"),
        ] {
            for versie in 0..versie::VERSIES.len() {
                versie::met_versie(versie, || {
                    let naam = versie::objectnaam(hoofdgroep, object);
                    let laag =
                        LayerName::build("B", None, DISCIPLINE, hoofdgroep, &naam, Some("G"), None);
                    let bekend = status::spec_voor(&laag, "B").is_some();
                    assert!(bekend, "{hoofdgroep} {object} in versie {versie}");
                });
            }
        }
    }

    #[test]
    fn beheerder_in_de_objectdata() {
        let levering = Levering {
            meldnummer: "26G1".to_string(),
            datum: "2026-01-02".to_string(),
            beheerders: vec![kern::Beheerder {
                naam: "Net & Zoon".to_string(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let onderdeel = Onderdeel {
            beheerder: Some(0),
            thema: kern::Thema::Water,
            plek: Plek {
                hoofdgroep: "KL",
                object: "WATER".to_string(),
                ouder: None,
            },
            rol: Rol::Net,
            vorm: Vorm::Lijn(Vec::new()),
            gegevens: vec![("materiaal", "é".repeat(300))],
        };
        let record = objectdata(&levering, &onderdeel);
        let rijen: Vec<_> = record
            .values
            .iter()
            .map(|waarde| match waarde {
                XDataValue::String(tekst) => tekst.as_str(),
                _ => panic!(),
            })
            .collect();
        assert_eq!(rijen[..2], ["beheerder=Net & Zoon", "net=water"]);
        assert_eq!(rijen[3], "melding=26G1 van 2026-01-02");
        assert!(rijen.iter().all(|rij| rij.len() <= 255));
        assert!(MANIFEST.xdata_apps.contains(&XDATA_KLIC));
    }

    #[test]
    fn tekst_op_schaal() {
        let tekenaar = Tekenaar {
            per_meter: 1000.0,
            papier: 200.0,
            stijl: None,
            units: 4,
            schaal_index: 0,
            symbolen: Vec::new(),
            blokken: HashMap::new(),
        };
        let EntityType::Text(tekst) = tekenaar.tekst("1.5", [2.0, 3.0], 0.0, [0.5, 1.0]) else {
            panic!()
        };
        assert_eq!(tekst.horizontal_alignment, TextHorizontalAlignment::Center);
        assert_eq!(tekst.vertical_alignment, TextVerticalAlignment::Top);
        assert_eq!((tekst.insertion_point.x, tekst.height), (2000.0, 360.0));
        let EntityType::MText(regels) = tekenaar.tekst("a\nb", [0.0, 0.0], 0.0, [0.0, 0.0]) else {
            panic!()
        };
        assert_eq!(regels.value, "a\\Pb");
    }
}
