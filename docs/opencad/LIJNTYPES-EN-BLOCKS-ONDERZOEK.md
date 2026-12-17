# Lijntypes en blocks (NLCS-symbolen) toevoegen — wat is ervoor nodig?

Onderzoeksnotitie 2026-12-17, vóór implementatie. Bronnen: de NLCS-data in
deze repo en de Open CAD Studio-bron op de FW13 (`~/Projects/OpenCADStudio`,
API 66, pin `ea0f51e…`).

## Conclusie in één alinea

Lijntypes zijn klein en kunnen met de bestaande plugin-API: de NLCS `.lin`
en `.shx` zitten al in de repo en de host heeft `TableOperation::LinetypeLoad`.
De laagaanmaak zet kleur en lijndikte al; hij weigert nu alleen een linetype
die nog niet in de tekening staat (bewust, zie `lib.rs:1676-1704`). Blocks
zijn een grotere stap: de 3570 NLCS-symbolen zijn 193 MB aan DWG's en de
host heeft geen plugin-API om een DWG als blockdefinitie in te lezen. De host
heeft wel een intern commando `_-INSERTFILE <pad>` dat een DWG als block
inleest en de INSERT-prompts start, maar plugincommando's mogen alleen als
de gebruiker `SCRIPTCOMMANDS 1` heeft aanstaan.

## Deel 1 — Lijntypes

### Wat er al is

- `data/nlcs/lijntypes/autocad/NLCS-5.0.lin` (50 KB): 542 definities
  (540 unieke namen); 392 verwijzingen naar shapes in `NLCS.SHX`
  (`data/nlcs/lijntypes/autocad/NLCS.shx`, 13 KB, + bron `NLCS.SHP` 41 KB).
- De verkorte objecttabellen gebruiken 476 verschillende linetype-namen; alle
  op `CONTINUOUS` na staan in `NLCS-5.0.lin`. `CONTINUOUS` is de standaard van
  de host zelf.
- De laagaanmaak (`create_layer`, `lib.rs:1674-1760`) berekent kleur,
  lijndikte en linetype al uit de NLCS-eigenschappen (`effective.kleur`,
  `effective.lijndikte`, `effective.lijntype`). Bij een niet-geladen linetype
  stopt hij met de melding "linetype ... is niet geladen ... (NLCS-linetypes
  laden volgt in een latere fase.)".

### Wat de host biedt

- `TableOperation::LinetypeLoad { definition: String }` (API v40,
  `crates/ocs_plugin_api/src/host.rs:387-390`): leest een `.lin`-bron, complexe
  linetypes met tekst én shapes inbegrepen. Roept in de host
  `crate::io::linetypes::populate_document_from_source` aan
  (`src/app/plugin_host/tables.rs:360-381`). Weigert de hele lading als één
  van de namen al in de tekening bestaat.
- `TableOperation::LinetypeCreate { name, description, pattern }` bestaat
  alleen voor eenvoudige patronen; complexe patronen moeten via `LinetypeLoad`.
- Shapes: de host zoekt een `.shx`-bestand via `find_shape_file`
  (`crates/ocs_model/src/text/shape_files.rs:72-86`) in de `lin_dir`, de
  meegeleverde fontmappen en de lokale fontmap. Lukt dat niet, dan probeert de
  renderer een ingebouwd substitutiesymbool voor standaard-shapes
  (`crates/ocs_model/src/catalog/linetypes.rs:227-260`). Voor NLCS-eigen
  shapes (`WATERLIJN`, `MAAIVELD`, …) is niet geverifieerd of dat substitutiesymbool
  bestaat — dus of de NLCS-lijntypes er in de tekening ook echt uitzien zoals
  in AutoCAD moet nog getest worden.

### Wat er voor nodig is

1. `NLCS-5.0.lin` in de plugin inbedden (`include_str!`, 50 KB) of mee
   installeren; `NLCS.SHX` in een fontmap van de host zetten.
2. Bij een laag met een niet-lege linetype: als die nog niet in
   `host.document().line_types` staat, één keer `LinetypeLoad` aanroepen met de
   `.lin`-inhoud. Omdat de host weigert zodra één naam al bestaat, vooraf de
   al aanwezige definities uit de bron filteren (of de host om een
   `LinetypeLoadMissing`-variant vragen). Dit is een kleine, lokale ingreep.
