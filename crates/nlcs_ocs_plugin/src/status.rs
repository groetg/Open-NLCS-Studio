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

/// Vraagt welke omzetting het wordt. Was er al een selectie, dan staan de
/// aantallen erbij en is de keuze meteen klaar.
struct StatusDialoog {
    handles: Vec<Handle>,
    /// Van, naar en hoeveel objecten er geselecteerd zijn.
    keuzes: Vec<(&'static str, &'static str, Option<usize>)>,
    eerste: usize,
    keuze: Arc<Mutex<Option<Aangewezen>>>,
}

impl InteractiveCommand for StatusDialoog {
    fn prompt(&self) -> String {
        "NLCS: kies de nieuwe status".to_string()
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        let info = |text: &str| DialogControl::InfoText {
            text: text.to_string(),
            align_h: None,
        };
        Some(
            DialogDef::new("Status wijzigen")
                .submit_label(if self.handles.is_empty() {
                    "Objecten selecteren"
                } else {
                    "Wijzigen"
                })
                .cancel_label("Annuleren")
                .with_control(info(if self.handles.is_empty() {
                    "Kies van welke naar welke status. Daarna selecteert u de objecten."
                } else {
                    "Dit geldt voor de objecten die u hebt geselecteerd."
                }))
                .with_control(DialogControl::RadioGroup {
                    id: "status_omzetting".to_string(),
                    label: "Wijzig".to_string(),
                    options: self
                        .keuzes
                        .iter()
                        .map(|(van, naar, aantal)| {
                            let aantal =
                                aantal.map_or(String::new(), |n| format!(" ({})", objecten(n)));
                            format!("{} naar {}{aantal}", status_label(van), status_label(naar))
                        })
                        .collect(),
                    default_index: self.eerste,
                    horizontal: false,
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
            _ => self.eerste,
        };
        let Some(&(van, naar, _)) = self.keuzes.get(index) else {
            return CommandStep::Cancel;
        };
        let handles = std::mem::take(&mut self.handles);
        *self.keuze.lock().unwrap() = Some(if handles.is_empty() {
            Aangewezen::StatusKeuze(van, naar)
        } else {
            Aangewezen::Status(StatusOpdracht { handles, van, naar })
        });
        CommandStep::Done
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }
}

/// De laag met een andere status; de rest van de naam blijft zoals hij is.
/// `None` als het object niet in de NLCS-tabel of bij de eigen objecten staat;
/// de eigen objecten van de BGT (`bgt::EIGEN`) en de versies van het AHN kent de plugin zelf.
pub(super) fn spec_voor(laag: &LayerName, code: &str) -> Option<LayerSpec> {
    let (status_label, status_code) = STATUS_UI.iter().copied().find(|(_, c)| *c == code)?;
    let element = laag.variant.as_deref().unwrap_or_default();
    let heeft = |obj: &nlcs_core::object::NlcsObject| {
        let basis = &element[..element.len().min(1)];
        obj.elementen.iter().any(|e| e == element || e == basis)
    };
    let met_naam = |naam: &str| -> Vec<_> {
        object_tree()
            .iter()
            .filter(|obj| {
                obj.hoofdgroep == laag.hoofdgroep && obj.omschrijving.eq_ignore_ascii_case(naam)
            })
            .collect()
    };
    let mut eigen = met_naam(&laag.object);
    if eigen.is_empty() && laag.hoofdgroep == "OG" {
        let van_bgt = nlcs_core::bgt::EIGEN;
        let bgt = van_bgt.iter().find(|(naam, _)| *naam == laag.object);
        let ouder = bgt.map(|(_, ouder)| *ouder);
        let ouder = ouder.or_else(|| ahn::ouder(&laag.object))?;
        eigen = met_naam(ouder);
    }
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
    /// Eerst de vraag van welke naar welke status, daarna de objecten. Staat er al
    /// iets geselecteerd, dan toont de vraag wat daarvoor kan.
    pub(super) fn start_status(state: &mut PluginState, host: &mut dyn HostApi) {
        *state.wizard.aangewezen.lock().unwrap() = None;
        let mut handles = Vec::new();
        let mut aantallen: HashMap<String, usize> = HashMap::new();
        let selectie = host.selection();
        if !selectie.is_empty() {
            let doc = host.document();
            for entiteit in selectie.iter().filter_map(|handle| doc.get_entity(*handle)) {
                let gemeen = entiteit.common();
                if let Some(status) = status_van(&gemeen.layer) {
                    *aantallen.entry(status).or_default() += 1;
                    handles.push(gemeen.handle);
                }
            }
        }
        let mut keuzes: Vec<_> = OMZETTINGEN
            .iter()
            .filter_map(|(van, naar)| Some((*van, *naar, Some(*aantallen.get(*van)?))))
            .collect();
        if keuzes.is_empty() {
            handles.clear();
            keuzes.extend(OMZETTINGEN.iter().map(|(van, naar)| (*van, *naar, None)));
        }
        let vorige = keuzes
            .iter()
            .position(|(van, naar, _)| state.wizard.status_keuze == Some((*van, *naar)));
        host.start_interactive(Box::new(StatusDialoog {
            handles,
            keuzes,
            eerste: vorige.unwrap_or(0),
            keuze: Arc::clone(&state.wizard.aangewezen),
        }));
    }

    pub(super) fn selecteer_voor_status(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        van: &'static str,
        naar: &'static str,
    ) {
        state.wizard.status_keuze = Some((van, naar));
        let _ = host.set_selection(&[]);
        host.start_interactive(Box::new(SelectieKiezer {
            vraag: format!(
                "NLCS status {} naar {}: selecteer de objecten en druk op Enter",
                status_label(van),
                status_label(naar)
            ),
            klaar: Box::new(move |handles| {
                Aangewezen::Status(StatusOpdracht { handles, van, naar })
            }),
            direct: false,
            gekozen: Vec::new(),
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
        state.wizard.status_keuze = Some((van, naar));
        let entiteiten: Vec<EntityType> = {
            let doc = host.document();
            handles
                .iter()
                .filter_map(|handle| doc.get_entity(*handle))
                .filter(|e| status_van(&e.common().layer).as_deref() == Some(*van))
                .cloned()
                .collect()
        };
        if entiteiten.is_empty() {
            let label = status_label(van);
            return Self::error(
                state,
                host,
                &format!(
                    "NLCS status: in de selectie staat niets met status {label}. Er is niets \
                     gewijzigd."
                ),
            );
        }
        let overgeslagen = handles.len() - entiteiten.len();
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
            let mut nieuwe_laag = |oud: &str| {
                if let Some(laag) = lagen.get(oud) {
                    return laag.clone();
                }
                let laag = Self::laag_met_status(state, host, oud, naar);
                lagen.insert(oud.to_string(), laag.clone());
                laag
            };
            // Een attribuut op een eigen NLCS-laag, zoals bij een hoogtepunt.
            if let EntityType::Insert(blok) = &mut entiteit {
                for attribuut in &mut blok.attributes {
                    let oud = &attribuut.common.layer;
                    if LayerName::parse(oud).is_ok_and(|laag| laag.status == *van) {
                        if let Some(laag) = nieuwe_laag(oud) {
                            attribuut.common.layer = laag;
                            attribuut.common.layer_handle = None;
                        }
                    }
                }
            }
            let Some(laag) = nieuwe_laag(&oude_laag) else {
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
        if overgeslagen > 0 {
            meldingen.push(format!(
                "{} overgeslagen: die hebben niet de status {}.",
                objecten(overgeslagen),
                status_label(van)
            ));
        }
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
