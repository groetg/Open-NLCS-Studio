//! De bestaande ondergrond in de tekening: welke lagen erbij horen, en teksten,
//! symbolen en kleuren volgens de stijl (`stijl.rs`) en de schaal. Volgt na het
//! downloaden van de BGT en na een wijziging van de stijl.

use super::*;
use acadrust::entities::{Text, TextHorizontalAlignment, TextVerticalAlignment};
use nlcs_core::bgt;
use stijl::{Namen, Stijl};

/// De eerste schaal zonder Annotatief; de ondergrond heeft een vaste schaal.
pub(super) const EERSTE_SCHAAL: usize = 1;
const RAND: Color = {
    let [r, g, b] = bgt::RANDKLEUR;
    Color::Rgb { r, g, b }
};
const WIT: Color = Color::Rgb {
    r: 255,
    g: 255,
    b: 255,
};

fn vlakken_pad() -> PathBuf {
    settings_dir().join("bgt-vlakken.txt")
}

/// Onthoudt de keuze voor de volgende download, ook na een herstart.
pub(super) fn onthoud_vlakken(aan: bool) -> std::io::Result<()> {
    std::fs::create_dir_all(settings_dir())?;
    std::fs::write(vlakken_pad(), if aan { "ja\n" } else { "nee\n" })
}

/// Of er vlakken mee moeten met een download: de laatste keuze van de gebruiker.
pub(super) fn vlakken_bij_download() -> bool {
    std::fs::read_to_string(vlakken_pad()).is_ok_and(|keuze| keuze.trim() == "ja")
}

/// Een laag van de bestaande ondergrond, met de objectnaam uit 5.2.
pub(super) fn ondergrondlaag(naam: &str) -> Option<LayerName> {
    LayerName::parse(naam)
        .ok()
        .map(|mut laag| {
            laag.object = versie::bgt_objectnaam(&laag.hoofdgroep, laag.object);
            laag
        })
        .filter(|laag| laag.status == "B" && bgt::is_ondergrond(&laag.hoofdgroep, &laag.object))
}

/// De kleur van een laag met kleur `eigenlijk`, als er wel of geen gevulde
/// vlakken onder liggen.
pub(super) fn kleur_in_beeld(laag: &LayerName, eigenlijk: Color, gevuld: bool) -> Color {
    match eigenlijk {
        // Rode huisnummers vallen weg op de rode panden van PDOK.
        _ if gevuld && laag.object == bgt::HUISNUMMER => WIT,
        // Kleur 7 is wit op een donkere achtergrond en valt dan weg op de witte
        // wegen en erven. PDOK geeft randen donkergrijs.
        Color::Index(7) if gevuld => RAND,
        kleur => kleur,
    }
}

/// Een tekst met het midden op `plek`.
pub(super) fn tekst(waarde: &str, plek: Vector3, hoek: f64, laag: &str) -> Text {
    let mut tekst = Text::new();
    tekst.common.layer = laag.to_string();
    tekst.value = waarde.to_string();
    tekst.insertion_point = plek;
    tekst.alignment_point = Some(plek);
    tekst.rotation = hoek;
    tekst.horizontal_alignment = TextHorizontalAlignment::Center;
    tekst.vertical_alignment = TextVerticalAlignment::Middle;
    tekst
}

impl NlcsOpentoolPlugin {
    /// De schaal van de ondergrond: die van de tool, en bij Annotatief 1:500.
    pub(super) fn ondergrond_schaal(state: &PluginState) -> usize {
        match state.wizard.schaal_index {
            index if (EERSTE_SCHAAL..SCHAAL_UI.len()).contains(&index) => index,
            _ => SCHAAL_UI
                .iter()
                .position(|(_, noemer)| *noemer == Some("500"))
                .unwrap_or(EERSTE_SCHAAL),
        }
    }

