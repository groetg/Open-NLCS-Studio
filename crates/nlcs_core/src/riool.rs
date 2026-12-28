//! Van de rioolgegevens van PDOK (GWSW, Stichting RIONED) naar de NLCS, en de
//! 3D-vorm van leidingen en putten. Soorten zijn de namen uit het GWSW, zonder
//! het webadres ervoor.

use std::collections::HashMap;

/// Leidingen en putten staan in de NLCS per stelsel, als eerste deel van de naam.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stelsel {
    // Van minst naar meest bepalend: bij een put met een gemengd riool en een
    // hemelwaterriool telt het gemengde.
    Overig,
    Drainage,
    Pers,
    Vacuum,
    Itr,
    Hwa,
    Dwa,
    Gwa,
}

impl Stelsel {
    pub fn naam(self) -> &'static str {
        match self {
            Stelsel::Overig => "OVERIG",
            Stelsel::Drainage => "DRAINAGE",
            Stelsel::Pers => "PERSLEIDING",
            Stelsel::Vacuum => "VACUUMLEIDING",
            Stelsel::Itr => "ITR",
            Stelsel::Hwa => "HWA",
            Stelsel::Dwa => "DWA",
            Stelsel::Gwa => "GWA",
        }
    }

    /// Omgekeerd van `naam`; een onbekende naam is `Overig`.
    pub fn van_naam(naam: &str) -> Self {
        [
            Stelsel::Drainage,
            Stelsel::Pers,
            Stelsel::Vacuum,
            Stelsel::Itr,
            Stelsel::Hwa,
            Stelsel::Dwa,
            Stelsel::Gwa,
        ]
        .into_iter()
        .find(|stelsel| stelsel.naam() == naam)
        .unwrap_or(Stelsel::Overig)
    }

    /// Uit de soort van de leiding, en anders uit het soort stelsel. "Rioolstelsel"
    /// zegt niets: daar kan alles in zitten.
    pub fn van(soort: &str, stelseltype: &str) -> Self {
        match soort {
            "GemengdRiool" => return Stelsel::Gwa,
            "Vuilwaterriool" => return Stelsel::Dwa,
            "Hemelwaterriool" => return Stelsel::Hwa,
            "Infiltratieriool" | "DIT_riool" | "DT_riool" | "IT_riool" => return Stelsel::Itr,
            "Drain" => return Stelsel::Drainage,
            "Persleiding" | "Drukleiding" | "Luchtpersleiding" => return Stelsel::Pers,
            "Vacuumleiding" => return Stelsel::Vacuum,
            _ => {}
        }
        for (deel, stelsel) in [
            ("Gemengd", Stelsel::Gwa),
            ("Vuilwater", Stelsel::Dwa),
            ("Hemelwater", Stelsel::Hwa),
            ("Infiltratie", Stelsel::Itr),
            ("Drainage", Stelsel::Drainage),
            ("Mechanisch", Stelsel::Pers),
        ] {
            if stelseltype.contains(deel) {
                return stelsel;
            }
        }
        Stelsel::Overig
    }
}

