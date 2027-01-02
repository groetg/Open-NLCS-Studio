//! Strengen die meegaan als een put verschuift.
//!
//! Bij het tekenen bewaart elk putsymbool en elke rioollijn zijn gegevens als
//! XDATA, met de handles van wat erbij hoort. De host meldt elke wijziging
//! (`DocumentChangedDelta`); staat een put dan ergens anders dan bij zijn
//! gegevens, dan gaan de aangesloten strengen mee. Omdat alleen dat verschil telt,
//! doen onze eigen wijzigingen vanzelf niets.

use super::*;
use acadrust::entities::{Mesh, MultiLeader};
use acadrust::types::Vector2;
use bgt::Lagen;
use bron::{lengte_van, Bezet, Deel, Leiding, Put, Tekenaar, Wat};
use nlcs_core::riool::{Maat, Stelsel};
use ocs_plugin_api::drawing::OP_DRAWING_EDITS;
use ocs_plugin_api::host::{ExtendedDataRecord, XDataValue};
use ocs_plugin_api::ops::{OpApply, OpItem, OpItemOutcome, OpRequest};
use ondergrond::EERSTE_SCHAAL;
use std::collections::{BTreeMap, HashSet};
use talud::XDATA_APP;

const SOORT_PUT: &str = "RIOOLPUT";
const SOORT_STRENG: &str = "RIOOLSTRENG";
/// Het 3D-lichaam van een put; daar pakt men in 3D het eerst op.
const SOORT_LICHAAM: &str = "RIOOLPUT_3D";

/// Meters. Bij PDOK eindigt een leiding op de centimeter in de put.
const AANGESLOTEN: f64 = 0.02;
const VERSCHOVEN: f64 = 0.0005;

type Punt = [f64; 2];

/// Hoe de strengen getekend zijn; nodig om ze net zo opnieuw te tekenen.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Net {
    teksten: bool,
    drie_d: bool,
    /// Letterhoogte in meters.
    letter: f64,
    /// De noemer; een index kan per versie anders zijn.
    schaal: String,
}

impl Net {
    pub(super) fn nieuw(teksten: bool, drie_d: bool, letter: f64, schaal_index: usize) -> Self {
        let schaal = SCHAAL_UI.get(schaal_index).and_then(|(_, noemer)| *noemer);
        Self {
            teksten,
            drie_d,
            letter,
            schaal: schaal.unwrap_or_default().to_string(),
        }
    }

    fn schaal_index(&self) -> usize {
        SCHAAL_UI
            .iter()
            .position(|(_, noemer)| *noemer == Some(self.schaal.as_str()))
            .unwrap_or(EERSTE_SCHAAL)
    }

    /// Zet alles in de tekening en legt daarna de verbanden vast: de handles zijn
    /// pas dan bekend. Geeft het aantal geplaatste onderdelen.
    pub(super) fn teken(&self, host: &mut dyn HostApi, getekend: Vec<Getekend>) -> usize {
        let mut entiteiten = Vec::with_capacity(getekend.len());
        let mut rest = Vec::with_capacity(getekend.len());
        for g in getekend {
            let soort = match &g.entiteit {
                EntityType::Mesh(_) => Onderdeel::Lichaam,
                EntityType::MultiLeader(_) => Onderdeel::Leader,
                _ => Onderdeel::Anders,
            };
            entiteiten.push(g.entiteit);
            rest.push((soort, g.groep, g.gegevens));
        }
        let handles = host.add_entities(entiteiten);
        let gelukt = handles.iter().filter(|h| !h.is_null()).count();
        // Per groep het hoofdonderdeel en de rest.
        let mut hoofden: HashMap<String, (Handle, Gegevens)> = HashMap::new();
        let mut delen: HashMap<String, Vec<(Onderdeel, Handle)>> = HashMap::new();
        for (handle, (soort, groep, gegevens)) in handles.into_iter().zip(rest) {
            let (Some(groep), false) = (groep, handle.is_null()) else {
                continue;
            };
            match gegevens {
                Some(gegevens) => {
                    hoofden.insert(groep, (handle, gegevens));
                }
                None => delen.entry(groep).or_default().push((soort, handle)),
            }
        }
        let mut records = Vec::new();
        for (groep, (zelf, gegevens)) in &hoofden {
            let delen = delen.remove(groep).unwrap_or_default();
            let eerste = |soort| {
                let deel = delen.iter().find(|(s, _)| *s == soort);
                deel.map_or(Handle::NULL, |(_, handle)| *handle)
            };
            match gegevens {
                Gegevens::Put(put) => {
                    let put = PutRecord {
                        zelf: *zelf,
                        lichaam: eerste(Onderdeel::Lichaam),
                        leader: eerste(Onderdeel::Leader),
                        put: put.clone(),
                    };
                    if !put.lichaam.is_null() {
                        records.push((put.lichaam, lichaam_record(put.lichaam, *zelf)));
                    }
                    records.push((*zelf, put.record()));
                }
                Gegevens::Streng(streng) => {
                    let putten = streng.putten.clone().map(|put| {
                        let put = put.and_then(|put| hoofden.get(&put));
                        put.map_or(Handle::NULL, |(handle, _)| *handle)
                    });
                    let streng = StrengRecord {
                        zelf: *zelf,
                        putten,
                        delen: delen.iter().map(|(_, handle)| *handle).collect(),
                        streng: streng.clone(),
                        net: self.clone(),
                    };
                    records.push((*zelf, streng.record()));
                }
            }
        }
        records.sort_by_key(|(handle, _)| handle.value());
        leg_vast(host, records);
        gelukt
    }
}

