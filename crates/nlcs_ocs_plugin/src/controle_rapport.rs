//! Het rapport van de NLCS-controle als PDF, om bij de tekening te leveren.
//! De norm vraagt alleen dat de NLCS-versie en de eigen laagnamen erin staan
//! (requirementssoftware 5.2 §2.2, Formele Beschrijving §5.1h).

use super::controle::{objecten, Bevinding, Overgeslagen, Punt, Soort};
use super::*;

const BREED: f64 = 595.0;
const HOOG: f64 = 842.0;
const RAND: f64 = 50.0;
const SITE: &str = "https://opennlcs.studio/";
type Kleur = [f64; 3];
// De kleuren van opennlcs.studio.
const WIT: Kleur = [1.0; 3];
const ZWART: Kleur = [0.08, 0.13, 0.17];
const GRIJS: Kleur = [0.36, 0.42, 0.45];
const HUIS: Kleur = [0.082, 0.224, 0.231];
const GEEL: Kleur = [1.0, 0.824, 0.247];
const ROOD: Kleur = [0.72, 0.11, 0.11];
const GROEN: Kleur = [0.08, 0.42, 0.22];
const ROOD_LICHT: Kleur = [0.988, 0.918, 0.910];
const GROEN_LICHT: Kleur = [0.902, 0.957, 0.922];
const LINK: Kleur = [0.043, 0.392, 0.416];

/// Donker voor tekst, licht voor een vlak.
fn kleuren(soort: Soort) -> (Kleur, Kleur) {
    match soort {
        Soort::Fout => (ROOD, ROOD_LICHT),
        Soort::Afwijking => (GROEN, GROEN_LICHT),
    }
}

/// Breedte van de tekens 32 t/m 126 van Helvetica, per 1000.
#[rustfmt::skip]
const BREEDTES: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278,
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556,
    1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778,
    667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556,
    333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556,
    556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

fn breedte(tekst: &str, corps: f64, vet: bool) -> f64 {
    let som: u32 = tekst
        .chars()
        .map(|c| {
            let plek = (c as usize).checked_sub(32);
            u32::from(plek.and_then(|i| BREEDTES.get(i)).copied().unwrap_or(556))
        })
        .sum();
    f64::from(som) / 1000.0 * corps * if vet { 1.08 } else { 1.0 }
}

/// Breekt af op spaties, en een lange laagnaam desnoods middenin.
fn regels(tekst: &str, corps: f64, vet: bool, ruimte: f64) -> Vec<String> {
    let past = |regel: &str| breedte(regel, corps, vet) <= ruimte;
    let mut uit = vec![String::new()];
    for woord in tekst.split_whitespace() {
        let laatste = uit.last_mut().unwrap();
        let samen = match laatste.is_empty() {
            true => woord.to_string(),
            false => format!("{laatste} {woord}"),
        };
        if past(&samen) {
            *laatste = samen;
            continue;
        }
        if !laatste.is_empty() {
            uit.push(String::new());
        }
        for teken in woord.chars() {
            let laatste = uit.last_mut().unwrap();
            if past(&format!("{laatste}{teken}")) {
                laatste.push(teken);
            } else {
                // Liever na een streepje dan midden in een woord.
                let knip = laatste.rfind(['_', '-']).map_or(laatste.len(), |i| i + 1);
                let mut rest = laatste.split_off(knip);
                rest.push(teken);
                uit.push(rest);
            }
        }
    }
    uit
}

/// Een PDF met alleen tekst en lijnen, in de standaardletter van elke lezer.
struct Pdf {
    bladen: Vec<Vec<u8>>,
    /// Klikbare vlakken naar de website, met het blad waar ze op staan.
    links: Vec<(usize, [f64; 4])>,
    y: f64,
}

impl Pdf {
    fn nieuw() -> Self {
        Self {
            bladen: vec![Vec::new()],
            links: Vec::new(),
            y: HOOG - RAND,
        }
    }

    fn schrijf(&mut self, stuk: &[u8]) {
        self.bladen.last_mut().unwrap().extend_from_slice(stuk);
    }

