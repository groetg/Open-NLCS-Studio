//! Taludlijnen tussen een kruin en een teen.
//!
//! De voor de hand liggende aanpak is een loodlijn vanaf de kruin tot hij iets
//! raakt. In een U-vorm raakt die het verkeerde been, en dan lopen er lijnen
//! kriskras door de tekening. Hier worden kruin en teen als geheel gekoppeld:
//!
//! 1. Elk punt op de kruin krijgt kandidaten op de teen. Een kandidaat telt
//!    alleen als de lijn aan de goede kant van beide lijnen ligt en nergens
//!    kruin of teen kruist.
//! 2. Uit die kandidaten kiest `koppel` de beste reeks die langs de teen nooit
//!    terugloopt. Lijnen binnen hetzelfde talud kunnen elkaar dan niet kruisen.
//! 3. `zonder_kruisingen` controleert het resultaat nog eens en laat weg wat
//!    toch kruist. Liever een lijn te weinig dan een verkeerde.
//!
//! Afstanden worden in het platte vlak gemeten; de hoogte loopt mee.

use std::collections::HashMap;

type Punt = [f64; 3];
type Vlak = [f64; 2];

/// Een kruin of teen als punten. Bogen zijn al in korte stukjes verdeeld.
#[derive(Debug, Clone, PartialEq)]
pub struct Lijn {
    pub punten: Vec<Punt>,
    pub gesloten: bool,
}

/// Een taludlijn, van hoog naar laag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Taludlijn {
    pub van: Punt,
    pub naar: Punt,
    /// Tot aan de teen; een korte lijn loopt tot halverwege.
    pub lang: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Talud {
    pub lijnen: Vec<Taludlijn>,
    /// Kruin en teen hebben samen meer dan één hoogte.
    pub is_3d: bool,
    /// De aangewezen teen lag hoger dan de kruin; ze zijn omgewisseld.
    pub omgewisseld: bool,
    /// Plekken op de kruin waar geen teen tegenover ligt.
    pub zonder_teen: usize,
}

const MAX_LIJNEN: f64 = 10_000.0;
/// Hoe zwaar een lijn telt die niet haaks op de kruin staat.
const HAAKS: f64 = 3.0;
/// Hoe zwaar een ongelijke stap langs de teen telt.
const GELIJKMATIG: f64 = 2.0;
/// Wat het kost om een plek over te slaan (in kwadraten van de afstand).
const OVERSLAAN: f64 = 150.0;
/// Een lijn staat hooguit zoveel uit het lood van de kruin (cosinus van 75°).
const MIN_COS: f64 = 0.26;
/// En hij loopt niet langs de teen (sinus van 6°).
const MIN_SIN_TEEN: f64 = 0.1;
/// Een lijn op het eindpunt van de teen staat hooguit zo scheef (25°), en wijkt
/// hooguit zoveel af van de lijn ernaast (5°).
const MAX_SCHEEF_EIND: f64 = 0.436;
const MAX_KNIK_EIND: f64 = 0.087;

fn min(a: Vlak, b: Vlak) -> Vlak {
    [a[0] - b[0], a[1] - b[1]]
}
fn kruis(a: Vlak, b: Vlak) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn punt(a: Vlak, b: Vlak) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn lengte(a: Vlak) -> f64 {
    a[0].hypot(a[1])
}
fn vlak(p: Punt) -> Vlak {
    [p[0], p[1]]
}
fn tussen(a: Punt, b: Punt, f: f64) -> Punt {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * f)
}

/// Snijden of raken de lijnstukken `ab` en `cd` elkaar?
fn raakt(a: Vlak, b: Vlak, c: Vlak, d: Vlak) -> bool {
    let (ab, cd) = (min(b, a), min(d, c));
    let (o1, o2) = (kruis(ab, min(c, a)), kruis(ab, min(d, a)));
    let (o3, o4) = (kruis(cd, min(a, c)), kruis(cd, min(b, c)));
    if o1 == 0.0 && o2 == 0.0 {
        // Op één lijn: raken ze als ze overlappen.
        let op = |p: Vlak| punt(min(p, a), ab);
        let (van, tot) = (op(c).min(op(d)), op(c).max(op(d)));
        return tot >= 0.0 && van <= punt(ab, ab);
    }
    o1 * o2 <= 0.0 && o3 * o4 <= 0.0
}

/// Een lijn met de afstand tot het begin per punt.
#[derive(Debug, Clone)]
struct Keten {
    p: Vec<Punt>,
    /// Oplopend; bij een gesloten lijn is het laatste punt gelijk aan het eerste.
    s: Vec<f64>,
    gesloten: bool,
}

impl Keten {
    fn nieuw(punten: impl IntoIterator<Item = Punt>, gesloten: bool, klein: f64) -> Option<Self> {
        let mut p: Vec<Punt> = Vec::new();
        for q in punten {
            if !q.iter().all(|v| v.is_finite()) {
                return None;
            }
            if p.last()
                .is_none_or(|l| lengte(min(vlak(q), vlak(*l))) > klein)
            {
                p.push(q);
            }
        }
        let rond = |p: &[Punt]| lengte(min(vlak(p[0]), vlak(p[p.len() - 1]))) <= klein;
        // Begin en eind op dezelfde plek is ook gesloten.
        let gesloten = p.len() > 2 && (gesloten || rond(&p));
        if gesloten {
            if rond(&p) {
                p.pop();
            }
            if p.len() < 3 {
                return None;
            }
            p.push(p[0]);
        }
        (p.len() >= 2).then(|| Self::met_lengten(p, gesloten))
    }

    fn met_lengten(p: Vec<Punt>, gesloten: bool) -> Self {
        let mut s = vec![0.0];
        for w in p.windows(2) {
            s.push(s[s.len() - 1] + lengte(min(vlak(w[1]), vlak(w[0]))));
        }
        Self { p, s, gesloten }
    }

    fn totaal(&self) -> f64 {
        self.s[self.s.len() - 1]
    }

    /// Het lijnstuk waar `s` op ligt, en hoe ver daarop (0 tot 1).
    fn plek(&self, s: f64) -> (usize, f64) {
        let s = s.clamp(0.0, self.totaal());
        let i = self
            .s
            .partition_point(|v| *v <= s)
            .clamp(1, self.s.len() - 1)
            - 1;
        let stuk = self.s[i + 1] - self.s[i];
        (
            i,
            if stuk > 0.0 {
                (s - self.s[i]) / stuk
            } else {
                0.0
            },
        )
    }

    fn op(&self, s: f64) -> Punt {
        let (i, f) = self.plek(s);
        tussen(self.p[i], self.p[i + 1], f)
    }

    /// Als `op`, maar een gesloten lijn loopt door voorbij het eind.
    fn op_rond(&self, s: f64) -> Punt {
        self.op(self.rond(s))
    }

    fn rond(&self, s: f64) -> f64 {
        if self.gesloten {
            s.rem_euclid(self.totaal())
        } else {
            s
        }
    }