3. Daarna de bestaande `add_layer`-aanroep laten doorlopen; die zet de
   linetype al mee zodra hij in de tekening staat.
4. Testen: (a) `LinetypeLoad` op een lege tekening met de echte 50 KB-bron,
   (b) een object met een complexe linetype (bv. `VH-GAZONBAND-SO`) aanmaken
   en bekijken of de lijn goed rendert, (c) een tweede laag met dezelfde
   linetype (mag niet opnieuw laden).

### Risico's / open punten

- 542 linetypes in één tekening: vermoedelijk wat InfraCAD ook doet, maar het
  maakt de linetype-tabel groot. Geen selectieve laad-API in de host; anders
  vragen we die aan de host.
- SHX-rendering van de NLCS-eigen shapes is niet in een echte sessie getest.
- De `.lin` is gegenereerd uit NLCS 5.0; actualiteit klopt met de tabellen in
  de repo (zelfde versie).

## Deel 2 — Blocks / NLCS-symbolen

### Wat er al is

- `data/nlcs/symbolen/autocad/`: **3570 DWG-bestanden, 193 MB**, in mappen
  per hoofdgroep (`SAL`, `SVH`, `SRI`, …), gemiddeld 52 KB (16 KB – 356 KB),
  formaat AutoCAD 2018/2019/2020.
- Bestandsnamen: 2090 zonder voorvoegsel (`SVH-…`), 1196 met `V-`, 284 met
  `B-`; gangbare eindes `-SO` (symbooloptie) en `-D` (detail). Namen kunnen
  spaties bevatten (bv. `SVH-KANTOPSLUITING_TROTTOIRBAND_130 150X160-D.dwg`).
- `5.02-symbolen.csv`: 3572 regels met symboolnaam, bibliotheek en optie;
  in de praktijk één-op-één met de DWG-namen.