    /// Een nieuw blad als er minder dan `hoog` over is.
    fn ruimte(&mut self, hoog: f64) {
        if self.y - hoog < RAND + 20.0 {
            self.bladen.push(Vec::new());
            self.y = HOOG - RAND;
        }
    }

    fn op(&mut self, [x, y]: [f64; 2], tekst: &str, corps: f64, vet: bool, [r, g, b]: Kleur) {
        let letter = if vet { 2 } else { 1 };
        self.schrijf(
            format!("BT /F{letter} {corps} Tf {r} {g} {b} rg {x:.1} {y:.1} Td (").as_bytes(),
        );
        let mut uit = Vec::new();
        for teken in tekst.chars() {
            match teken {
                '(' | ')' | '\\' => uit.extend([b'\\', teken as u8]),
                _ => uit.push(u8::try_from(u32::from(teken)).unwrap_or(b'?')),
            }
        }
        self.schrijf(&uit);
        self.schrijf(b") Tj ET\n");
    }

    fn vlak(&mut self, [x, y, b, h]: [f64; 4], [r, g, bl]: Kleur) {
        self.schrijf(format!("{r} {g} {bl} rg {x:.1} {y:.1} {b:.1} {h:.1} re f\n").as_bytes());
    }

    /// Onderstreept, en klikbaar.
    fn link(&mut self, blad: usize, [x, y]: [f64; 2], tekst: &str, corps: f64, kleur: Kleur) {
        self.op([x, y], tekst, corps, true, kleur);
        let breed = breedte(tekst, corps, true);
        self.vlak([x, y - 2.0, breed, 0.7], kleur);
        self.links.push((blad, [x, y - 4.0, x + breed, y + corps]));
    }

    /// Het beeldmerk van de website, `hoog` punten hoog.
    fn beeldmerk(&mut self, [x, y]: [f64; 2], hoog: f64) {
        let m = hoog / 56.0;
        let [r, g, b] = GEEL;
        let p = |px: f64, py: f64| format!("{:.1} {:.1}", x + px * m, y + py * m);
        let streep = format!(
            "{r} {g} {b} RG {:.1} w 1 j {} m {} l {} l {} l S\n",
            9.0 * m,
            p(6.0, 6.0),
            p(6.0, 50.0),
            p(50.0, 6.0),
            p(50.0, 50.0)
        );
        self.schrijf(streep.as_bytes());
        for (px, py) in [(0.0, 0.0), (0.0, 44.0), (44.0, 0.0), (44.0, 44.0)] {
            self.vlak([x + px * m, y + py * m, 12.0 * m, 12.0 * m], WIT);
        }
    }

    fn lijn(&mut self) {
        let y = self.y;
        let tot = BREED - RAND;
        self.schrijf(
            format!("0.8 0.84 0.83 RG 0.6 w {RAND} {y:.1} m {tot} {y:.1} l S\n").as_bytes(),
        );
    }

    fn alinea(&mut self, tekst: &str, corps: f64, vet: bool, kleur: Kleur) {
        for regel in regels(tekst, corps, vet, BREED - 2.0 * RAND) {
            self.ruimte(corps * 1.4);
            self.y -= corps * 1.4;
            self.op([RAND, self.y], &regel, corps, vet, kleur);
        }
    }

    fn kop(&mut self, tekst: &str) {
        // Een kop staat niet alleen onderaan een blad.
        self.ruimte(90.0);
        self.y -= 16.0;
        self.alinea(tekst, 14.0, true, HUIS);
        self.y -= 6.0;
        self.vlak([RAND, self.y, 36.0, 2.5], GEEL);
        self.y -= 4.0;
    }

    /// Een gekleurde balk boven de fouten of de afwijkingen.
    fn balk(&mut self, tekst: &str, soort: Soort) {
        self.ruimte(120.0);
        self.y -= 46.0;
        let (donker, _) = kleuren(soort);
        self.vlak([RAND, self.y, BREED - 2.0 * RAND, 28.0], donker);
        self.op([RAND + 12.0, self.y + 9.0], tekst, 13.0, true, WIT);
        self.y -= 4.0;
    }