    fn richting(&self, i: usize) -> Vlak {
        min(vlak(self.p[i + 1]), vlak(self.p[i]))
    }

    /// Ligt `q` links van de lijn, gezien vanaf het punt op `s`?
    fn links(&self, s: f64, q: Vlak) -> bool {
        let (i, f) = self.plek(s);
        let laatste = self.p.len() - 2;
        let (voor, na) = if f < 1e-9 {
            let vorige = match i {
                0 if self.gesloten => laatste,
                0 => 0,
                i => i - 1,
            };
            (vorige, i)
        } else if f > 1.0 - 1e-9 {
            let volgende = match i {
                i if i < laatste => i + 1,
                _ if self.gesloten => 0,
                i => i,
            };
            (i, volgende)
        } else {
            (i, i)
        };
        let v = min(q, vlak(self.op(s)));
        let (voor, na) = (self.richting(voor), self.richting(na));
        let (a, b) = (kruis(voor, v) > 0.0, kruis(na, v) > 0.0);
        if kruis(voor, na) >= 0.0 {
            a && b
        } else {
            a || b
        }
    }

    /// De richting rond `s`, gemiddeld over `ruim` aan beide kanten. Daardoor
    /// draaien de lijnen in een hoek geleidelijk mee.
    fn normaal(&self, s: f64, ruim: f64, links: bool) -> Vlak {
        let t = min(vlak(self.op_rond(s + ruim)), vlak(self.op_rond(s - ruim)));
        let t = if lengte(t) > 1e-3 * ruim {
            t
        } else {
            self.richting(self.plek(s).0)
        };
        let l = lengte(t);
        if links {
            [-t[1] / l, t[0] / l]
        } else {
            [t[1] / l, -t[0] / l]
        }
    }

    /// De plek op de lijn die het dichtst bij `q` ligt.
    fn dichtstbij(&self, q: Vlak) -> f64 {
        let mut best = (f64::INFINITY, 0.0);
        for i in 0..self.p.len() - 1 {
            let (a, r) = (vlak(self.p[i]), self.richting(i));
            let f = (punt(min(q, a), r) / punt(r, r)).clamp(0.0, 1.0);
            let d = lengte(min(q, [a[0] + r[0] * f, a[1] + r[1] * f]));
            if d < best.0 {
                best = (d, self.s[i] + (self.s[i + 1] - self.s[i]) * f);
            }
        }
        best.1
    }

    fn omgekeerd(&self) -> Self {
        Self::met_lengten(self.p.iter().rev().copied().collect(), self.gesloten)
    }

    /// Het stuk van `a` tot `b`, als open lijn.
    fn deel(&self, a: f64, b: f64) -> Self {
        let mut p = vec![self.op(a)];
        for (q, s) in self.p.iter().zip(&self.s) {
            if *s > a + 1e-9 && *s < b - 1e-9 {
                p.push(*q);
            }
        }
        p.push(self.op(b));
        Self::met_lengten(p, false)
    }

    /// Dezelfde gesloten lijn, beginnend op `s`.
    fn begin_op(&self, s: f64) -> Self {
        let s = s.rem_euclid(self.totaal());
        let mut p = self.deel(s, self.totaal()).p;
        p.extend(self.deel(0.0, s).p.into_iter().skip(1));
        Self::met_lengten(p, true)
    }

    fn gemiddelde_hoogte(&self) -> f64 {
        let som: f64 = (0..self.p.len() - 1)
            .map(|i| (self.p[i][2] + self.p[i + 1][2]) / 2.0 * (self.s[i + 1] - self.s[i]))
            .sum();
        som / self.totaal()
    }
}

/// Lijnstukken in vakjes, zodat een controle niet alles hoeft na te lopen.
struct Raster {
    vak: f64,
    stukken: Vec<(Vlak, Vlak)>,
    vakken: HashMap<(i64, i64), Vec<u32>>,
}

impl Raster {
    fn nieuw(vak: f64) -> Self {
        Self {
            vak,
            stukken: Vec::new(),
            vakken: HashMap::new(),
        }
    }

    /// De vakjes waar `ab` doorheen loopt, per kolom iets te ruim genomen.
    fn langs(&self, a: Vlak, b: Vlak, mut doe: impl FnMut((i64, i64)) -> bool) -> bool {
        let nr = |v: f64| (v / self.vak).floor() as i64;
        let (l, r) = if a[0] <= b[0] { (a, b) } else { (b, a) };
        let hoogte = |x: f64| {
            if r[0] - l[0] < 1e-12 {
                return l[1];
            }
            l[1] + (r[1] - l[1]) * ((x - l[0]) / (r[0] - l[0])).clamp(0.0, 1.0)
        };
        let ruim = self.vak * 1e-6;
        for kolom in nr(l[0] - ruim)..=nr(r[0] + ruim) {
            let (mut y0, mut y1) = (
                hoogte(kolom as f64 * self.vak),
                hoogte((kolom + 1) as f64 * self.vak),
            );
            if r[0] - l[0] < 1e-12 {
                (y0, y1) = (l[1], r[1]);
            }
            for rij in nr(y0.min(y1) - ruim)..=nr(y0.max(y1) + ruim) {
                if doe((kolom, rij)) {
                    return true;
                }
            }
        }
        false
    }

    fn erbij(&mut self, a: Vlak, b: Vlak) {
        let nr = self.stukken.len() as u32;
        self.stukken.push((a, b));
        let mut vakken = Vec::new();
        self.langs(a, b, |vak| {
            vakken.push(vak);
            false
        });
        for vak in vakken {
            self.vakken.entry(vak).or_default().push(nr);
        }
    }

    fn geraakt(&self, a: Vlak, b: Vlak) -> bool {
        self.langs(a, b, |vak| {
            self.vakken.get(&vak).is_some_and(|lijst| {
                lijst.iter().any(|nr| {
                    let (c, d) = self.stukken[*nr as usize];
                    raakt(a, b, c, d)
                })
            })
        })
    }
}

/// `ab` zonder de uiterste puntjes, want die liggen op kruin en teen.
fn binnenkant(a: Vlak, b: Vlak, marge: f64) -> (Vlak, Vlak) {
    let d = min(b, a);
    let f = (marge / lengte(d)).min(0.4);
    let op = |f: f64| [a[0] + d[0] * f, a[1] + d[1] * f];
    (op(f), op(1.0 - f))
}

/// Een deel van het talud waar kruin en teen elkaar niet kruisen. De teen loopt
/// dezelfde kant op als de kruin.
struct Vak {
    kruin: Keten,
    teen: Keten,
    /// Het talud ligt links van de kruin, en dus rechts van de teen.
    links: bool,
    afstand: f64,
    raster: Raster,
}

/// Een plek op de kruin met zijn plek op de teen.
#[derive(Debug, Clone, Copy)]
struct Paar {
    k: f64,
    t: f64,
}

