# Controle reviewpunten en voorstel volgende ronde

Datum: 2026-12-16. Branch `opencad-studio`, v0.8.0 (`f8c0a7b`), host
v2026.51 / API 66 (`ea0f51e`). Alleen documentatie; geen code, commit of
release.

## Deel A — Controle van de 7 reviewpunten

### 1. De zes tekenknoppen starten geen native commando

**Klopt.** `draw_trigger` (`crates/nlcs_ocs_plugin/src/lib.rs:1427-1461`)
kiest de juiste variant en roept `create_layer` aan; er staat nergens een
`host.execute_command(...)` in de plugin. De host-API heeft die wel:
`HostApi::execute_command` (`crates/ocs_plugin_api/src/host.rs:2538`), en
`docs/opencad/FASE0.md` §5 (regels 315-337) beschrijft al de volgorde
"laag zetten, dan commando starten".

**Kan één klik beide?** Technisch ja: `dispatch` krijgt een `&mut dyn HostApi`
(`lib.rs:1673`) en kan na `create_layer` `execute_command("PLINE")` enzovoort
aanroepen. Valkuilen:

- Welk commando hoort bij een variant? `Geometrie` (`G`) kan `LINE`, `PLINE`,
  `CIRCLE`, ... zijn; `Maatvoering` kan meerdere DIM-varianten zijn;
  `Symbolen` (`S`) vereist een blok/`INSERT` met een gekozen symbool, en dat
  is nog niet gebouwd.
- Als `execute_command` vanuit een paneelknop een native commando start,
  verliest het paneel mogelijk de focus of klapt het weg; niet live getest.
- Het starten van een native commando levert weer een
  `CommandStateChanged`-melding op, waardoor de automatische laagstap nog eens
  loopt (zie punt 4).
- Bij een ontbrekende variant moet je beslissen: geen commando starten, of
  fout melden en toch laten starten.

**Voorstel: als optie aanbieden, niet stilzwijgend forceren.** De gebruiker
moet per variant kunnen kiezen welk commando start, of dit per knop kiezen.

### 2. Automatische laagwissel bij commando-start is onbewezen

**Klopt als verificatiepunt.** De melding `CommandStateChanged` wordt pas ná
`update_inner` uitgegeven, als `tab.active_cmd` al veranderd is:
`src/app/update/mod.rs:1455-1476` en
`src/app/plugin/v4_support.rs:248-250`. De plugin handelt de melding af in
`lib.rs:1877-1885`. In de tests is alleen een nagebootste host gebruikt
(`lib.rs:3311-3377`); er is geen live bevestiging dat een `PLINE` die daarna
begint ook op de automatisch gezette laag eindigt. Bij een ontbrekende
variant geeft `draw_trigger` een fout en return (`lib.rs:1448-1455`), terwijl
het native commando al loopt en dus op de vorige laag doorgaat; dat staat ook
zo in `DEVELOPMENT_CONTEXT.md:2396-2410, 2438-2442`.

**Waarneembare waarschuwing voorstellen:** toon in het paneel altijd de
actuele laag (bijv. `resultaat`: "Actieve laag: ...") en meld bij een
variantfout expliciet: "Commando loopt door op laag X". Of de melding in de
praktijk te laat komt, is niet zonder echte sessie te bepalen.

### 3. Overschrijven van een door de gebruiker gekozen laag

**Klopt.** Zolang er een object geselecteerd is, zet elke start van een
gemapt native commando (`PLINE`, `HATCH`, `TEXT`, ...) de laag terug naar de
NLCS-laag van dat object, ook als de gebruiker zelf net een andere laag
actief koos (`lib.rs:1877-1885` met `draw_trigger`/`create_layer`). Er is
geen schakelaar en geen controle op de huidige laag.

**Voorstel:** optie "automatisch meesturen" in het paneel (aan/uit), of
alleen ingrijpen als de huidige laag geen NLCS-laag is. De host-documentlaag
is leesbaar via `header.current_layer_name`
(`acadrust/src/document.rs:844` in de vastgepinde versie); of dat in de
praktijk de actuele laag van het actieve tabblad is, is niet live getest.

### 4. Meldingsvenster wordt praatgraag

**Klopt.** `create_layer` meldt bij elke aanroep iets via `push_info`, ook
als de laag al bestond ("bestond al, nu actief gemaakt") en ook als hij al
actief was (`lib.rs:1393-1402`). Daarnaast meldt `pick_object_from_tree` bij
elke objectkeuze (`lib.rs:1117-1124`) en `do_search` bij elke zoekactie
(`lib.rs:853-857, 877-884`). Fouten gaan wel via `push_error` (`lib.rs:462-465`).

**Voorstel:** alleen melden als er echt iets verandert (nieuwe laag, of laag
wisselt van actief); vaste status in het paneel zetten in plaats van elke
keer een losse melding; fouten als fout blijven tonen.

