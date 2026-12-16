# Testen — Fase 1 (nlcs_core + nlcs-zoek)

Dit document leg uit hoe je Fase 1 van de Open CAD Studio-kant van
Open NLCS Studio test. Er is in deze fase **nog geen tekenprogramma-scherm** —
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
- **v0.5.0: laagnamen hebben nu een echte discipline-segment**
  (`{STATUS}-{DISCIPLINE}-{HOOFDGROEP}-{OBJECT}[-{VARIANT}]`, bijv.
  `N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G`) — een correctie op
  een eerdere, verkeerde conclusie dat discipline geen echt laagnaamsegment
  was, zie `DEVELOPMENT_CONTEXT.md`. `nlcs-zoek` heeft een nieuwe optionele
  `--discipline <code>` vlag (standaard `WE`) voor `<zoekterm>` en
  `--export-lagenlijst`; `--laag <laagnaam>` leest de discipline nu
  rechtstreeks uit de opgegeven laagnaam zelf.
- **v0.6.0/v0.7.0: substatus en schaal.** `{STATUS}` kan een optionele
  `{SUBSTATUS}` (01-99) direct achter de statusletter krijgen (bijv. `N03`),
  en `{VARIANT}` (G/A/S/M/T18-T50 — dit veld heet nog steeds gewoon
  "variant", zie het commentaar hieronder) kan een optionele `{SCHAAL}`
  erachter krijgen (bijv. `-S-200` voor 1:200) — volledige grammatica:
  `{STATUS}[{SUBSTATUS}]-{DISCIPLINE}-{HOOFDGROEP}-{OBJECT}[-{VARIANT}[-{SCHAAL}]]`.
  `--laag` toont beide nieuwe velden. Zie `DEVELOPMENT_CONTEXT.md` voor de
  twee echte RVV-lagen die hierdoor voor het eerst goed werden ontleed.
  (v0.6.0 hernoemde dit veld kort naar "elementcode" — dat bleek een
  andere, échte NLCS-term te verwarren met iets anders en is in v0.7.0
  teruggedraaid; zie de Fase 2-sectie hieronder voor wat "Elementcode"
  daar wél betekent.)
- Nog geen Open CAD Studio-plugin, nog geen tekenscherm. Dat is Fase 2.

## 2. Installeren

