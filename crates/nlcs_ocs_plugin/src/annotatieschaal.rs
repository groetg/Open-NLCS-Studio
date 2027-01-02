//! De annotatieschaal van de tekening: hoe groot annotatieve tekst en maten in het
//! model worden, en het keuzeveld dat verschijnt als Schaal op Annotatief staat.

use super::*;
use acadrust::CadDocument;

pub(super) const VELD: &str = "annotatieschaal";

/// `200` bij "1:200" en bij eigen namen als "M_1:200".
fn noemer(naam: &str) -> Option<f64> {
    let (voor, na) = naam.rsplit_once(':')?;
    let voor = voor.strip_suffix('1')?;
    if voor.ends_with(|teken: char| teken.is_ascii_digit() || ".,/".contains(teken)) {
        return None;
    }
    na.parse::<f64>().ok().filter(|n| n.is_finite() && *n > 0.0)
}

/// De schalen in de tekening zelf die als 1:N te lezen zijn, met N en hoeveel
/// tekeneenheden een eenheid op papier is.
fn eigen_schalen(doc: &CadDocument) -> Vec<(String, f64, f64)> {
    let mut schalen: Vec<_> = doc
        .objects
        .values()
        .filter_map(|object| match object {
            ObjectType::Scale(schaal) if !schaal.is_temporary => Some(schaal),
            _ => None,
        })
        // Uit een onderlegger, en namen die niet in een opdrachtregel passen.
        .filter(|schaal| {
            let naam = &schaal.name;
            let gek = |teken: char| teken == '|' || teken == '"' || teken.is_whitespace();
            !naam.contains(gek) && !naam.to_uppercase().ends_with("_XREF")
        })
        .filter_map(|schaal| {
            let noemer = noemer(&schaal.name)?;
            Some((schaal.name.clone(), noemer, schaal.inverse_factor()))
        })
        .collect();
    schalen.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    schalen
}

fn huidige(doc: &CadDocument) -> &str {
    &doc.header.current_annotation_scale
}

/// Elke schaal één keer. Met een sjabloon of ander werk komen vaak dubbele mee, zoals
/// `M_1:200` naast `NLCS_M_1:200`. De huidige blijft, en anders de naamreeks die de
/// tekening het meest gebruikt.
fn zonder_dubbele(doc: &CadDocument) -> Vec<(String, f64, f64)> {
    let voorvoegsel = |naam: &str| naam.rsplit_once("1:").map_or("", |(v, _)| v).to_string();
    let alle = eigen_schalen(doc);
    let mut reeksen: HashMap<String, usize> = HashMap::new();
    for (naam, ..) in &alle {
        *reeksen.entry(voorvoegsel(naam)).or_default() += 1;
    }
    let rang = |naam: &str| {
        let is_huidige = naam.eq_ignore_ascii_case(huidige(doc));
        (is_huidige, reeksen[&voorvoegsel(naam)])
    };
    let mut uit: Vec<(String, f64, f64)> = Vec::new();
    for schaal in alle {
        match uit.last_mut().filter(|vorige| vorige.1 == schaal.1) {
            Some(vorige) if rang(&schaal.0) > rang(&vorige.0) => *vorige = schaal,
            Some(_) => {}
            None => uit.push(schaal),
        }
    }
    uit
}

/// Wat 1 mm op papier is in een annotatieve stijl. De host vermenigvuldigt die met
/// de schaal zoals de tekening hem bewaart, en daar zijn twee soorten van: 1:200 als
/// 1 = 200 (oudere tekeningen) of in een tekening in meters als 1 = 0,2, met papier
/// in mm (`default_scale_unit_factor`, v2026.53).
pub(super) fn papier_per_mm(doc: &CadDocument, units: i16) -> f64 {
    let mm = if units == 6 { 0.001 } else { 1.0 };
    let schalen = eigen_schalen(doc);
    let schaal = schalen
        .iter()
        .find(|(naam, ..)| naam.eq_ignore_ascii_case(huidige(doc)))
        .or_else(|| schalen.first());
    match schaal {
        Some((_, noemer, factor)) => {
            let papier = mm * noemer / factor;
            // Afrondingsverschil weg, anders lijkt de stijl steeds gewijzigd.
            (papier * 1e9).round() / 1e9
        }
        // Dan maakt de host zijn eigen lijst, naar de eenheid van de tekening.
        None if units == 6 && doc.header.insertion_units == 6 => 1.0,
        None => mm,
    }
}

