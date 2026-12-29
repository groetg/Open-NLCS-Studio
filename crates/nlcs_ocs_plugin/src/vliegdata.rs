//! Wanneer een luchtfoto is gemaakt. PDOK geeft alleen het jaar; de dagen komen uit
//! de overzichten van Beeldmateriaal Nederland (CC BY 4.0). `scripts/vliegdata.py`
//! maakt daar `assets/vliegdata.bin` van: per jaar en per vak van 500 meter een
//! nummer dat naar een of meer dagen wijst.

use super::bgt::Gebied;

const DATA: &[u8] = include_bytes!("../assets/vliegdata.bin");
/// De hoek linksonder van het eerste vak, in RD.
const HOEK: [f64; 2] = [0.0, 300_000.0];
const MAANDEN: [(&str, u32); 12] = [
    ("januari", 31),
    ("februari", 28),
    ("maart", 31),
    ("april", 30),
    ("mei", 31),
    ("juni", 30),
    ("juli", 31),
    ("augustus", 31),
    ("september", 30),
    ("oktober", 31),
    ("november", 30),
    ("december", 31),
];

struct Lezer<'a>(&'a [u8]);

impl Lezer<'_> {
    fn byte(&mut self) -> Option<u8> {
        let (eerste, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(*eerste)
    }

    fn vast(&mut self) -> Option<usize> {
        Some(usize::from(self.byte()?) | usize::from(self.byte()?) << 8)
    }

    /// Een getal met 7 bits per byte, het laagste deel eerst.
    fn getal(&mut self) -> Option<usize> {
        let mut uit = 0;
        for plek in 0..4 {
            let byte = self.byte()?;
            uit |= usize::from(byte & 127) << (7 * plek);
            if byte < 128 {
                return Some(uit);
            }
        }
        None
    }
}

/// De vliegdagen (dag van het jaar) in een gebied. `true`: het is de laatste
/// vliegdag, en de foto kan ook van eerder zijn.
fn dagen(jaar: usize, gebied: &Gebied) -> Option<(bool, Vec<usize>)> {
    let mut lezer = Lezer(DATA);
    let (vak, breed, hoog) = (lezer.vast()?, lezer.vast()?, lezer.vast()?);
    let bereik = |as_: usize, aantal: usize| {
        let nummer = |w: f64| ((w - HOEK[as_]) / vak as f64).floor().max(0.0) as usize;
        // Een rand precies op de grens hoort niet bij het volgende vak.
        nummer(gebied.min[as_])..=nummer(gebied.max[as_] - 0.01).min(aantal - 1)
    };
    let (kolommen, rijen) = (bereik(0, breed), bereik(1, hoog));
    for _ in 0..lezer.byte()? {
        let dit = lezer.vast()?;
        let uiterlijk = lezer.byte()? == 1;
        let mut reeksen = vec![Vec::new()];
        for _ in 0..lezer.getal()? {
            let aantal = lezer.getal()?;
            reeksen.push(
                (0..aantal)
                    .map(|_| lezer.vast())
                    .collect::<Option<Vec<_>>>()?,
            );
        }
        let mut uit = Vec::new();
        let mut plek = 0;
        while plek < breed * hoog {
            let (reeks, aantal) = (lezer.getal()?, lezer.getal()?);
            if dit == jaar {
                let raakt = rijen.clone().any(|rij| {
                    let van = rij * breed;
                    van + kolommen.start() < plek + aantal && van + kolommen.end() >= plek
                });
                if raakt {
                    uit.extend(reeksen.get(reeks)?);
                }
            }
            plek += aantal;
        }
        if dit == jaar {
            uit.sort_unstable();
            uit.dedup();
            return (!uit.is_empty()).then_some((uiterlijk, uit));
        }
    }
    None
}

/// "29 april", van de dag van het jaar.
fn dag_en_maand(jaar: usize, dag: usize) -> String {
    let schrikkel = jaar.is_multiple_of(4);
    let mut rest = dag as u32;
    for (i, (maand, lengte)) in MAANDEN.iter().enumerate() {
        let lengte = lengte + u32::from(i == 1 && schrikkel);
        if rest <= lengte {
            return format!("{rest} {maand}");
        }
        rest -= lengte;
    }
    format!("dag {dag}")
}

/// Wanneer de foto van dit jaar in dit gebied is gemaakt, zo precies als bekend.
pub(super) fn datum(jaar: usize, gebied: &Gebied) -> String {
    let Some((uiterlijk, dagen)) = dagen(jaar, gebied) else {
        return jaar.to_string();
    };
    let dag = |dag: &usize| dag_en_maand(jaar, *dag);
    match &dagen[..] {
        [.., laatste] if uiterlijk => format!("uiterlijk {} {jaar}", dag(laatste)),
        [een] => format!("{} {jaar}", dag(een)),
        [een, twee] => format!("{} of {} {jaar}", dag(een), dag(twee)),
        [eerste, .., laatste] => format!("tussen {} en {} {jaar}", dag(eerste), dag(laatste)),
        [] => jaar.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gelijk aan wat de WFS van Rijkswaterstaat per opname geeft
    /// (beeldmiddenoverzicht_luchtfoto, 29-12-2026).
    #[test]
    fn datums_kloppen_met_rijkswaterstaat() {
        let alkmaar = Gebied::rond([118_450.0, 520_850.0], 100.0, 100.0);
        for (jaar, verwacht) in [
            (2017, "22 juni 2017"),
            (2018, "15 mei 2018"),
            (2019, "24 mei 2019"),
            (2020, "7 mei 2020"),
            (2021, "31 mei 2021"),
            (2022, "26 maart 2022"),
            (2023, "29 april 2023"),
        ] {
            assert_eq!(datum(jaar, &alkmaar), verwacht);
        }
        let limburg = Gebied::rond([185_250.0, 330_250.0], 100.0, 100.0);
        assert_eq!(datum(2023, &limburg), "5 april of 28 mei 2023");
    }

    #[test]
    fn onbekend_geeft_alleen_het_jaar() {
        let zee = Gebied::rond([1_000.0, 600_000.0], 100.0, 100.0);
        assert_eq!(datum(2023, &zee), "2023");
        let alkmaar = Gebied::rond([118_450.0, 520_850.0], 100.0, 100.0);
        assert_eq!(datum(2027, &alkmaar), "2027");
        assert!(datum(2026, &alkmaar).starts_with("uiterlijk "));
        let nederland = Gebied {
            min: [-5_000.0, 200_000.0],
            max: [400_000.0, 700_000.0],
        };
        assert!(datum(2024, &nederland).starts_with("tussen "));
    }

    #[test]
    fn dag_van_het_jaar() {
        assert_eq!(dag_en_maand(2023, 60), "1 maart");
        assert_eq!(dag_en_maand(2024, 60), "29 februari");
        assert_eq!(dag_en_maand(2023, 365), "31 december");
    }
}