fn raster_van(kruin: &Keten, teen: &Keten) -> Raster {
    let aantal = (kruin.p.len() + teen.p.len()) as f64;
    let vak = (kruin.totaal() + teen.totaal()) / aantal.max(200.0);
    let mut raster = Raster::nieuw(vak);
    for keten in [kruin, teen] {
        for w in keten.p.windows(2) {
            raster.erbij(vlak(w[0]), vlak(w[1]));
        }
    }
    raster
}

impl Vak {
    fn nieuw(kruin: Keten, teen: Keten, afstand: f64) -> Option<Self> {
        let raster = raster_van(&kruin, &teen);
        // Aan welke kant van `a` ligt `b`? De meeste plekken beslissen.
        let kant = |a: &Keten, b: &Keten| {
            let mut stem = 0;
            for i in 0..200 {
                let s = a.totaal() * (f64::from(i) + 0.5) / 200.0;
                let van = vlak(a.op(s));
                let naar = vlak(b.op(b.dichtstbij(van)));
                if lengte(min(naar, van)) < afstand * 1e-3 {
                    continue;
                }
                let (p, q) = binnenkant(van, naar, afstand * 1e-5);
                if !raster.geraakt(p, q) {
                    stem += if a.links(s, naar) { 1 } else { -1 };
                }
            }
            (stem != 0).then_some(stem > 0)
        };
        let links = kant(&kruin, &teen)?;
        let teen = if kant(&teen, &kruin)? == links {
            teen.omgekeerd()
        } else {
            teen
        };
        let mut vak = Self {
            kruin,
            teen,
            links,
            afstand,
            raster,
        };
        vak.kies_begin()?;
        Some(vak)
    }

    /// Een gesloten lijn heeft geen begin; kies er een dat bij de andere past.
    fn kies_begin(&mut self) -> Option<()> {
        match (self.kruin.gesloten, self.teen.gesloten) {
            (false, false) => {}
            (true, false) => {
                let s = self.kruin.dichtstbij(vlak(self.teen.p[0]));
                self.kruin = self.kruin.begin_op(s);
            }
            (false, true) => {
                let laatste = self.kruin.p.len() - 1;
                let [van, tot] = [0, laatste].map(|i| self.teen.dichtstbij(vlak(self.kruin.p[i])));
                let rest = (van - tot).rem_euclid(self.teen.totaal());
                self.teen = self.teen.begin_op(van - rest / 2.0);
            }
            (true, true) => {
                let kortste = (0..200)
                    .filter_map(|i| {
                        let k = self.kruin.totaal() * f64::from(i) / 200.0;
                        let p = vlak(self.kruin.op(k));
                        let t = self.teen.dichtstbij(p);
                        let l = lengte(min(vlak(self.teen.op(t)), p));
                        self.mag(k, t).then_some((l, k, t))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0))?;
                self.kruin = self.kruin.begin_op(kortste.1);
                self.teen = self.teen.begin_op(kortste.2);
            }
        }
        Some(())
    }

    /// De kosten van de lijn van `k` naar `t`: het kwadraat van de lengte, met
    /// een toeslag als hij scheef op de kruin staat. `None` als hij te scheef is
    /// of aan de verkeerde kant ligt.
    fn kosten(&self, k: f64, normaal: Vlak, t: f64) -> Option<f64> {
        let (p, q) = (vlak(self.kruin.op(k)), vlak(self.teen.op(t)));
        let v = min(q, p);
        let l = lengte(v);
        if l < self.afstand * 0.02 {
            return None;
        }
        let cos = punt(normaal, v) / l;
        if cos < MIN_COS
            || self.kruin.links(k, q) != self.links
            || self.teen.links(t, p) == self.links
            || self.scheert(t, v)
        {
            return None;
        }
        Some((l * (1.0 + HAAKS * (1.0 - cos)) / self.afstand).powi(2))
    }

    /// Loopt `v` op `t` bijna evenwijdig aan de teen?
    fn scheert(&self, t: f64, v: Vlak) -> bool {
        let normaal = self.teen.normaal(t, self.afstand * 0.1, self.links);
        punt(normaal, v).abs() < MIN_SIN_TEEN * lengte(v)
    }

    /// Kruist de lijn van `k` naar `t` nergens kruin of teen?
    fn vrij(&self, k: f64, t: f64) -> bool {
        let (p, q) = binnenkant(
            vlak(self.kruin.op(k)),
            vlak(self.teen.op(t)),
            self.afstand * 1e-5,
        );
        !self.raster.geraakt(p, q)
    }

    fn normaal(&self, k: f64) -> Vlak {
        // Ruimer dan een kort lijntje heeft geen zin.
        let ruim = (2.0 * self.afstand).min(self.kruin.totaal() / 8.0);
        self.kruin.normaal(k, ruim, self.links)
    }

    fn mag(&self, k: f64, t: f64) -> bool {
        self.kosten(k, self.normaal(k), t).is_some() && self.vrij(k, t)
    }

    fn plekken(&self) -> Vec<f64> {
        let totaal = self.kruin.totaal();
        if self.kruin.gesloten {
            // Een even aantal, zodat lang en kort ook bij de naad afwisselen.
            let aantal = ((totaal / self.afstand / 2.0).round() * 2.0).max(4.0);
            (0..aantal as usize)
                .map(|i| totaal * i as f64 / aantal)
                .collect()
        } else {
            let aantal = (totaal / self.afstand + 1e-6).floor() as usize;
            (0..=aantal)
                .map(|i| (i as f64 * self.afstand).min(totaal))
                .collect()
        }
    }

    /// De kosten van een stap langs de teen, `stappen` plekken verder.
    fn stap(&self, van: f64, tot: f64, stappen: f64) -> f64 {
        let e = (tot - van) / self.afstand - stappen;
        GELIJKMATIG * (e * e).min(36.0) / stappen
    }

