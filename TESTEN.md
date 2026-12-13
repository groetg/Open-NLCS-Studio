# Testen — Fase 1 (nlcs_core + nlcs-zoek)

Dit document leg uit hoe je Fase 1 van de Open CAD Studio-kant van
NLCS-Opentool test. Er is in deze fase **nog geen tekenprogramma-scherm** —
die komt in Fase 2. Fase 1 bouwt alleen de NLCS-datalaag (`nlcs_core`) en een
commandoregel-hulpje (`nlcs-zoek`) waarmee je die data kunt controleren.

## 1. Wat is er nieuw

- Alle NLCS-tabellen (statussen, disciplines, hoofdgroepen, objecten,
  symbolen, arceringen) worden nu rechtstreeks uit de officiële
  `data/nlcs`-submodule gelezen door nieuwe, geteste Rust-code
  (`crates/nlcs_core`) — niet opnieuw met de hand overgetypt.
- `nlcs-zoek`: een commandoregel-programma waarmee je kunt opzoeken welke
  laagnaam, kleur, lijndikte en lijntype bij een NLCS-object horen, een
  bestaande laagnaam kunt laten uitleggen, en kunt zien welke symbool-DWG's
  bij een object horen.
- Een export `test/output/lagenlijst.csv` met **alle** gegenereerde lagen en
  hun eigenschappen, zodat je die in Excel/LibreOffice kunt vergelijken met
  wat je van InfraCAD/BricsCAD gewend bent.
- **Nieuw: je eigen RVV-verkeersbordenbibliotheek** (`A01`, `B01`, ...) is nu
  ook doorzoekbaar via `--symbolen`, duidelijk gelabeld als "eigen
  bibliotheek" zodat je nooit in de war raakt met de officiële NLCS-symbolen.
- **Nieuw: een persoonlijke kleur-/lijndikte-/lijntype-afwijking instellen,
  bekijken en terugzetten** (`--override-set`/`--override-get`/
  `--override-clear`/`--override-list`), met een duidelijk "AANGEPAST"-label
  zodra iets van de NLCS-standaard afwijkt — precies zoals NLCS dat toestaat.
- Nog geen Open CAD Studio-plugin, nog geen tekenscherm. Dat is Fase 2.

## 2. Installeren

