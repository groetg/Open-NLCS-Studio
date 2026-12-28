//! Kantopsluitingen afleiden uit de BGT. Die kent geen banden, maar tussen een
//! trottoir en een rijweg, drempel, groen of erf ligt er altijd een, net als langs
//! parkeervakken en fietspaden (`met_band`). De vlakken van de BGT sluiten op de millimeter aan, dus de gedeelde rand is de band.

use std::collections::{HashMap, HashSet};

/// Wat voor vlak er aan een kant van de band ligt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kant {
    Trottoir,
    Fietspad,
    Parkeervak,
    /// Rijweg, drempel, groen of erf.
    Overig,
}

/// De regels van Guido: tussen welke vlakken een kantopsluiting ligt. Een inrit
/// hoort er bewust niet bij.
fn met_band(langs: Kant, buur: Kant) -> bool {
    match langs {
        Kant::Trottoir => buur != Kant::Trottoir,
        Kant::Fietspad => buur == Kant::Parkeervak,
        Kant::Parkeervak | Kant::Overig => false,
    }
}

/// `materiaal` is het fysiek voorkomen. `None` als er bij dit vlak geen
/// kantopsluiting hoort.
pub fn kant(collectie: &str, soort: &str, plus: &str, materiaal: &str) -> Option<Kant> {
    match collectie {
        "wegdeel" if plus == "verkeersdrempel" || soort.starts_with("rijbaan") => {
            Some(Kant::Overig)
        }
        "wegdeel" => match soort {
            "voetpad" => Some(Kant::Trottoir),
            "fietspad" => Some(Kant::Fietspad),
            "parkeervlak" => Some(Kant::Parkeervak),
            _ => None,
        },
        "begroeidterreindeel" => Some(Kant::Overig),
        "ondersteunendwegdeel" if materiaal == "groenvoorziening" => Some(Kant::Overig),
        "onbegroeidterreindeel" if soort == "erf" => Some(Kant::Overig),
        _ => None,
    }
}

/// Een gesloten rand van een vlak, in meters.
#[derive(Debug, Clone, PartialEq)]
pub struct Rand {
    pub kant: Kant,
    /// Een weg op een brug grenst niet aan het groen eronder.
    pub hoogteligging: i32,
    pub punten: Vec<[f64; 2]>,
}

type Punt = [f64; 2];
/// De zijden van alle buren per hoogteligging en vak van de kaart.
type Zijden = HashMap<(i32, i64, i64), Vec<(Kant, Punt, Punt)>>;

/// Zo ver mogen twee randen uit elkaar liggen om dezelfde te zijn.
const SPELING: f64 = 0.02;
/// Een korter stukje is een hoek die elkaar raakt, geen gedeelde rand.
const KORTSTE: f64 = 0.05;
const VAK: f64 = 5.0;

fn zijden(punten: &[Punt]) -> impl Iterator<Item = (Punt, Punt)> + '_ {
    (0..punten.len())
        .map(|i| (punten[i], punten[(i + 1) % punten.len()]))
        .filter(|(a, b)| afstand(*a, *b) > 1e-6)
}

fn afstand(a: Punt, b: Punt) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn vakken(a: Punt, b: Punt) -> impl Iterator<Item = (i64, i64)> {
    let vak = |waarde: f64| (waarde / VAK).floor() as i64;
    let bereik = move |i: usize| vak(a[i].min(b[i]) - SPELING)..=vak(a[i].max(b[i]) + SPELING);
    bereik(0).flat_map(move |x| bereik(1).map(move |y| (x, y)))
}

/// Welk deel van `a`-`b` samenvalt met `c`-`d`, in meters vanaf `a`.
fn overlap((a, b): (Punt, Punt), (c, d): (Punt, Punt)) -> Option<(f64, f64)> {
    let lengte = afstand(a, b);
    let richting = [(b[0] - a[0]) / lengte, (b[1] - a[1]) / lengte];
    let langs = |p: Punt| {
        let [x, y] = [p[0] - a[0], p[1] - a[1]];
        let opzij = (y * richting[0] - x * richting[1]).abs();
        (opzij <= SPELING).then_some(x * richting[0] + y * richting[1])
    };
    let (c, d) = (langs(c)?, langs(d)?);
    let (van, tot) = (c.min(d).max(0.0), c.max(d).min(lengte));
    // Een heel korte zijde telt mee als hij helemaal gedeeld is.
    (tot - van > SPELING || tot - van > 0.9 * lengte).then_some((van, tot))
}