Je hebt [Nix](https://nixos.org/download) nodig (op NixOS zit dat er al op).
Daarmee hoef je zelf geen Rust te installeren.

```bash
cd ~/Projects/Open-NLCS-Studio   # of waar je de repo hebt gecloned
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
moet `KANTOPSLUITING` staan met laagnamen als `B-WE-VH-KANTOPSLUITING` (kleur
7, lijndikte 0.18, lijntype CONTINUOUS) — de discipline is hier `WE`, de
standaardwaarde (zet `--discipline <code>` ervoor om een andere te gebruiken,
bijv. `nlcs-zoek --discipline WA opsluit`).

### Stap 2 — laat een laagnaam uitleggen

```bash
nix develop -c cargo run -q -p nlcs_zoek -- --laag N-WE-VH-KANTOPSLUITING_OPSLUITBAND-G
```

**Verwacht resultaat:**
```
'N-WE-VH-KANTOPSLUITING_OPSLUITBAND-G' is een geldige NLCS-laagnaam:
  status:     N (nieuw werk)
  substatus:  (geen)
  discipline: WE (wegen)
  hoofdgroep: VH (VerHardingen)
  object:     KANTOPSLUITING_OPSLUITBAND
  variant:    G
  schaal:     (geen)
  NLCS-conform: ja (verwacht kleur=150, lijndikte=0.35, lijntype=VH-OPSLUITBAND-SO)
```

### Stap 3 — een ongeldige laagnaam

```bash
nix develop -c cargo run -q -p nlcs_zoek -- --laag Q-WE-VH-ASFALT-G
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
nix develop -c cargo run -q -p nlcs_zoek -- --override-get N-WE-VH-KANTOPSLUITING_OPSLUITBAND-G
```

**Verwacht resultaat:** de NLCS-standaard (kleur 150, lijndikte 0.35,
lijntype VH-OPSLUITBAND-SO), "Eigen (globale) afwijking: (geen)", en een
resultaat dat gelijk is aan de standaard.

```bash
nix develop -c cargo run -q -p nlcs_zoek -- --override-set N-WE-VH-KANTOPSLUITING_OPSLUITBAND-G --kleur 3
```

**Verwacht resultaat:** bevestiging dat de afwijking is opgeslagen, gevolgd
door dezelfde `--override-get`-uitvoer, nu met kleur 3 in het resultaat en
de regel "Let op: deze laag wijkt af van de NLCS-standaard (AANGEPAST)."

```bash
nix develop -c cargo run -q -p nlcs_zoek -- --override-list
nix develop -c cargo run -q -p nlcs_zoek -- --override-clear N-WE-VH-KANTOPSLUITING_OPSLUITBAND-G
```

**Verwacht resultaat:** `--override-list` toont de zojuist gezette
afwijking; `--override-clear` verwijdert hem weer (en zegt dat met zoveel
woorden), waarna `--override-get` weer "(geen)" toont.

Deze afwijkingen worden opgeslagen in
`~/.config/open-nlcs-studio/overrides.json` (Linux/macOS) of
`%APPDATA%\Open-NLCS-Studio\overrides.json` (Windows) — dezelfde plek die de
Open CAD Studio-plugin vanaf Fase 2 gebruikt, zodat je instellingen ook in
de echte plugin terugkomen. Een afwijking **per tekening**
(die een globale afwijking kan overstemmen) is in Fase 1 alleen als
datastructuur voorbereid; het lezen/schrijven daarvan uit een echte tekening
is Fase 2+ werk.

### Stap 5 — de volledige lagenlijst

```bash
cat test/output/lagenlijst.csv | head
```

**Verwacht resultaat:** een puntkomma-gescheiden CSV met 27307 regels
(1 header + 27306 lagen), kolommen
`laagnaam;discipline;hoofdgroep;object;status;variant;kleur;lijndikte;lijntype`
(de `discipline`-kolom is
sinds v0.5.0 "WE" voor elke regel, tenzij je `--export-lagenlijst` met
`--discipline <code>` draait).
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
- **Opgelost, en eerder verkeerd begrepen (v0.5.0)**: de laagnamen in je
  eigen RVV-verkeersbordenbibliotheek (bijv. `N-WE-IE-VERKEERSTEKEN_BORD_S`)
  zijn gewoon **volledig NLCS-conform** — een eerdere conclusie dat dit
  niet-conforme, oudere laagnamen waren was fout. `N`=status, `WE`=discipline
  ("wegen", een echte code), `IE`=hoofdgroep, `VERKEERSTEKEN_BORD_S`=object.
  Dat was alleen te zien nadat vaststond dat discipline echt een eigen
  segment in de laagnaam is (`STATUS-DISCIPLINE-HOOFDGROEP-OBJECT`), niet
  iets wat NLCS alleen als los tabel-concept kent — zie
  `DEVELOPMENT_CONTEXT.md` voor hoe dat is vastgesteld (de echte
  spec-tekst én twee van je eigen echte laagnamen).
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

---

# Fase 2 — de echte Open CAD Studio-plugin

## 1. Wat is er nieuw

- Er is nu een **echte, installeerbare Open CAD Studio-plugin**
  (`nl.groet.open_nlcs_studio`), geen commandoregel-hulpje meer. Hij voegt een
  **NLCS-tab** toe aan het lint (de ribbon) met de knoppen **NLCS laag
  kiezen**, **Zoek object**, **Laag aanmaken** en **NLCS diagnose**.
- **NLCS laag kiezen** opent een vast paneel (geen pop-up-dialoog) waarin je
  status, vakdiscipline, een zoekterm, het gevonden object en de variant
  kiest.
- **NLCS diagnose** (`NLCS_DIAG`) zet plugin-versie, NLCS-dataversie, het
  pluginbestand en de laatste meldingen op de commandoregel — kopieer die
  tekst als je iets aan mij terugstuurt, in plaats van een screenshot.
- Dezelfde eigen kleurafwijkingen uit Fase 1 (`nlcs-zoek --override-...`)
  werken nu ook automatisch in de plugin: beide lezen hetzelfde bestand.
- **v0.2.2**: twee foutjes opgelost (een verwarrende foutmelding bij "Laag
  aanmaken" voor objecten met een nog niet geladen lijntype, en een
  Hoofdgroep-veld dat zijn weergave na het opnieuw openen van het paneel
  verkeerd toonde) en een **nieuwe boomstructuur** om objecten te kiezen
  ("NLCS-objecten"), naast de bestaande zoekbalk — zie Stap 3b hieronder.
- **v0.2.3**: "Zoek object" doorzoekt nu weer alles, ongeacht wat er in het
  Hoofdgroep-veld staat (was per ongeluk beperkt tot één hoofdgroep — zie
  Stap 3d). In de boomstructuur zijn "Kies dit object" en "Terug" nu pas
  aanklikbaar zodra je ook echt binnen een hoofdgroep zit, zodat je niet
  meer per ongeluk op "Kies dit object" klikt terwijl alleen "Open"
  daar iets doet.
- **v0.2.4**: een leeg lijntype (komt voor bij 84 van de 3707 objecten,
  geen zeldzaamheid) gaf onterecht een foutmelding bij "Laag aanmaken" —
  zie Stap 3e. Nieuwe knop **"Vernieuw variant"** naast het Variant-veld,
  voor als je na het zoeken een ander object dan het eerste resultaat
  kiest — zie Stap 3f.
- **v0.2.5: de boomstructuur is helemaal herbouwd**, na je eigen
  klikvolgorde en de Infradesign-schermafbeelding. Het is nu een echte,
  aanhoudende uitklapbare boom (▸/▾ per regel) in plaats van een lijst die
  bij elke stap vervangen werd — meerdere takken blijven tegelijk open
  staan, net als in Infradesign. "Terug" is vervallen (dichtklappen = nog
  een keer op dezelfde regel klikken); nieuwe knop **"Toon hoofdgroep in
  boom"** verbindt het Hoofdgroep-veld met de boom. Zie Stap 3b hieronder
  voor het volledige, vier niveaus diepe voorbeeld.
- **v0.2.6**: een regel in de boomstructuur **kiezen** beslist nu al meteen
  of hij open- of dichtklapt — je hoeft niet meer te bedenken welke knop
  daarbij hoort. Rechtstreeks dubbelklikken bleek bij deze versie van Open
  CAD Studio niet mogelijk (zie Stap 3b en `DEVELOPMENT_CONTEXT.md`); de
  knop "Open/dichtklappen" heette toen nog **"Boom verversen"** en liet
  alleen nog zien wat je al gekozen had.
- **v0.4.0: de knop "Boom verversen" is helemaal vervallen.** Open CAD
  Studio kreeg deze versie een hostuitbreiding (API v65+) die het de
  plugin toestaat meteen te hertekenen zodra je een regel kiest — dus geen
  aparte klik meer nodig om het resultaat te ZIEN, alleen nog om het te
  kiezen. Eén klik op een regel in de boomstructuur volstaat nu voor
  open-/dichtklappen, precies zoals bij de start van dit project gevraagd
  werd. Vereist de bijgewerkte host (Open CAD Studio v2026.51 of later,
  API v66) — zie Stap 3b hieronder voor het bijgewerkte voorbeeld.
- **v0.5.0: het Hoofdgroep-veld is vervangen door "Vakdiscipline".**
  Laagnamen bleken altijd al een echt discipline-segment te hebben
  (`STATUS-DISCIPLINE-HOOFDGROEP-OBJECT`, bijv.
  `N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G`) — een eerdere, foute
  conclusie dat dit geen echt laagnaamsegment was is hiermee gecorrigeerd,
  zie `DEVELOPMENT_CONTEXT.md`. Hoofdgroep is geen apart veld meer: die komt
  nu altijd van het object dat je kiest (via zoeken of de boomstructuur) —
  dit repareert ook een echte bug waarbij een laag met de verkeerde
  hoofdgroep kon worden aangemaakt als je over hoofdgroepen heen zocht
  zonder het (oude) Hoofdgroep-veld bij te werken. "Vakdiscipline" staat
  standaard op **WE (Wegenbouw)**, onthouden tussen heropeningen net als
  Status, en zelf aan te passen (bijvoorbeeld bij een rioleringstekening) —
  zie Stap 3 en Stap 3g hieronder. De knop "Toon hoofdgroep in boom" is
  vervallen (die verbond het oude Hoofdgroep-veld met de boom; dat veld
  bestaat niet meer), en de boom opent voortaan altijd volledig
  dichtgeklapt (geen automatische eerste-keer-openklap meer, omdat er geen
  "huidige hoofdgroep" meer is om op te seeden).
- **v0.5.1: boomregels tonen voortaan alleen hun eigen naamdeel**, niet de
  hele onderstreepte objectnaam herhaald bij elk niveau (bijv.
  `GELEIDEBAND` onder `KANTOPSLUITING`, niet `KANTOPSLUITING_GELEIDEBAND`)
  — zie Stap 3b hieronder. Puur een wijziging van wat een regel in de
  boom LAAT ZIEN; de echte objectnaam (zoeken, laagnamen, ...) blijft
  overal hetzelfde volledige woord.
- **v0.5.2: een installatiefout verholpen** waardoor de plugin soms ongemerkt
  een oudere versie bleef draaien na een update, ook al klopte
  `plugin.lock.json` en kwam er geen goedkeuringsvenster — veroorzaakt door
  `test-install.sh`'s eigen back-upmap die per ongeluk als een tweede
  installatie van dezelfde plugin kon worden gezien. Zie
  `DEVELOPMENT_CONTEXT.md`. Geen zichtbare wijziging in het paneel zelf.
- **v0.6.0: Substatus en Schaal toegevoegd** — De paneeltitel toont
  voortaan het versienummer ("NLCS laag kiezen — v0.6.0"), zodat je nooit
  meer hoeft te gokken welke versie er draait. Twee nieuwe velden, gelezen
  uit `requirementscadmodels` §5.1.1/§5.1.7: **Substatus** (optioneel,
  01-99, naast Status) en **Schaal** (optioneel, alleen samen met een
  variant). v0.6.0 hernoemde het bestaande "Variant"-veld ook naar
  "Elementcode" — dat bleek fout (zie de v0.7.0-regel hieronder).
- **v0.7.0: "Variant" teruggedraaid, een écht nieuw "Elementcode"-veld,
  Schaal als keuzelijst, paneel-indeling, en de eerste teken-knoppen.**
  Vijf dingen, na een eerste echte test met v0.6.0:
  - **"Variant" heet weer gewoon "Variant"** (G/A/S/M/T18-T50) — de
    v0.6.0-hernoeming naar "Elementcode" bleek twee verschillende NLCS-
    begrippen door elkaar te halen. Zie `DEVELOPMENT_CONTEXT.md`.
  - **Een écht nieuw, apart "Elementcode"-veld**: Bovenaanzicht/
    Doorsnede/Niet zichtbaar — combineert met Variant tot een bestaande
    NLCS-code (`G` + Doorsnede → `GD`), niet een los toegevoegd teken.
    Zie Stap 3h hieronder, inclusief de twee kleine verschillen met de
    oorspronkelijke beschrijving die daarbij aan het licht kwamen.
  - **Schaal is nu een keuzelijst** (Annotatief, 1:1 t/m 1:100.000) in
    plaats van los in te typen tekst.
  - **Paneel-indeling**: Substatus staat naast Status, en de
    boomstructuur staat vóór Zoeken — beide zodat het paneel in één keer
    op het scherm past.
  - **Nieuw: zes teken-knoppen** (Geometrie/Symbolen/Arcering/
    Vlakvulling/Tekst/Maatvoering) — zie Stap 3i hieronder. Dit is het
    begin van Fase 3.
- **v0.7.1: het "Variant"-veld is weg, paneel compacter, boom altijd
  open, dubbelklik maakt laag.** Vier dingen, na een eerste echte test
  met v0.7.0:
  - **"Variant" (G/A/S/M/T18-T50) is geen zichtbaar veld meer.**
    Onderzocht, niet zomaar verwijderd: bij 3 op de 4 echte NLCS-objecten
    is er toch maar één variant om uit te kiezen (bijna altijd "G") — het
    veld deed voor de meeste objecten dus écht niets. "Laag aanmaken"
    gebruikt nu automatisch de eigen standaardvariant van het gekozen
    object (niet zomaar altijd "-G" — dat zou fout zijn voor objecten
    waarvan de enige variant iets anders is, zoals "M"). De zes
    teken-knoppen werken ongewijzigd door; zie `DEVELOPMENT_CONTEXT.md`.
  - **Substatus staat dichter tegen Status aan en is nu een smaller
    getalveld** (01-99) in plaats van een los tekstveld. **Elementcode en
    Schaal staan nu bovenaan**, naast Status/Substatus en Vakdiscipline.
  - **De boomstructuur staat voortaan altijd open** bij het openen van
    het paneel.
  - **Dubbelklikken op een laag (een echt object) in de boomstructuur
    maakt die laag nu meteen aan** — zie Stap 3b1 hieronder.
- **v0.8.0: laag aanmaken gebeurt helemaal automatisch, "Kies dit
  object" en "Laag aanmaken" zijn weg.** Drie dingen, na een test met
  v0.7.1:
  - **Een object kiezen + een gewoon teken-commando geven (PLINE, HATCH,
    DIMLINEAR, TEXT, INSERT, ...) maakt de bijbehorende laag nu vanzelf
    aan en actief** — geen knop meer nodig, ook geen van de zes
    teken-knoppen. Zie Stap 3k hieronder.
  - **"Kies dit object" is weg** — één klik op een rij in de
    boomstructuur kiest het object al.
  - **"Laag aanmaken" is weg** — de zes teken-knoppen en de automatische
    afhandeling hierboven dekken alles wat deze knop deed. Overal waar dit
    stappenplan hieronder nog "klik Laag aanmaken" zegt, is dat vervangen
    door de bijpassende teken-knop (meestal **Geometrie**).
  - **De boomstructuur onthoudt nu waar je was** als je het paneel
    opnieuw opent (bijv. na het lagenmenu bekeken te hebben) — geen reset
    naar bovenaan meer, zolang je het paneel via het lint-commando weer
    opent (rechtstreeks tussen docktabbladen wisselen kan de plugin niet
    waarnemen — zie `DEVELOPMENT_CONTEXT.md`).
- **Nog niet actief**: de check/overnemen/status-wijzigen-commando's. Die
  komen in Fase 4.

## 2. Installeren

```bash
cd ~/Projects/Open-NLCS-Studio
git checkout opencad-studio
git pull
./scripts/test-install.sh
```

Dit bouwt de plugin, vraagt (als Open CAD Studio nog open staat) of hij mag
afsluiten, biedt aan de oude `nl.groet.nlcs_opentool`-map op te ruimen als
die van vóór de v0.3.0-hernoeming nog bestaat, maakt een back-up van een
eventuele vorige versie, en kopieert de nieuwe plugin naar
`~/.config/OpenCADStudio/plugins/nl.groet.open_nlcs_studio/`. Het script
werkt daarna ook meteen de sha256 van de plugin bij in Open CAD Studio's
eigen `plugin.lock.json`, zodat **één herstart genoeg is** om de nieuwe
versie echt te laden — zonder die stap zou Open CAD Studio bij elke nieuwe
build een "wijziging goedkeuren"-dialoog tonen die pas bij de *volgende*
herstart ingaat, dus twee herstarts nodig maken. Lukt het bijwerken van
`plugin.lock.json` onverhoopt niet (het script meldt dat expliciet), dan
val je terug op dat oude twee-herstarts-gedrag: gewoon de dialoog
goedkeuren en nog een keer herstarten. Start Open CAD Studio daarna zelf op
(of opnieuw op, als hij nog openstond).

**Alternatief, zonder zelf te bouwen** (als er al een pre-release is):
Open CAD Studio → **PLUGINS** (Plugin Manager) → zoek
`groetg/Open-NLCS-Studio` → installeer de laatste pre-release. Terugzetten
naar een eerdere versie kan in hetzelfde scherm.

## 3. Testscript als stappenplan

Open `test/tekeningen/fase2.dwg` (of maak zelf een lege nieuwe tekening als
dat bestand er nog niet is: **Nieuwe tekening** → opslaan als
`test/tekeningen/fase2.dwg`).

### Stap 1 — de NLCS-tab zien

**Verwacht resultaat:** een tab **NLCS** in het lint, met de groepen "Laag"
(NLCS laag kiezen, Zoek object, Laag aanmaken) en "Controle" (NLCS diagnose).

### Stap 2 — NLCS diagnose

Klik **NLCS diagnose**.

**Verwacht resultaat:** op de commandoregel verschijnt o.a. de plugin-versie,
de NLCS-datacommit, het pluginbestand-pad, en "Laatste meldingen:" (eerst nog
leeg). Kopieer deze tekst als je mij iets terugstuurt.

### Stap 3 — een laag kiezen en aanmaken

1. Klik **NLCS laag kiezen** — het paneel "NLCS laag kiezen — v0.8.0"
   (titel bevat sinds v0.5.2 het versienummer, zodat je altijd kunt zien
   welke versie er echt draait, ook zonder NLCS diagnose) verschijnt.
2. Bovenaan staan sinds v0.7.1 twee compacte rijen: **Status/Substatus/
   Elementcode** op de eerste, **Vakdiscipline/Schaal** op de tweede.
   Status: kies **Bestaand**. Laat "Substatus" op **0** staan (dat
   betekent "geen substatus" — zie Stap 3h voor een voorbeeld mét
   substatus). Laat "Elementcode" op **Bovenaanzicht** en "Schaal" op
   **Annotatief** staan (beide de standaardwaarde; zie Stap 3h/3i voor
   voorbeelden met allebei).
3. Vakdiscipline: laat op **WE — wegen** staan (de standaardwaarde; zie
   Stap 3g voor zelf een andere kiezen). Er is geen Hoofdgroep-veld meer om
   apart te zetten — dat komt sinds v0.5.0 automatisch mee met het object
   dat je zo meteen kiest.
4. De boomstructuur ("NLCS-objecten") staat sinds v0.7.1 altijd al open —
   geen extra klik meer nodig om hem te zien. Zoek object: typ `opsluit`
   (de "Zoeken"-sectie staat sinds v0.7.0 ONDER "NLCS-objecten").
5. Klik **Zoek object** (in het paneel, of de knop in het lint).
   **Verwacht resultaat:** het veld "Object" vult zich met gevonden objecten,
   waaronder `KANTOPSLUITING_OPSLUITBAND`; op de commandoregel verschijnt
   "... object(en) gevonden voor 'opsluit'."
6. Kies in "Object" de regel met `KANTOPSLUITING_OPSLUITBAND`. Er is geen
   zichtbaar "Variant"-veld meer (sinds v0.7.1 — zie "Wat is er nieuw"
   hierboven); laag aanmaken gebruikt automatisch de eigen
   standaardvariant van dit object.
7. Klik **Geometrie** (onderaan het paneel, of in het lint, groep
   "Tekenen" — "Laag aanmaken" is sinds v0.8.0 weg, zie "Wat is er
   nieuw").
   **Verwacht resultaat:** je zou nu laag
   `B-WE-VH-KANTOPSLUITING_OPSLUITBAND-G` moeten zien met kleur 150, lijntype
   `VH-OPSLUITBAND-SO`, dikte 0.18 mm — en die laag is meteen actief
   (CLAYER). `VH` komt hier automatisch van `KANTOPSLUITING_OPSLUITBAND`'s
   eigen hoofdgroep, niet van een handmatig veld; `-G` komt automatisch van
   dit object's eigen (enige) variant. Op de commandoregel en in het
   paneel verschijnt een bevestiging.
8. Typ nu, zonder nog iets aan te klikken, het Open CAD Studio-commando
   `PLINE` op de commandoregel (sinds v0.8.0 — zie Stap 3k hieronder voor
   het volledige voorbeeld).
   **Verwacht resultaat:** dezelfde laag `B-WE-VH-KANTOPSLUITING_OPSLUITBAND-G`
   wordt opnieuw actief gemaakt (vanzelf, zonder knop), en je kunt meteen
   een lijn tekenen die daarop terechtkomt.

### Stap 3b — de boomstructuur ("NLCS-objecten"), nu een echte uitklapbare boom

**v0.2.5: dit is geen bugfix meer, maar een echte herbouw.** Je liet zien
(met een schermafbeelding van Infradesign) dat je een boom verwachtte
waarin meerdere takken TEGELIJK opengeklapt kunnen blijven staan — niet
een lijst die bij elke stap vervangen wordt. Dat is nu zo gebouwd: elke
regel heeft een ▸ (dichtgeklapt, heeft subniveaus), ▾ (opengeklapt) of
geen teken (geen subniveaus). Eén tak openklappen laat nooit een andere,
al-open tak ergens anders in de lijst dichtklappen. "Terug" bestaat niet
meer — dichtklappen doe je door nogmaals op dezelfde regel te klikken.

**v0.2.6 (historisch): een regel kiezen besliste meteen, een knop liet het
pas zien.** Je vroeg om dubbelklikken op een regel in plaats van een regel
kiezen en dan een aparte knop ergens anders aanklikken. Dat
rechtstreeks-iets-laten-gebeuren bij een (dubbel)klik bleek bij de toen
geïnstalleerde hostversie niet mogelijk (zie `DEVELOPMENT_CONTEXT.md` voor
de precieze, nagetrokken reden) — het **kiezen** van een regel klapte toen
al meteen open of dicht, maar je moest nog los op **"Boom verversen"**
klikken om dat zichtbaar te maken.

**v0.4.0: die knop is vervallen.** Open CAD Studio v2026.51 (API v66) gaf
de plugin een hostaanwezige notificatie-callback die eerder niet bestond
(`on_notification_with_host`, zie `DEVELOPMENT_CONTEXT.md`) — kiezen EN
zien gebeuren nu allebei in dezelfde klik. Het onderstaande voorbeeld is
dus simpeler dan in eerdere versies: geen aparte "Boom verversen"-stap
meer nodig.

**v0.5.1: elke regel toont voortaan alleen zijn EIGEN naamdeel, niet de
volledige onderstreepte objectnaam.** Je liet (met een Infradesign-
schermafbeelding) zien dat een regel als `KANTOPSLUITING_GELEIDEBAND`
onder `KANTOPSLUITING` gewoon `GELEIDEBAND` zou moeten tonen, en
`KANTOPSLUITING_GELEIDEBAND_50X200` daaronder gewoon `50X200` — niet de
hele naam herhaald bij elk niveau. Dat is nu zo: elke regel laat alleen
het stuk zien dat NA zijn eigen bovenliggende regel komt. De onderliggende
echte objectnaam (voor zoeken, laagnamen, enzovoort) verandert niet — dit
is puur hoe een regel in de boom wordt getoond. Het onderstaande voorbeeld
is bijgewerkt om de verkorte namen te laten zien.

Werkend voorbeeld — jouw eigen casus (Riolering → DRAINAGE → "een stapje
lager"), nagebouwd tegen de echte data, die hier nog een stapje verder
blijkt te gaan dan in je bericht:

1. De sectie **"NLCS-objecten (boomstructuur)"** staat sinds v0.7.1 al
   open zodra je het paneel opent (geen extra klik meer nodig) — staat
   onder "Zoeken".
2. Kies **RI — RIolering** in de lijst.
   **Verwacht resultaat:** RI toont meteen ▾ en de lijst toont RI's
   objecten eronder, ingesprongen, waaronder `▸ DRAINAGE` (een object op
   het hoogste niveau toont nog altijd zijn volledige naam — er is niets
   om van af te korten) — geen aparte klik nodig om dit te zien.
3. Kies **DRAINAGE**.
   **Verwacht resultaat (dit was de fout uit eerdere meldingen):**
   DRAINAGE toont nu ▾ en de lijst toont DRAINAGE's eigen objecten
   eronder, nog verder ingesprongen, waaronder `▸ PUT` (verkort van het
   echte `DRAINAGE_PUT` — alleen het stuk na "DRAINAGE_"). RI blijft ook
   nu nog zichtbaar en opengeklapt — niets klapt dicht.
4. Kies **PUT**.
   **Verwacht resultaat:** toont `▸ DOORSPUITPUT` eronder (verkort van
   `DRAINAGE_PUT_DOORSPUITPUT`). RI en DRAINAGE blijven allebei nog steeds
   zichtbaar en opengeklapt.
5. Kies **DOORSPUITPUT**.
   **Verwacht resultaat:** toont `BETON` en `PE` eronder (verkort van
   `DRAINAGE_PUT_DOORSPUITPUT_BETON`/`_PE`; geen subniveaus meer, dus geen
   ▸/▾-teken) — vier niveaus onder RI, en alle vier de voorouders
   (RI/DRAINAGE/PUT/DOORSPUITPUT) nog steeds zichtbaar opengeklapt in
   dezelfde lijst.
6. Kies **PE** (dit is een eindobject zonder subniveaus, dus er valt
   niets open/dicht te klappen — sinds v0.8.0 kiest deze ene klik het
   object meteen ook, geen aparte "Kies dit object" meer, zie "Wat is er
   nieuw").
   **Verwacht resultaat:** het veld "Object" (in de "Zoeken"-sectie)
   springt naar `DRAINAGE_PUT_DOORSPUITPUT_PE` (dáár, buiten de boom, zie
   je nog steeds de volledige, echte naam) en er verschijnt een melding
   "... gekozen via de boomstructuur." Status Nieuw + klik **Geometrie**
   geeft laag `N-WE-RI-DRAINAGE_PUT_DOORSPUITPUT_PE-G` (Vakdiscipline
   staat nog op de standaardwaarde WE; er is geen Variant-veld meer om
   apart te zetten, zie "Wat is er nieuw").
7. Kies nu nogmaals **RI** (helemaal bovenaan).
   **Verwacht resultaat:** RI en alles eronder (inclusief DRAINAGE,
   DRAINAGE_PUT, enzovoort) klapt meteen in één keer dicht.
8. Probeer ook dubbelklikken op **RI** (een tak, heeft subniveaus).
   **Verwacht resultaat:** een dubbelklik beslist en toont hetzelfde als
   één enkele klik (per saldo precies één toggle, niet twee die elkaar
   opheffen en niet twee keer hertekend) — zie `DEVELOPMENT_CONTEXT.md`
   voor waarom een dubbelklik wordt afgehandeld als twee losse klik-
   notificaties, waarvan alleen de eerste toggelt/hertekent. Er wordt
   hierbij geen laag aangemaakt — zie Stap 3b1 voor dubbelklikken op een
   eindobject, dat juist WEL een laag aanmaakt.

### Stap 3b1 — dubbelklikken op een eindobject maakt de laag meteen aan (v0.7.1)

*"als ik op een laag dubbelklik moet de laag aangemaakt worden."* Vervolg
op Stap 3b: ga terug naar dezelfde, nog opengeklapte boom (RI ▸ DRAINAGE ▸
PUT ▸ DOORSPUITPUT).

1. Dubbelklik rechtstreeks op **BETON** (een eindobject — geen ▸/▾-teken,
   dus niets om open/dicht te klappen).
   **Verwacht resultaat:** in één gebaar — geen aparte "Kies dit object" +
   "Laag aanmaken" meer nodig — verschijnt eerst de melding "... gekozen
   via de boomstructuur", meteen gevolgd door laag
   `N-WE-RI-DRAINAGE_PUT_DOORSPUITPUT_BETON-G` (of de combinatie van
   Status/Vakdiscipline/Elementcode/Schaal die op dat moment bovenaan
   stond), en die laag is meteen actief.
2. Dubbelklik nogmaals op **RI** (bovenaan, een tak).
   **Verwacht resultaat:** zoals Stap 3b.8 — alleen open-/dichtklappen,
   geen nieuwe laag.

(De knop "Toon hoofdgroep in boom" die hier eerder stond is vervallen in
v0.5.0, samen met het Hoofdgroep-veld die hij verbond — zie "Wat is er
nieuw" hierboven.)

### Stap 3c — de twee foutjes uit het vorige rapport, opnieuw geprobeerd

1. Status: **Nieuw**. Vakdiscipline: **WE**. Zoek object: `gazonband`, klik
   **Zoek**, kies `KANTOPSLUITING_GAZONBAND_150X400`. Klik **Geometrie**.
   **Verwacht resultaat (dit was de fout uit het vorige rapport):** als het
   lijntype `VH-GAZONBAND-SO` nog niet in de tekening geladen is, krijg je
   nu een duidelijke melding ("linetype '...' is niet geladen in deze
   tekening; laag '...' is niet aangemaakt") in plaats van de verwarrende
   "...does not exist"-fout. Is het lijntype al wel aanwezig (bijvoorbeeld
   omdat je het zelf al eens geladen hebt), dan wordt de laag gewoon
   aangemaakt.
2. Zet Vakdiscipline op **WA — waterbouw**, sluit het paneel daarna (of
   klik nogmaals op **NLCS laag kiezen** in het lint om het opnieuw te
   openen).
   **Verwacht resultaat:** het Vakdiscipline-veld toont bij het opnieuw
   openen nog steeds **WA**, niet terug naar de standaardwaarde WE (dit is
   dezelfde "onthoud de laatste keuze"-aanpak die eerder voor het
   (inmiddels vervallen) Hoofdgroep-veld is gebouwd, nu voor dit veld).

### Stap 3d — zoeken is niet beperkt tot één hoofdgroep

1. Open (of heropen) het paneel "NLCS laag kiezen".
2. Zoek object: typ `kantopsluiting`, klik **Zoek**.
   **Verwacht resultaat:** het veld "Object" vult zich met
   `KANTOPSLUITING_*`-objecten (allemaal hoofdgroep VH) — er is geen
   Hoofdgroep-veld meer dat dit zou kunnen beperken.

### Stap 3e — een leeg lijntype is geen fout meer

1. Status: **Nieuw**. Zoek object: `trottoirband_130x150`, klik **Zoek**,
   kies `KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP`. Klik **Geometrie**.
   **Verwacht resultaat (dit was de fout uit het vorige rapport):** de
   laag wordt gewoon aangemaakt (dit object heeft voor status Nieuw geen
   eigen lijntype in de NLCS-tabel — dat betekent "gebruik de standaard",
   niet een fout). Vroeger gaf dit "linetype '' is niet geladen".

### Stap 3f — een andere zoekresultaat kiezen gebruikt meteen de juiste variant (v0.7.1)

Tot v0.7.0 kon dit stil misgaan (zichtbaar via de inmiddels vervallen
"Vernieuw variant"-knop); sinds het "Variant"-veld weg is (zie "Wat is er
nieuw") moet dit vanzelf goed gaan, zonder enige handmatige stap.

1. Zoek object: `gesloten`, klik **Zoek**.
   **Verwacht resultaat:** meerdere objecten, waaronder
   `GESLOTENVERHARDING_BENTONIET` (heeft de varianten G, S én A).
2. Kies in "Object" EERST een ANDER resultaat dan
   `GESLOTENVERHARDING_BENTONIET` zelf (bijvoorbeeld het eerste resultaat
   in de lijst).
3. Kies nu alsnog `GESLOTENVERHARDING_BENTONIET` in "Object", en klik
   direct **Geometrie** (zonder tussendoor iets anders te doen).
   **Verwacht resultaat:** laag `B-WE-VH-GESLOTENVERHARDING_BENTONIET-G`
   — de eigen standaardvariant ("G") van `GESLOTENVERHARDING_BENTONIET`,
   niet van het object dat je eerst even aanklikte.

### Stap 3g — Vakdiscipline: standaardwaarde, eigen voorbeelden, en de XX/AL-regel

Nieuw sinds v0.5.0 — vervangt het oude Hoofdgroep-veld.

1. Open (of heropen) het paneel "NLCS laag kiezen" in een verse sessie.
   **Verwacht resultaat:** Vakdiscipline staat standaard op **WE — wegen**
   (jouw eigen gebruikelijke keuze, zoals je zelf aangaf).
2. Zet Vakdiscipline op **WA — waterbouw**. Zoek object: `riool`, klik
   **Zoek**, kies een object (bijv. `RIOOLBUIS`). Klik **Geometrie**.
   **Verwacht resultaat:** de laag krijgt discipline `WA` in de naam (bijv.
   `N-WA-RI-RIOOLBUIS-G`) — hoofdgroep `RI` komt automatisch van het
   object, niet van een apart veld.
3. Zet Status op **Onafhankelijk van status/fase**, Vakdiscipline op
   **XX — Onafhankelijk van discipline**. Zoek een gewoon object dat NIET
   bij hoofdgroep AL hoort (bijv. opnieuw `KANTOPSLUITING_OPSLUITBAND`,
   hoofdgroep VH) en klik **Geometrie**.
   **Verwacht resultaat:** een duidelijke foutmelding dat discipline `XX`
   en hoofdgroep `AL` alleen samen mogen voorkomen (met status `X`) — de
   laag wordt NIET aangemaakt. Dit is de `X-XX-AL`-regel uit de echte
   NLCS-spec (`requirementscadmodels`, §5.1.2/5.1.3), nu afgedwongen bij
   het aanmaken, niet alleen gecontroleerd achteraf.
4. Zoek nu een `AL`-object (bijv. `TEKENBLAD`, enige variant: S) en klik
   **Symbolen** (Status nog steeds "Onafhankelijk van status/fase",
   Vakdiscipline nog steeds `XX`).
   **Verwacht resultaat:** dit lukt wel — laag `X-XX-AL-TEKENBLAD-S`
   (`TEKENBLAD` heeft alleen de `-S`-variant, zie `nlcs-zoek TEKENBLAD`).

### Stap 3h — Substatus en Schaal (v0.6.0/v0.7.0/v0.7.1)

Nieuw sinds v0.6.0, gelezen uit `requirementscadmodels` §5.1.1/§5.1.6/§5.1.7
(zie `DEVELOPMENT_CONTEXT.md` voor de exacte citaten). Sinds v0.7.1 staan
Substatus en Schaal bovenaan, naast Status/Vakdiscipline (zie "Wat is er
nieuw"), en is er geen Variant-veld meer om handmatig op een niet-
standaardwaarde te zetten — waar dat voor dit stappenplan nodig is
(stap 4), gebruik je daarvoor een van de teken-knoppen (sinds v0.8.0
geen "Laag aanmaken" meer).

1. Open (of heropen) het paneel "NLCS laag kiezen — v0.8.0".
2. Status: **Nieuw**. Substatus (nu een getalveld, naast Status): typ
   `3`. Zoek object: `opsluit`, klik **Zoek**, kies
   `KANTOPSLUITING_OPSLUITBAND` (enige variant: G). Laat Schaal op
   **Annotatief** staan. Klik **Geometrie**.
   **Verwacht resultaat:** laag `N03-WE-VH-KANTOPSLUITING_OPSLUITBAND-G` —
   de substatus `03` staat direct achter de statusletter, zonder
   koppelteken ertussen, precies zoals de spec het voorschrijft.
3. Typ in Substatus `100` en klik **Geometrie** opnieuw.
   **Verwacht resultaat:** een duidelijke foutmelding dat substatus een
   geheel getal van 01-99 moet zijn (of 0 voor geen substatus) — er wordt
   geen laag aangemaakt. (De spec geeft het bereik expliciet als 01-99.)
4. Zet Substatus terug op **0**. Zoek `bentoniet`, kies
   `GESLOTENVERHARDING_BENTONIET` (heeft varianten G, S én A — de
   standaardvariant is G, niet A). Schaal: kies **1:100**. Klik
   **Arcering** (niet **Geometrie** — die zou de standaardvariant G
   gebruiken; de knop **Arcering** forceert variant A).
   **Verwacht resultaat:** laag
   `N-WE-VH-GESLOTENVERHARDING_BENTONIET-A-100` — de schaal staat achter de
   variant met een koppelteken ertussen.
5. Schaal: laat op **1:100** staan. Klap in de boomstructuur hoofdgroep
   **KL** open en dubbelklik direct op **STROOK** (een eindobject zonder
   enkele variant — sinds v0.8.0 is dubbelklikken in de boom de ENIGE
   manier om dit specifieke geval nog te testen: elk van de zes
   teken-knoppen zou hier al meteen weigeren omdat STROOK geen enkele
   variant heeft, vóórdat de schaal-check ooit aan de beurt komt).
   **Verwacht resultaat:** een duidelijke foutmelding dat schaal alleen
   samen met een variant mag — er wordt geen laag aangemaakt. De spec
   laat SCHAAL alleen ná een ELEMENT zien, nooit alleen.

### Stap 3i — Elementcode (Bovenaanzicht/Doorsnede/Niet zichtbaar), v0.7.0

Dit is het veld dat écht "Elementcode" heet — niet te verwarren met
Variant hierboven (dat sinds v0.7.1 geen zichtbaar veld meer is). Zie
`DEVELOPMENT_CONTEXT.md` voor de twee kleine verschillen met de
oorspronkelijke beschrijving die bij het narekenen van de echte
spec-tekst aan het licht kwamen (de spec noemt het "Doorsnede", niet
"Dwarsaanzicht", en de "D"/"N" komt aan de variantletter zelf vast te
zitten — `GD`, niet een los toegevoegd teken achter de hele laagnaam).

1. Zoek object: `opsluit`, kies `KANTOPSLUITING_OPSLUITBAND` (enige
   variant: G). Elementcode: **Doorsnede**. Klik **Geometrie**.
   **Verwacht resultaat:** laag `N-WE-VH-KANTOPSLUITING_OPSLUITBAND-GD` —
   de "D" zit vast aan de "G", niet er los achteraan.
2. Zoek `(M)` (het maatvoeringsobject in hoofdgroep ZZ — enige variant:
   M), kies het. Elementcode: **Doorsnede**. Klik **Maatvoering**.
   **Verwacht resultaat:** een duidelijke foutmelding die naar §5.1.6
   verwijst — er bestaat geen `MD`-code, Doorsnede is alleen gedefinieerd
   voor G/A/S.
3. Zoek `bentoniet`, kies `GESLOTENVERHARDING_BENTONIET` (standaardvariant
   G, niet A). Elementcode: **Niet zichtbaar**. Klik **Arcering** (niet
   **Geometrie** — die zou de standaardvariant G gebruiken; de knop
   **Arcering** forceert variant A).
   **Verwacht resultaat:** een duidelijke foutmelding — er bestaat geen
   `AN`-code, Niet zichtbaar is alleen gedefinieerd voor G/S. Zet
   Elementcode terug op **Bovenaanzicht** voordat je verdergaat met
   Stap 3j, anders blijft elke knop daar deze fout geven.

### Stap 3j — de zes teken-knoppen (v0.7.0, begin van Fase 3)

Matcht InfraDesign's eigen linker iconenbalk. Kies eerst een object (via
zoeken of de boomstructuur), en klik dan een van de knoppen onderaan het
paneel (of in het lint, groep "Tekenen").

1. Zoek `opsluit`, kies `KANTOPSLUITING_OPSLUITBAND`. Klik **Geometrie**.
   **Verwacht resultaat:** laag `B-WE-VH-KANTOPSLUITING_OPSLUITBAND-G`
   (standaardstatus Bestaand) wordt aangemaakt én meteen actief (CLAYER).
   Teken nu zelf een lijn met Open CAD Studio's eigen `PLINE`-commando:
   die komt vanzelf op deze laag terecht.
2. Zoek `bentoniet`, kies `GESLOTENVERHARDING_BENTONIET` (standaardvariant
   G, niet A). Klik **Arcering**.
   **Verwacht resultaat:** laag `B-WE-VH-GESLOTENVERHARDING_BENTONIET-A`
   wordt aangemaakt en actief — de knop forceert variant A, ongeacht de
   standaardvariant van dit object.
3. Zoek `opsluit`, kies `KANTOPSLUITING_OPSLUITBAND` (heeft geen
   Arcering-variant). Klik **Arcering**.
   **Verwacht resultaat:** een duidelijke foutmelding dat dit object geen
   Arcering-variant heeft — er wordt geen laag aangemaakt, niets wordt
   actief gemaakt.

### Stap 3k — laag aanmaken helemaal automatisch, zonder enige knop (v0.8.0)

Dit is het nieuwe hoofdpad: een object kiezen en meteen een gewoon Open
CAD Studio-tekencommando geven, zonder ook maar één knop in dit paneel
aan te raken. Werkt dankzij een echte functie van Open CAD Studio zelf
(zie `DEVELOPMENT_CONTEXT.md` voor de precieze broncode-citaten).

1. Zoek `opsluit`, kies `KANTOPSLUITING_OPSLUITBAND`. Typ meteen, zonder
   een knop aan te klikken, het commando `PLINE` op de commandoregel.
   **Verwacht resultaat:** laag `B-WE-VH-KANTOPSLUITING_OPSLUITBAND-G`
   wordt vanzelf aangemaakt en actief, en `PLINE` loopt gewoon door — je
   kunt meteen een lijn tekenen.
2. Zoek `bentoniet`, kies `GESLOTENVERHARDING_BENTONIET`. Typ `HATCH`.
   **Verwacht resultaat:** laag `B-WE-VH-GESLOTENVERHARDING_BENTONIET-A`
   wordt vanzelf aangemaakt en actief (`HATCH` hoort bij Arcering, niet
   bij de standaardvariant G van dit object).
3. Zoek `opsluit`, kies `KANTOPSLUITING_OPSLUITBAND` (heeft geen
   Arcering-variant). Typ `HATCH`.
   **Verwacht resultaat:** een duidelijke foutmelding dat dit object geen
   Arcering-variant heeft — geen laag wordt aangemaakt of actief gemaakt,
   en het `HATCH`-commando loopt gewoon door op de laag die al actief
   was (de plugin kan een al gestart commando niet meer tegenhouden — zie
   `DEVELOPMENT_CONTEXT.md`).
4. Zonder een object te kiezen: typ een willekeurig commando, bijv.
   `ZOOM` of `MOVE`.
   **Verwacht resultaat:** niets gebeurt vanuit de plugin — geen melding,
   geen laagwijziging. Dit pad bemoeit zich alleen met tekencommando's
   als er ook echt een object gekozen is.

### Stap 3l — de boomstructuur onthoudt waar je was (v0.8.0)

1. Klap de boomstructuur open tot een paar niveaus diep (bijv.
   RI ▸ DRAINAGE ▸ PUT, zoals in Stap 3b) en kies een rij een eind naar
   beneden, zodat die niet meer bovenaan zichtbaar zou zijn als de lijst
   weer naar boven sprong.
2. Open het lagenmenu (of een ander dockpaneel) en klik daarna weer op
   **NLCS laag kiezen** in het lint om het paneel opnieuw te openen.
   **Verwacht resultaat:** de boomstructuur toont nog steeds dezelfde,
   eerder gekozen rij (en zijn opengeklapte voorouders), niet weer
   bovenaan de lijst. (Let op: dit werkt alleen via dit lint-commando.
   Rechtstreeks tussen docktabbladen wisselen — zonder het paneel opnieuw
   via het lint te openen — kan de plugin niet waarnemen; zie
   `DEVELOPMENT_CONTEXT.md`. Als je dat laatste probeert en het gaat toch
   mis, is dat dus een apart, nog niet oplosbaar geval — laat het weten
   wat je precies deed.)

### Stap 4 — opslaan en opnieuw openen

Sla de tekening op, sluit hem, open hem opnieuw.

**Verwacht resultaat:** de laag `B-WE-VH-KANTOPSLUITING_OPSLUITBAND-G`
bestaat nog steeds, met dezelfde kleur/lijntype/dikte — dit zit nu echt in
het DWG-bestand, niet alleen in de huidige sessie.

## 4. Checklist

- [ ] ✅/❌ Stap 1: de NLCS-tab met de juiste knoppen is zichtbaar
- [ ] ✅/❌ Stap 2: NLCS diagnose toont zinvolle, leesbare informatie
- [ ] ✅/❌ Stap 3.5: zoeken vindt KANTOPSLUITING_OPSLUITBAND
- [ ] ✅/❌ Stap 3.8: de laag wordt aangemaakt met kleur 150/lijntype
      VH-OPSLUITBAND-SO/dikte 0.18 en wordt meteen actief
- [ ] ✅/❌ Stap 3b.2-5: RI ▸ DRAINAGE ▸ DRAINAGE_PUT ▸
      DRAINAGE_PUT_DOORSPUITPUT klapt stap voor stap open — alleen een
      regel KIEZEN volstaat sinds v0.4.0, geen aparte "Boom verversen"-klik
      meer — en bij elke stap blijven ALLE eerdere niveaus (RI, DRAINAGE,
      ...) zichtbaar en opengeklapt — niets klapt dicht door iets anders
      open te klappen
- [ ] ✅/❌ Stap 3b.6: `DRAINAGE_PUT_DOORSPUITPUT_PE` kiezen en een laag
      aanmaken geeft `N-WE-RI-DRAINAGE_PUT_DOORSPUITPUT_PE-G`
- [ ] ✅/❌ Stap 3b.7: RI opnieuw kiezen klapt RI èn alles eronder in één
      keer dicht, meteen zichtbaar
- [ ] ✅/❌ Stap 3b.8: dubbelklikken op een TAK (bijv. RI) doet hetzelfde als
      een gewone klik (geen apart dubbelklik-gedrag, geen "niets
      gebeurt"-fout, geen dubbele/flikkerende herteken-beurt) — en maakt
      geen laag aan
- [ ] ✅/❌ Stap 3b1: de boomstructuur staat meteen open bij het openen van
      het paneel; dubbelklikken op een eindobject (bijv. BETON) maakt de
      bijbehorende laag meteen aan, zonder aparte "Kies dit object" +
      "Laag aanmaken"
- [ ] ✅/❌ Stap 3c.1: `KANTOPSLUITING_GAZONBAND_150X400` geeft een
      duidelijke melding bij een ontbrekend lijntype, geen "...does not
      exist"
- [ ] ✅/❌ Stap 3c.2: Vakdiscipline blijft **WA** tonen na het opnieuw
      openen van het paneel
- [ ] ✅/❌ Stap 3d.2: zoeken op "kantopsluiting" vindt objecten (er is geen
      Hoofdgroep-veld meer dat dit zou kunnen beperken)
- [ ] ✅/❌ Stap 3e: `KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP` (leeg
      lijntype) wordt gewoon aangemaakt, geen "linetype '' is niet geladen"
- [ ] ✅/❌ Stap 3f: een ander zoekresultaat kiezen en dan terug naar
      `GESLOTENVERHARDING_BENTONIET` gebruikt meteen weer de juiste
      (eigen) standaardvariant van dat object, zonder enige extra stap
- [ ] ✅/❌ Stap 3g: Vakdiscipline staat standaard op WE, blijft `WA` tonen
      na een handmatige wijziging, en discipline `XX` wordt geweigerd
      tenzij hoofdgroep AL + status X (en geaccepteerd wél in die combinatie)
- [ ] ✅/❌ Stap 3h.2: Status en Substatus staan samen bovenaan (Substatus
      is nu een smal getalveld); substatus `3` geeft laagnaam
      `N03-WE-VH-KANTOPSLUITING_OPSLUITBAND-G` (glued, geen koppelteken)
- [ ] ✅/❌ Stap 3h.3: substatus `100` wordt geweigerd met een duidelijke
      01-99-foutmelding, geen laag aangemaakt
- [ ] ✅/❌ Stap 3h.4: Schaal is een keuzelijst (geen los tekstveld), en
      staat bovenaan naast Vakdiscipline; **Arcering**-knop + schaal
      1:100 geeft laagnaam `N-WE-VH-GESLOTENVERHARDING_BENTONIET-A-100`
- [ ] ✅/❌ Stap 3h.5: schaal zonder variant (dubbelklik op `STROOK` in de
      boom, geen enkele variant) wordt geweigerd, geen laag aangemaakt
- [ ] ✅/❌ Stap 3i.1: Elementcode Doorsnede op `KANTOPSLUITING_OPSLUITBAND`
      (variant G) geeft laagnaam eindigend op `-GD` (vast aan elkaar,
      geen los teken)
- [ ] ✅/❌ Stap 3i.2-3: Doorsnede op `(M)` (variant M), en Niet zichtbaar
      via de **Arcering**-knop (variant A), worden allebei geweigerd met
      een duidelijke §5.1.6-fout — zet Elementcode terug op Bovenaanzicht
      na deze stap
- [ ] ✅/❌ Stap 3j: de "Zoeken"-sectie staat onder "NLCS-objecten" in het
      paneel (niet erboven); er is geen zichtbaar "Variant"-veld meer
- [ ] ✅/❌ Stap 3j.1-2: **Geometrie**/**Arcering**-knoppen maken en
      activeren de juiste laag, ook als de standaardvariant van het
      object iets anders was
- [ ] ✅/❌ Stap 3j.3: **Arcering** op een object zonder Arcering-variant
      geeft een duidelijke foutmelding, geen laag
- [ ] ✅/❌ Stap 3k.1-2: object kiezen + rechtstreeks `PLINE`/`HATCH` typen
      (geen knop) maakt en activeert vanzelf de juiste laag
- [ ] ✅/❌ Stap 3k.3: `HATCH` op een object zonder Arcering-variant geeft
      een duidelijke foutmelding; het `HATCH`-commando loopt zelf gewoon
      door
- [ ] ✅/❌ Stap 3k.4: een willekeurig commando (`ZOOM`/`MOVE`) zonder
      gekozen object doet niets vanuit de plugin
- [ ] ✅/❌ Stap 3l: de boomstructuur toont bij het heropenen van het
      paneel (via het lint-commando) nog steeds de eerder gekozen rij,
      niet weer bovenaan
- [ ] ✅/❌ Stap 4: de laag overleeft opslaan + opnieuw openen
- [ ] Opmerkingen: ______________________________________________

## 5. Wat terugsturen als iets fout gaat

- De tekst van **NLCS diagnose** (kopiëren/plakken).
- Het exacte moment in het stappenplan waar het misging.
- Of `./scripts/test-install.sh` zelf foutloos doorliep.
- **Bij de boomstructuur specifiek** (stap 3b): bij welke exacte stap het
  niet klopt (welk niveau klapt niet open, of klapt er iets onverwacht
  dicht), en of je met de muis of het toetsenbord een regel kiest.

## 6. Bekende beperkingen van deze tussenversie

- **De in-paneel-knoppen "Zoek" en "Laag aanmaken" zijn in deze versie niet
  live door mij getest in een echte, interactieve Open CAD Studio-sessie.**
  Reden: de installatie is uitvoerig getest op het niveau van bouwen,
  automatische tests en het vergelijken met al werkende plugins op dit
  systeem (zelfde API-versie, compiler en codec-bron als het al werkende
  `opencad.landsurvey`), maar de **headless automatiseringsserver**
  (`--http`), die ik gebruik om zonder jouw echte Open CAD Studio-profiel
  aan te raken te kunnen testen, laadt om onbekende reden geen
  zelfgeïnstalleerde plugins (alleen de ingebouwde). Jouw eigen test via
  stap 3 hierboven, in je echte, interactieve Open CAD Studio, is daarom de
  eerste keer dat dit paneel echt met een draaiende gebruiker wordt getest.
  Als een paneelknop niets lijkt te doen: probeer de **gelijknamige knop in
  het lint** (Zoek object / Laag aanmaken) als alternatief — die gebruikt
  dezelfde code maar via een ander, zekerder pad.
- Statusafwijking "Vervallen" versus "Verwijderen": nog steeds een open
  naamkeuze, zie `DEVELOPMENT_CONTEXT.md`.
- Nog geen "Tekenen"- of "Instellingen"-groep op het lint — die komen in
  Fase 3/4.
- Een afwijking **per tekening** (in plaats van globaal) is nog niet uit een
  echte tekening te lezen/schrijven — dat is ook Fase 3/4-werk.
- **De boomstructuur is sinds v0.2.5 wel een echte, aanhoudende
  uitklapbare boom** (▸/▾ per regel, meerdere takken tegelijk open), net
  als Infradesign's eigen NLCS-boom — dit was eerst een drill-down die
  steeds de hele lijst verving, wat precies de drie eerdere meldingen
  verklaart. Open CAD Studio's paneel-scherm heeft nog steeds geen echte
  boom-bouwsteen (nog steeds een `ListBox`, zelf ingesprongen en met
  ▸/▾-tekens opgebouwd). Sinds v0.2.6 beslist het **kiezen** van een regel
  al meteen of hij open- of dichtklapt; dubbelklikken op de regel zelf
  (zoals in een bestandsverkenner) direct iets laten doen bleek niet
  mogelijk — bij deze versie van Open CAD Studio heeft het onderdeel dat
  op een (dubbel)klik reageert geen toegang tot het scherm, alleen een
  knop heeft dat. Je klikt daarom nog steeds één keer op **"Boom
  verversen"** om zichtbaar te maken wat je net gekozen hebt — zie
  `DEVELOPMENT_CONTEXT.md` voor de precieze, nagetrokken reden en wat er
  zou veranderen als Open CAD Studio dat ooit wel rechtstreeks
  ondersteunt.
- De fixes in v0.2.2/v0.2.4 zijn niet door mij zelf in een levende,
  interactieve Open CAD Studio-sessie getest; voor v0.2.3 en de
  lijntype-/variant-fix in v0.2.4 kon dat wel, via dezelfde
  automatiseringskoppeling die jij gebruikt. **De v0.2.5-herbouw van de
  boomstructuur kon ik dit keer niet live testen** — jouw sessie draaide
  nog de vorige versie terwijl ik hiermee bezig was, en ik verander niets
  aan jouw draaiende installatie zonder dat jij zelf opnieuw installeert.
  Alle beschreven diepte-/niet-dichtklappen-gedrag is wel gedekt door
  nieuwe geautomatiseerde tests tegen de echte RI-tabel (inclusief het
  vier-niveaus-diepe voorbeeld hierboven) — maar Stap 3b in jouw eigen
  sessie blijft de eerste echte test op een draaiend scherm.