/// De hoogte van een tekst in het model. Een annotatieve stijl bewaart de hoogte op
/// papier; die gaat nog maal de schaal van de tekening.
pub(super) fn hoogte_in_model(doc: &CadDocument, stijl: &TekstStijl) -> f64 {
    let hoogte = stijl.in_tekening(doc).height_units();
    if !stijl.annotative {
        return hoogte;
    }
    let schaal = doc.objects.values().find_map(|object| match object {
        ObjectType::Scale(schaal) if schaal.name.eq_ignore_ascii_case(huidige(doc)) => {
            Some(schaal.inverse_factor())
        }
        _ => None,
    });
    hoogte * schaal.unwrap_or(1.0)
}

/// De keuzes, met de huidige schaal van de tekening gekozen.
fn keuzes(doc: &CadDocument) -> (Vec<String>, usize) {
    let mut namen: Vec<String> = zonder_dubbele(doc).into_iter().map(|s| s.0).collect();
    if namen.is_empty() {
        let vast = SCHAAL_UI.iter().filter(|(_, noemer)| noemer.is_some());
        namen = vast.map(|(naam, _)| naam.to_string()).collect();
    }
    let nu = huidige(doc);
    let plek = namen.iter().position(|naam| naam.eq_ignore_ascii_case(nu));
    let plek = plek.unwrap_or_else(|| {
        // Een schaal die niet als 1:N te lezen is, blijft wel zichtbaar.
        namen.insert(0, nu.to_string());
        0
    });
    (namen, plek)
}

/// Welke schaal erbij komt als iemand Annotatief kiest: zijn laatste vaste schaal,
/// maar alleen als de tekening nog op 1:1 staat. Anders heeft iemand hem al gekozen.
fn over_te_nemen(doc: &CadDocument, vast: f64) -> Option<String> {
    let nu = huidige(doc);
    if vast == 1.0 || !(nu.is_empty() || noemer(nu) == Some(1.0)) {
        return None;
    }
    let schalen = zonder_dubbele(doc);
    let gelijk = schalen.into_iter().find(|(_, noemer, _)| *noemer == vast);
    Some(gelijk.map_or_else(|| format!("1:{vast}"), |(naam, ..)| naam))
}

impl NlcsOpentoolPlugin {
    /// Het veld Annotatieschaal: alleen te zien als Schaal op Annotatief staat.
    pub(super) fn toon_annotatieschaal(state: &mut PluginState, host: &mut dyn HostApi) {
        let zichtbaar = Self::is_annotatief(state);
        let veld = |waarde| HashMap::from([(VELD.to_string(), waarde)]);
        if zichtbaar {
            let (options, selected_index) = keuzes(host.document());
            state.wizard.annotatieschaal = huidige(host.document()).to_string();
            host.update_panel(
                PANEL_ID,
                veld(DialogValue::ChoiceOptions {
                    options,
                    selected_index,
                }),
            );
        }
        host.update_panel(PANEL_ID, veld(DialogValue::Visible(zichtbaar)));
    }

    /// De gebruiker kan de schaal ook onderin het scherm wijzigen.
    pub(super) fn volg_annotatieschaal(state: &mut PluginState, host: &mut dyn HostApi) {
        if Self::is_annotatief(state) && state.wizard.annotatieschaal != huidige(host.document()) {
            Self::toon_annotatieschaal(state, host);
        }
    }

    /// Schaal is net op Annotatief gezet.
    pub(super) fn neem_annotatieschaal_over(state: &mut PluginState, host: &mut dyn HostApi) {
        let model = !matches!(
            host.system_variable("CTAB"),
            Some(HostSettingValue::Text(naam)) if naam != "Model"
        );
        let vast = SCHAAL_UI
            .get(state.wizard.vaste_schaal)
            .and_then(|(_, noemer)| noemer.as_ref()?.parse::<f64>().ok());
        if let Some(naam) = vast
            .filter(|_| model && Self::is_annotatief(state))
            .and_then(|vast| over_te_nemen(host.document(), vast))
        {
            Self::zet_annotatieschaal(state, host, &naam);
        }
    }