/// De objecten in hoofdgroep RI voor een leiding, van precies naar algemeen. De
/// NLCS heeft niet elk materiaal bij elk stelsel; het eerste dat bestaat, geldt.
pub fn leiding(soort: &str, stelsel: Stelsel, materiaal: &str) -> Vec<String> {
    let s = stelsel.naam();
    let (basis, met_materiaal) = match soort {
        "Drain" => ("DRAINAGE_DRAIN".to_string(), true),
        "Duiker" => ("OVERIG_DUIKER".to_string(), false),
        "Overstortleiding" => ("OVERIG_OVERSTORTLEIDING".to_string(), false),
        "Bergbezinkleiding" => ("OVERIG_BERGBEZINKLEIDING".to_string(), false),
        "Bergingsleiding" => ("OVERIG_BERGINGSLEIDING".to_string(), false),
        "Lijngoot" => ("HWA_GOOT_LIJNGOOT".to_string(), false),
        "Goot" | "Molgoot" => ("HWA_GOOT".to_string(), false),
        // Waar een kolk op loost staat er niet bij.
        "Kolkaansluitleiding" => ("HWA_KOLKAANSLUITLEIDING".to_string(), true),
        "Perceelaansluitleiding" => (format!("{s}_PERCEELAANSLUITLEIDING"), true),
        "Mantelbuis" => (format!("{s}_MANTELBUIS"), false),
        "LozeLeiding" => (format!("{s}_LOZELEIDING"), false),
        "Uitlegger" => (format!("{s}_LOZELEIDING_UITLEGGER"), false),
        "Zinker" if matches!(stelsel, Stelsel::Pers | Stelsel::Vacuum) => {
            (format!("{s}_ZINKER"), false)
        }
        "Zinker" => (format!("{s}_RIOOLLEIDING_ZINKER"), false),
        "Transportrioolleiding" => (format!("{s}_TRANSPORTLEIDING"), true),
        _ if matches!(stelsel, Stelsel::Pers | Stelsel::Vacuum) => (s.to_string(), false),
        _ => (format!("{s}_RIOOLLEIDING"), true),
    };
    let mut uit = Vec::new();
    if let Some(materiaal) = nlcs_materiaal(materiaal).filter(|_| met_materiaal) {
        uit.push(format!("{basis}_{materiaal}"));
    }
    uit.push(basis);
    uit.push(format!("{s}_RIOOLLEIDING"));
    uit.push(s.to_string());
    uit.push("OVERIG_RIOOLLEIDING".to_string());
    uit
}

fn nlcs_materiaal(materiaal: &str) -> Option<&'static str> {
    let klein = materiaal.to_ascii_lowercase();
    Some(match klein.as_str() {
        _ if klein.contains("beton") => "BETON",
        "pvc" | "ultrarib" => "PVC",
        "pe" | "hdpe" | "hpe" => "PE",
        "gres" => "GRES",
        "gvk" => "GVK",
        "polypropyleen" | "polypropeen" | "pp" => "PP",
        _ => return None,
    })
}

/// De objecten in hoofdgroep RI voor een punt, van precies naar algemeen, en het
/// symbool.
pub fn punt(soort: &str, stelsel: Stelsel) -> (Vec<String>, &'static str) {
    let s = stelsel.naam();
    let put = match stelsel {
        Stelsel::Gwa => "SRI-PUT_GWA-SO",
        Stelsel::Dwa => "SRI-PUT_DWA-SO",
        Stelsel::Hwa => "SRI-PUT_HWA-SO",
        Stelsel::Itr => "SRI-PUT_ITR-SO",
        Stelsel::Drainage => "SRI-PUT_DRAIN-SO",
        Stelsel::Pers => "SRI-PUT_PERS-SO",
        Stelsel::Vacuum => "SRI-PUT_VACUUM-SO",
        Stelsel::Overig => "SRI-PUT_INSPECTIE-SO",
    };
    let (deel, symbool) = match soort {
        "Kolk" => return (vec!["HWA_KOLK".to_string()], "SRI-KOLK-SO"),
        "Straatkolk" => {
            return (
                vec!["HWA_KOLK_STRAATKOLK".to_string()],
                "SRI-KOLK_STRAAT-SO",
            );
        }
        "Trottoirkolk" => {
            return (
                vec!["HWA_KOLK_TROTTOIRKOLK".to_string()],
                "SRI-KOLK_TROTTOIR-SO",
            );
        }
        "Uitlaatconstructie" => (
            "UITLAATCONSTRUCTIE",
            "SRI-UITLAATCONSTRUCTIE_UITSTROOMVOORZIENING-SO",
        ),
        "Rioolgemaal" | "Gemaal" | "Tunnelgemaal" => {
            return (vec!["PERSLEIDING_GEMAAL".to_string()], "SRI-GEMAAL-SO");
        }
        "Pompunit" | "Pompput" => ("RIOOLPUT_POMPPUT", "SRI-PUT_POMPPUT-SO"),
        "BlindePut" => ("RIOOLPUT_BLINDEPUT", "SRI-PUT_BLINDEPUT-SO"),
        "Kruisingsput" => ("RIOOLPUT_KRUISINGSPUT", "SRI-PUT_KRUISPUT-SO"),
        "Stuwput" => ("RIOOLPUT_STUWPUT", "SRI-PUT_STUWPUT-SO"),
        "Valput" => ("RIOOLPUT_VALPUT", "SRI-PUT_VALPUT-SO"),
        "Zinkerput" => ("RIOOLPUT_ZINKERPUT", put),
        "Lozingsput" => ("RIOOLPUT_LOZINGSPUT", put),
        "VerdektePut" => ("RIOOLPUT_VERDEKTEPUT", put),
        _ if soort.ends_with("verstortput") => ("RIOOLPUT_OVERSTORTPUT", "SRI-PUT_OVERSTORT-SO"),
        _ if soort.contains("ergbezinkbassin") => ("RESERVOIR_BERGBEZINKBASIN", "SRI-TANK-SO"),
        _ if stelsel == Stelsel::Drainage => ("PUT_DRAINAGEPUT", put),
        _ if stelsel == Stelsel::Overig => ("RIOOLPUT_INSPECTIE", put),
        _ => ("RIOOLPUT_INSPECTIEPUT", put),
    };
    let algemeen = if stelsel == Stelsel::Drainage {
        "PUT"
    } else {
        "RIOOLPUT"
    };
    let objecten = vec![
        format!("{s}_{deel}"),
        format!("{s}_{algemeen}"),
        "OVERIG_RIOOLPUT".to_string(),
    ];
    (objecten, symbool)
}

