//! Hoe een kolk ligt: evenwijdig aan de rand van de rijbaan of de stoep.
//! De bron geeft alleen een punt; de richting volgt uit de wegdelen van de BGT.

use std::collections::HashMap;

/// Verder van de rand ligt een kolk niet langs die rand.
const HOOGUIT: f64 = 3.0;

type Zijde = [[f64; 2]; 2];

/// De randen van wegdelen, met de weg aan de linkerkant.
#[derive(Debug, Default)]
pub struct Wegranden {
    /// Tussen rijbaan en iets anders.
    rijbaan: Vec<Zijde>,
    /// Van de overige wegdelen, zoals een stoep of een voetgangersgebied.
    overig: Vec<Zijde>,
}

/// Twee keer de oppervlakte; positief bij een ring die linksom loopt.
fn oppervlak(ring: &[[f64; 2]]) -> f64 {
    let volgende = ring.iter().cycle().skip(1);
    ring.iter()
        .zip(volgende)
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum()
}

impl Wegranden {
    /// Per wegdeel de soort en de ringen: de buitenrand en daarna de gaten.
    pub fn nieuw<'a>(wegdelen: impl Iterator<Item = (&'a str, &'a [Vec<[f64; 2]>])>) -> Self {
        let sleutel = |p: [f64; 2]| p.map(|w| (w * 100.0).round() as i64);
        let (mut rijbaan, mut overig) = (Vec::new(), Vec::new());
        for (soort, ringen) in wegdelen {
            let stoep = soort.starts_with("voet") || soort == "inrit";
            let lijst = if stoep { &mut overig } else { &mut rijbaan };
            for (i, ring) in ringen.iter().enumerate() {
                let linksom = oppervlak(ring) > 0.0;
                // Bij een gat ligt de weg aan de buitenkant.
                let goed = linksom == (i == 0);
                for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                    if sleutel(*a) != sleutel(*b) {
                        lijst.push(if goed { [*a, *b] } else { [*b, *a] });
                    }
                }
            }
        }
        // Een rijbaan bestaat uit stukken; een naad dwars over de weg is geen rand.
        let zonder_naden = |lijst: Vec<Zijde>| {
            let mut keer: HashMap<_, usize> = HashMap::new();
            let plek = |[a, b]: &Zijde| {
                let (a, b) = (sleutel(*a), sleutel(*b));
                (a.min(b), a.max(b))
            };
            for zijde in &lijst {
                *keer.entry(plek(zijde)).or_default() += 1;
            }
            lijst
                .into_iter()
                .filter(|zijde| keer[&plek(zijde)] == 1)
                .collect()
        };
        Self {
            rijbaan: zonder_naden(rijbaan),
            overig: zonder_naden(overig),
        }
    }

    /// De richting van de dichtstbijzijnde rand, linksom in radialen. De weg ligt
    /// aan de linkerkant, dus boven een symbool dat zo gedraaid is.
    pub fn richting(&self, punt: [f64; 2]) -> Option<f64> {
        [&self.rijbaan, &self.overig].into_iter().find_map(|lijst| {
            let afstanden = lijst.iter().map(|zijde| (afstand(punt, zijde), zijde));
            let (ver, [a, b]) = afstanden.min_by(|x, y| x.0.total_cmp(&y.0))?;
            (ver <= HOOGUIT).then(|| (b[1] - a[1]).atan2(b[0] - a[0]))
        })
    }
}

fn afstand([x, y]: [f64; 2], [a, b]: &Zijde) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let deel = ((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy);
    let deel = deel.clamp(0.0, 1.0);
    (a[0] + deel * dx - x).hypot(a[1] + deel * dy - y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vak(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Vec<[f64; 2]>> {
        vec![vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]]
    }

    #[test]
    fn kolk_ligt_langs_de_rand_van_de_weg() {
        let mut omgekeerd = vak(10.0, 0.0, 20.0, 6.0);
        omgekeerd[0].reverse();
        let weg = [
            ("rijbaan lokale weg", vak(0.0, 0.0, 10.0, 6.0)),
            ("rijbaan lokale weg", omgekeerd),
            ("voetpad", vak(0.0, 6.0, 20.0, 8.0)),
        ];
        let randen = Wegranden::nieuw(weg.iter().map(|(s, v)| (*s, v.as_slice())));
        let graden = |x, y| {
            randen
                .richting([x, y])
                .map(|h| h.to_degrees().round().abs())
        };
        // Onderaan ligt de weg boven de rand, bovenaan eronder.
        assert_eq!(graden(4.0, 0.3), Some(0.0));
        assert_eq!(graden(4.0, 5.7), Some(180.0));
        assert_eq!(graden(16.0, 5.7), Some(180.0));
        // Vlak bij de naad tussen twee stukken weg telt de naad niet.
        assert_eq!(graden(10.1, 0.4), Some(0.0));
        assert_eq!(graden(10.0, 40.0), None);
    }

    #[test]
    fn zonder_rijbaan_telt_de_stoep() {
        let plein = vak(0.0, 0.0, 8.0, 30.0);
        let randen = Wegranden::nieuw(std::iter::once(("voetgangersgebied", plein.as_slice())));
        let hoek = randen.richting([0.2, 12.0]).unwrap();
        assert!((hoek.to_degrees() + 90.0).abs() < 1e-9);
    }
}
