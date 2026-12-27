//! Status wijzigen: zet objecten met een bepaalde status over op een andere,
//! bijvoorbeeld van Nieuw naar Bestaand. De laag wisselt, en een symbool krijgt
//! zijn versie voor de nieuwe status.

use super::*;
use std::collections::BTreeSet;

pub(super) const CMD_STATUS_WIJZIGEN: &str = "NLCS_STATUS_WIJZIGEN";
/// Een lijn met een pijl naar dezelfde lijn, maar dan gestreept.
pub(super) const ICOON_STATUS: &str = r##"<path d="M4.5 7H19.5"/><path stroke="#fefefe" stroke-width="1.3" d="M12 9.6V14M10.2 12.4L12 14.2L13.8 12.4"/><path stroke-dasharray="2.6 3.2" d="M4.5 17.2H19.5"/>"##;

/// Wat mag, afgesproken met de gebruiker op 2026-12-27: nooit terug naar Nieuw.
const OMZETTINGEN: [(&str, &str); 8] = [
    ("N", "B"),
    ("N", "R"),
    ("N", "T"),
    ("R", "B"),
    ("R", "V"),
    ("B", "V"),
    ("B", "T"),
    ("V", "T"),
];

fn status_label(code: &str) -> &'static str {
    STATUS_UI
        .iter()
        .find(|(_, c)| *c == code)
        .map_or("", |(label, _)| label)
}