    pub(super) fn zet_annotatieschaal(state: &mut PluginState, host: &mut dyn HostApi, naam: &str) {
        let line = format!("ANNOSCALE {naam}");
        let fout = match host.run_command(CommandRequest::RunQuiet { line }) {
            Ok(uitkomst) => uitkomst.error,
            Err(err) => Some(err),
        };
        if let Some(err) = fout {
            let melding = format!("NLCS: de annotatieschaal is niet gewijzigd: {err}");
            Self::error(state, host, &melding);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acadrust::objects::Scale;

    fn tekening(units: i16, nu: &str, schalen: &[(&str, f64)]) -> CadDocument {
        let mut doc = CadDocument::new();
        doc.objects
            .retain(|_, o| !matches!(o, ObjectType::Scale(_)));
        doc.header.insertion_units = units;
        doc.header.current_annotation_scale = nu.to_string();
        for (naam, eenheden) in schalen {
            let mut schaal = Scale::new(naam, 1.0, *eenheden);
            schaal.handle = doc.allocate_handle();
            doc.objects.insert(schaal.handle, ObjectType::Scale(schaal));
        }
        doc
    }

    /// 2,5 mm op papier is bij 1:200 altijd 0,5 m in het model, hoe de tekening zijn
    /// schalen ook bewaart.
    #[test]
    fn hoogte_klopt_in_elke_tekening() {
        for (units, nu, factor) in [
            (6, "1:200", 0.2),
            (6, "1:200", 200.0),
            (6, "M_1:200", 0.2),
            (4, "1:200", 200.0),
        ] {
            let doc = tekening(units, nu, &[("1:1", factor / 200.0), (nu, factor)]);
            let in_model = 2.5 * papier_per_mm(&doc, units) * factor;
            let hoort = if units == 6 { 0.5 } else { 500.0 };
            assert!((in_model - hoort).abs() < 1e-9, "{units} {nu} {factor}");
            let stijl = tekst_stijl_voor(units, 0, 1, false).unwrap();
            assert!((hoogte_in_model(&doc, &stijl) - hoort).abs() < 1e-9);
        }
        // Zonder eigen schalen maakt de host ze, naar de eenheid van de tekening.
        assert_eq!(papier_per_mm(&tekening(6, "1:1", &[]), 6), 1.0);
        assert_eq!(papier_per_mm(&tekening(0, "1:1", &[]), 6), 0.001);
        assert_eq!(papier_per_mm(&tekening(4, "1:1", &[]), 4), 1.0);
    }

    #[test]
    fn noemer_uit_de_naam() {
        for (naam, goed) in [
            ("1:200", Some(200.0)),
            ("M_1:200", Some(200.0)),
            ("2:1", None),
            ("11:200", None),
            ("1:200 m", None),
            ("1/8\" = 1'-0\"", None),
        ] {
            assert_eq!(noemer(naam), goed, "{naam}");
        }
    }

    /// Een schaal die de tekening al heeft, blijft staan.
    #[test]
    fn neemt_de_vaste_schaal_alleen_over_van_een_op_een() {
        let eigen = [("M_1:1", 0.001), ("M_1:200", 0.2)];
        let naam = |nu, schalen: &[_]| over_te_nemen(&tekening(6, nu, schalen), 200.0);
        assert_eq!(naam("M_1:1", &eigen).as_deref(), Some("M_1:200"));
        assert_eq!(naam("1:1", &[]).as_deref(), Some("1:200"));
        assert_eq!(naam("1:500", &[]), None);
        assert_eq!(over_te_nemen(&tekening(6, "1:1", &[]), 1.0), None);
    }

    #[test]
    fn keuzelijst_toont_de_schalen_van_de_tekening() {
        let eigen = [("M_1:500", 0.5), ("M_1:200", 0.2), ("2:1", 0.0005)];
        let (namen, plek) = keuzes(&tekening(6, "M_1:500", &eigen));
        assert_eq!((namen, plek), (vec!["M_1:200".into(), "M_1:500".into()], 1));
        let (namen, plek) = keuzes(&tekening(6, "1:200", &[]));
        assert_eq!(namen[plek], "1:200");
        assert!(namen.len() > 10 && !namen.contains(&"Annotatief".to_string()));
    }

    /// Zoals in een echte tekening, met drie naamreeksen door elkaar.
    #[test]
    fn elke_schaal_staat_een_keer_in_de_lijst() {
        let eigen = [
            ("M_1:200", 0.2),
            ("M_1:500", 0.5),
            ("M_1:1000", 1.0),
            ("NLCS_M_1:200", 0.2),
            ("1:1000", 1.0),
        ];
        let lijst = |nu| keuzes(&tekening(6, nu, &eigen));
        let (namen, plek) = lijst("M_1:200");
        assert_eq!(
            (namen.join(" "), plek),
            ("M_1:200 M_1:500 M_1:1000".into(), 0)
        );
        // De huidige schaal blijft altijd te zien.
        let (namen, plek) = lijst("NLCS_M_1:200");
        assert_eq!(
            (namen.join(" "), plek),
            ("NLCS_M_1:200 M_1:500 M_1:1000".into(), 0)
        );
    }
}