    /// Het aantal in het groot, met eronder wat het betekent.
    fn tegel(&mut self, x: f64, breed: f64, n: usize, soort: Soort) {
        let (donker, licht) = match (soort, n) {
            // Geen fouten is goed nieuws.
            (Soort::Fout, 0) => kleuren(Soort::Afwijking),
            _ => kleuren(soort),
        };
        self.vlak([x, self.y, breed, 74.0], licht);
        self.vlak([x, self.y, 5.0, 74.0], donker);
        self.op(
            [x + 20.0, self.y + 34.0],
            &n.to_string(),
            30.0,
            true,
            donker,
        );
        let naast = x + 34.0 + breedte(&n.to_string(), 30.0, true);
        let aantal = soort.aantal(n);
        let woord = aantal.split_once(' ').map_or("", |(_, woord)| woord);
        self.op([naast, self.y + 36.0], woord, 14.0, true, donker);
        let uitleg = match soort {
            Soort::Fout => "Mag niet volgens de NLCS",
            Soort::Afwijking => "Anders dan de standaard: toegestaan, wel gemeld",
        };
        self.op([x + 20.0, self.y + 14.0], uitleg, 9.5, false, ZWART);
    }

    /// Een rij met kolommen op `x`; `true` is vet.
    fn rij(&mut self, cellen: &[(f64, f64, &str, bool, Kleur)]) {
        const CORPS: f64 = 9.0;
        let cellen: Vec<_> = cellen
            .iter()
            .map(|(x, tot, tekst, vet, kleur)| {
                (*x, regels(tekst, CORPS, *vet, tot - x - 8.0), *vet, *kleur)
            })
            .collect();
        let hoog = cellen.iter().map(|(_, r, ..)| r.len()).max().unwrap_or(0) as f64 * 12.0;
        self.ruimte(hoog + 6.0);
        for (x, regels, vet, kleur) in &cellen {
            for (i, regel) in regels.iter().enumerate() {
                let y = self.y - 12.0 * (i + 1) as f64;
                self.op([*x, y], regel, CORPS, *vet, *kleur);
            }
        }
        self.y -= hoog + 5.0;
        self.lijn();
    }

    fn bytes(mut self, voet: &str) -> Vec<u8> {
        let aantal = self.bladen.len();
        let mut objecten: Vec<Vec<u8>> = vec![
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            Vec::new(),
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
                .to_vec(),
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
                .to_vec(),
        ];
        let bladen = std::mem::take(&mut self.bladen);
        let mut kinderen = String::new();
        for (i, inhoud) in bladen.into_iter().enumerate() {
            self.bladen = vec![inhoud];
            self.op([RAND, 30.0], voet, 8.0, false, GRIJS);
            self.link(i, [BREED / 2.0 - 34.0, 30.0], "opennlcs.studio", 8.0, LINK);
            let blad = format!("Blad {} van {aantal}", i + 1);
            let x = BREED - RAND - breedte(&blad, 8.0, false);
            self.op([x, 30.0], &blad, 8.0, false, GRIJS);
            let inhoud = self.bladen.pop().unwrap();
            let nummer = objecten.len() + 1;
            kinderen += &format!("{nummer} 0 R ");
            let annots: String = self
                .links
                .iter()
                .filter(|(blad, _)| *blad == i)
                .map(|(_, [x0, y0, x1, y1])| {
                    format!("<< /Type /Annot /Subtype /Link /Rect [{x0:.1} {y0:.1} {x1:.1} {y1:.1}] /Border [0 0 0] /A << /S /URI /URI ({SITE}) >> >> ")
                })
                .collect();
            objecten.push(
                format!(
                    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {BREED} {HOOG}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Annots [{annots}] /Contents {} 0 R >>",
                    nummer + 1
                )
                .into_bytes(),
            );
            let mut stroom = format!("<< /Length {} >>\nstream\n", inhoud.len()).into_bytes();
            stroom.extend(inhoud);
            stroom.extend(b"\nendstream");
            objecten.push(stroom);
        }
        objecten[1] = format!("<< /Type /Pages /Kids [{kinderen}] /Count {aantal} >>").into_bytes();
        let mut uit = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
        let mut plekken = Vec::new();
        for (i, object) in objecten.iter().enumerate() {
            plekken.push(uit.len());
            uit.extend(format!("{} 0 obj\n", i + 1).into_bytes());
            uit.extend(object);
            uit.extend(b"\nendobj\n");
        }
        let xref = uit.len();
        let n = objecten.len() + 1;
        uit.extend(format!("xref\n0 {n}\n0000000000 65535 f \n").into_bytes());
        for plek in plekken {
            uit.extend(format!("{plek:010} 00000 n \n").into_bytes());
        }
        uit.extend(
            format!("trailer\n<< /Size {n} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n")
                .into_bytes(),
        );
        uit
    }
}