/// Geen hoogte: niet ingevuld, of precies 0 omdat er niets bekend was.
pub fn hoogte(waarde: Option<f64>) -> Option<f64> {
    waarde.filter(|h| h.is_finite() && *h != 0.0)
}

/// Per putplek het meest bepalende stelsel van de leidingen die er aansluiten,
/// en de laagste binnenonderkant van een buis.
#[derive(Default)]
pub struct Aansluitingen(HashMap<[i64; 2], (Option<Stelsel>, Option<f64>)>);

impl Aansluitingen {
    /// Op centimeters; bij PDOK eindigt een leiding precies in de put.
    fn plek(punt: [f64; 2]) -> [i64; 2] {
        punt.map(|w| (w * 100.0).round() as i64)
    }

    pub fn voeg_toe(&mut self, punt: [f64; 2], stelsel: Stelsel, bob: Option<f64>) {
        let plek = self.0.entry(Self::plek(punt)).or_default();
        plek.0 = plek.0.max(Some(stelsel));
        plek.1 = match (plek.1, bob) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
    }

    pub fn stelsel(&self, punt: [f64; 2]) -> Option<Stelsel> {
        self.0.get(&Self::plek(punt))?.0
    }

    pub fn bodem(&self, punt: [f64; 2]) -> Option<f64> {
        self.0.get(&Self::plek(punt))?.1
    }
}

/// Een veelvlak in meters. De zijden zijn naar buiten gericht.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lichaam {
    pub punten: Vec<[f64; 3]>,
    pub vlakken: Vec<Vec<usize>>,
}

/// Zoveel zijden heeft een ronde buis.
const ZIJDEN: usize = 16;