Je hebt [Nix](https://nixos.org/download) nodig (op NixOS zit dat er al op).
Daarmee hoef je zelf geen Rust te installeren.

```bash
cd ~/Projects/NLCS-Opentool   # of waar je de repo hebt gecloned
git checkout opencad-studio
git pull
./scripts/test-install.sh
```

Dit bouwt het project, draait alle automatische tests, en schrijft
`test/output/lagenlijst.csv`. Op Windows gebruik je in plaats daarvan
`scripts\test-install.ps1` (vereist de Rust-toolchain via
[rustup.rs](https://rustup.rs), niet Nix).

## 3. Testscript als stappenplan

Open een terminal in de repo-map en volg deze stappen. Elke stap heeft het
**verwachte resultaat** erbij.

### Stap 1 — zoek een object op

```bash
nix develop -c cargo run -q -p nlcs_zoek -- opsluit
```

**Verwacht resultaat:** een lijst van meer dan 100 objecten waarvan de naam
"opsluit" bevat, elk met de volledige laagnaam per status (N/B/V/T/X/R) en
eventuele variant (-G/-S/...), plus kleur, lijndikte en lijntype. Bovenaan
moet `KANTOPSLUITING` staan met laagnamen als `B-VH-KANTOPSLUITING` (kleur 7,
lijndikte 0.18, lijntype CONTINUOUS).

### Stap 2 — laat een laagnaam uitleggen

```bash
nix develop -c cargo run -q -p nlcs_zoek -- --laag B-VH-KANTOPSLUITING_OPSLUITBAND-G
```

**Verwacht resultaat:**
```
'B-VH-KANTOPSLUITING_OPSLUITBAND-G' is een geldige NLCS-laagnaam:
  status:     B (bestaand werk)
  hoofdgroep: VH (VerHardingen)
  object:     KANTOPSLUITING_OPSLUITBAND
  variant:    G
  NLCS-conform: ja (verwacht kleur=150, lijndikte=0.18, lijntype=VH-OPSLUITBAND-SO)
```

### Stap 3 — een ongeldige laagnaam

```bash
nix develop -c cargo run -q -p nlcs_zoek -- --laag Q-VH-ASFALT-G
```

**Verwacht resultaat:** een duidelijke foutmelding dat "Q" geen bekende
NLCS-status is (de echte statussen zijn N, B, V, T, X, R).

### Stap 4 — symbolen bij een object

```bash
nix develop -c cargo run -q -p nlcs_zoek -- --symbolen TEKENBLAD
```

**Verwacht resultaat:** een lijst van tekenblad-symbolen (A0, A1, ...) met
het echte bestandspad naar de `.dwg` in `data/nlcs/symbolen/autocad/SAL/`.

**Bekende beperking (zie hieronder):** voor de meeste objecten — bijvoorbeeld
`--symbolen KOLK_COMBINATIE` — vindt dit commando **niets**, ook al bestaat
het symbool wél in de NLCS-bibliotheek. Dit komt doordat de naam van het
object in de objectentabel (bijv. `GWA_KOLK_COMBIKOLK`) en de naam van het
symbool in de symbolentabel (bijv. `SRI-KOLK_COMBINATIE-SO`) vaak niet op
elkaar lijken. Dit is geen bug in dit commando, maar een eigenschap van de
NLCS-data zelf — zie "Bekende beperkingen" onderaan.

### Stap 4b — RVV-verkeersborden (eigen bibliotheek)

```bash
nix develop -c cargo run -q -p nlcs_zoek -- --symbolen A01
```

**Verwacht resultaat:** een blok `[eigen bibliotheek: RVV-verkeersborden]`
met borden als `A01`, `A01-F`, `A01-S`, elk met de laag zoals die in de
brontekening staat en een verwijzing naar
`data/eigen/rvv_borden/RVV_borden.dwg`. Dit zijn **jouw eigen** borden, geen
NLCS-standaard — vandaar het aparte label.

### Stap 4c — een eigen kleurafwijking instellen en terugzetten

NLCS staat toe dat je van de standaardkleur afwijkt, zolang dat zichtbaar,
terug te zetten en onthouden is. Probeer dat hier uit:

```bash
nix develop -c cargo run -q -p nlcs_zoek -- --override-get B-VH-KANTOPSLUITING_OPSLUITBAND-G
```

**Verwacht resultaat:** de NLCS-standaard (kleur 150, lijndikte 0.18,
lijntype VH-OPSLUITBAND-SO), "Eigen (globale) afwijking: (geen)", en een
resultaat dat gelijk is aan de standaard.

```bash
nix develop -c cargo run -q -p nlcs_zoek -- --override-set B-VH-KANTOPSLUITING_OPSLUITBAND-G --kleur 3
```

**Verwacht resultaat:** bevestiging dat de afwijking is opgeslagen, gevolgd
door dezelfde `--override-get`-uitvoer, nu met kleur 3 in het resultaat en
de regel "Let op: deze laag wijkt af van de NLCS-standaard (AANGEPAST)."

```bash
nix develop -c cargo run -q -p nlcs_zoek -- --override-list
nix develop -c cargo run -q -p nlcs_zoek -- --override-clear B-VH-KANTOPSLUITING_OPSLUITBAND-G
```

**Verwacht resultaat:** `--override-list` toont de zojuist gezette
afwijking; `--override-clear` verwijdert hem weer (en zegt dat met zoveel
woorden), waarna `--override-get` weer "(geen)" toont.

Deze afwijkingen worden opgeslagen in
`~/.config/nlcs-opentool/overrides.json` (Linux/macOS) of
`%APPDATA%\NLCS-Opentool\overrides.json` (Windows) — dezelfde plek die de
Open CAD Studio-plugin vanaf Fase 2 zal gebruiken, zodat je instellingen
straks ook in de echte plugin terugkomen. Een afwijking **per tekening**
(die een globale afwijking kan overstemmen) is in Fase 1 alleen als
datastructuur voorbereid; het lezen/schrijven daarvan uit een echte tekening
is Fase 2+ werk.

### Stap 5 — de volledige lagenlijst

```bash
cat test/output/lagenlijst.csv | head
```

**Verwacht resultaat:** een puntkomma-gescheiden CSV met 27307 regels
(1 header + 27306 lagen), kolommen `laagnaam;hoofdgroep;object;status;variant;kleur;lijndikte;lijntype`.
Open dit bestand in Excel/LibreOffice (kolomscheidingsteken `;`) om te
vergelijken met een lagenlijst die je uit InfraCAD/BricsCAD kent.

## 4. Checklist

Vink aan wat klopt, en noteer bij een ❌ wat je precies zag.

- [ ] ✅/❌ Stap 1 (`opsluit`) toont `KANTOPSLUITING` met de juiste eigenschappen
- [ ] ✅/❌ Stap 2 (`--laag ...-G`) legt de laagnaam goed uit
- [ ] ✅/❌ Stap 3 (ongeldige laag) geeft een begrijpelijke foutmelding
- [ ] ✅/❌ Stap 4 (`--symbolen TEKENBLAD`) vindt de tekenbladen
- [ ] ✅/❌ Stap 4b (`--symbolen A01`) vindt de RVV-borden en noemt ze "eigen bibliotheek"
- [ ] ✅/❌ Stap 4c (override set/get/list/clear) werkt zoals beschreven en
      "AANGEPAST" verschijnt alleen als er echt een afwijking is
- [ ] ✅/❌ Stap 5 (`lagenlijst.csv`) opent goed in je spreadsheetprogramma en
      de kleuren/lijndiktes/lijntypes kloppen met wat je van InfraCAD gewend bent
- [ ] Opmerkingen: ______________________________________________

## 5. Wat terugsturen als iets fout gaat

- De **exacte tekst** die op de commandoregel verscheen (kopiëren/plakken,
  geen screenshot nodig — tenzij het om een opmaakprobleem gaat, dan wel een
  screenshot).
- Het **exacte commando** dat je draaide.
- Of `./scripts/test-install.sh` zelf foutloos doorliep (als dat al misgaat,
  stuur dan de volledige uitvoer).
- Er is in Fase 1 geen apart logbestand of `NLCS_DIAG`-commando — dat komt in
  Fase 2 zodra er een echte Open CAD Studio-plugin is. Voor nu is de
  commandoregel-uitvoer zelf het "logbestand".

## 6. Bekende beperkingen van deze tussenversie

- **Geen Open CAD Studio-plugin, geen tekenscherm.** `nlcs-zoek` is puur een
  controlemiddel voor de data; het tekent niets.
- **Symbool-koppeling werkt slecht voor de meeste objecten** (zie Stap 4
  hierboven). Gemeten op de riolering-tabel: slechts 5 van de 1078 objecten
  vinden automatisch een symbool. Dit moet in Fase 3 anders opgelost worden
  (bijvoorbeeld: zelf bladeren door de symbolenbibliotheek van een
  hoofdgroep, in plaats van automatisch filteren op het gekozen object).
- **Opgelost**: de laagnamen in je eigen RVV-verkeersbordenbibliotheek
  (bijv. `N-WE-IE-VERKEERSTEKEN_BORD_S`) bleken géén geldige, alleen nog
  niet ondersteunde NLCS-laagopbouw te zijn — het zijn gewoon **niet-NLCS-
  conforme, oudere laagnamen** uit je eigen bronbestand. Het echte,
  NLCS-conforme bord `VERKEERSTEKEN_BORD` hoort bij hoofdgroep `VW`, niet
  `IE` zoals die oude laag zegt, en `WE` is geen hoofdgroep maar een
  discipline. `--symbolen` toont voor deze borden daarom terecht alleen de
  ruwe laagnaam, niet een status/hoofdgroep/object-uitleg — dat is nu een
  bewuste, gecontroleerde keuze (zie `DEVELOPMENT_CONTEXT.md`), geen gat.
- **De regel over laag `X-XX-AL`** is óók opgelost, en bleek iets heel
  anders te zijn dan gedacht: geen regel over hoe een laagnaam eruitziet,
  maar een regel over welke combinaties van status/discipline een *object*
  in de tabel mag hebben (gecontroleerd via `conformance::check_al_scope_rule`).
- **Een afwijking per tekening** (die een globale afwijking kan overstemmen)
  bestaat in Fase 1 alleen als voorbereide datastructuur in `nlcs_core` —
  er is nog geen tekening om er echt een in op te slaan. Dat komt met de
  Fase 2-plugin.
- **De kolommen `kl_b_a`, `kl_b_gd`, `kl_b_gn`, `kl_b_v`** (en hun
  tegenhangers voor nieuw/tijdelijk/vervallen) worden wel ingelezen maar nog
  niet gebruikt — hun precieze betekenis is nog niet gevonden in de
  documentatie die in Fase 0 is bekeken.
- Eén open naamkeuze wacht nog op jouw beslissing (zie
  `DEVELOPMENT_CONTEXT.md`): of de V-status "Vervallen" of "Verwijderen"
  heet in de UI-teksten.
  (De eerdere twijfel over variant-letter "A" versus "M" is opgelost: dit
  zijn gewoon **twee verschillende** varianten — "A" = arcering, "M" =
  maatvoering — geen typefout of oude/nieuwe vorm van elkaar. Beide worden nu
  los herkend en getest; "M" komt in de brondata bijna niet voor omdat
  maatvoering meestal hoofdgroep-breed is geregeld, niet per object.)