/// Dag, maand en jaar, uit het aantal dagen sinds 1970 (kalender van Hinnant).
fn datum(dagen: i64) -> String {
    let z = dagen + 719_468;
    let eeuw = z.div_euclid(146_097);
    let dag = z.rem_euclid(146_097);
    let jaar = (dag - dag / 1460 + dag / 36_524 - dag / 146_096) / 365;
    let rest = dag - (365 * jaar + jaar / 4 - jaar / 100);
    let m = (5 * rest + 2) / 153;
    let maand = if m < 10 { m + 3 } else { m - 9 };
    let jaar = jaar + eeuw * 400 + i64::from(maand <= 2);
    format!("{:02}-{maand:02}-{jaar}", rest - (153 * m + 2) / 5 + 1)
}

fn vandaag() -> String {
    let nu = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // Nederlandse wintertijd.
    datum((nu as i64 + 3600) / 86_400)
}

/// Wat het rapport over de tekening zegt.
pub(super) struct Kop<'a> {
    pub(super) tekening: &'a str,
    pub(super) datum: &'a str,
    pub(super) lagen: usize,
    pub(super) objecten: usize,
    /// De versie van de NLCS, uit `versie::VERSIES`.
    pub(super) versie: usize,
}

pub(super) fn rapport(kop: &Kop, bevindingen: &[Bevinding], over: &Overgeslagen) -> Vec<u8> {
    let tel = |soort| bevindingen.iter().filter(|b| b.soort == soort).count();
    let mut pdf = Pdf::nieuw();
    let onder = HOOG - 104.0;
    pdf.vlak([0.0, onder, BREED, 104.0], HUIS);
    pdf.vlak([0.0, onder - 4.0, BREED, 4.0], GEEL);
    pdf.beeldmerk([RAND, onder + 32.0], 40.0);
    pdf.op(
        [108.0, onder + 54.0],
        "NLCS-controlerapport",
        22.0,
        true,
        WIT,
    );
    let titel = "Open NLCS Studio";
    pdf.op([108.0, onder + 34.0], titel, 11.0, false, WIT);
    let site = "opennlcs.studio";
    let x = BREED - RAND - breedte(site, 11.0, true);
    pdf.link(0, [x, onder + 34.0], site, 11.0, GEEL);
    pdf.y = onder - 18.0;

    let omvang = format!(
        "{} lagen waar iets op staat, {}",
        kop.lagen,
        objecten(kop.objecten)
    );
    let nlcs = &versie::VERSIES[kop.versie];
    let versie = format!("{}, gegevens van uitgave {}", nlcs.naam, nlcs.uitgave);
    let met = format!("Open NLCS Studio {}", env!("CARGO_PKG_VERSION"));
    for (wat, waarde) in [
        ("Tekening", kop.tekening),
        ("Datum", kop.datum),
        ("Gecontroleerd op", &versie),
        ("Omvang", &omvang),
        ("Gecontroleerd met", &met),
    ] {
        pdf.rij(&[
            (RAND, 170.0, wat, true, ZWART),
            (170.0, BREED - RAND, waarde, false, ZWART),
        ]);
    }

    pdf.y -= 92.0;
    let breed = (BREED - 2.0 * RAND - 15.0) / 2.0;
    pdf.tegel(RAND, breed, tel(Soort::Fout), Soort::Fout);
    let rechts = RAND + breed + 15.0;
    pdf.tegel(rechts, breed, tel(Soort::Afwijking), Soort::Afwijking);

    pdf.kop("Wat is gecontroleerd");
    let [een, twee] = [310.0, 430.0];
    pdf.rij(&[
        (RAND, een, "Onderdeel", true, GRIJS),
        (een, twee, "Fout: mag niet", true, GRIJS),
        (
            twee,
            BREED - RAND,
            "Afwijking: toegestaan, wel gemeld",
            true,
            GRIJS,
        ),
    ]);
    for punt in Punt::ALLE {
        let tel = |soort| {
            bevindingen
                .iter()
                .filter(|b| b.punt == punt && b.soort == soort)
                .count()
        };
        let cel = |soort: Soort| match (soort, tel(soort)) {
            (Soort::Fout, 0) => ("geen".to_string(), false, GROEN),
            (_, 0) => ("geen".to_string(), false, GRIJS),
            (soort, n) => (soort.aantal(n), true, kleuren(soort).0),
        };
        let (fout, mag) = (cel(Soort::Fout), cel(Soort::Afwijking));
        pdf.rij(&[
            (RAND, een, punt.naam(), false, ZWART),
            (een, twee, &fout.0, fout.1, fout.2),
            (twee, BREED - RAND, &mag.0, mag.1, mag.2),
        ]);
    }

    for soort in Soort::ALLE {
        if tel(soort) == 0 {
            continue;
        }
        pdf.balk(&format!("{} ({})", soort.kop(), tel(soort)), soort);
        for punt in Punt::ALLE {
            let bij: Vec<_> = bevindingen
                .iter()
                .filter(|b| b.punt == punt && b.soort == soort)
                .collect();
            if bij.is_empty() {
                continue;
            }
            pdf.ruimte(85.0);
            pdf.y -= 12.0;
            let naam = format!("{} ({})", punt.naam(), bij.len());
            pdf.alinea(&naam, 10.5, true, kleuren(soort).0);
            pdf.alinea(punt.regel(soort), 8.5, false, GRIJS);
            pdf.y -= 5.0;
            pdf.lijn();
            for b in bij {
                pdf.rij(&[
                    (RAND, 300.0, &b.laag, false, ZWART),
                    (300.0, BREED - RAND, &b.tekst, false, ZWART),
                ]);
            }
        }
    }

    pdf.kop("Toelichting");
    for tekst in [
        "Gecontroleerd volgens de checklist voor controletools in de NLCS 5.2 (eisen aan software 2.4). FB is de Formele Beschrijving NLCS 5.0. Die staat sommige afwijkingen uitdrukkelijk toe, zoals een andere kleur; de checklist noemt ook die een afwijking om te melden.",
        "Achter een kleur of lijntype staat \"eigen keuze\" als dat zo is ingesteld door de tekenaar of het bedrijf.",
        "Het rapport zegt niets over het ontwerp zelf.",
    ] {
        pdf.y -= 4.0;
        pdf.alinea(tekst, 9.0, false, GRIJS);
    }
    pdf.kop("Niet gecontroleerd");
    let altijd = [
        "wat er binnen blokken en externe verwijzingen staat",
        "de tekst in verwijslijnen, en losse maten uit een KLIC-melding",
        "of voor elk onderdeel het juiste object is gekozen",
    ];
    for regel in over.regels().into_iter().chain(altijd.map(String::from)) {
        pdf.y -= 2.0;
        pdf.alinea(&format!("- {regel}."), 9.0, false, GRIJS);
    }
    pdf.ruimte(40.0);
    pdf.y -= 26.0;
    let tekst = "Meer over deze controle en de plug-in: ";
    pdf.op([RAND, pdf.y], tekst, 9.0, false, ZWART);
    let x = RAND + breedte(tekst, 9.0, false);
    let blad = pdf.bladen.len() - 1;
    pdf.link(blad, [x, pdf.y], "opennlcs.studio", 9.0, LINK);
    // Een lange bestandsnaam loopt anders door de link in het midden.
    let mut naam = kop.tekening.to_string();
    while breedte(&naam, 8.0, false) > 140.0 {
        naam.truncate(
            naam.trim_end_matches("...")
                .char_indices()
                .last()
                .map_or(0, |(i, _)| i),
        );
        naam.push_str("...");
    }
    pdf.bytes(&format!("{naam}, {}", kop.datum))
}

