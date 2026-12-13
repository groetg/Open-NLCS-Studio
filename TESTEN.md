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
- **De regel over laag `X-XX-AL`** (status X mag alleen met discipline XX,
  die weer alleen met hoofdgroep AL) uit de officiële eisen is nog niet
  gecontroleerd door de `NLCS_CHECK`-logica — dat komt in Fase 4.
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