    /// Heeft de tekening gevulde vlakken, en zijn ze dan te zien?
    pub(super) fn vlakken_in_beeld(host: &dyn HostApi) -> Option<bool> {
        let vlaklaag =
            |naam: &str| ondergrondlaag(naam).is_some_and(|l| l.variant.as_deref() == Some("V"));
        let er_zijn_er = host
            .document()
            .layers
            .iter()
            .any(|laag| vlaklaag(&laag.name));
        er_zijn_er.then(|| Self::toont_vlakken(host))
    }

    /// Staan er al gevulde vlakken in beeld?
    pub(super) fn toont_vlakken(host: &dyn HostApi) -> bool {
        host.document().layers.iter().any(|laag| {
            !laag.is_off()
                && !laag.is_frozen()
                && ondergrondlaag(&laag.name).is_some_and(|l| l.variant.as_deref() == Some("V"))
        })
    }

    /// `vlakken`: gevulde vlakken tonen of bevriezen; `None` laat ze zoals ze zijn.
    pub(super) fn pas_opmaak_toe(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        stijl: &Stijl,
        oud: &Stijl,
        vlakken: Option<bool>,
        schaal_index: usize,
    ) {
        let namen = &stijl.namen;
        let units = Self::insert_units(state, host);
        Self::zet_straatnamen(state, host, namen, units, schaal_index);
        Self::zet_huisnummers(state, host, units, schaal_index);
        Self::zet_symbolen(host, units, schaal_index);

        let lagen: Vec<(String, LayerName, Color)> = host
            .document()
            .layers
            .iter()
            .filter_map(|laag| Some((laag.name.clone(), ondergrondlaag(&laag.name)?, laag.color)))
            .collect();
        let gevuld = vlakken.unwrap_or_else(|| Self::toont_vlakken(host));
        let actief = host.document().header.current_layer_name.clone();
        for (naam, laag, nu) in lagen {
            let vulling = laag.variant.as_deref() == Some("V");
            let straatnaam = laag.object == bgt::STRAATNAAM;
            let kleur = if straatnaam {
                Some(kleur_in_beeld(
                    &laag,
                    Color::from_index(i16::from(namen.straat_kleur)),
                    gevuld,
                ))
            } else if vulling {
                None
            } else {
                // Eerder aangepast aan de vlakken: ga uit van de kleur van de NLCS of
                // de afspraak. Een laag met een andere kleur blijft zoals hij is.
                let eigenlijk = if nu == RAND || nu == WIT {
                    status::spec_voor(&laag, "B").and_then(|spec| {
                        let store = eigen_keuzes(&spec, &override_store_path());
                        Self::lijn_keuzes(&spec, &store)
                            .map(|(_, _, geldt)| Color::from_index(geldt.kleur.value as i16))
                    })
                } else {
                    Some(nu)
                };
                eigenlijk
                    .map(|kleur| kleur_in_beeld(&laag, kleur, gevuld))
                    .filter(|kleur| *kleur != nu)
            };
            let uit = if vulling {
                // De host kan de actieve laag niet bevriezen; die gaat dan uit.
                match vlakken {
                    Some(true) => Some(false),
                    Some(false) if naam.eq_ignore_ascii_case(&actief) => Some(true),
                    _ => None,
                }
            } else if straatnaam {
                Some(!namen.straatnamen)
            } else if laag.object == bgt::HUISNUMMER {
                Some(!namen.huisnummers)
            } else {
                None
            };
            let bevroren = vlakken
                .filter(|_| vulling)
                .map(|aan| !aan)
                .filter(|bevries| !bevries || uit.is_none());
            if kleur.is_none() && uit.is_none() && bevroren.is_none() {
                continue;
            }
            let config = LayerConfig {
                name: naam.clone(),
                color: kleur,
                off: uit,
                frozen: bevroren,
                ..Default::default()
            };
            if let Err(e) = host.table_operation(TableOperation::LayerModify { config }) {
                Self::error(
                    state,
                    host,
                    &format!("NLCS ondergrond: laag '{naam}' kon niet worden aangepast: {e}."),
                );
            }
        }
        Self::zet_stijl(state, host, stijl, oud, schaal_index);
        Self::update_panel_preview(state, host);
    }