### 5. Paneelmogelijkheden: oude aannames kloppen niet meer

**Klopt grotendeels.** In de vastgepinde host (v2026.51, API 66) bestaan:

- `DialogControl::Tabs` (API v57): `crates/ocs_plugin_api/src/dialog.rs:525-534`;
- `PanelDef::disabled` + `DialogValue::Enabled(bool)` (API v56):
  `dialog.rs:1193-1203, 1268-1271, 1416`;
- `PanelDef::searchable` (API v60): `dialog.rs:1216, 1286-1288`;
- `PanelDef::tooltips` (API v59): `dialog.rs:1212, 1280-1282`;
- `DialogControl::HostPicker` (API v61): `dialog.rs:539-545`;
- `DialogControl::Svg` (API v19), `ImageButton` (API v37) en `Sketch`
  (API v64): `dialog.rs:331-338, 430-442, 573-581`;
- `IconKind::Svg` voor linticonen: `crates/ocs_plugin_api/src/ribbon.rs:62-66`.

Eén nuance: de opmerking dat een ribbon-item geen uitgrijstoestand heeft
(`lib.rs:1646-1650`) klopt nog voor `RibbonItem`; `disabled`/`Enabled` geldt
voor paneelbesturing. De opmerkingen dat de dialoog-API geen tabbladen heeft
(`lib.rs:571-574`, `DEVELOPMENT_CONTEXT.md:737-739`) zijn verouderd, evenals
de `IconKind::Glyph`-letters als enige optie (`lib.rs:1576-1641`).

**Wat dichter bij InfraCAD brengt:** echte tabbladen voor de paneelonderdelen
(Actieve instellingen, Bibliotheek, Eigenschappen, Historie), SVG-pictogrammen
in plaats van de letters `L/Z/G/A/V/T/M`, knoppen uitgrijzen als ze niet van
toepassing zijn (bijv. tekenknop zonder passende variant) in plaats van pas
na klikken een fout te geven, en een doorzoekbare keuzelijst voor objecten.
De oude codecommentaren moeten dan worden aangepast.

### 6. Branch en release lopen niet gelijk

**Klopt in hoofdlijnen, met twee feitelijke correcties.**

- `main` staat op `75c2692` (15 december 2026) en is **8 commits** achter op
  `opencad-studio` (`f8c0a7b`, v0.8.0), niet negen. `git rev-list --count
  main..opencad-studio` geeft 8. De commits van v0.4.0 t/m v0.8.0 staan alleen
  op `opencad-studio`. Op `main` staat `plugin.toml` nog op versie 0.3.0.
- De `README.md` op beide branches beschrijft nog de oude flow "status →
  hoofdgroep → object → variant" (`README.md:45-48`); dat is inderdaad
  verouderd (Variant is sinds v0.7.1 geen zichtbaar veld, en de
  automatische laagwissel sinds v0.8.0 bestaat daarin nog niet).
- De enige lokale tag is `v0.2.0-fase2`; die heeft inderdaad plugin-id
  `nl.groet.nlcs_opentool` en API 46 (`git show
  v0.2.0-fase2:crates/nlcs_ocs_plugin/plugin.toml`). Of er op GitHub precies
  één release is, is hier niet geverifieerd (geen GitHub-toegang gebruikt).
- `.github/workflows/release.yml:37-44` bevat nog de oude commentaren over
  v2026.49 en API 46.

**Voorstel (niet uitvoeren zonder toestemming):** `opencad-studio` naar
`main` samenvoegen (of `main` bijwerken), README en release-workflow-commentaren
bijwerken naar v0.8.0/v2026.51/API 66, daarna een nieuwe tag/release (bijv.
`v0.8.0`) maken zodat PLUGINS de nieuwe plugin-id en versie installeert. Oude
installaties met `nl.groet.nlcs_opentool` moeten dan worden verwijderd en
opnieuw geïnstalleerd.

### 7. Onderhoudbaarheid en leesbaarheid

**Klopt.** `crates/nlcs_ocs_plugin/src/lib.rs` is 3.800 regels;
`DEVELOPMENT_CONTEXT.md` is 2.504 regels (telling op 2026-12-16). De
geschiedenis staat door het hele bestand heen, niet in een aparte map.
`lib.rs` bevat UI (`panel_def`, `ribbon_groups`), toestand (`WizardState`,
`PluginState`) en laaglogica (`create_layer`, `draw_trigger`,
`variant_family_for_native_command`) in één bestand. Tests voor
paneelindeling staan tussen de gedragstests (bijv. `lib.rs:2573-2764`).