    /// De beste reeks: per plek hooguit één lijn, en langs de teen nooit terug.
    fn koppel(&self) -> Vec<Paar> {
        struct Knoop {
            paar: Paar,
            plek: usize,
            vorige: Option<usize>,
        }
        let plekken = self.plekken();
        let aantal = ((self.teen.totaal() / self.afstand * 4.0).ceil() as usize).max(8);
        let teen_op = |j: usize| self.teen.totaal() * j as f64 / aantal as f64;
        let ver = (6 * aantal) / ((self.teen.totaal() / self.afstand).ceil() as usize).max(1);

        let mut knopen: Vec<Knoop> = Vec::new();
        // Per plek op de teen de goedkoopste reeks die daar eindigt.
        let mut stand: Vec<Option<(f64, usize)>> = vec![None; aantal + 1];
        for (i, &k) in plekken.iter().enumerate() {
            let normaal = self.normaal(k);
            let mut kandidaten: Vec<(f64, usize)> = (0..=aantal)
                .filter_map(|j| Some((self.kosten(k, normaal, teen_op(j))?, j)))
                .collect();
            kandidaten.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut laagste = None;
            let mut goed: Vec<(f64, usize)> = Vec::new();
            for (kosten, j) in kandidaten {
                if laagste.is_some_and(|l| kosten > l + OVERSLAAN) {
                    break;
                }
                if self.vrij(k, teen_op(j)) {
                    goed.push((kosten - *laagste.get_or_insert(kosten), j));
                }
            }
            goed.sort_by_key(|(_, j)| *j);

            let mut nieuw = Vec::with_capacity(goed.len());
            // Het minimum van alles wat verder terug ligt dan `ver`.
            let mut achter: Option<(f64, usize)> = None;
            let mut tot = 0;
            let beter = |a: Option<(f64, usize)>, b: (f64, usize)| match a {
                Some(a) if a.0 <= b.0 => Some(a),
                _ => Some(b),
            };
            for (kosten, j) in goed {
                while tot + ver < j {
                    if let Some((c, n)) = stand[tot] {
                        achter = beter(achter, (c + GELIJKMATIG * 36.0, n));
                    }
                    tot += 1;
                }
                let mut best = achter;
                for (jj, stand) in stand.iter().enumerate().take(j + 1).skip(tot) {
                    if let Some((c, n)) = *stand {
                        let stappen = (i - knopen[n].plek) as f64;
                        let stap = self.stap(teen_op(jj), teen_op(j), stappen);
                        best = beter(best, (c + stap, n));
                    }
                }
                // Een gekoppelde plek scheelt de kosten van overslaan.
                let (c, vorige) = match best {
                    Some((c, n)) if c < 0.0 => (c, Some(n)),
                    _ => (0.0, None),
                };
                nieuw.push((j, c + kosten - OVERSLAAN, vorige));
            }
            for (j, c, vorige) in nieuw {
                if stand[j].is_none_or(|(oud, _)| c < oud) {
                    stand[j] = Some((c, knopen.len()));
                    knopen.push(Knoop {
                        paar: Paar { k, t: teen_op(j) },
                        plek: i,
                        vorige,
                    });
                }
            }
        }
        let mut nu = stand
            .iter()
            .flatten()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, n)| *n);
        let mut paren = Vec::new();
        while let Some(n) = nu {
            paren.push(knopen[n].paar);
            nu = knopen[n].vorige;
        }
        paren.reverse();
        loop {
            self.verfijn(&mut paren);
            let aantal = paren.len();
            self.zonder_scheve_einden(&mut paren);
            // Zonder scheve laatste lijn kunnen zijn buren weer recht gaan staan.
            if paren.len() == aantal {
                return paren;
            }
        }
    }

    /// Schuift de punten op de teen naar hun beste plek tussen de stappen van
    /// `koppel` in.
    fn verfijn(&self, paren: &mut [Paar]) {
        let totaal = self.teen.totaal();
        let normalen: Vec<Vlak> = paren.iter().map(|p| self.normaal(p.k)).collect();
        let mut stap = self.afstand / 8.0;
        while stap > self.afstand * 1e-4 {
            for _ in 0..2 {
                for i in 0..paren.len() {
                    let paar = paren[i];
                    let vorige = i.checked_sub(1).map(|j| paren[j]);
                    let volgende = paren.get(i + 1).copied();
                    let onder = vorige.map_or(0.0, |p| p.t);
                    let boven = volgende.map_or(totaal, |p| p.t);
                    let stappen = |a: Paar, b: Paar| ((b.k - a.k) / self.afstand).max(0.5);
                    let som = |t: f64| {
                        let hier = Paar { k: paar.k, t };
                        Some(
                            self.kosten(paar.k, normalen[i], t)?
                                + vorige.map_or(0.0, |v| self.stap(v.t, t, stappen(v, hier)))
                                + volgende.map_or(0.0, |v| self.stap(t, v.t, stappen(hier, v))),
                        )
                    };
                    let mut best = som(paar.t).unwrap_or(f64::INFINITY);
                    for t in [paar.t - stap, paar.t + stap] {
                        let t = t.min(boven).max(onder);
                        if let Some(kosten) = som(t) {
                            if kosten < best - 1e-12 && self.vrij(paar.k, t) {
                                best = kosten;
                                paren[i].t = t;
                            }
                        }
                    }
                }
            }
            stap /= 2.0;
        }
    }

    /// Steekt de kruin verder door dan de teen, dan worden de laatste lijnen naar
    /// het eindpunt van de teen getrokken. Wat daar schever staat dan de lijn
    /// ernaast, hoort er niet.
    fn zonder_scheve_einden(&self, paren: &mut Vec<Paar>) {
        if self.teen.gesloten {
            return;
        }
        let totaal = self.teen.totaal();
        let klein = self.afstand * 0.05;
        let binnen = |p: &Paar| p.t > klein && p.t < totaal - klein;
        // De hoek met de loodlijn op de kruin.
        let hoek = |p: &Paar| {
            let v = min(vlak(self.teen.op(p.t)), vlak(self.kruin.op(p.k)));
            let n = self.normaal(p.k);
            kruis(n, v).atan2(punt(n, v))
        };
        let eerste = paren.iter().find(|p| binnen(p)).map(hoek);
        let laatste = paren.iter().rev().find(|p| binnen(p)).map(hoek);
        paren.retain(|p| {
            let naast = if p.t <= klein { eerste } else { laatste };
            binnen(p)
                || hoek(p).abs() < MAX_SCHEEF_EIND
                    && naast.is_none_or(|naast| (hoek(p) - naast).abs() < MAX_KNIK_EIND)
        });
    }

    /// In een buitenbocht ligt de teen veel verder uit elkaar dan de kruin. Valt
    /// er een gat, dan komen er lijnen bij.
    fn vul_gaten(&self, paren: Vec<Paar>) -> Vec<Paar> {
        let mut gaten: Vec<f64> = paren.windows(2).map(|w| w[1].t - w[0].t).collect();
        gaten.sort_by(f64::total_cmp);
        let gewoon = gaten.get(gaten.len() / 2).copied().unwrap_or(0.0);
        let grens = (3.0 * self.afstand).max(2.5 * gewoon);
        let mut uit = Vec::with_capacity(paren.len());
        let (kl, tl) = (self.kruin.totaal(), self.teen.totaal());
        // Bij een gesloten talud is de eerste lijn ook de buur van de laatste.
        let rondom = (self.kruin.gesloten && self.teen.gesloten)
            .then(|| {
                paren.first().map(|p| Paar {
                    k: p.k + kl,
                    t: p.t + tl,
                })
            })
            .flatten();
        for (i, paar) in paren.iter().enumerate() {
            uit.push(*paar);
            let Some(volgende) = paren.get(i + 1).copied().or(rondom) else {
                continue;
            };
            let gat = volgende.t - paar.t;
            let recht = lengte(min(
                vlak(self.teen.op_rond(volgende.t)),
                vlak(self.teen.op(paar.t)),
            ));
            // Alleen tussen buren, en niet als de teen er een inham heeft.
            if gat <= grens || recht < gat / 2.0 || volgende.k - paar.k > 1.5 * self.afstand {
                continue;
            }
            let delen = (gat / (2.0 * self.afstand).max(gewoon)).ceil();
            for n in 1..delen as usize {
                let f = n as f64 / delen;
                let extra = Paar {
                    k: self.kruin.rond(paar.k + (volgende.k - paar.k) * f),
                    t: self.teen.rond(paar.t + gat * f),
                };
                if self.kosten_ruim(extra) && self.vrij(extra.k, extra.t) {
                    uit.push(extra);
                }
            }
        }
        uit
    }

    /// Als `kosten`, maar zonder eis aan de hoek: in een waaier staan de lijnen
    /// per definitie scheef.
    fn kosten_ruim(&self, p: Paar) -> bool {
        let (a, b) = (vlak(self.kruin.op(p.k)), vlak(self.teen.op(p.t)));
        self.kruin.links(p.k, b) == self.links
            && self.teen.links(p.t, a) != self.links
            && !self.scheert(p.t, min(b, a))
    }
}