/// De lijnen waar twee vlakken met een band ertussen aan elkaar grenzen. Bij een
/// gesloten lijn is het laatste punt gelijk aan het eerste.
pub fn kantopsluitingen(randen: &[Rand]) -> Vec<Vec<Punt>> {
    let mut buren = Zijden::new();
    for rand in randen.iter().filter(|r| r.kant != Kant::Trottoir) {
        for (a, b) in zijden(&rand.punten) {
            for (x, y) in vakken(a, b) {
                let vak = buren.entry((rand.hoogteligging, x, y)).or_default();
                vak.push((rand.kant, a, b));
            }
        }
    }
    let mut uit = Vec::new();
    // Een gebied dat twee keer gedownload is, geeft toch maar één lijn.
    let mut gehad = HashSet::new();
    for rand in randen {
        let mut lijnen: Vec<Vec<Punt>> = Vec::new();
        for (a, b) in zijden(&rand.punten) {
            let lengte = afstand(a, b);
            let mut delen: Vec<(f64, f64)> = vakken(a, b)
                .filter_map(|(x, y)| buren.get(&(rand.hoogteligging, x, y)))
                .flatten()
                .filter(|(buur, ..)| met_band(rand.kant, *buur))
                .filter_map(|(_, c, d)| overlap((a, b), (*c, *d)))
                .collect();
            delen.sort_by(|p, q| p.0.total_cmp(&q.0));
            let mut samen: Vec<(f64, f64)> = Vec::new();
            for (van, tot) in delen {
                match samen.last_mut() {
                    Some(vorige) if van <= vorige.1 + SPELING => vorige.1 = vorige.1.max(tot),
                    _ => samen.push((van, tot)),
                }
            }
            for (van, tot) in samen {
                // Bijna op een hoekpunt is op het hoekpunt.
                let punt = |t: f64| {
                    if t < SPELING {
                        a
                    } else if t > lengte - SPELING {
                        b
                    } else {
                        [0, 1].map(|i| a[i] + (b[i] - a[i]) * t / lengte)
                    }
                };
                let (p, q) = if lengte <= 2.0 * SPELING {
                    (a, b)
                } else {
                    (punt(van), punt(tot))
                };
                let sleutel = |p: Punt| p.map(|w| (w * 1000.0).round() as i64);
                let (k, l) = (sleutel(p), sleutel(q));
                if k == l || !gehad.insert((k.min(l), k.max(l))) {
                    continue;
                }
                match lijnen.last_mut() {
                    Some(lijn) if lijn.last() == Some(&p) => lijn.push(q),
                    _ => lijnen.push(vec![p, q]),
                }
            }
        }
        // De rand is gesloten: het laatste stuk kan op het eerste aansluiten.
        if lijnen.len() > 1 && lijnen.last().and_then(|l| l.last()) == lijnen[0].first() {
            let eerste = lijnen.remove(0);
            if let Some(laatste) = lijnen.last_mut() {
                laatste.extend(eerste.into_iter().skip(1));
            }
        }
        uit.extend(lijnen.into_iter().filter(|lijn| {
            let lengte: f64 = lijn.windows(2).map(|z| afstand(z[0], z[1])).sum();
            lengte > KORTSTE
        }));
    }
    uit
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rechthoek(kant: Kant, [x0, y0, x1, y1]: [f64; 4]) -> Rand {
        Rand {
            kant,
            hoogteligging: 0,
            punten: vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
        }
    }

    #[test]
    fn vlakken_uit_de_bgt() {
        let trottoir = Some(Kant::Trottoir);
        let buur = Some(Kant::Overig);
        for (collectie, soort, plus, materiaal, goed) in [
            ("wegdeel", "voetpad", "", "open verharding", trottoir),
            (
                "wegdeel",
                "rijbaan lokale weg",
                "",
                "gesloten verharding",
                buur,
            ),
            ("wegdeel", "rijbaan lokale weg", "verkeersdrempel", "", buur),
            ("wegdeel", "inrit", "", "open verharding", None),
            ("wegdeel", "fietspad", "", "", Some(Kant::Fietspad)),
            ("wegdeel", "parkeervlak", "", "", Some(Kant::Parkeervak)),
            ("begroeidterreindeel", "groenvoorziening", "", "", buur),
            ("ondersteunendwegdeel", "berm", "", "groenvoorziening", buur),
            ("ondersteunendwegdeel", "berm", "", "open verharding", None),
            ("onbegroeidterreindeel", "erf", "", "erf", buur),
            ("onbegroeidterreindeel", "zand", "", "zand", None),
            ("pand", "", "", "", None),
        ] {
            assert_eq!(kant(collectie, soort, plus, materiaal), goed, "{soort}");
        }
    }

    /// Een trottoir met onder de rijweg in twee delen, links groen en boven niets.
    #[test]
    fn gedeelde_rand_wordt_een_doorgaande_lijn() {
        let trottoir = rechthoek(Kant::Trottoir, [0.0, 0.0, 20.0, 2.0]);
        let randen = [
            trottoir.clone(),
            rechthoek(Kant::Overig, [-5.0, -6.0, 8.0, 0.0]),
            rechthoek(Kant::Overig, [8.0, -6.0, 15.0, 0.0]),
            rechthoek(Kant::Overig, [-9.0, 0.0, 0.0, 2.0]),
            trottoir,
        ];
        let lijnen = kantopsluitingen(&randen);
        assert_eq!(lijnen, [vec![[0.0, 2.0], [0.0, 0.0], [15.0, 0.0]]]);
    }

    /// Elk tweetal vlakken naast elkaar, in beide volgordes.
    #[test]
    fn welke_vlakken_een_band_krijgen() {
        use Kant::{Fietspad, Overig, Parkeervak, Trottoir};
        for (een, ander, goed) in [
            (Trottoir, Overig, 1),
            (Trottoir, Parkeervak, 1),
            (Trottoir, Fietspad, 1),
            (Fietspad, Parkeervak, 1),
            (Fietspad, Overig, 0),
            (Parkeervak, Overig, 0),
            (Trottoir, Trottoir, 0),
        ] {
            for (onder, boven) in [(een, ander), (ander, een)] {
                let lijnen = kantopsluitingen(&[
                    rechthoek(onder, [0.0, 0.0, 9.0, 2.0]),
                    rechthoek(boven, [0.0, 2.0, 9.0, 5.0]),
                ]);
                assert_eq!(lijnen.len(), goed, "{onder:?} en {boven:?}");
            }
        }
    }

    #[test]
    fn een_eiland_geeft_een_gesloten_lijn() {
        let vlak = [0.0, 0.0, 20.0, 2.0];
        let lijnen = kantopsluitingen(&[
            rechthoek(Kant::Trottoir, vlak),
            rechthoek(Kant::Overig, vlak),
        ]);
        assert_eq!(lijnen.len(), 1);
        assert_eq!((lijnen[0].len(), lijnen[0][0]), (5, lijnen[0][4]));
    }

    #[test]
    fn geen_lijn_bij_een_hoekpunt_of_op_een_brug() {
        let trottoir = rechthoek(Kant::Trottoir, [0.0, 0.0, 20.0, 2.0]);
        let hoek = rechthoek(Kant::Overig, [20.0, 2.0, 30.0, 9.0]);
        let mut brug = rechthoek(Kant::Overig, [0.0, -6.0, 20.0, 0.0]);
        brug.hoogteligging = 1;
        assert!(kantopsluitingen(&[trottoir, hoek, brug]).is_empty());
    }
}