    /// Zet de straatnamen op de laag, in de tekststijl en op de hoogte die gekozen is.
    fn zet_straatnamen(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        namen: &Namen,
        units: i16,
        schaal_index: usize,
    ) {
        let mut teksten: Vec<Text> = host
            .document()
            .entities()
            .filter_map(|e| match e {
                EntityType::Text(tekst) => Some(tekst),
                _ => None,
            })
            .filter(|t| {
                ondergrondlaag(&t.common.layer).is_some_and(|l| l.object == bgt::STRAATNAAM)
            })
            .cloned()
            .collect();
        let Some(eerste) = teksten.first() else {
            return;
        };
        let Some(stijl) = tekst_stijl_voor(units, schaal_index, namen.hoogte_index(), false) else {
            return;
        };
        let Some(mut laag) = ondergrondlaag(&eerste.common.layer) else {
            return;
        };
        laag.variant = Some(namen.straat_hoogte.clone());
        let Some(spec) = status::spec_voor(&laag, "B") else {
            return;
        };
        let naam = spec.layer_name.clone();
        if !Self::maak_laag_van(state, host, spec, None, false) {
            return;
        }
        if let Err(e) = Self::ensure_nlcs_tekststijl(&stijl, host) {
            return Self::error(state, host, &format!("NLCS ondergrond: {e}."));
        }
        for tekst in &mut teksten {
            tekst.common.layer = naam.clone();
            tekst.common.layer_handle = None;
            tekst.style = stijl.name.clone();
            tekst.height = stijl.height_units();
        }
        host.update_entities(teksten.into_iter().map(EntityType::Text).collect());
    }

    /// De huisnummers in de NLCS-letter, op de kleinste hoogte.
    fn zet_huisnummers(
        state: &mut PluginState,
        host: &mut dyn HostApi,
        units: i16,
        schaal_index: usize,
    ) {
        let Some(stijl) = tekst_stijl_voor(units, schaal_index, 0, false) else {
            return;
        };
        let hoogte = stijl.height_units();
        let teksten: Vec<EntityType> = host
            .document()
            .entities()
            .filter_map(|e| match e {
                EntityType::Text(tekst) => Some(tekst),
                _ => None,
            })
            .filter(|t| {
                ondergrondlaag(&t.common.layer).is_some_and(|l| l.object == bgt::HUISNUMMER)
                    && (t.style != stijl.name || (t.height - hoogte).abs() > 1e-9)
            })
            .cloned()
            .map(|mut tekst| {
                tekst.style = stijl.name.clone();
                tekst.height = hoogte;
                EntityType::Text(tekst)
            })
            .collect();
        if teksten.is_empty() {
            return;
        }
        if let Err(e) = Self::ensure_nlcs_tekststijl(&stijl, host) {
            return Self::error(state, host, &format!("NLCS ondergrond: {e}."));
        }
        host.update_entities(teksten);
    }

    /// Symbolen met een vaste maat op papier volgen de schaal. Een symbool op ware
    /// grootte blijft zoals het is.
    fn zet_symbolen(host: &mut dyn HostApi, units: i16, schaal_index: usize) {
        let symbolen: Vec<EntityType> = host
            .document()
            .entities()
            .filter_map(|e| match e {
                EntityType::Insert(blok) => Some(blok),
                _ => None,
            })
            .filter(|blok| ondergrondlaag(&blok.common.layer).is_some())
            .filter_map(|blok| {
                let naam = symboolnaam_van_blok(&blok.block_name);
                if !naam.ends_with("-SO") {
                    return None;
                }
                let (factor, _) = Self::schaalfactor_bij(schaal_index, naam, units, 0);
                ((blok.x_scale() - factor).abs() > 1e-9)
                    .then(|| EntityType::Insert(blok.clone().with_uniform_scale(factor)))
            })
            .collect();
        if !symbolen.is_empty() {
            host.update_entities(symbolen);
        }
    }
}