/// Laat elke lijn weg die een eerdere kruist. Hoort niets te vinden, maar kruin
/// en teen kunnen zelf ook kruisen.
fn zonder_kruisingen(lijnen: Vec<(Punt, Punt)>, afstand: f64) -> Vec<(Punt, Punt)> {
    let som: f64 = lijnen
        .iter()
        .map(|(a, b)| lengte(min(vlak(*b), vlak(*a))))
        .sum();
    let mut raster = Raster::nieuw((som / lijnen.len().max(1) as f64).max(afstand));
    lijnen
        .into_iter()
        .filter(|(a, b)| {
            let (a, b) = binnenkant(vlak(*a), vlak(*b), afstand * 1e-3);
            let vrij = !raster.geraakt(a, b);
            if vrij {
                raster.erbij(a, b);
            }
            vrij
        })
        .collect()
}

/// Waar kruin en teen elkaar kruisen, als plek op beide.
fn snijpunten(a: &Keten, b: &Keten) -> Vec<(f64, f64)> {
    let mut raster = Raster::nieuw((a.totaal() + b.totaal()) / 200.0);
    for w in b.p.windows(2) {
        raster.erbij(vlak(w[0]), vlak(w[1]));
    }
    let mut uit: Vec<(f64, f64)> = Vec::new();
    for i in 0..a.p.len() - 1 {
        let (p, r) = (vlak(a.p[i]), a.richting(i));
        let mut bij = Vec::new();
        raster.langs(p, vlak(a.p[i + 1]), |vak| {
            bij.extend(raster.vakken.get(&vak).into_iter().flatten().copied());
            false
        });
        bij.sort_unstable();
        bij.dedup();
        for j in bij.into_iter().map(|j| j as usize) {
            let (q, t) = (vlak(b.p[j]), b.richting(j));
            let noemer = kruis(r, t);
            if noemer.abs() < 1e-12 * lengte(r) * lengte(t) {
                continue;
            }
            let (f, g) = (kruis(min(q, p), t) / noemer, kruis(min(q, p), r) / noemer);
            if (0.0..=1.0).contains(&f) && (0.0..=1.0).contains(&g) {
                uit.push((
                    a.s[i] + (a.s[i + 1] - a.s[i]) * f,
                    b.s[j] + (b.s[j + 1] - b.s[j]) * g,
                ));
            }
        }
    }
    uit.sort_by(|a, b| a.0.total_cmp(&b.0));
    uit
}

/// Verdeelt het talud op de plekken waar kruin en teen elkaar kruisen of raken,
/// zoals bij de overgang van ophoging naar ontgraving.
fn vakken(kruin: Keten, teen: Keten, klein: f64) -> Result<Vec<(Keten, Keten)>, String> {
    let mut snij = snijpunten(&kruin, &teen);
    snij.dedup_by(|a, b| (a.0 - b.0).abs() < klein && (a.1 - b.1).abs() < klein);
    let (kl, tl) = (kruin.totaal(), teen.totaal());
    if !kruin.gesloten && !teen.gesloten {
        // Een gedeeld begin of eind verdeelt niets.
        let rand = |s: f64, l: f64| s < klein || s > l - klein;
        snij.retain(|(k, t)| !(rand(*k, kl) && rand(*t, tl)));
    }
    if snij.is_empty() {
        return Ok(vec![(kruin, teen)]);
    }
    let op = snij.windows(2).all(|w| w[0].1 < w[1].1);
    let neer = snij.windows(2).all(|w| w[0].1 > w[1].1);
    if kruin.gesloten || teen.gesloten || !(op || neer) {
        return Err(
            "kruin en teen kruisen elkaar op een manier die geen talud oplevert.".to_string(),
        );
    }
    let mut teen = teen;
    if snij.len() == 1 {
        // Eén kruising zegt niets over de richting; de uiteinden wel.
        let ver = |a: Punt, b: Punt| lengte(min(vlak(a), vlak(b)));
        let (k0, k1) = (kruin.p[0], kruin.p[kruin.p.len() - 1]);
        let (t0, t1) = (teen.p[0], teen.p[teen.p.len() - 1]);
        if ver(k0, t0) + ver(k1, t1) > ver(k0, t1) + ver(k1, t0) {
            teen = teen.omgekeerd();
            snij[0].1 = tl - snij[0].1;
        }
    } else if neer {
        teen = teen.omgekeerd();
        for s in &mut snij {
            s.1 = tl - s.1;
        }
    }
    snij.insert(0, (0.0, 0.0));
    snij.push((kl, tl));
    Ok(snij
        .windows(2)
        .filter(|w| w[1].0 - w[0].0 > klein && w[1].1 - w[0].1 > klein)
        .map(|w| (kruin.deel(w[0].0, w[1].0), teen.deel(w[0].1, w[1].1)))
        .collect())
}