**Voorstel:** bovenaan `DEVELOPMENT_CONTEXT.md` een korte sectie "stand van
zaken / volgende stap / open vragen" en de geschiedenis naar
`docs/opencad/geschiedenis/`; `lib.rs` opsplitsen in UI, toestand en
laaglogica; gedragstests scheiden van tests die de exacte paneelindeling
vastpinnen.

## Deel B — Voorstel volgende ronde (maximaal 3 punten)

Pas na akkoord op deze drie punten bouwen. Elk punt heeft een meetbaar
"klaar wanneer" en een expliciete "niet te verifiëren zonder sessie"-regel.

### Punt 1 — Eén klik zet de laag klaar én start het tekencommando

- **Wat verandert:** een tekenknop of objectkeuze kan na het aanmaken/actief
  maken van de laag direct een passend native commando starten via
  `execute_command` (bijv. Geometrie → `PLINE`/`LINE`, Arcering → `HATCH`,
  Tekst → `TEXT`). Welk commando bij welke variant hoort, wordt expliciet
  gekozen; bij een ontbrekende variant start er niets en volgt een fout.
- **Klaar wanneer:** in een echte sessie is te zien dat na één klik de laag
  actief is en het gekozen tekencommando loopt; daarna getekende punten op
  die laag staan. Niet klaar als de knop alleen de laag zet.
- **Niet te verifiëren zonder echte sessie:** paneelfocus/wegklappen na het
  starten van het commando, en de exacte volgorde van de daaropvolgende
  `CommandStateChanged`-melding.

### Punt 2 — Automatische laagwissel voorspelbaar en rustig maken

- **Wat verandert:** (a) in het paneel staat altijd zichtbaar welke laag
  actief wordt/is; (b) bij een variantfout staat er expliciet bij dat het
  commando op de vorige laag doorloopt; (c) een schakelaar "automatisch
  meesturen" (aan/uit) of alleen ingrijpen als de huidige laag geen NLCS-laag
  is; (d) meldingen alleen bij een echte wijziging, niet bij elke klik.
- **Klaar wanneer:** bij het starten van `PLINE` met een gekozen object is
  de actieve laag zichtbaar; bij een ontbrekende variant is de fout plus de
  doorgaande laag zichtbaar; bij een door de gebruiker gekozen laag blijft
  die staan als "automatisch meesturen" uit staat; en er verschijnt geen
  "bestond al"-regel meer bij elke klik.
- **Niet te verifiëren zonder echte sessie:** of de melding op tijd komt
  voordat de gebruiker de eerste punt klikt, of het overschrijven in de
  praktijk als storend wordt ervaren, en of de actuele laag via
  `header.current_layer_name` betrouwbaar te lezen is.

### Punt 3 — Paneel dichter bij InfraCAD: tabbladen, pictogrammen, uitgrijzen

- **Wat verandert:** de paneelonderdelen krijgen echte tabbladen
  (`DialogControl::Tabs`); de lintknoppen krijgen SVG-pictogrammen
  (`IconKind::Svg`) in plaats van de letters `L/Z/G/A/V/T/M`; knoppen die
  niet van toepassing zijn (bijv. geen passende variant) worden uitgegrijsd
  (`PanelDef::disabled`/`DialogValue::Enabled`) in plaats van pas na een klik
  een fout te geven; objectkeuze kan doorzoekbaar worden
  (`PanelDef::searchable`). De verouderde commentaren over niet-bestaande
  mogelijkheden worden bijgewerkt.
- **Klaar wanneer:** in een echte sessie zijn de tabbladen te zien en te
  wisselen, tonen de lintknoppen pictogrammen, en is een niet-toepasselijke
  knop uitgegrijsd zonder foutmelding. Niet klaar als de oude letters of
  verouderde commentaren blijven staan.
- **Niet te verifiëren zonder echte sessie:** de werkelijke weergave van
  tabbladen, SVG-pictogrammen, uitgrijzen, tooltips en doorzoekbare
  keuzelijsten in de host (alleen het bestaan in de API is uit de
  vastgepinde bron bevestigd).

## Deel C — Keuze die nodig is vóór het bouwen

Vraag de gebruiker om voor elk gekozen punt een scenario zoals dit in te
vullen en goed te keuren:

> Ik kies in de boom `TROTTOIRBAND`. Ik klik op de knop "Lijn". Meteen start
> het lijnteken-commando en is laag `N-WE-VH-KANTOPSLUITING_TROTTOIRBAND-G`
> actief. Ik teken twee punten; de lijn staat op die laag.
>
> Klaar wanneer: de laag actief is, het commando is gestart, en de lijn in de
> tekening op die laag staat. Niet: de knop doet alleen het eerste.

Zonder akkoord op de gekozen punten en zonder ingevuld scenario wordt er
niets gebouwd. Punt 6 (branch/release) en punt 7 (opsplitsing) vallen buiten
deze drie voorstellen en wachten op een aparte opdracht.