/// De omtrek van een buis: opzij en omhoog vanaf de binnenonderkant, linksom.
/// Maten in meters; `wand` is de wanddikte.
fn doorsnede(vorm: &str, breedte: f64, hoogte: f64, wand: f64) -> Vec<[f64; 2]> {
    let vorm = vorm.to_ascii_lowercase();
    let (b, h) = (breedte + 2.0 * wand, hoogte + 2.0 * wand);
    if vorm.contains("recht") || vorm.contains("vierkant") {
        return [[0.0, 0.0], [b, 0.0], [b, h], [0.0, h]]
            .map(|[x, z]| [x - b / 2.0, z - wand])
            .to_vec();
    }
    (0..ZIJDEN)
        .map(|i| {
            let hoek = std::f64::consts::TAU * (i as f64 + 0.5) / ZIJDEN as f64;
            let (z, x) = hoek.sin_cos();
            // Een ei heeft het breedste punt op twee derde en is onderin smal.
            let (midden, smal) = if vorm.contains("ei") && h > b {
                let onderin = (-z).max(0.0);
                (h * 2.0 / 3.0, 1.0 - 0.25 * onderin)
            } else {
                (h / 2.0, 1.0)
            };
            let omhoog = if z < 0.0 { midden } else { h - midden };
            [x * b / 2.0 * smal, midden + z * omhoog - wand]
        })
        .collect()
}

/// De maten van een leiding zoals het GWSW ze geeft, in millimeters.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Maat {
    pub vorm: String,
    pub breedte: f64,
    pub hoogte: f64,
    pub wand: f64,
}

impl Maat {
    /// Breedte en hoogte. Vaak is maar één van beide ingevuld.
    pub fn binnenmaat(&self) -> Option<(f64, f64)> {
        let goed = |maat: f64| (maat >= 20.0).then_some(maat);
        let (b, h) = (goed(self.breedte), goed(self.hoogte));
        Some((b.or(h)?, h.or(b)?))
    }

    /// Bijvoorbeeld "400" of "400x600".
    pub fn tekst(&self) -> Option<String> {
        let (b, h) = self.binnenmaat()?;
        Some(if (b - h).abs() < 0.5 {
            format!("{b:.0}")
        } else {
            format!("{b:.0}x{h:.0}")
        })
    }
}

