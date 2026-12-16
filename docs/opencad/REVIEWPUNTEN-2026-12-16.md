# Externe reviewpunten — controle op 2026-12-16

Zeven punten uit een externe review, per punt gecontroleerd tegen Open NLCS
Studio v0.8.0 (branch `opencad-studio`, commit `f8c0a7b`) en Open CAD Studio
v2026.51 (API 66, commit `ea0f51e`). Verwijzingen: `lib.rs` =
`crates/nlcs_ocs_plugin/src/lib.rs`; `dialog.rs`, `host.rs`, `ribbon.rs`,
`manifest.rs` = `crates/ocs_plugin_api/src/…`; `update/mod.rs` =
`src/app/update/mod.rs` van Open CAD Studio.

Oordeel per punt: **klopt**, **klopt niet** of **open** (niet te bepalen
zonder bron of echte sessie).

## 1. De zes tekenknoppen starten geen commando — klopt

- De zes knoppen komen via `dispatch` binnen (`lib.rs:1744-1779`) en roepen
  `draw_trigger` aan (`lib.rs:1427-1461`). `draw_trigger` kiest een variant en
  roept daarna alleen `create_layer` aan (`lib.rs:1460`); er wordt nergens
  `execute_command` aangeroepen. De enige treffer van `execute_command` in
  `lib.rs` is een commentaar (`lib.rs:1423`).