/// Schrijft veel records in één keer. Alleen voor net geplaatste objecten: na het
/// openen van een bestand wint anders bij opslaan de oude waarde.
fn leg_vast(host: &mut dyn HostApi, records: Vec<(Handle, ExtendedDataRecord)>) {
    let Some((eerste, record)) = records.first() else {
        return;
    };
    // Dit meldt de toepassing aan in de tekening.
    host.write_record(*eerste, record.clone());
    let handles: Vec<Handle> = records.iter().map(|(handle, _)| *handle).collect();
    let mut wijzigingen = Vec::with_capacity(records.len());
    for (entiteit, (_, record)) in lees(host, &handles).into_iter().zip(records) {
        if let Some(mut entiteit) = entiteit {
            entiteit.common_mut().extended_data.upsert_record(record);
            wijzigingen.push(entiteit);
        }
    }
    host.update_entities(wijzigingen);
}

fn lees(host: &dyn HostApi, handles: &[Handle]) -> Vec<Option<EntityType>> {
    let mut uit = Vec::with_capacity(handles.len());
    for stuk in handles.chunks(1000) {
        match host.entities_batch(stuk) {
            Ok(entiteiten) => uit.extend(entiteiten),
            Err(_) => uit.extend(stuk.iter().map(|_| None)),
        }
    }
    uit
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Onderdeel {
    Lichaam,
    Leader,
    Anders,
}

/// Een object dat klaar is om geplaatst te worden.
pub(super) struct Getekend {
    pub entiteit: EntityType,
    pub groep: Option<String>,
    pub gegevens: Option<Gegevens>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Gegevens {
    Put(PutGegevens),
    Streng(StrengGegevens),
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct PutGegevens {
    /// De plek waar de strengen op aansluiten, in meters.
    punt: Punt,
    soort: String,
    stelsel: Stelsel,
    naam: String,
    maaiveld: Option<f64>,
    onder: Option<f64>,
    maat: [f64; 2],
    vorm: String,
}

impl PutGegevens {
    pub(super) fn van(put: &Put, onder: Option<f64>) -> Self {
        Self {
            punt: put.punt,
            soort: put.soort.clone(),
            stelsel: put.stelsel,
            naam: put.naam.clone(),
            maaiveld: put.maaiveld,
            onder,
            maat: put.maat,
            vorm: put.vorm.clone(),
        }
    }

    fn als_put(&self) -> Put {
        Put {
            nummer: String::new(),
            soort: self.soort.clone(),
            stelsel: self.stelsel,
            naam: self.naam.clone(),
            punt: self.punt,
            maaiveld: self.maaiveld,
            maat: self.maat,
            vorm: self.vorm.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct StrengGegevens {
    /// De groepen van de putten aan begin en eind; alleen bekend bij het tekenen.
    putten: [Option<String>; 2],
    einden: [Punt; 2],
    lengte: f64,
    soort: String,
    stelsel: Stelsel,
    materiaal: String,
    maat: Maat,
    bob: [Option<f64>; 2],
}

fn lengte(lijn: &[Punt]) -> f64 {
    lijn.windows(2).map(|z| lengte_van(z[0], z[1])).sum()
}

impl StrengGegevens {
    pub(super) fn van(leiding: &Leiding, lijn: &[Punt], putten: [Option<String>; 2]) -> Self {
        Self {
            putten,
            einden: [lijn[0], lijn[lijn.len() - 1]],
            lengte: lengte(lijn),
            soort: leiding.soort.clone(),
            stelsel: leiding.stelsel,
            materiaal: leiding.materiaal.clone(),
            maat: leiding.maat.clone(),
            bob: leiding.bob,
        }
    }

    fn als_leiding(&self, lijn: Vec<Punt>) -> Leiding {
        Leiding {
            nummer: String::new(),
            soort: self.soort.clone(),
            stelsel: self.stelsel,
            materiaal: self.materiaal.clone(),
            maat: self.maat.clone(),
            bob: self.bob,
            lijnen: vec![lijn],
        }
    }

    fn ligt_anders(&self, lijn: &[Punt]) -> bool {
        lengte_van(self.einden[0], lijn[0]) > VERSCHOVEN
            || lengte_van(self.einden[1], lijn[lijn.len() - 1]) > VERSCHOVEN
            || (self.lengte - lengte(lijn)).abs() > VERSCHOVEN
    }
}

#[derive(Debug, Clone, PartialEq)]
struct PutRecord {
    /// Het symbool zelf. Bij een kopie klopt dit niet meer.
    zelf: Handle,
    lichaam: Handle,
    leader: Handle,
    put: PutGegevens,
}

#[derive(Debug, Clone, PartialEq)]
struct StrengRecord {
    zelf: Handle,
    putten: [Handle; 2],
    /// Teksten, stroomrichting en buis.
    delen: Vec<Handle>,
    streng: StrengGegevens,
    net: Net,
}

fn tekst(waarde: &str) -> XDataValue {
    // Een XDATA-tekst is hooguit 255 tekens.
    XDataValue::String(waarde.chars().take(120).collect())
}

/// Een onbekende waarde is een lege tekst.
fn misschien(waarde: Option<f64>) -> XDataValue {
    waarde.map_or_else(|| tekst(""), XDataValue::Real)
}

fn als_record(values: Vec<XDataValue>) -> ExtendedDataRecord {
    ExtendedDataRecord {
        application_name: XDATA_APP.to_string(),
        values,
    }
}

/// Leest de waarden van een record op volgorde.
struct Lezer<'a>(std::slice::Iter<'a, XDataValue>);

impl<'a> Lezer<'a> {
    /// Alleen als het record van deze soort is en bij dit object zelf hoort.
    fn van(entiteit: &'a EntityType, soort: &str) -> Option<(Self, Handle)> {
        let common = entiteit.common();
        let records = common.extended_data.records();
        let record = records.iter().find(|r| r.application_name == XDATA_APP)?;
        let mut lezer = Self(record.values.iter());
        if lezer.tekst()? != soort {
            return None;
        }
        let zelf = lezer.handle()?;
        (zelf == common.handle).then_some((lezer, zelf))
    }

    fn tekst(&mut self) -> Option<String> {
        match self.0.next()? {
            XDataValue::String(tekst) => Some(tekst.clone()),
            _ => None,
        }
    }

    fn handle(&mut self) -> Option<Handle> {
        match self.0.next()? {
            XDataValue::Handle(handle) => Some(*handle),
            _ => None,
        }
    }

    fn misschien(&mut self) -> Option<Option<f64>> {
        match self.0.next()? {
            XDataValue::Real(getal) => Some(Some(*getal)),
            XDataValue::String(_) => Some(None),
            _ => None,
        }
    }

    fn getal(&mut self) -> Option<f64> {
        self.misschien()?
    }

    fn paar(&mut self) -> Option<Punt> {
        Some([self.getal()?, self.getal()?])
    }
}

/// Een put of streng die de plugin uit het GWSW tekende.
pub(super) fn is_onderdeel(entiteit: &EntityType) -> bool {
    PutRecord::van(entiteit).is_some() || StrengRecord::van(entiteit).is_some()
}

impl PutRecord {
    fn record(&self) -> ExtendedDataRecord {
        let put = &self.put;
        als_record(vec![
            tekst(SOORT_PUT),
            XDataValue::Handle(self.zelf),
            XDataValue::Handle(self.lichaam),
            XDataValue::Handle(self.leader),
            XDataValue::Real(put.punt[0]),
            XDataValue::Real(put.punt[1]),
            tekst(&put.soort),
            tekst(put.stelsel.naam()),
            tekst(&put.naam),
            misschien(put.maaiveld),
            misschien(put.onder),
            XDataValue::Real(put.maat[0]),
            XDataValue::Real(put.maat[1]),
            tekst(&put.vorm),
        ])
    }

    fn van(entiteit: &EntityType) -> Option<Self> {
        let (mut lezer, zelf) = Lezer::van(entiteit, SOORT_PUT)?;
        Some(Self {
            zelf,
            lichaam: lezer.handle()?,
            leader: lezer.handle()?,
            put: PutGegevens {
                punt: lezer.paar()?,
                soort: lezer.tekst()?,
                stelsel: Stelsel::van_naam(&lezer.tekst()?),
                naam: lezer.tekst()?,
                maaiveld: lezer.misschien()?,
                onder: lezer.misschien()?,
                maat: lezer.paar()?,
                vorm: lezer.tekst()?,
            },
        })
    }
}

fn lichaam_record(zelf: Handle, put: Handle) -> ExtendedDataRecord {
    als_record(vec![
        tekst(SOORT_LICHAAM),
        XDataValue::Handle(zelf),
        XDataValue::Handle(put),
    ])
}

impl StrengRecord {
    fn record(&self) -> ExtendedDataRecord {
        let (streng, net) = (&self.streng, &self.net);
        let mut values = vec![
            tekst(SOORT_STRENG),
            XDataValue::Handle(self.zelf),
            XDataValue::Handle(self.putten[0]),
            XDataValue::Handle(self.putten[1]),
            XDataValue::Real(streng.einden[0][0]),
            XDataValue::Real(streng.einden[0][1]),
            XDataValue::Real(streng.einden[1][0]),
            XDataValue::Real(streng.einden[1][1]),
            XDataValue::Real(streng.lengte),
            tekst(&streng.soort),
            tekst(streng.stelsel.naam()),
            tekst(&streng.materiaal),
            tekst(&streng.maat.vorm),
            XDataValue::Real(streng.maat.breedte),
            XDataValue::Real(streng.maat.hoogte),
            XDataValue::Real(streng.maat.wand),
            misschien(streng.bob[0]),
            misschien(streng.bob[1]),
            tekst(if net.teksten { "TEKST" } else { "" }),
            tekst(if net.drie_d { "3D" } else { "2D" }),
            XDataValue::Real(net.letter),
            tekst(&net.schaal),
        ];
        values.extend(self.delen.iter().map(|deel| XDataValue::Handle(*deel)));
        als_record(values)
    }

    fn van(entiteit: &EntityType) -> Option<Self> {
        let (mut lezer, zelf) = Lezer::van(entiteit, SOORT_STRENG)?;
        let putten = [lezer.handle()?, lezer.handle()?];
        let streng = StrengGegevens {
            putten: [None, None],
            einden: [lezer.paar()?, lezer.paar()?],
            lengte: lezer.getal()?,
            soort: lezer.tekst()?,
            stelsel: Stelsel::van_naam(&lezer.tekst()?),
            materiaal: lezer.tekst()?,
            maat: Maat {
                vorm: lezer.tekst()?,
                breedte: lezer.getal()?,
                hoogte: lezer.getal()?,
                wand: lezer.getal()?,
            },
            bob: [lezer.misschien()?, lezer.misschien()?],
        };
        let net = Net {
            teksten: lezer.tekst()? == "TEKST",
            drie_d: lezer.tekst()? == "3D",
            letter: lezer.getal()?,
            schaal: lezer.tekst()?,
        };
        Some(Self {
            zelf,
            putten,
            delen: std::iter::from_fn(|| lezer.handle()).collect(),
            streng,
            net,
        })
    }
}

fn punten_van(lijn: &LwPolyline, per_meter: f64) -> Vec<Punt> {
    let hoekpunten = lijn.vertices.iter();
    hoekpunten
        .map(|v| [v.location.x / per_meter, v.location.y / per_meter])
        .collect()
}

/// Het midden van een putlichaam; dat is de plek van de put.
fn midden(mesh: &Mesh, per_meter: f64) -> Option<Punt> {
    let rand = |waarde: fn(&Vector3) -> f64| {
        let waarden = mesh.vertices.iter().map(waarde);
        let [laag, hoog] = waarden.fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], w| {
            [a.min(w), b.max(w)]
        });
        (laag + hoog) / 2.0 / per_meter
    };
    (!mesh.vertices.is_empty()).then(|| [rand(|v| v.x), rand(|v| v.y)])
}

/// Waar de lijn van een leader begint en waar hij knikt.
fn leaderlijn(leader: &MultiLeader, per_meter: f64) -> Option<[Punt; 2]> {
    let wortel = leader.context.leader_roots.first()?;
    let begin = wortel.lines.first()?.points.first()?;
    let plek = |p: &Vector3| [p.x / per_meter, p.y / per_meter];
    Some([plek(begin), plek(&wortel.connection_point)])
}

/// Een put die van zijn plek is.
struct Verschoven {
    record: PutRecord,
    symbool: Insert,
    oud: Punt,
}

/// Een streng die opnieuw getekend moet worden.
struct Streng {
    record: StrengRecord,
    lijn: LwPolyline,
    punten: Vec<Punt>,
}

/// Haalt uit `oud` het onderdeel dat het nieuwe vervangt en zet dat op de nieuwe
/// plek. Zo blijven een eigen kleur, laag en letterhoogte staan. `None`: er was er
/// geen.
fn vervang(oud: &mut Vec<EntityType>, nieuw: &EntityType) -> Option<EntityType> {
    let object = |e: &EntityType| {
        let laag = LayerName::parse(&e.common().layer).ok()?;
        Some((laag.object, laag.variant))
    };
    let past = |e: &EntityType| {
        std::mem::discriminant(e) == std::mem::discriminant(nieuw) && object(e) == object(nieuw)
    };
    let gelijk = |e: &EntityType| match (e, nieuw) {
        (EntityType::Text(a), EntityType::Text(b)) => a.value == b.value,
        _ => true,
    };
    let index =
        (oud.iter().position(|e| past(e) && gelijk(e))).or_else(|| oud.iter().position(past))?;
    let mut e = oud.remove(index);
    match (&mut e, nieuw) {
        (EntityType::Text(e), EntityType::Text(n)) => {
            e.value = n.value.clone();
            e.insertion_point = n.insertion_point;
            e.alignment_point = n.alignment_point;
            e.rotation = n.rotation;
        }
        (EntityType::Insert(e), EntityType::Insert(n)) => {
            e.insert_point = n.insert_point;
            e.rotation = n.rotation;
        }
        (EntityType::Mesh(e), EntityType::Mesh(n)) => {
            e.vertices = n.vertices.clone();
            e.faces = n.faces.clone();
            e.edges = n.edges.clone();
        }
        _ => {}
    }
    Some(e)
}

/// Een verschuiving die misschien nog bezig is.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Wacht {
    tab_id: u64,
    version: u64,
    gewijzigd: Vec<Handle>,
}

/// Hoe de host zegt dat een wijziging tot stand kwam.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Oorzaak {
    /// MOVE en dergelijke: de wijziging is af.
    Opdracht,
    OngedaanGemaakt,
    /// Bijvoorbeeld een greep, die misschien nog vastgehouden wordt.
    Onbekend,
}

/// Leest het antwoord op `drawing.edits@1` (API v104).
fn oorzaak(antwoord: &str, gewijzigd: &[Handle]) -> Oorzaak {
    let antwoord: serde_json::Value = serde_json::from_str(antwoord).unwrap_or_default();
    let mut uit = Oorzaak::Onbekend;
    for edit in antwoord["edits"].as_array().into_iter().flatten() {
        if edit["operation"] == "history" {
            return Oorzaak::OngedaanGemaakt;
        }
        let handles = edit["handles"].as_array().into_iter().flatten();
        let mut handles = handles.filter_map(|h| u64::from_str_radix(h.as_str()?, 16).ok());
        if handles.any(|h| gewijzigd.contains(&Handle::new(h))) {
            uit = Oorzaak::Opdracht;
        }
    }
    uit
}

fn vraag_oorzaak(host: &mut dyn HostApi, na: u64, gewijzigd: &[Handle]) -> Oorzaak {
    let vraag = OpRequest {
        request_id: 1,
        op_id: OP_DRAWING_EDITS.to_string(),
        undo: None,
        apply: OpApply::AllOrNothing,
        items: vec![OpItem {
            item_id: 1,
            args_json: serde_json::json!({ "after": na }).to_string(),
        }],
    };
    let antwoord = host.op_invoke(&vraag).ok();
    let eerste = antwoord.and_then(|a| a.results.into_iter().next());
    match eerste.map(|r| r.outcome) {
        Some(OpItemOutcome::Applied { summary_json }) => oorzaak(&summary_json, gewijzigd),
        _ => Oorzaak::Onbekend,
    }
}

impl NlcsOpentoolPlugin {
    /// Verwerkt een `DocumentChangedDelta`. Zolang de gebruiker een greep vasthoudt,
    /// meldt de host ook tussenstanden; wat wij dan wijzigen, komt bij de vorige stap
    /// van ongedaan maken terecht. Een greep werkt alleen op een geselecteerd object.
    /// Bij een symbool komt er één melding bij het begin van het slepen en één bij het
    /// loslaten (nagegaan in v2026.53, `grip_rigid_deferred`). Bij een lijn of 3D-lichaam
    /// komen er meer; dan wachten we tot de selectie verandert.
    pub(super) fn volg_wijziging(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        (tab_id, version): (u64, u64),
        gewijzigd: &[Handle],
    ) {
        let vorige = state.riool_versie.replace((tab_id, version));
        if gewijzigd.is_empty() || host.tab_id() != tab_id {
            return;
        }
        let units = Self::insert_units(state, host);
        let per_meter = if units == 4 { 1000.0 } else { 1.0 };
        let (verschoven, strengen) = Self::zoek_verschoven(host, gewijzigd, per_meter);
        let wacht = state.riool_wacht.take();
        if verschoven.is_empty() && strengen.is_empty() {
            // Een andere wijziging laat het wachten in stand; staat de put weer op
            // zijn plek, dan is er niets meer te doen.
            state.riool_wacht =
                wacht.filter(|w| !w.gewijzigd.iter().any(|h| gewijzigd.contains(h)));
            return;
        }
        let na = vorige
            .filter(|(tab, _)| *tab == tab_id)
            .map_or(version.saturating_sub(1), |(_, version)| version);
        let klaar = match vraag_oorzaak(host, na, gewijzigd) {
            Oorzaak::OngedaanGemaakt => return,
            Oorzaak::Opdracht => true,
            Oorzaak::Onbekend => {
                let selectie = host.selection();
                let vast = gewijzigd.iter().any(|h| selectie.contains(h));
                let tweede = wacht
                    .as_ref()
                    .is_some_and(|w| w.tab_id == tab_id && w.gewijzigd == gewijzigd);
                let alleen_symbolen = || {
                    let entiteiten = lees(host, gewijzigd);
                    let mut entiteiten = entiteiten.iter().flatten();
                    entiteiten.all(|e| matches!(e, EntityType::Insert(_)))
                };
                !vast || (tweede && alleen_symbolen())
            }
        };
        if klaar {
            Self::volg_putten(state, host, (tab_id, version), gewijzigd);
        } else {
            state.riool_wacht = Some(Wacht {
                tab_id,
                version,
                gewijzigd: gewijzigd.to_vec(),
            });
        }
    }

    /// De selectie is veranderd, dus er wordt niets meer versleept.
    pub(super) fn volg_na_selectie(state: &mut PluginState, host: &mut dyn HostApi) {
        if let Some(wacht) = state.riool_wacht.take() {
            let melding = (wacht.tab_id, wacht.version);
            Self::volg_putten(state, host, melding, &wacht.gewijzigd);
        }
    }

    /// Werkt de strengen bij van putten die van hun plek zijn, en strengen die zelf
    /// gewijzigd zijn. Eén keer ongedaan maken neemt dit en de wijziging terug.
    fn volg_putten(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        (tab_id, version): (u64, u64),
        gewijzigd: &[Handle],
    ) {
        if host.tab_id() != tab_id {
            return;
        }
        let units = Self::insert_units(state, host);
        let per_meter = if units == 4 { 1000.0 } else { 1.0 };
        let (verschoven, zelf_gewijzigd) = Self::zoek_verschoven(host, gewijzigd, per_meter);
        if verschoven.is_empty() && zelf_gewijzigd.is_empty() {
            return;
        }

        // Eerst alles lezen; daarna pas schrijven.
        let nieuwe_plek: HashMap<Handle, (Punt, Punt)> = verschoven
            .iter()
            .map(|v| (v.record.zelf, (v.oud, v.record.put.punt)))
            .collect();
        let mut strengen: Vec<Streng> = Vec::new();
        let mut rustig: Vec<(StrengRecord, Vec<Punt>)> = Vec::new();
        let mut putten: HashMap<Handle, PutRecord> = HashMap::new();
        for entiteit in host.document().entities() {
            match entiteit {
                EntityType::Insert(_) => {
                    if let Some(put) = PutRecord::van(entiteit) {
                        putten.insert(put.zelf, put);
                    }
                }
                EntityType::LwPolyline(lijn) => {
                    let Some(record) = StrengRecord::van(entiteit) else {
                        continue;
                    };
                    let punten = punten_van(lijn, per_meter);
                    if punten.len() < 2 {
                        continue;
                    }
                    let mee = record.putten.iter().any(|p| nieuwe_plek.contains_key(p));
                    if mee || zelf_gewijzigd.contains(&record.zelf) {
                        strengen.push(Streng {
                            record,
                            lijn: lijn.clone(),
                            punten,
                        });
                    } else {
                        rustig.push((record, punten));
                    }
                }
                _ => {}
            }
        }
        for streng in &mut strengen {
            let mee = streng.record.putten;
            if !mee.iter().any(|p| nieuwe_plek.contains_key(p)) {
                continue;
            }
            // Ook het andere eind: wie put en streng samen verschuift, trekt de
            // streng anders los van de put die blijft staan.
            for (i, put) in mee.iter().enumerate() {
                let was = streng.record.streng.einden[i];
                let plek = i * (streng.punten.len() - 1);
                // Twee strengen kunnen ook zonder put op elkaar aansluiten.
                if put.is_null() {
                    let mut blijft = rustig.iter().flat_map(|(r, _)| r.streng.einden);
                    if blijft.any(|eind| lengte_van(eind, was) < AANGESLOTEN) {
                        streng.punten[plek] = was;
                    }
                    continue;
                }
                let plekken = nieuwe_plek
                    .get(put)
                    .copied()
                    .or_else(|| putten.get(put).map(|p| (p.put.punt, p.put.punt)));
                let Some((oud, nieuw)) = plekken else {
                    continue;
                };
                if lengte_van(was, oud) > AANGESLOTEN {
                    continue;
                }
                streng.punten[plek] = [0, 1].map(|k| nieuw[k] + was[k] - oud[k]);
            }
        }
        // Een streng die nog goed ligt, blijft zoals hij is.
        strengen.retain(|s| s.record.streng.ligt_anders(&s.punten));

        // Wat er in de weg kan staan voor de nieuwe teksten.
        let letter = strengen.first().map_or(0.0, |s| s.record.net.letter);
        let mut bezet = Bezet::default();
        let mut teksten: Vec<Handle> = Vec::new();
        for (record, punten) in &rustig {
            bezet.lijn(punten);
            teksten.extend(&record.delen);
        }
        strengen.iter().for_each(|s| bezet.lijn(&s.punten));
        let teksten: HashSet<Handle> = teksten.into_iter().collect();
        for entiteit in host.document().entities() {
            match entiteit {
                EntityType::Text(t) if teksten.contains(&t.common.handle) => {
                    let plek = t.alignment_point.unwrap_or(t.insertion_point);
                    let plek = [plek.x / per_meter, plek.y / per_meter];
                    bezet.tekst(plek, t.rotation, bron::breed(&t.value, letter));
                }
                _ => {}
            }
        }
        for v in &verschoven {
            putten.insert(v.record.zelf, v.record.clone());
        }
        let mut wijzigingen: Vec<EntityType> = Vec::new();
        let leaders: Vec<Handle> = putten.values().map(|p| p.leader).collect();
        for (put, entiteit) in putten.values().zip(lees(host, &leaders)) {
            bezet.tekst(put.put.punt, 0.0, 2.0 * letter);
            let Some(EntityType::MultiLeader(mut leader)) = entiteit else {
                continue;
            };
            let Some([begin, _]) = leaderlijn(&leader, per_meter) else {
                continue;
            };
            if let Some((oud, nieuw)) = nieuwe_plek.get(&put.zelf) {
                // Niet als de gebruiker hem tegelijk met de put verschoof.
                if lengte_van(begin, *oud) < lengte_van(begin, *nieuw) {
                    let [dx, dy] = [0, 1].map(|i| (nieuw[i] - oud[i]) * per_meter);
                    leader.translate(Vector3::new(dx, dy, 0.0));
                    wijzigingen.push(EntityType::MultiLeader(leader.clone()));
                }
            }
            if let Some([begin, knik]) = leaderlijn(&leader, per_meter) {
                let links = knik[0] < begin[0];
                put.put
                    .als_put()
                    .bezet_leader([begin, knik], links, letter, &mut bezet);
            }
        }

        host.begin_undo_group_joining("NLCS riool", tab_id, version);
        let mut records = Vec::new();
        for v in &verschoven {
            let punt = v.record.put.punt;
            let mut symbool = v.symbool.clone();
            symbool.insert_point.x = punt[0] * per_meter;
            symbool.insert_point.y = punt[1] * per_meter;
            wijzigingen.push(EntityType::Insert(symbool));
            records.push((v.record.zelf, v.record.record()));
            let lichaam = lees(host, &[v.record.lichaam]).into_iter().flatten().next();
            if let Some(EntityType::Mesh(mut mesh)) = lichaam {
                if let Some(nu) = midden(&mesh, per_meter) {
                    let [dx, dy] = [0, 1].map(|i| (punt[i] - nu[i]) * per_meter);
                    for hoekpunt in &mut mesh.vertices {
                        hoekpunt.x += dx;
                        hoekpunt.y += dy;
                    }
                    wijzigingen.push(EntityType::Mesh(mesh));
                }
            }
        }
        let mut tekenaars: BTreeMap<String, Tekenaar> = BTreeMap::new();
        let mut weg: Vec<Handle> = Vec::new();
        let aantal = strengen.len();
        for streng in strengen {
            let Streng {
                mut record,
                mut lijn,
                punten,
            } = streng;
            let net = record.net.clone();
            let zoals = LayerName::parse(&lijn.common.layer).ok();
            let sleutel = zoals.as_ref().map_or_else(String::new, |l| {
                format!("{}{:?}-{}", l.status, l.substatus, l.discipline)
            });
            let tekenaar = tekenaars
                .entry(format!("{sleutel}|{}", net.schaal))
                .or_insert_with(|| {
                    let lagen = zoals
                        .as_ref()
                        .map_or_else(|| Lagen::nieuw(state), Lagen::zoals);
                    Tekenaar::nieuw(lagen, units, net.schaal_index())
                });
            for (hoekpunt, punt) in lijn.vertices.iter_mut().zip(&punten) {
                hoekpunt.location = Vector2::new(punt[0] * per_meter, punt[1] * per_meter);
            }
            record.streng.einden = [punten[0], punten[punten.len() - 1]];
            record.streng.lengte = lengte(&punten);
            let leiding = record.streng.als_leiding(punten);
            let nieuw = leiding.delen(net.teksten, net.drie_d, net.letter, &mut bezet);
            let mut oud: Vec<EntityType> =
                lees(host, &record.delen).into_iter().flatten().collect();
            let mut erbij = Vec::new();
            record.delen.clear();
            for deel in nieuw.delen {
                let Deel { z, wat, .. } = &deel;
                if matches!(wat, Wat::Lijn { .. }) {
                    if net.drie_d {
                        lijn.elevation = z * per_meter;
                    }
                    continue;
                }
                let Some(mut entiteit) = tekenaar.entiteit(state, host, deel) else {
                    continue;
                };
                match vervang(&mut oud, &entiteit) {
                    Some(entiteit) => {
                        record.delen.push(entiteit.common().handle);
                        wijzigingen.push(entiteit);
                    }
                    None => {
                        herkomst::hoort_bij(&lijn.common, entiteit.common_mut());
                        erbij.push(entiteit);
                    }
                }
            }
            if !erbij.is_empty() {
                let handles = host.add_entities(erbij);
                let gelukt = handles.into_iter().filter(|h| !h.is_null());
                record.delen.extend(gelukt);
            }
            weg.extend(oud.iter().map(|e| e.common().handle));
            records.push((record.zelf, record.record()));
            wijzigingen.push(EntityType::LwPolyline(lijn));
        }
        let mut gelukt = host.update_entities(wijzigingen).iter().all(|ok| *ok);
        if !weg.is_empty() {
            gelukt &= host.remove_entities(weg).iter().all(|ok| *ok);
        }
        for (handle, record) in records {
            gelukt &= host.write_record(handle, record);
        }
        host.end_undo_group();

        let wat = match verschoven.as_slice() {
            [] => String::new(),
            [v] if !v.record.put.naam.is_empty() => {
                format!("put {} verplaatst, ", v.record.put.naam)
            }
            [_] => "put verplaatst, ".to_string(),
            meer => format!("{} putten verplaatst, ", meer.len()),
        };
        let strengen = match aantal {
            0 => "geen strengen aangesloten".to_string(),
            1 => "1 streng bijgewerkt".to_string(),
            n => format!("{n} strengen bijgewerkt"),
        };
        Self::info(state, host, &format!("NLCS riool: {wat}{strengen}."));
        if !gelukt {
            Self::error(
                state,
                host,
                "NLCS riool: niet alles kon mee. Staat er een laag op slot?",
            );
        }
    }

    /// De putten die niet meer op hun bewaarde plek staan, en de strengen die zelf
    /// gewijzigd zijn.
    fn zoek_verschoven(
        host: &dyn HostApi,
        gewijzigd: &[Handle],
        per_meter: f64,
    ) -> (Vec<Verschoven>, HashSet<Handle>) {
        let mut strengen = HashSet::new();
        let mut symbolen: Vec<(PutRecord, Insert)> = Vec::new();
        // Put en de plek van zijn 3D-lichaam.
        let mut lichamen: HashMap<Handle, Punt> = HashMap::new();
        for entiteit in lees(host, gewijzigd).into_iter().flatten() {
            match &entiteit {
                EntityType::Insert(insert) => {
                    symbolen.extend(PutRecord::van(&entiteit).map(|r| (r, insert.clone())));
                }
                EntityType::LwPolyline(lijn) => {
                    let punten = punten_van(lijn, per_meter);
                    let record = StrengRecord::van(&entiteit).filter(|_| punten.len() > 1);
                    let anders = record.filter(|r| r.streng.ligt_anders(&punten));
                    strengen.extend(anders.map(|r| r.zelf));
                }
                EntityType::Mesh(mesh) => {
                    let put = Lezer::van(&entiteit, SOORT_LICHAAM);
                    let put = put.and_then(|(mut lezer, _)| lezer.handle());
                    if let (Some(put), Some(plek)) = (put, midden(mesh, per_meter)) {
                        lichamen.insert(put, plek);
                    }
                }
                _ => {}
            }
        }
        let gehad: HashSet<Handle> = symbolen.iter().map(|(r, _)| r.zelf).collect();
        let rest: Vec<Handle> = lichamen
            .keys()
            .copied()
            .filter(|h| !gehad.contains(h))
            .collect();
        for entiteit in lees(host, &rest).into_iter().flatten() {
            if let (Some(record), EntityType::Insert(insert)) =
                (PutRecord::van(&entiteit), &entiteit)
            {
                symbolen.push((record, insert.clone()));
            }
        }
        let mut verschoven = Vec::new();
        for (mut record, symbool) in symbolen {
            let oud = record.put.punt;
            let symboolplek = [
                symbool.insert_point.x / per_meter,
                symbool.insert_point.y / per_meter,
            ];
            let plekken = [Some(symboolplek), lichamen.get(&record.zelf).copied()];
            let nieuw = plekken
                .into_iter()
                .flatten()
                .find(|plek| lengte_van(*plek, oud) > VERSCHOVEN);
            if let Some(nieuw) = nieuw {
                record.put.punt = nieuw;
                verschoven.push(Verschoven {
                    record,
                    symbool,
                    oud,
                });
            }
        }
        (verschoven, strengen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oorzaak_uit_het_antwoord_van_de_host() {
        let antwoord = |operatie: &str, handles: &str| {
            format!(
                r#"{{"complete":true,"edits":[{{"operation":"{operatie}","handles":{handles}}}],"next":null,"version":50}}"#
            )
        };
        let put = [Handle::new(0x2F)];
        let is = |tekst: String| oorzaak(&tekst, &put);
        assert_eq!(is(antwoord("move", r#"["2E","2F"]"#)), Oorzaak::Opdracht);
        assert_eq!(is(antwoord("move", r#"["2E"]"#)), Oorzaak::Onbekend);
        assert_eq!(is(antwoord("history", "[]")), Oorzaak::OngedaanGemaakt);
        assert_eq!(is(r#"{"edits":[]}"#.to_string()), Oorzaak::Onbekend);
    }
}