fn afstand(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// Een buis langs een lijn, met de binnenonderkant op `van` aan het begin en op
/// `tot` aan het eind.
pub fn buis(lijn: &[[f64; 2]], [van, tot]: [f64; 2], maat: &Maat) -> Option<Lichaam> {
    let (breedte, hoogte) = maat.binnenmaat()?;
    let mut lijn = lijn.to_vec();
    lijn.dedup_by(|a, b| afstand(*a, *b) < 1e-4);
    let totaal: f64 = lijn.windows(2).map(|z| afstand(z[0], z[1])).sum();
    if lijn.len() < 2 {
        return None;
    }
    // Buiten een redelijke wanddikte is het een invoerfout.
    let wand = Some(maat.wand).filter(|w| (1.0..=500.0).contains(w));
    let rand = doorsnede(
        &maat.vorm,
        breedte / 1000.0,
        hoogte / 1000.0,
        wand.unwrap_or(0.0) / 1000.0,
    );
    let richtingen: Vec<[f64; 2]> = lijn
        .windows(2)
        .map(|z| {
            let lengte = afstand(z[0], z[1]);
            [(z[1][0] - z[0][0]) / lengte, (z[1][1] - z[0][1]) / lengte]
        })
        .collect();
    let mut lichaam = Lichaam::default();
    let mut langs = 0.0;
    for (i, [x, y]) in lijn.iter().copied().enumerate() {
        if i > 0 {
            langs += afstand(lijn[i - 1], lijn[i]);
        }
        let voor = richtingen[i.saturating_sub(1)];
        let na = richtingen[i.min(richtingen.len() - 1)];
        // In een knik staat de doorsnede op de bissectrice, iets breder.
        let som = [voor[0] + na[0], voor[1] + na[1]];
        let maat = som[0].hypot(som[1]);
        let (dx, dy, breder) = if maat < 0.5 {
            (na[0], na[1], 1.0)
        } else {
            (som[0] / maat, som[1] / maat, 2.0 / maat)
        };
        let bob = van + (tot - van) * langs / totaal;
        lichaam.punten.extend(
            rand.iter()
                .map(|[u, v]| [x + dy * u * breder, y - dx * u * breder, bob + v]),
        );
    }
    let (n, ringen) = (rand.len(), lijn.len());
    for r in 0..ringen - 1 {
        for i in 0..n {
            let j = (i + 1) % n;
            let (a, b) = (r * n, (r + 1) * n);
            lichaam.vlakken.push(vec![a + i, b + i, b + j, a + j]);
        }
    }
    lichaam.vlakken.push((0..n).collect());
    lichaam
        .vlakken
        .push((0..n).rev().map(|i| (ringen - 1) * n + i).collect());
    Some(lichaam)
}

/// Een put van `onder` tot `boven`; `breedte` en `lengte` in millimeters. Een
/// rechthoekige put draait mee met `richting`. `None` bij een onzinnige maat.
pub fn put(
    [x, y]: [f64; 2],
    onder: f64,
    boven: f64,
    maat: [f64; 2],
    vorm: &str,
    richting: f64,
) -> Option<Lichaam> {
    let geldig = maat.iter().all(|m| (200.0..=20_000.0).contains(m));
    if !geldig || !(0.1..=30.0).contains(&(boven - onder)) {
        return None;
    }
    let [b, l] = maat.map(|m| m / 2000.0);
    let vorm = vorm.to_ascii_lowercase();
    let rand: Vec<[f64; 2]> = if vorm.contains("recht") || vorm.contains("vierkant") {
        let (sin, cos) = richting.sin_cos();
        [[-l, -b], [l, -b], [l, b], [-l, b]]
            .map(|[u, v]| [x + u * cos - v * sin, y + u * sin + v * cos])
            .to_vec()
    } else {
        (0..ZIJDEN)
            .map(|i| {
                let hoek = std::f64::consts::TAU * i as f64 / ZIJDEN as f64;
                [x + l * hoek.cos(), y + b * hoek.sin()]
            })
            .collect()
    };
    let n = rand.len();
    let mut lichaam = Lichaam::default();
    for z in [onder, boven] {
        lichaam.punten.extend(rand.iter().map(|[x, y]| [*x, *y, z]));
    }
    for i in 0..n {
        let j = (i + 1) % n;
        lichaam.vlakken.push(vec![i, j, n + j, n + i]);
    }
    lichaam.vlakken.push((0..n).rev().collect());
    lichaam.vlakken.push((n..2 * n).collect());
    Some(lichaam)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// De inhoud; negatief als de zijden naar binnen wijzen.
    fn inhoud(l: &Lichaam) -> f64 {
        l.vlakken
            .iter()
            .flat_map(|v| (1..v.len() - 1).map(move |i| [v[0], v[i], v[i + 1]]))
            .map(|drie| {
                let o = l.punten[0];
                let [a, b, c] = drie.map(|i| [0, 1, 2].map(|k| l.punten[i][k] - o[k]));
                (a[0] * (b[1] * c[2] - b[2] * c[1])
                    + a[1] * (b[2] * c[0] - b[0] * c[2])
                    + a[2] * (b[0] * c[1] - b[1] * c[0]))
                    / 6.0
            })
            .sum()
    }

    #[test]
    fn leiding_en_put_naar_de_nlcs() {
        let eerste = |soort, stelseltype, materiaal| {
            leiding(soort, Stelsel::van(soort, stelseltype), materiaal)[0].clone()
        };
        assert_eq!(
            eerste("GemengdRiool", "", "beton_gewapend"),
            "GWA_RIOOLLEIDING_BETON"
        );
        assert_eq!(
            eerste("Hemelwaterriool", "Rioolstelsel", "PVC"),
            "HWA_RIOOLLEIDING_PVC"
        );
        assert_eq!(eerste("Drukleiding", "", "HDPE"), "PERSLEIDING");
        assert_eq!(
            eerste("Leidingsegment", "Vuilwaterstelsel", ""),
            "DWA_RIOOLLEIDING"
        );
        assert_eq!(eerste("Duiker", "Duikerstelsel", "Beton"), "OVERIG_DUIKER");
        let (objecten, symbool) = punt("Inspectieput", Stelsel::Dwa);
        assert_eq!(objecten[0], "DWA_RIOOLPUT_INSPECTIEPUT");
        assert_eq!(symbool, "SRI-PUT_DWA-SO");
        assert_eq!(
            punt("ExterneOverstortput", Stelsel::Gwa).1,
            "SRI-PUT_OVERSTORT-SO"
        );
    }

    #[test]
    fn put_krijgt_stelsel_en_bodem_van_de_leidingen() {
        let mut a = Aansluitingen::default();
        a.voeg_toe([10.0, 5.0], Stelsel::Hwa, Some(1.2));
        a.voeg_toe([10.001, 5.0], Stelsel::Gwa, None);
        a.voeg_toe([10.0, 5.0], Stelsel::Overig, Some(0.8));
        assert_eq!(a.stelsel([10.0, 5.0]), Some(Stelsel::Gwa));
        assert_eq!(a.bodem([10.0, 5.0]), Some(0.8));
        assert_eq!(a.stelsel([11.0, 5.0]), None);
    }

    fn maat(vorm: &str, breedte: f64, hoogte: f64, wand: f64) -> Maat {
        Maat {
            vorm: vorm.to_string(),
            breedte,
            hoogte,
            wand,
        }
    }

    #[test]
    fn buis_ligt_op_de_bob() {
        let lijn = [[0.0, 0.0], [10.0, 0.0]];
        let rond = buis(&lijn, [1.0, 0.5], &maat("Rond", 400.0, 0.0, 0.0)).unwrap();
        let laagste = |x: f64, l: &Lichaam| {
            let hier = l.punten.iter().filter(|p| (p[0] - x).abs() < 1e-9);
            hier.map(|p| p[2]).fold(f64::INFINITY, f64::min)
        };
        assert!((laagste(0.0, &rond) - 1.0).abs() < 0.01);
        assert!((laagste(10.0, &rond) - 0.5).abs() < 0.01);
        // Een zestienhoek is iets kleiner dan de cirkel.
        let cirkel = std::f64::consts::PI * 0.04 * 10.0;
        assert!((0.96..1.0).contains(&(inhoud(&rond) / cirkel)));

        let recht = buis(&lijn, [1.0, 1.0], &maat("Rechthoekig", 800.0, 500.0, 100.0)).unwrap();
        assert!((inhoud(&recht) - 7.0).abs() < 1e-9);
        assert!((laagste(0.0, &recht) - 0.9).abs() < 1e-9);
        let ei = buis(&lijn, [0.0, 0.0], &maat("eivorm", 400.0, 600.0, 0.0)).unwrap();
        assert!(inhoud(&ei) > 1.5 && inhoud(&ei) < 2.4);
    }

    #[test]
    fn buis_met_knik_houdt_zijn_breedte() {
        let lijn = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
        let l = buis(&lijn, [0.0, 0.0], &maat("Rechthoekig", 1000.0, 1000.0, 0.0)).unwrap();
        assert!((inhoud(&l) - 20.0).abs() < 1e-9, "{}", inhoud(&l));
        assert!(buis(&lijn[..1], [0.0, 0.0], &maat("Rond", 400.0, 0.0, 0.0)).is_none());
        assert!(buis(&lijn, [0.0, 0.0], &maat("Rond", 0.0, 0.0, 0.0)).is_none());
    }

    #[test]
    fn put_alleen_met_een_bruikbare_maat() {
        let l = put([5.0, 5.0], -1.0, 1.0, [800.0, 1000.0], "Rechthoekig", 0.3).unwrap();
        assert!((inhoud(&l) - 1.6).abs() < 1e-9);
        assert!(put([5.0, 5.0], -1.0, 1.0, [1.0, 1.0], "Rond", 0.0).is_none());
        assert!(put([5.0, 5.0], 1.0, 1.0, [800.0, 800.0], "Rond", 0.0).is_none());
        assert_eq!(maat("Rond", 400.0, 400.0, 0.0).tekst().unwrap(), "400");
        assert_eq!(maat("ei", 400.0, 600.0, 0.0).tekst().unwrap(), "400x600");
        assert_eq!(hoogte(Some(0.0)), None);
    }
}