fn objecten(aantal: usize) -> String {
    match aantal {
        1 => "1 object".to_string(),
        n => format!("{n} objecten"),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct StatusOpdracht {
    pub handles: Vec<Handle>,
    pub van: &'static str,
    pub naar: &'static str,
}

/// Laat zien wat er kan, met de aantallen, en vraagt welke omzetting het wordt.
struct StatusDialoog {
    handles: Vec<Handle>,
    hele_tekening: bool,
    /// Van, naar en hoeveel objecten.
    keuzes: Vec<(&'static str, &'static str, usize)>,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for StatusDialoog {
    fn prompt(&self) -> String {
        "NLCS: kies de nieuwe status".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        let waar = if self.hele_tekening {
            "U hebt niets geselecteerd. Dit geldt voor de HELE tekening (Model)."
        } else {
            "Dit geldt voor de objecten die u hebt geselecteerd."
        };
        let info = |text: &str| DialogControl::InfoText {
            text: text.to_string(),
            align_h: None,
        };
        Some(
            DialogDef::new("Status wijzigen")
                .submit_label("Wijzigen")
                .cancel_label("Annuleren")
                .with_control(info(waar))
                .with_control(DialogControl::Choice {
                    id: "status_omzetting".to_string(),
                    label: "Wijzig".to_string(),
                    options: self
                        .keuzes
                        .iter()
                        .map(|(van, naar, aantal)| {
                            format!(
                                "{} naar {} ({})",
                                status_label(van),
                                status_label(naar),
                                objecten(*aantal)
                            )
                        })
                        .collect(),
                    default_index: 0,
                })
                .with_control(info(
                    "De lagen en de symbolen gaan mee. Er wordt niets verwijderd. Terug naar \
                     Nieuw kan alleen met Ongedaan maken.",
                )),
        )
    }

    fn on_dialog_response(&mut self, antwoord: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(velden) = antwoord else {
            return CommandStep::Cancel;
        };
        let index = match velden.get("status_omzetting") {
            Some(DialogValue::Choice { index, .. }) => *index,
            _ => 0,
        };
        let Some(&(van, naar, _)) = self.keuzes.get(index) else {
            return CommandStep::Cancel;
        };
        *self.keuze.lock().unwrap() = Some(Aangewezen::Status(StatusOpdracht {
            handles: std::mem::take(&mut self.handles),
            van,
            naar,
        }));
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// De laag met een andere status; de rest van de naam blijft zoals hij is.
/// `None` als het object niet in de NLCS-tabel of bij de eigen objecten staat.
fn spec_voor(laag: &LayerName, code: &str) -> Option<LayerSpec> {
    let (status_label, status_code) = STATUS_UI.iter().copied().find(|(_, c)| *c == code)?;
    let element = laag.variant.as_deref().unwrap_or_default();
    let heeft = |obj: &nlcs_core::object::NlcsObject| {
        let basis = &element[..element.len().min(1)];
        obj.elementen.iter().any(|e| e == element || e == basis)
    };
    let mut eigen: Vec<_> = object_tree()
        .iter()
        .filter(|obj| {
            obj.hoofdgroep == laag.hoofdgroep && obj.omschrijving.eq_ignore_ascii_case(&laag.object)
        })
        .collect();
    eigen.sort_by_key(|obj| !heeft(obj));
    let eigen = *eigen.first()?;
    // Tekst en maat krijgen hun eigenschappen van ZZ, zie `compose_layer`.
    let obj = match element {
        "M" if !heeft(eigen) => NlcsOpentoolPlugin::default_object_for_mode(DrawMode::Maatvoering)?,
        _ if element.starts_with('T') => {
            let optie = TEKST_HOOGTE_OPTIES
                .iter()
                .find(|optie| optie.code == element)?;
            object_tree()
                .iter()
                .find(|obj| obj.hoofdgroep == "ZZ" && obj.omschrijving == optie.marker)?
        }
        _ => eigen,
    };
    let layer_name = LayerName {
        status: code.to_string(),
        ..laag.clone()
    }
    .to_layer_string();
    Some(LayerSpec {
        status_label,
        status_code,
        obj,
        layer_name,
        vlakvulling: element == "V",
    })
}

/// De status van een NLCS-laag. AL-lagen (X) en andere lagen doen niet mee.
fn status_van(laag: &str) -> Option<String> {
    LayerName::parse(laag)
        .ok()
        .map(|laag| laag.status)
        .filter(|status| status != "X")
}

impl NlcsOpentoolPlugin {
    pub(super) fn start_status(state: &mut PluginState, host: &mut dyn HostApi) {
        *state.wizard.aangewezen.lock().unwrap() = None;
        let selectie = host.selection();
        let hele_tekening = selectie.is_empty();
        let op_papier = matches!(
            host.system_variable("TILEMODE"),
            Some(HostSettingValue::Number(n)) if n == 0.0
        );
        // Op een papierblad komt een vervangen symbool op dat blad terecht.
        if hele_tekening && op_papier {
            return Self::error(
                state,
                host,
                "NLCS status: ga eerst naar Model, of selecteer wat u wilt wijzigen.",
            );
        }
        let mut handles = Vec::new();
        let mut aantallen: HashMap<String, usize> = HashMap::new();
        {
            let doc = host.document();
            let model = doc.block_records.get("*Model_Space").map(|r| r.handle);
            let mut tel = |entiteit: &EntityType| {
                let gemeen = entiteit.common();
                if let Some(status) = status_van(&gemeen.layer) {
                    *aantallen.entry(status).or_default() += 1;
                    handles.push(gemeen.handle);
                }
            };
            if hele_tekening {
                doc.entities()
                    .filter(|e| Some(e.common().owner_handle) == model)
                    .for_each(&mut tel);
            } else {
                selectie
                    .iter()
                    .filter_map(|handle| doc.get_entity(*handle))
                    .for_each(&mut tel);
            }
        }
        let keuzes: Vec<_> = OMZETTINGEN
            .iter()
            .filter_map(|(van, naar)| Some((*van, *naar, *aantallen.get(*van)?)))
            .collect();
        if keuzes.is_empty() {
            let waar = if hele_tekening {
                "in deze tekening"
            } else {
                "in de selectie"
            };
            return Self::error(
                state,
                host,
                &format!(
                    "NLCS status: {waar} staat niets waarvan de status kan wijzigen. Dat kan bij \
                     Nieuw, Revisie, Bestaand en Vervallen."
                ),
            );
        }
        host.start_interactive(Box::new(StatusDialoog {
            handles,
            hele_tekening,
            keuzes,
            keuze: Arc::clone(&state.wizard.aangewezen),
        }));
    }

    /// Maakt de laag voor de nieuwe status en geeft de naam.
    fn laag_met_status(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        laagnaam: &str,
        naar: &str,
    ) -> Option<String> {
        let laag = LayerName::parse(laagnaam).ok()?;
        let spec = spec_voor(&laag, naar)?;
        let vulling = if spec.vlakvulling {
            // Een zelf gekozen vulkleur gaat mee, de standaardkleur wisselt.
            let nu = host
                .document()
                .layers
                .get(laagnaam)
                .and_then(|l| match l.color {
                    Color::Index(aci) => Some(Vulkleur::Aci(aci)),
                    Color::Rgb { r, g, b } => Some(Vulkleur::Rgb(r, g, b)),
                    _ => None,
                });
            let oud = spec_voor(&laag, &laag.status)
                .as_ref()
                .and_then(laag_standaard);
            let eigen = nu.filter(|_| {
                oud.is_some_and(|oud| nu != oud.geldt.vulkleur && nu != oud.nlcs.vulkleur)
            });
            let standaard = laag_standaard(&spec)?;
            let eigen = eigen.filter(|_| !standaard.vast);
            Some((eigen.or(standaard.geldt.vulkleur), eigen.is_some()))
        } else {
            None
        };
        let naam = spec.layer_name.clone();
        Self::maak_laag_van(state, host, spec, vulling, false).then_some(naam)
    }

    pub(super) fn wijzig_status(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        opdracht: &StatusOpdracht,
    ) {
        let StatusOpdracht { handles, van, naar } = opdracht;
        let entiteiten: Vec<EntityType> = {
            let doc = host.document();
            handles
                .iter()
                .filter_map(|handle| doc.get_entity(*handle))
                .filter(|e| status_van(&e.common().layer).as_deref() == Some(*van))
                .cloned()
                .collect()
        };
        let taluds: Vec<Handle> = entiteiten
            .iter()
            .filter(|e| matches!(e, EntityType::Insert(i) if talud::is_talud(i)))
            .map(|e| e.common().handle)
            .collect();
        let gemengd = Self::blokken_met_status(host, &entiteiten, van, &taluds);

        host.begin_undo_group("NLCS status wijzigen");
        let entries = alle_symbolen();
        let mut lagen: HashMap<String, Option<String>> = HashMap::new();
        let mut plannen: HashMap<String, Option<(String, Vec<AttributeEntity>)>> = HashMap::new();
        let (mut wijzigen, mut vervangen) = (Vec::new(), Vec::new());
        let mut onbekend: BTreeSet<String> = BTreeSet::new();
        let mut zonder_versie: BTreeSet<String> = BTreeSet::new();
        let (mut blijft, mut mislukt) = (0, 0);
        for mut entiteit in entiteiten {
            let oude_laag = entiteit.common().layer.clone();
            let laag = match lagen.get(&oude_laag) {
                Some(laag) => laag.clone(),
                None => {
                    let laag = Self::laag_met_status(state, host, &oude_laag, naar);
                    lagen.insert(oude_laag.clone(), laag.clone());
                    laag
                }
            };
            let Some(laag) = laag else {
                blijft += 1;
                onbekend.insert(oude_laag);
                continue;
            };
            // Alleen de laag: een eigen kleur of lijntype van het object blijft.
            entiteit.common_mut().layer = laag;
            entiteit.common_mut().layer_handle = None;
            let symbool = match &entiteit {
                EntityType::Insert(blok) => {
                    let naam = symboolnaam_van_blok(&blok.block_name);
                    symbool_voor_status(naam, naar, &entries).map(|entry| (naam, entry))
                }
                _ => None,
            };
            let Some((naam, entry)) = symbool else {
                wijzigen.push(entiteit);
                continue;
            };
            // Revisie ziet eruit als Nieuw; daar hoort geen eigen versie bij.
            if *naar != "R" && symbol_status_prefix(&entry.name) != prefix_for_status(naar) {
                zonder_versie.insert(entry.name.clone());
            }
            if entry.name.eq_ignore_ascii_case(naam) {
                wijzigen.push(entiteit);
                continue;
            }
            let plan = plannen
                .entry(entry.name.clone())
                .or_insert_with(|| {
                    let plan = Self::prepare_direct_symbol(&entry.path, 1.0)?;
                    let blok =
                        Self::zorg_voor_blok_in_groep(host, entry, plan.base, plan.entities)?;
                    Some((blok, plan.attributes))
                })
                .clone();
            match (plan, &entiteit) {
                (Some((bloknaam, attributen)), EntityType::Insert(oud)) => vervangen.push((
                    oud.common.handle,
                    Self::vervangend_blok(oud, bloknaam, attributen),
                )),
                _ => mislukt += 1,
            }
        }
        let (gelukt, fout) = Self::wissel_objecten(host, wijzigen, vervangen);
        mislukt += fout;
        // De lijnen van een talud zitten in zijn blok; dat wordt opnieuw gemaakt.
        if !taluds.is_empty() {
            Self::werk_taluds_bij(state, host, Some(&taluds));
        }
        host.end_undo_group();
        let _ = host.set_selection(&[]);
        Self::update_panel_preview(state, host);

        let mut meldingen = vec![format!(
            "{} van {} naar {} gezet.",
            objecten(gelukt),
            status_label(van),
            status_label(naar)
        )];
        let opsomming = |namen: &BTreeSet<String>| {
            let eerste: Vec<&str> = namen.iter().take(5).map(String::as_str).collect();
            let rest = namen.len().saturating_sub(5);
            let meer = if rest > 0 {
                format!(" en nog {rest}")
            } else {
                String::new()
            };
            format!("{}{meer}", eerste.join(", "))
        };
        if !zonder_versie.is_empty() {
            meldingen.push(format!(
                "Deze symbolen hebben geen eigen versie voor {}, daar staat nu het gewone \
                 symbool: {}.",
                status_label(naar),
                opsomming(&zonder_versie)
            ));
        }
        if gemengd > 0 {
            meldingen.push(format!(
                "In {gemengd} blokken zitten nog onderdelen met status {}. Die zijn niet \
                 aangepast.",
                status_label(van)
            ));
        }
        for melding in meldingen {
            Self::info(state, host, &format!("NLCS status: {melding}"));
        }
        if blijft > 0 {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS status: {} niet aangepast, omdat de laag niet gemaakt kon worden of \
                     het object niet in de NLCS-tabel staat: {}.",
                    objecten(blijft),
                    opsomming(&onbekend)
                ),
            );
        }
        if mislukt > 0 {
            Self::error(
                state,
                host,
                &format!(
                    "NLCS status: {} niet gelukt. Staat de laag op slot?",
                    objecten(mislukt)
                ),
            );
        }
    }

    /// Hoeveel blokken zelf nog onderdelen op een laag met status `van` hebben.
    fn blokken_met_status(
        host: &dyn HostApi,
        entiteiten: &[EntityType],
        van: &str,
        taluds: &[Handle],
    ) -> usize {
        let doc = host.document();
        let eigenaren: HashSet<Handle> = doc
            .entities()
            .filter(|e| status_van(&e.common().layer).as_deref() == Some(van))
            .map(|e| e.common().owner_handle)
            .collect();
        entiteiten
            .iter()
            .filter(|e| !taluds.contains(&e.common().handle))
            .filter(|e| {
                matches!(e, EntityType::Insert(blok) if doc
                    .block_records
                    .get(&blok.block_name)
                    .is_some_and(|record| eigenaren.contains(&record.handle)))
            })
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Elke laag die de tool kan maken, bestaat ook bij de andere statussen.
    #[test]
    fn elke_laag_kan_naar_de_andere_status() {
        // Een steekproef: alle objecten samen (2026-12-27: goed) duurt een minuut.
        let objecten = object_tree().iter().filter(|obj| obj.hoofdgroep != "AL");
        for obj in objecten.step_by(20) {
            for element in obj.elementen.iter().map(String::as_str).chain(["T25", "M"]) {
                if element.starts_with('T')
                    && !TEKST_HOOGTE_OPTIES.iter().any(|o| o.code == element)
                {
                    continue;
                }
                let laag = LayerName::build(
                    "N",
                    Some(3),
                    "WE",
                    &obj.hoofdgroep,
                    &obj.omschrijving,
                    Some(element),
                    None,
                );
                for (_, naar) in OMZETTINGEN {
                    let spec = spec_voor(&laag, naar)
                        .unwrap_or_else(|| panic!("{} naar {naar}", laag.to_layer_string()));
                    assert_eq!(
                        spec.layer_name[1..],
                        laag.to_layer_string()[1..],
                        "alleen de statusletter wisselt"
                    );
                    assert!(spec.layer_name.starts_with(naar));
                    assert!(laag_standaard(&spec).is_some(), "{}", spec.layer_name);
                }
            }
        }
    }

    #[test]
    fn nooit_terug_naar_nieuw() {
        assert!(OMZETTINGEN
            .iter()
            .all(|(van, naar)| *naar != "N" && van != naar));
        assert_eq!(status_van("X-XX-AL-AANKLEDING-G"), None);
        assert_eq!(status_van("0"), None);
        assert_eq!(
            status_van("N03-WE-VH-KANTVERHARDING-G").as_deref(),
            Some("N")
        );
    }

    /// Een boom die van Nieuw naar Bestaand gaat, wordt een bestaande boom en
    /// nooit een vervallen boom. Bij elke omzetting: de versie van die status,
    /// of het gewone symbool.
    #[test]
    fn een_symbool_krijgt_nooit_de_versie_van_een_andere_status() {
        let entries = collect_symbol_entries(&nlcs_symbols_dir(), Path::new(""));
        assert!(entries.len() > 2000, "{}", entries.len());
        for entry in &entries {
            for (van, naar) in OMZETTINGEN {
                let begin = symbol_status_prefix(&entry.name);
                if begin.is_some() && begin != prefix_for_status(van) {
                    continue;
                }
                let Some(ander) = symbool_voor_status(&entry.name, naar, &entries) else {
                    continue;
                };
                let status = symbol_status_prefix(&ander.name);
                assert!(
                    status.is_none() || status == prefix_for_status(naar),
                    "{} van {van} naar {naar}: {}",
                    entry.name,
                    ander.name
                );
            }
        }
    }
}