/// Berekent de taludlijnen, om de `afstand` langs de kruin, om en om lang en
/// kort. Eenheden zijn die van de tekening.
pub fn bereken(kruin: &Lijn, teen: &Lijn, afstand: f64) -> Result<Talud, String> {
    if !(afstand.is_finite() && afstand > 0.0) {
        return Err("de afstand moet groter zijn dan 0.".to_string());
    }
    // Rond nul rekenen: RD-coördinaten zijn groot en kosten nauwkeurigheid.
    let nul = *kruin.punten.first().ok_or("de kruin heeft geen punten.")?;
    let klein = afstand * 1e-6;
    let keten = |lijn: &Lijn, naam: &str| {
        let punten = lijn
            .punten
            .iter()
            .map(|p| [p[0] - nul[0], p[1] - nul[1], p[2]]);
        Keten::nieuw(punten, lijn.gesloten, klein)
            .ok_or_else(|| format!("de {naam} is geen bruikbare lijn."))
    };
    let (mut kruin, mut teen) = (keten(kruin, "kruin")?, keten(teen, "teen")?);
    if kruin.totaal().max(teen.totaal()) / afstand > MAX_LIJNEN {
        return Err(format!(
            "dit worden meer dan {MAX_LIJNEN} lijnen; kies een grotere afstand."
        ));
    }
    let hoogten = || kruin.p.iter().chain(&teen.p).map(|p| p[2]);
    let hoogste = hoogten().fold(f64::NEG_INFINITY, f64::max);
    let laagste = hoogten().fold(f64::INFINITY, f64::min);
    let mut talud = Talud {
        is_3d: hoogste - laagste > klein,
        ..Talud::default()
    };
    if teen.gemiddelde_hoogte() > kruin.gemiddelde_hoogte() + klein {
        std::mem::swap(&mut kruin, &mut teen);
        talud.omgewisseld = true;
    }
    let heel = raster_van(&kruin, &teen);
    let geheel = [kruin.clone(), teen.clone()];
    let mut paren: Vec<(Punt, Punt)> = Vec::new();
    for (mut kruin, mut teen) in vakken(kruin, teen, afstand * 1e-3)? {
        if teen.gemiddelde_hoogte() > kruin.gemiddelde_hoogte() + klein {
            std::mem::swap(&mut kruin, &mut teen);
        }
        let Some(vak) = Vak::nieuw(kruin, teen, afstand) else {
            continue;
        };
        let reeks = vak.koppel();
        talud.zonder_teen += vak.plekken().len() - reeks.len();
        paren.extend(
            vak.vul_gaten(reeks)
                .into_iter()
                .map(|p| (vak.kruin.op(p.k), vak.teen.op(p.t))),
        );
    }
    // Per vak is dit al nagekeken; hier ook tegen de rest van kruin en teen.
    paren.retain(|(a, b)| {
        // Waar kruin en teen elkaar raken is het talud nul breed.
        let breed = [*a, *b].iter().all(|p| {
            geheel.iter().any(|keten| {
                let naast = vlak(keten.op(keten.dichtstbij(vlak(*p))));
                lengte(min(naast, vlak(*p))) > afstand * 0.02
            })
        });
        let (a, b) = binnenkant(vlak(*a), vlak(*b), afstand * 1e-5);
        breed && !heel.geraakt(a, b)
    });
    let paren = zonder_kruisingen(paren, afstand);
    if paren.is_empty() {
        return Err("kruin en teen liggen nergens tegenover elkaar.".to_string());
    }
    let terug = |p: Punt| [p[0] + nul[0], p[1] + nul[1], p[2]];
    talud.lijnen = paren
        .into_iter()
        .enumerate()
        .map(|(i, (hoog, laag))| {
            let (hoog, laag) = if laag[2] > hoog[2] + klein {
                (laag, hoog)
            } else {
                (hoog, laag)
            };
            let lang = i % 2 == 0;
            let naar = if lang { laag } else { tussen(hoog, laag, 0.5) };
            Taludlijn {
                van: terug(hoog),
                naar: terug(naar),
                lang,
            }
        })
        .collect();
    Ok(talud)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lijn(punten: &[(f64, f64)], z: f64) -> Lijn {
        Lijn {
            punten: punten.iter().map(|(x, y)| [*x, *y, z]).collect(),
            gesloten: false,
        }
    }
    fn rond(mut lijn: Lijn) -> Lijn {
        lijn.gesloten = true;
        lijn
    }
    fn boog(mx: f64, my: f64, r: f64, van: f64, tot: f64) -> Vec<(f64, f64)> {
        (0..=60)
            .map(|i| (van + (tot - van) * f64::from(i) / 60.0).to_radians())
            .map(|h| (mx + r * h.cos(), my + r * h.sin()))
            .collect()
    }
    /// Een U met een halfronde bodem, `uit` meter buiten straal 10.
    fn u_vorm(uit: f64, hoogte: f64) -> Vec<(f64, f64)> {
        let mut p = vec![(-10.0 - uit, hoogte)];
        p.extend(boog(0.0, 0.0, 10.0 + uit, 180.0, 360.0));
        p.push((10.0 + uit, hoogte));
        p
    }

    /// Wat altijd moet gelden: geen lijn kruist een andere, de kruin of de teen,
    /// en elke lijn begint op de ene lijn en loopt naar de andere.
    fn keur(kruin: &Lijn, teen: &Lijn, talud: &Talud, afstand: f64, geval: &str) {
        let klein = afstand * 1e-3;
        let ketens = [kruin, teen]
            .map(|l| Keten::nieuw(l.punten.iter().copied(), l.gesloten, 1e-9).unwrap());
        let stukken: Vec<(Vlak, Vlak)> = talud
            .lijnen
            .iter()
            .map(|l| binnenkant(vlak(l.van), vlak(l.naar), klein))
            .collect();
        for (i, (a, b)) in stukken.iter().enumerate() {
            for (c, d) in &stukken[i + 1..] {
                assert!(!raakt(*a, *b, *c, *d), "{geval}: twee lijnen kruisen");
            }
            for w in ketens.iter().flat_map(|k| k.p.windows(2)) {
                assert!(
                    !raakt(*a, *b, vlak(w[0]), vlak(w[1])),
                    "{geval}: lijn {i} kruist kruin of teen: {:?} {w:?}\n{:?}",
                    talud.lijnen[i],
                    ketens.each_ref().map(|k| &k.p)
                );
            }
            let l = &talud.lijnen[i];
            assert!(l.van[2] >= l.naar[2] - 1e-9, "{geval}: loopt omhoog");
            let bij =
                |k: &Keten, p: Punt| lengte(min(vlak(k.op(k.dichtstbij(vlak(p)))), vlak(p))) < 1e-6;
            assert!(ketens.iter().any(|k| bij(k, l.van)), "{geval}: begint los");
            assert!(
                !l.lang || ketens.iter().any(|k| bij(k, l.naar)),
                "{geval}: eindigt los"
            );
        }
    }

    fn maak(kruin: &Lijn, teen: &Lijn, afstand: f64, geval: &str) -> Talud {
        let talud = bereken(kruin, teen, afstand).unwrap_or_else(|e| panic!("{geval}: {e}"));
        keur(kruin, teen, &talud, afstand, geval);
        if let Ok(map) = std::env::var("TALUD_SVG") {
            teken(&map, geval, kruin, teen, &talud);
        }
        talud
    }

    /// Met `TALUD_SVG=map` komt er van elk geval een plaatje, om na te kijken.
    fn teken(map: &str, geval: &str, kruin: &Lijn, teen: &Lijn, talud: &Talud) {
        let alle = || kruin.punten.iter().chain(&teen.punten);
        let rand = |i: usize, f: fn(f64, f64) -> f64, s: f64| alle().map(|p| p[i]).fold(s, f);
        let (x0, x1) = (
            rand(0, f64::min, f64::INFINITY),
            rand(0, f64::max, f64::NEG_INFINITY),
        );
        let (y0, y1) = (
            rand(1, f64::min, f64::INFINITY),
            rand(1, f64::max, f64::NEG_INFINITY),
        );
        let schaal = 760.0 / (x1 - x0).max(y1 - y0);
        let xy = |p: &Punt| {
            format!(
                "{:.2},{:.2}",
                20.0 + (p[0] - x0) * schaal,
                20.0 + (y1 - p[1]) * schaal
            )
        };
        let mut svg = format!(
            "<svg xmlns='http://www.w3.org/2000/svg' width='800' height='{}'>\
             <rect width='100%' height='100%' fill='white'/>",
            40.0 + (y1 - y0) * schaal
        );
        let mut pad = |punten: Vec<String>, dicht: bool, kleur: &str, dikte: f64| {
            let soort = if dicht { "polygon" } else { "polyline" };
            svg.push_str(&format!(
                "<{soort} points='{}' fill='none' stroke='{kleur}' stroke-width='{dikte}'/>",
                punten.join(" ")
            ));
        };
        for l in &talud.lijnen {
            let (kleur, dikte) = if l.lang {
                ("green", 1.0)
            } else {
                ("black", 1.6)
            };
            pad(vec![xy(&l.van), xy(&l.naar)], false, kleur, dikte);
        }
        for (l, kleur) in [(kruin, "red"), (teen, "blue")] {
            pad(l.punten.iter().map(xy).collect(), l.gesloten, kleur, 2.5);
        }
        svg.push_str("</svg>");
        std::fs::write(format!("{map}/{}.svg", geval.replace(' ', "_")), svg).unwrap();
    }

    #[test]
    fn recht_talud_om_de_meter() {
        let kruin = lijn(&[(0.0, 5.0), (20.0, 5.0)], 0.0);
        // De teen is andersom getekend; dat mag niets uitmaken.
        let teen = lijn(&[(20.0, 0.0), (0.0, 0.0)], 0.0);
        let talud = maak(&kruin, &teen, 1.0, "recht");
        assert_eq!((talud.lijnen.len(), talud.zonder_teen), (21, 0));
        assert!(!talud.is_3d && !talud.omgewisseld);
        for (i, l) in talud.lijnen.iter().enumerate() {
            assert_eq!(l.lang, i % 2 == 0);
            assert!((l.van[0] - i as f64).abs() < 1e-6 && (l.van[1] - 5.0).abs() < 1e-9);
            assert!((l.naar[0] - i as f64).abs() < 1e-3, "lijn {i}: {l:?}");
            let y = if l.lang { 0.0 } else { 2.5 };
            assert!((l.naar[1] - y).abs() < 1e-9);
        }
    }

    #[test]
    fn hoogte_loopt_van_hoog_naar_laag() {
        let kruin = Lijn {
            punten: vec![[0.0, 5.0, 3.0], [20.0, 5.0, 5.0]],
            gesloten: false,
        };
        let teen = lijn(&[(0.0, 0.0), (20.0, 0.0)], 1.0);
        for (a, b, om) in [(&kruin, &teen, false), (&teen, &kruin, true)] {
            let talud = maak(a, b, 1.0, "hoogte");
            assert!(talud.is_3d);
            assert_eq!(talud.omgewisseld, om);
            let l = &talud.lijnen[10];
            assert!((l.van[2] - 4.0).abs() < 1e-6 && (l.naar[2] - 1.0).abs() < 1e-9);
            let kort = &talud.lijnen[11];
            assert!((kort.naar[2] - (kort.van[2] + 1.0) / 2.0).abs() < 1e-9);
        }
    }

    #[test]
    fn u_vormen() {
        let binnen = lijn(&u_vorm(0.0, 30.0), 0.0);
        let buiten = lijn(&u_vorm(4.0, 30.0), 0.0);
        let smal = lijn(&u_vorm(-8.0, 30.0), 0.0);
        for (a, b, geval) in [
            (&binnen, &buiten, "u naar buiten"),
            (&buiten, &binnen, "u naar binnen"),
            (&binnen, &smal, "u smal binnen"),
            (&smal, &binnen, "u smal kruin"),
        ] {
            let talud = maak(a, b, 1.0, geval);
            assert_eq!(talud.zonder_teen, 0, "{geval}");
            // Nergens naar het andere been.
            let breed = if geval.contains("smal") { 9.5 } else { 5.0 };
            for l in &talud.lijnen {
                assert!(
                    lengte(min(vlak(l.naar), vlak(l.van))) < breed,
                    "{geval}: {l:?}"
                );
            }
        }
        // De teen houdt halverwege het rechterbeen op. Daar mag niets naar het
        // linkerbeen schieten.
        let mut kort = u_vorm(-4.0, 30.0);
        *kort.last_mut().unwrap() = (6.0, 5.0);
        let kort = lijn(&kort, 0.0);
        let talud = maak(&binnen, &kort, 1.0, "u halve teen");
        assert!(talud.zonder_teen > 15);
        for l in &talud.lijnen {
            assert!(lengte(min(vlak(l.naar), vlak(l.van))) < 6.0, "{l:?}");
        }
    }

    #[test]
    fn hoeken_en_gesloten_lijnen() {
        let vierkant = |r: f64| rond(lijn(&[(-r, -r), (r, -r), (r, r), (-r, r)], 0.0));
        for (a, b, geval) in [
            (vierkant(10.0), vierkant(16.0), "terp"),
            (vierkant(16.0), vierkant(10.0), "vijver"),
        ] {
            let talud = maak(&a, &b, 1.0, geval);
            assert_eq!(talud.zonder_teen, 0, "{geval}");
        }
        // Andersom getekend en met een ander beginpunt.
        let mut b = vierkant(16.0);
        b.punten.reverse();
        b.punten.rotate_left(1);
        assert_eq!(maak(&vierkant(10.0), &b, 1.0, "terp om").zonder_teen, 0);

        let l = |r: f64| lijn(&[(-30.0, r), (r, r), (r, -30.0)], 0.0);
        maak(&l(0.0), &l(6.0), 1.0, "buitenhoek");
        maak(&l(6.0), &l(0.0), 1.0, "binnenhoek");
        let cirkel = |r| rond(lijn(&boog(0.0, 0.0, r, 0.0, 354.0), 0.0));
        maak(&cirkel(3.0), &cirkel(12.0), 1.0, "cirkel");
        // Bijna gesloten, met een open teen.
        let open = lijn(&boog(0.0, 0.0, 14.0, 20.0, 340.0), 0.0);
        maak(&cirkel(9.0), &open, 1.0, "gesloten kruin open teen");
        maak(&open, &cirkel(9.0), 1.0, "open kruin gesloten teen");
    }

    #[test]
    fn inhammen_en_scheve_lijnen() {
        let recht = lijn(&[(0.0, 0.0), (60.0, 0.0)], 0.0);
        let inham = [
            (0.0, 6.0),
            (22.0, 6.0),
            (24.0, 18.0),
            (36.0, 18.0),
            (38.0, 6.0),
            (60.0, 6.0),
        ];
        maak(&lijn(&inham, 0.0), &recht, 1.0, "inham in kruin");
        maak(&recht, &lijn(&inham, 0.0), 1.0, "inham in teen");
        let zaag: Vec<_> = (0..13)
            .map(|i| (f64::from(i) * 5.0, if i % 2 == 0 { 4.0 } else { 9.0 }))
            .collect();
        maak(&lijn(&zaag, 0.0), &recht, 1.0, "zaag kruin");
        maak(&recht, &lijn(&zaag, 0.0), 1.0, "zaag teen");
        maak(
            &recht,
            &lijn(&[(0.0, 0.0), (60.0, 20.0)], 0.0),
            1.0,
            "uitlopend",
        );
        maak(
            &recht,
            &lijn(&[(10.0, 5.0), (30.0, 5.0)], 0.0),
            1.0,
            "korte teen",
        );
    }

    /// Uit de praktijk: de teen stopt eerder dan de kruin. De laatste lijn werd
    /// naar het eindpunt van de teen getrokken en stond scheef.
    #[test]
    fn laatste_lijn_staat_niet_scheef() {
        // Nagetekend van een schermafdruk; een meter is ongeveer 14 pixels.
        let kruin = [(851.0, -923.0), (903.0, -692.0), (1365.0, -675.0)];
        for eind in 0..12 {
            let f = f64::from(eind) * 0.03;
            let teen = [
                (797.0 + 96.0 * f, -833.0 + 155.0 * f),
                (893.0, -678.0),
                (1387.0, -659.0),
            ];
            let talud = maak(
                &lijn(&kruin, 0.0),
                &lijn(&teen, 0.0),
                14.4,
                &format!("teen stopt eerder {eind}"),
            );
            let hoek = |l: &Taludlijn| (l.naar[1] - l.van[1]).atan2(l.naar[0] - l.van[0]);
            // Bij de korte teen horen de eerste lijnen bijna evenwijdig te zijn.
            for w in talud.lijnen[..5].windows(2) {
                let verschil = (hoek(&w[0]) - hoek(&w[1])).sin().abs().to_degrees();
                assert!(verschil < 6.0, "{eind}: {verschil}");
            }
        }
    }

    /// Van ophoging naar ontgraving: de lijnen kruisen, en aan elke kant loopt
    /// het talud van hoog naar laag.
    #[test]
    fn kruisende_kruin_en_teen() {
        let a = Lijn {
            punten: vec![[0.0, 0.0, 5.0], [60.0, 0.0, 5.0]],
            gesloten: false,
        };
        let b = Lijn {
            punten: vec![[0.0, 8.0, 2.0], [60.0, -8.0, 8.0]],
            gesloten: false,
        };
        let talud = maak(&a, &b, 1.0, "kruisend");
        assert!(talud
            .lijnen
            .iter()
            .any(|l| l.van[1] == 0.0 && l.van[0] < 30.0));
        assert!(talud
            .lijnen
            .iter()
            .any(|l| l.van[1] < 0.0 && l.van[0] > 30.0));
        let mut om = b.clone();
        om.punten.reverse();
        assert_eq!(
            maak(&a, &om, 1.0, "kruisend om").lijnen.len(),
            talud.lijnen.len()
        );
    }

    #[test]
    fn grote_coordinaten_en_foute_invoer() {
        let schuif = |l: Lijn| Lijn {
            punten: l
                .punten
                .iter()
                .map(|p| [p[0] + 155_000.0, p[1] + 463_000.0, p[2]])
                .collect(),
            ..l
        };
        let (a, b) = (lijn(&u_vorm(0.0, 9.0), 3.0), lijn(&u_vorm(5.0, 9.0), 1.0));
        let hier = maak(&a, &b, 1.0, "klein");
        let (a, b) = (schuif(a), schuif(b));
        let ver = maak(&a, &b, 1.0, "rd");
        assert_eq!(hier.lijnen.len(), ver.lijnen.len());

        assert!(bereken(&a, &b, 0.0).is_err());
        assert!(bereken(&a, &b, 1e-4).is_err());
        assert!(bereken(&lijn(&[(1.0, 1.0), (1.0, 1.0)], 0.0), &b, 1.0).is_err());
        assert!(bereken(&a, &lijn(&[], 0.0), 1.0).is_err());
        assert!(bereken(&a, &a, 1.0).is_err());
    }

    /// Honderden willekeurige slingers: bochten, scherpe hoeken en inhammen.
    #[test]
    fn willekeurige_taluds_kruisen_nooit() {
        let mut zaad = 42_u64;
        let mut toeval = move || {
            zaad ^= zaad << 13;
            zaad ^= zaad >> 7;
            zaad ^= zaad << 17;
            (zaad % 10_000) as f64 / 10_000.0
        };
        let (mut gelukt, mut plekken, mut leeg) = (0, 0, 0);
        // Met `cargo test --release` ook de zeldzame gevallen.
        let gevallen = if cfg!(debug_assertions) { 300 } else { 3000 };
        for geval in 0..gevallen {
            let bocht = 0.2 + toeval() * 1.4;
            let maak_lijn = |rand: &mut dyn FnMut() -> f64, af: f64, ruis: f64| {
                let (mut x, mut y, mut h) = (0.0_f64, 0.0_f64, 0.0_f64);
                let mut punten = Vec::new();
                for i in 0..14 {
                    // Dezelfde slinger voor beide lijnen, plus eigen ruis.
                    h += bocht * (f64::from(i * 7 + geval)).sin();
                    x += 5.0 * h.cos();
                    y += 5.0 * h.sin();
                    punten.push([
                        x - h.sin() * af + (rand() - 0.5) * ruis,
                        y + h.cos() * af + (rand() - 0.5) * ruis,
                        af + rand(),
                    ]);
                }
                Lijn {
                    punten,
                    gesloten: false,
                }
            };
            let ruis = toeval() * 3.0;
            let teen_af = -2.0 - toeval() * 8.0;
            let kruin = maak_lijn(&mut toeval, 0.0, ruis);
            let teen = maak_lijn(&mut toeval, teen_af, ruis);
            if let Ok(talud) = bereken(&kruin, &teen, 1.0) {
                let naam = format!("toeval {geval}");
                keur(&kruin, &teen, &talud, 1.0, &naam);
                if geval < 12 {
                    if let Ok(map) = std::env::var("TALUD_SVG") {
                        teken(&map, &naam, &kruin, &teen, &talud);
                    }
                }
                gelukt += 1;
                plekken += talud.lijnen.len();
                leeg += talud.zonder_teen;
            }
        }
        println!("{gelukt} gelukt, {plekken} lijnen, {leeg} plekken leeg");
        assert!(gelukt * 3 > gevallen * 2, "{gelukt}");
    }
}