- Object en symbool zijn **niet** automatisch 1-op-1: objecten in de
  boom hebben omschrijvingen als `KANTOPSLUITING_TROTTOIRBAND_130X150`, de
  symbolen heten `SVH-KANTOPSLUITING_TROTTOIRBAND_130 150X160-D`. Er moet dus
  een keuze-/zoekstap zijn (zoals InfraCAD's symboolbibliotheek), niet "het
  ene plaatje bij het object".

### Wat de host biedt

- Geen plugin-API om een DWG als blockdefinitie in te lezen.
- Wel intern commando `_-INSERTFILE <pad>`:
  `src/app/commands/blocks.rs:1880-1921` leest de DWG via
  `import_file_as_block` (`src/app/update/dialog.rs:410-430`, entities uit
  modelspace, basepoint uit het bestand), maakt een block genaamd naar de
  bestandsnaam en start daarna de gewone INSERT-prompts.
- Plugin kan commando's starten en invoer voeden via
  `HostApi::run_command(CommandRequest::Run/Start/Point/Text/Enter)` en
  `execute_command`. **Beide zijn geblokkeerd tenzij de gebruiker
  `SCRIPTCOMMANDS 1` heeft staan** (`src/app/plugin_host/tables.rs:284-289`,
  `src/app/plugin_host/commands.rs:240-263`), en alleen via de actieve tekening.
- De host kent wel block-referentie-entiteiten en kan die tonen/aanmaken; de
  plugin kan ze alleen niet zelf de geometrie geven.

### Twee routes voor het inlezen

**Route A — via `_-INSERTFILE` (snelst werkend, afhankelijk van een host-instelling).**
Plugin start `_-INSERTFILE "<volledig pad>"` en voedt daarna de INSERT-prompts
(placeholder, schaal, rotatie, eventueel explode). Pad quoten vanwege spaties
in bestandsnamen. De gebruiker moet `SCRIPTCOMMANDS 1` aan hebben. Onbekend:
of de promptreeks met `run_command` helemaal doorloopt en of puntkeuze 'live'
aan de gebruiker overgelaten kan worden (plugin kan ook zelf een punt opgeven).

**Route B — host-API uitbreiden (schoon, aanbevolen voor de lange termijn).**
Eén nieuwe `TableOperation`/HostApi-methode, bv.
`BlockImportFromFile { path, name }` die dezelfde `import_file_as_block`
aanroept en een handle teruggeeft, plus eventueel een INSERT-start. Dan is de
plugin niet afhankelijk van `SCRIPTCOMMANDS` en blijft het gedrag hetzelfde
als in de UI. Dit is een wijziging in Open CAD Studio, niet in de plugin.

**Route C — plugin parseert DWG's zelf.** Technisch mogelijk via
`opencaddocument`/`acadrust`, maar dat brengt een grote extra afhankelijkheid
in de plugin, dupliceert hostlogica en is onderhoudsgevoelig. Niet aanbevolen
tenzij de host niets wil toevoegen.

### Wat er verder bij komt kijken

1. **Installatie/bestanden.** 193 MB kan niet in de `.so`. De plugin heeft
   al een configmap (`~/.config/open-nlcs-studio/`, `override_store_path`,
   `lib.rs:423-436`); daar kan een `symbolen/`-map komen. Het installatiescript
   kopieert de symbolen (of de plugin wijst naar de repo-map op ontwikkeling).
   Op Windows hetzelfde onder `%APPDATA%\Open-NLCS-Studio`.
2. **Keuze-interface.** 3570 namen passen niet in een keuzelijst-`Choice`;
   een zoekveld + ListBox (eventueel gefilterd op discipline/hoofdgroep en
   voorvoegsel `S`/`V-`/`B-`) ligt voor de hand. De Dialog-API heeft geen
   DWG-preview, dus voorlopig kiest men op naam; een preview zou een aparte
   host-oppervlakte vragen.
3. **Status van het symbool.** De `V-`/`B-`-varianten horen bij vervallen/
   bestaande objecten; welke lijst je toont hangt af van de gekozen status.
   Dit moet met de gebruiker afgestemd worden (is `V-` hetzelfde als status
   Vervallen?).
4. **Laag en eigenschappen.** Het block wordt op de actieve laag ingevoegd
   (de plugin zet de NLCS-laag al actief). Of de entiteiten ín de DWG op laag
   0/ByLayer staan (zodat ze de NLCS-laag overnemen) moet bij een paar
   symbolen getest worden; sommige DWG's hebben eigen lagen/kleuren.
5. **Eenheid en basepoint.** De hostdocumentatie zegt "base = the file's
   model-space insertion base"; of NLCS-symbolen in mm zijn en met schaal 1
   goed passen, is niet in de praktijk gecontroleerd. Geen schaal-UI nodig als
   1:1 klopt; anders een schaalveld.

## Voorgesteld plan (in deze volgorde)

1. **Lijntypes** (klein): `.lin` inbedden, ontbrekende linetypes laden, laag
   aanmaken, testen met één complexe linetype en SHX-neveneffect.
2. **Blocks — techniek kiezen**: vraag de host om Route B (nieuwe API) of
   accepteer tijdelijk Route A met `SCRIPTCOMMANDS 1`. Zonder die keuze is
   blocks inbouwen niet verantwoord.
3. **Symbolen installeren + picker**: installscript kopieert
   `symbolen/autocad` naar de configmap; zoekveld + lijst in een nieuw
   tabblad of sectie van het NLCS-paneel.
4. **Invoegen**: gekozen symbool inlezen, op de NLCS-laag plaatsen, prompt-
   gedrag testen; daarna status-/hoofdgroepfilter op de symbolenlijst.

## Niet in een echte sessie getest

- `TableOperation::LinetypeLoad` met de echte `NLCS-5.0.lin` (542 definities)
  en het samenwerken met `add_layer` in Open CAD Studio.
- Rendering van NLCS-shapes via `NLCS.SHX` (substitutiesymbool of niet).
- `_-INSERTFILE` via `run_command`, inclusief paden met spaties en de
  promptreeks, en het effect van `SCRIPTCOMMANDS`.
- Inhoud van de NLCS-symbolen op laag 0/ByLayer en hun echte schaal/basepoint.
- De indeling `V-`/`B-`/`-SO`/`-D` tegenover de NLCS-status en -weergave.