- De host heeft die functie wel: `host.rs:2525-2538` ("Run a command on the
  active document tab's command line"), en `docs/opencad/FASE0.md:315-334`
  beschrijft die route al.
- **Voorstel (als optie, niet als vaststelling):** na een geslaagde
  `create_layer` optioneel één commando starten. Valkuilen:
  1. Welk commando per knop? InfraCAD start het laatst gebruikte commando
     voor dat object (`historielijsten`); wij hebben zo'n geschiedenis niet.
     Een vaste keuze per familie kan (Geometrie → `PLINE`, Arcering →
     `HATCH`, Symbolen → `INSERT`, Tekst → `TEXT`, Maatvoering →
     `DIMLINEAR`), met "laatst gebruikt" als latere verfijning.
  2. Dubbel werk: `execute_command` laat `active_cmd` veranderen, waardoor de
     `CommandStateChanged`-melding opnieuw afgaat en `draw_trigger` nog een
     keer `create_layer` draait (met dezelfde laag en een tweede
     melding). Er is een rem nodig (bijv. een vlag "net zelf gestart").
  3. Focus: of de host de toetsenbordfocus teruggeeft aan de tekening, zodat
     je punten kunt klikken, staat niet in de API-beschrijving. Alleen in een
     echte sessie te zien.

## 2. De automatische laagwissel bij commando-start is onbewezen — klopt

- De melding komt ná het starten van het commando: `update/mod.rs:1455` en
  `1470-1476` vergelijken `active_cmd` voor en na `update_inner` en
  publiceren dan pas `publish_command_state_changed`.
- `DEVELOPMENT_CONTEXT.md` (v0.8.0) zegt zelf: "Not verified: whether the
  automatic flow actually feels instantaneous in a live session (the
  notification timing argument above is reasoned from source, not measured)."
  Ook is niet in een echte sessie vastgesteld dat een daarna gestarte PLINE
  echt op de automatisch gezette laag eindigt.
- Bij een ontbrekende variant geeft `draw_trigger` een foutmelding en keert
  terug (`lib.rs:1447-1456`); het commando loopt door op de vorige laag. De
  host heeft geen annuleer- of afbreekfunctie in `host.rs` (geen `cancel`/
  `abort` gevonden).
- **Voorstel:** (a) toon in het paneel, vóórdat je tekent, op welke laag je
  uitkomt (het resultaatveld `lib.rs:741-745` is er al); (b) als er bij het
  starten van een commando geen passende variant is, waarschuw dan met de
  laag die nu actief is — de host laat `CLAYER` uitlezen via
  `system_variable("CLAYER")` (`host.rs:2435-2451`); (c) hoever die melding
  te laat komt, is alleen in een echte sessie te meten.

## 3. Overschrijven van een laag die de gebruiker zelf koos — klopt

- De `CommandStateChanged`-tak roept bij elk herkend commando en een gekozen
  object `draw_trigger` aan (`lib.rs:1877-1886`), en `create_layer` zet de
  NLCS-laag altijd actief (`lib.rs:1382-1391`). Er is geen controle of de
  gebruiker zelf een andere laag koos en geen schakelaar in het paneel.
- **Voorstel:** een schakelaar in het paneel ("laag automatisch meesturen",
  standaard aan), of alleen ingrijpen als de huidige laag (uit te lezen via
  `system_variable("CLAYER")`) geen NLCS-laag is. Dit is een
  gedragskeuze voor de gebruiker, geen technische fout.

## 4. Meldingsvenster wordt praatgraag — klopt

- `create_layer` meldt altijd via `Self::info`, ook als de laag al bestond:
  "bestond al, nu actief gemaakt" (`lib.rs:1394-1402`). Bij elk tekencommando
  met een gekozen object komt die regel dus opnieuw in het meldingenvenster.
- Fouten gaan al via `Self::error` (`lib.rs:462-465`).
- **Voorstel:** alleen melden bij een nieuwe laag of als de actieve laag
  echt verandert (vergelijken met `CLAYER` vóór en na); anders stil blijven
  en hooguit het resultaatveld bijwerken.

## 5. Paneelmogelijkheden — klopt

In de vastgepinde bron (API 66, `manifest.rs:412`) bestaan inderdaad:

- `DialogControl::Tabs` (API 57): `dialog.rs:516-525`.
- Doorzoekbare `Choice`-lijsten (API 60): `dialog.rs:1052-1055` en bouwer
  `searchable` op `dialog.rs:1135`.
- Tooltips (API 59): `dialog.rs:1048-1051`, bouwer `tooltip` op
  `dialog.rs:1129`.
- `PanelDef.disabled` / `DialogValue::Enabled` (API 56): `dialog.rs:1032-1042`,
  bouwer op `dialog.rs:1117`.
- `IconKind::Svg` voor linticonen: `ribbon.rs:62-68`.
- `DialogControl::Svg` (`dialog.rs:331`), `ImageButton` (`dialog.rs:430`),
  `Sketch` (API 64, `dialog.rs:573-580`), `HostPicker` (API 61,
  `dialog.rs:539`).

Wat **niet** verouderd is: er is nog steeds geen boomwidget in
`DialogControl` (de volledige lijst `dialog.rs:201-583` bevat niets als een
tree/outline), en `RibbonItem` heeft nog steeds geen uitgrijsvariant
(`ribbon.rs:84` e.v. — de lintknop kent alleen de gewone varianten).

Verouderde texten in onze code:

- `lib.rs:571-573`: "this dialog API has no tab widget".
- `DEVELOPMENT_CONTEXT.md:737`: "the dialog API has no tab widget either".
- De opmerking over lintknoppen zonder uitgrijsstand (`lib.rs:1646-1650`,
  `DEVELOPMENT_CONTEXT.md:468-469`) blijft voor het lint kloppen, maar geldt
  niet voor paneelknoppen.

**Voorstel:** echte tabbladen ("NLCS-objecten" / "Zoeken", zoals InfraCAD),
pictogrammen in plaats van de letters L/Z/G/A/V/T/M (`IconKind::Svg` of
`ImageButton`), en knoppen uitgrijzen zolang er geen object gekozen is in
plaats van een foutmelding bij een klik.

## 6. Branch en release lopen niet gelijk — klopt

- `main` staat op `8ce2fdf` (v0.3.0, 14 december); `opencad-studio` staat op
  `f8c0a7b` (v0.8.0, 16 december). GitHub-vergelijking: 9 commits vóór,
  0 achter.
- De enige release is `v0.2.0-fase2` (tag `c08ae3f`) met bestanden
  `nl.groet.nlcs_opentool-linux-x86_64.so`, `…-windows-x86_64.dll`,
  `…-macos-aarch64.dylib` en een `plugin.toml` — de oude plugin-id. De
  huidige `plugin.toml` heeft `id = "nl.groet.open_nlcs_studio"` en
  `api_version = 66`.
- De README op de branch is sinds `8b4c1dc` (14 december) niet meer
  bijgewerkt: hij beschrijft nog "status → hoofdgroep → object → variant" en
  noemt de tekenknoppen en de automatische laagaanmaak niet.
- `.github/workflows/release.yml` noemt in een commentaar nog "v2026.49" en
  "api_version = 46".
- **Voorstel (niet uitgevoerd):** na goedkeuring `opencad-studio` in `main`
  samenvoegen, versie ophogen en een tag zetten zodat de release-workflow
  een build met de nieuwe plugin-id maakt; README en het commentaar in
  `release.yml` bijwerken. De oude release niet stilzwijgend verwijderen maar
  laten staan of als verouderd merken.

## 7. Onderhoudbaarheid en leesbaarheid — klopt

- `lib.rs`: 3800 regels; `DEVELOPMENT_CONTEXT.md`: 2504 regels, met de
  nieuwste secties onderaan (de v0.8.0-sectie begint op regel 2364).
- Tests: 104 in totaal (60 in `nlcs_core`, 44 in de plugin).
- Er zijn tests die de exacte paneelindeling vastpinnen: titelformaat
  (`lib.rs:2601-2608`), rijen en volgorde van de bedieningselementen
  (`lib.rs:2630-2666`), standaard uitgeklapt (`lib.rs:2670-2681`), Substatus
  als getalveld (`lib.rs:2688-2710`), Schaal als vaste keuzelijst
  (`lib.rs:2717-2737`), en de bouwtijd van het paneel (`lib.rs:2743-2752`).
  Een UI-ronde raakt daardoor al snel meerdere tests.
- **Voorstel:** bovenaan `DEVELOPMENT_CONTEXT.md` een korte "stand van zaken
  / volgende stap / open vragen" met verwijzingen, en de geschiedenis naar
  `docs/opencad/geschiedenis/`; `lib.rs` opsplitsen in UI, toestand en
  laaglogica; gedragstests scheiden van tests die de paneelindeling
  vastpinnen. Geen code deze ronde.