impl NlcsOpentoolPlugin {
    /// Controleert opnieuw en zet het rapport naast de tekening.
    pub(super) fn bewaar_controlerapport(state: &mut PluginState, host: &mut dyn HostApi) {
        let pad = host
            .document_path(host.tab_id())
            .filter(|pad| pad.is_absolute());
        let Some(pad) = pad else {
            Self::error(
                state,
                host,
                "NLCS-controle: sla de tekening eerst op. Het rapport komt ernaast.",
            );
            return;
        };
        let Some(lagen) = Self::start_controle(state, host) else {
            return;
        };
        let deel = |deel: Option<&std::ffi::OsStr>| {
            deel.map_or_else(String::new, |d| d.to_string_lossy().into_owned())
        };
        let inhoud = rapport(
            &Kop {
                tekening: &deel(pad.file_name()),
                datum: &vandaag(),
                lagen,
                objecten: controle::aantal_objecten(host.document()),
                versie: state.controle.versie(),
            },
            state.controle.bevindingen(),
            state.controle.overgeslagen(),
        );
        let doel = pad.with_file_name(format!("{}-NLCS-controle.pdf", deel(pad.file_stem())));
        match std::fs::write(&doel, inhoud) {
            Ok(()) => Self::info(
                state,
                host,
                &format!("NLCS-controle: rapport opgeslagen als {}.", doel.display()),
            ),
            Err(fout) => Self::error(
                state,
                host,
                &format!(
                    "NLCS-controle: {} is niet opgeslagen: {fout}. Staat het rapport nog open?",
                    doel.display()
                ),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datum_klopt() {
        assert_eq!(datum(0), "01-01-1970");
        assert_eq!(datum(19_782), "29-02-2024");
        assert_eq!(datum(20_817), "30-12-2026");
    }

    #[test]
    fn lange_namen_breken_af() {
        let naam = "N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G";
        let uit = regels(naam, 9.0, true, 100.0);
        assert!(uit.len() > 1);
        assert_eq!(uit.concat(), naam);
        assert_eq!(uit[0], "N-WE-VH-");
    }

    #[test]
    fn rapport_is_een_pdf_met_alles_erin() {
        let bevindingen: Vec<_> = (0..80)
            .map(|i| Bevinding {
                laag: format!("N-WE-VH-PROEF{i}-G"),
                soort: Soort::Fout,
                punt: Punt::Lijntype,
                tekst: "kleur 3, hoort 90 (twee\u{eb}n)".to_string(),
                handles: Vec::new(),
            })
            .collect();
        let kop = Kop {
            tekening: "een heel lange naam van een tekening voor de voettekst.dwg",
            datum: "30-12-2026",
            lagen: 80,
            objecten: 81,
            versie: 0,
        };
        let over = Overgeslagen {
            naamloos: 7,
            ..Default::default()
        };
        let pdf = rapport(&kop, &bevindingen, &over);
        let tekst: String = pdf.iter().map(|b| char::from(*b)).collect();
        assert!(tekst.starts_with("%PDF-1.4"));
        assert!(tekst.contains("(Fout: mag niet \\(80\\))"));
        assert!(tekst.contains("/URI (https://opennlcs.studio/)"));
        assert!(tekst.contains("PROEF79"));
        assert!(tekst.contains("7 blokken zonder eigen naam"));
        assert!(tekst.contains("NLCS 5.0.2, gegevens van uitgave v5.02def-clean"));
        assert!(tekst.contains("..., 30-12-2026)"));
        assert!(tekst.contains("\\(twee\u{eb}n\\)"));
        assert!(tekst.contains("(Blad 1 van "));
        // Elk object staat waar de index zegt.
        let xref: usize = tekst
            .rsplit("startxref\n")
            .next()
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(pdf[xref..].starts_with(b"xref"));
    }
}
