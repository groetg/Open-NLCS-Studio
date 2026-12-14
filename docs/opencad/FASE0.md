# Fase 0 — Onderzoeksrapport: NLCS-Opentool voor Open CAD Studio

> **Historisch document, vóór de hernoeming naar Open NLCS Studio (v0.3.0).**
> Geschreven toen dit project nog twee kanten had: een bestaande, proprietaire
> BricsCAD/AutoLISP-plugin én een nieuw te bouwen Open CAD Studio-plugin, met
> als expliciete eis dat de BricsCAD-kant niet geraakt mocht worden. Die
> BricsCAD/AutoLISP-code is in v0.3.0 volledig verwijderd — het project is nu
> alleen nog de Open CAD Studio-plugin. De BricsCAD-verwijzingen hieronder
> zijn dus geschiedenis, geen actuele beperking; de technische
> onderzoeksbevindingen over de Open CAD Studio-plugin-API zelf blijven
> geldig en zijn de reden dat dit document bewaard is.

Dit document beantwoordt de 6 onderzoeksvragen uit de opdracht, met verwijzingen
naar bestand en regel in de daadwerkelijke broncode. Onderzocht:

- `groetg/NLCS-Opentool` (dit project, inmiddels hernoemd naar
  `groetg/Open-NLCS-Studio`), commit van clone-moment.
- `nl-digigo/NLCS` submodule, pinned op commit `2d5b907b` (2026-04-29, op de
  `main`-branch van die repo).
- `HakanSeven12/OpenCADStudio`, shallow clone van de `main`-branch
  (2026-12-13). `ocs_plugin_api` versie `0.2.1`, `API_VERSION = 66`
  (`crates/ocs_plugin_api/src/manifest.rs:412`).

**Belangrijkste conclusie vooraf:** de documentatie-samenvatting in de
opdracht ("geen dialoog/paneel-API, alleen PluginFileDialog") klopt niet meer
met de huidige code. De plugin-API is sinds die aanname sterk gegroeid (tot
v66). Er bestaat wél een volwaardige dockable-paneel/dialoog-API
(`HostApi::register_panel`), een laag-aanmaak-API, een tabel-API voor
lijntypes/tekststijlen/blokken, en een ingebouwd `-INSERT`-commando dat een
externe DWG als blokdefinitie kan importeren. Dit verandert het antwoord op
bijna elke vraag hieronder.

---

## 0. Discrepanties met de opdracht-samenvatting (NLCS-data)

De opdracht verwijst naar `docs/archive/NLCS 5.0/` en een document "Eisen aan
de software-implementatie" binnen de `data/nlcs`-submodule. **Deze paden
bestaan niet op de commit die de submodule nu pint** (`main`, commit
`2d5b907b`). Op die commit bestaat alleen `docs/voorbeeldtekeningen/`.

De gevraagde documenten bestaan wél, maar op de `development`-branch van
`nl-digigo/NLCS`, onder andere paden:

- `docs/archive/NLCS 5.0/Formele_beschrijving_NLCS_versie_5_0_V1_0.pdf` — de
  formele spec.
- `docs/requirementssoftware/5-2/h/1.md` (en `0-samenvatting.md`) — dit IS het
  document "Eisen aan de software-implementatie" dat de opdracht bedoelt, hier
  "requirementssoftware" genoemd, in versie 5-2 (gelijk aan 5.0 volgens de
  tekst zelf: "Deze eisen zijn gelijk aan de eisen voor versie 5.0").
- `docs/archive/` met alle oudere NLCS-versies (1.2 t/m 5.0) staat ook alleen
  op `development`.

**Gevolg:** als we de normatieve spec willen meenemen in `nlcs_core`
(bijvoorbeeld als commentaar-citaten), moet de submodule-pin naar een commit
op `development` (of een latere `main`-commit als DigiGO die ooit samenvoegt)
— of we lezen de spec apart zonder de submodule-pin te wijzigen. Dit is een
keuze voor jou: de huidige BricsCAD-plugin werkt prima met de `main`-pin
voor de CSV/symbool-data, dus ik stel voor de submodule-pin **niet** te
wijzigen, en de normatieve tekst-documenten apart (buiten de submodule, of met
een losse sparse-checkout) te raadplegen waar nodig. Zie sectie "Openstaande
keuzes" onderaan.

Inhoudelijk gevonden in de requirementssoftware 5-2 spec (`h/1.md`), relevant
voor de bouw van `nlcs_core` en de UI-flow:

- Software moet toestaan dat een gebruiker een lijndikte dunner/dikker kiest
  dan de standaard (toegestaan, geen fout).
  Dit is al ingebouwd als uitzondering in de eigen checklist van de spec.
- Software moet een object kunnen verplaatsen naar een andere laag "om het
  harmonicamodel te kunnen volgen" **zonder het object opnieuw te hoeven
  tekenen** — dit is exact wat `NLCS_STATUS` (sectie 3.4 van de opdracht) moet
  doen, en bevestigt dat dit geen "nice-to-have" maar een expliciete NLCS-eis
  is.
- De checklist vermeldt expliciet een regel voor de combinatie
  status/discipline/hoofdgroep "AL" (bijv. `X-XX-AL`): status "X" mag alleen
  met discipline "XX", en die weer alleen met hoofdgroep "AL". Dit is een
  controleregel die `NLCS_CHECK` moet implementeren maar die nergens in de
  opdracht-samenvatting stond — toevoegen aan de check-logica in fase 4.
- Toegestane lettertypes volgens de checklist: **NLCS, RVV, ANWB, Arial**;
  andere lettertypes worden gemeld maar zijn geen fout.

De BricsCAD-implementatie wijkt op één punt licht af van de opdracht-tekst:
`nlcs_main.lsp:222-230` gebruikt het label **"Verwijderen"** (niet "Vervallen"
zoals de opdracht zegt) voor de `V-`-prefix. Functioneel identiek (prefix
`V-`), maar de Nederlandse UI-tekst in de nieuwe plugin moet een bewuste keuze
zijn tussen beide — ik stel voor "Vervallen" aan te houden zoals de opdracht
vraagt, tenzij je "Verwijderen" wilt aanhouden voor consistentie met de
BricsCAD-versie.

De tekstsuffixen (`-T18/-T25/-T35/-T50`) bestaan wél als data
(`src/nlcs_layers.lsp:3767-3780`, kolom "element" uit de CSV) maar de huidige
BricsCAD-UI (`nlcs_main.lsp`) heeft er nog **geen** keuze-flow voor gebouwd.
Geen tegenstrijdigheid met de opdracht, wel een gat in de huidige
referentie-implementatie om niet per ongeluk te kopiëren.

---

## 1. Laag aanmaken met kleur, lijntype en lijndikte

**Antwoord: er is een directe, eersteklas HostApi-methode. Geen command-frame
nodig.**

```rust
// crates/ocs_plugin_api/src/host.rs:2512
fn add_layer(&mut self, config: LayerConfig) -> Option<Handle>
// crates/ocs_plugin_api/src/host.rs:2522
fn modify_layer(&mut self, config: LayerConfig) -> bool
```

`LayerConfig` (`host.rs:3829-3840`):

```rust
pub struct LayerConfig {
    pub name: String,
    pub color: Option<document::types::Color>,
    pub linetype: Option<String>,
    pub lineweight: Option<document::types::LineWeight>,
    pub off: Option<bool>,
    pub frozen: Option<bool>,
    pub locked: Option<bool>,
    pub plottable: Option<bool>,
    pub transparency: Option<document::types::Transparency>,
    pub description: Option<String>,
}
```

`add_layer` geeft `None` als de laag al bestaat — dus altijd eerst proberen
aan te maken, bij `None` betekent dat "bestaat al" en gebruik je
`modify_layer` als je de eigenschappen alsnog wilt forceren naar de
NLCS-standaard (relevant voor `NLCS_CHECK`'s "fix" in fase 4).

Er is ook een equivalent via de generieke tabel-API:
`TableOperation::LayerCreate { config }` / `LayerModify { config }`
(`host.rs:235-238`), aangeroepen via `table_operation()`. Functioneel
hetzelfde; `add_layer`/`modify_layer` zijn de rechtstreekse, aanbevolen
ingang.

**Wordt dit teruggeschreven naar de tekening?** Ja, direct en zichtbaar voor
de host — dit is geen lokale kopie. Het onderscheid zit in `document()` /
`document_mut()`: die geven "a local cached copy of the document (API v3);
the first access in a dispatch clones the full Document over IPC. Use
`add_entity()` / `write_record()` for host-visible mutations"
(`docs/plugin-architecture.md:173`). Dus: **nooit** lagen aanmaken door
`document_mut()` te bewerken — dat werkt niet terug. Altijd `add_layer` /
`modify_layer` / `table_operation` gebruiken voor iets dat echt in de
tekening moet landen.

Een `-LAYER`-commandoframe (zoals de BricsCAD-LISP nu doet,
`src/nlcs_generate_lisp.py:162`) is dus niet nodig en ook niet de aanbevolen
weg in OCS — `add_layer` is directer, type-veilig en geeft een `Handle`
terug.

---

## 2. Lijntype (.lin), arcering (.pat) en font/tekststijl laden

Drie verschillende mechanismen, geen van alle identiek:

### Lijntype (.lin)
Een echte HostApi-operatie, geen bestandspad:

```rust
// host.rs:388-392 (TableOperation variant)
LinetypeLoad { definition: String }
```

> "Add the linetypes a `.lin` source defines, complex ones with text and
> shapes included (...). Refused when it defines none or a name the drawing
> already has. Returns the first linetype's handle (API v40)."

De plugin leest dus zelf de `.lin`-bestandsinhoud (bijvoorbeeld uit
`data/nlcs/lijntypes/autocad/`) als tekst, en geeft die string door aan
`table_operation(TableOperation::LinetypeLoad { definition })`. Er is ook een
losse `LinetypeCreate { name, description, pattern: Vec<f64> }`
(`host.rs:300-306`) voor simpele (niet-complexe) lijntypes met alleen
streep/gap-lengtes, zonder tekst/vorm — die kan `nlcs_core` gebruiken als het
`.lin`-bestand alleen simpele patronen bevat, maar `LinetypeLoad` dekt ook de
complexe NLCS-lijntypes met symbolen erin (voor zover NLCS die gebruikt — te
controleren in fase 1 bij het inlezen van `data/nlcs/lijntypes/`).

### Arcering (.pat)
**Geen HostApi-aanroep.** Dit is bestandssysteem-gebaseerd: OCS leest zelf
alle `.pat`-bestanden uit een vaste gebruikersmap bij het opbouwen van zijn
arcering-catalogus:

```rust
// crates/ocs_model/src/catalog/patterns.rs:72-95 (user_definitions)
let dirs = crate::config::config_dir()
    .map(|dir| dir.join(folder))       // config_dir()/patterns/
    .into_iter()
    .chain(crate::text::font_repo::support_folder());  // + evt. een eigen map via Options
```

Praktisch: de installatiescript (`scripts/test-install.*`) moet NLCS se
`.pat`-bestanden kopiëren naar `~/.config/OpenCADStudio/patterns/`
(Linux) resp. `%APPDATA%\OpenCADStudio\patterns\` (Windows), **niet** iets
aanroepen vanuit de plugin zelf. De catalogus wordt éénmalig ingelezen per
opstart (`OnceLock`, `patterns.rs:39`), dus een her-install vereist een
herstart van Open CAD Studio — exact zoals bij de NLCS-fonts die we eerder al
op deze manier hebben geïnstalleerd voor de losse NLCS.SHX/NLCS-ISO.SHX-fonts.

### Font / tekststijl
Twee lagen, net als bij arceringen:
- Het fysieke `.shx`/`.ttf`-bestand: zelfde bestandssysteem-mechanisme als
  hierboven, via `fonts_dir()`/`support_folder()`
  (`crates/ocs_model/src/text/font_repo.rs:14-70` — dit is het mechanisme dat
  we al hebben gebruikt om `NLCS.SHX`/`NLCS-ISO.SHX` te installeren in de
  hoofdsessie van dit gesprek).
- De NLCS-**tekststijl** zelf (naam, hoogte, welk font-bestand erbij hoort) is
  wél een directe HostApi-aanroep:

```rust
// host.rs:562-575
pub struct TextStyleConfig {
    pub name: String,
    pub height: Option<f64>,
    pub width_factor: Option<f64>,
    pub oblique_angle: Option<f64>,
    pub font_file: Option<String>,       // .shx
    pub big_font_file: Option<String>,   // .shx (Aziatische talen / bigfont)
    pub true_type_font: Option<String>,  // .ttf
    pub backward: Option<bool>,
    pub upside_down: Option<bool>,
    pub vertical: Option<bool>,
    pub annotative: Option<bool>,
}
```

via `TableOperation::TextStyleCreate { config }` / `TextStyleModify { config }`
(`host.rs:247-250`).

**Samengevat voor de installer:** `.lin`-inhoud leest de plugin zelf in en
stuurt die actief naar de host (`LinetypeLoad`); `.pat`- en font-bestanden
moeten gewoon op schijf staan in de OCS-configuratiemap vóórdat je de
tekststijl/laag aanmaakt — dat laatste is dus een **installatie**-taak
(`scripts/test-install.*`), geen **plugin-runtime**-taak.

---

## 3. NLCS-symbool-DWG als blokdefinitie + INSERT

**Geen `opencadcodec`-aanroep nodig vanuit de plugin.** OCS heeft het
klassieke AutoCAD-commando `-INSERT` (commandline-vorm, geen dialoog) dat een
blokdefinitie **of een los DWG-bestand** accepteert:

> `-INSERT` — "Command-line (no dialog) form of INSERT."
> (`docs/commands-reference.md:168`)
> `INSERT` — "Inserts a named block or drawing file into the current drawing
> via the Blocks palette or classic dialog."
> (`docs/commands-reference.md:188`)

Dit is precies het klassieke AutoCAD-gedrag: geef je een naam die nog geen
blok in de tekening is, dan leest `-INSERT` het DWG-bestand met die naam in
als nieuwe blokdefinitie (genoemd naar de bestandsnaam) en plaatst er meteen
een `INSERT`-entiteit van. Een tweede keer hetzelfde symbool invoegen
hergebruikt de al geladen blokdefinitie (geen dubbele import) — dat is
precies het gedrag dat de opdracht vraagt ("Laad de blokdefinitie alleen als
die nog niet in de tekening staat").

Aanroepen vanuit de plugin kan via:
- `host.execute_command("-INSERT ...")` (`host.rs:2538`, "Run a command ...
  supporting command names, space/newline-delimited arguments ..."), of
- `host.run_command(CommandRequest { .. })` (`host.rs:2498`, de v7-opvolger
  die ook een gestructureerd resultaat teruggeeft, `CommandOutcome`).

De exacte prompt-volgorde van `-INSERT` (pad, invoegpunt, schaal, rotatie) heb
ik nog niet stap-voor-stap getest tegen een live OCS-sessie — dat hoort bij
fase 2/3 (het `NLCS_SYMBOOL`-commando), waar we dit met de automation-API
(`--mcp`/`--serve`) empirisch vaststellen voordat we het in `nlcs_core`
vastleggen. Belangrijk: dit bevestigt ook dat **"nooit blokpaden raden op
basis van objectnamen"** (de bestaande regel uit `DEVELOPMENT_CONTEXT.md:88`)
nog steeds geldt — `-INSERT` heeft nog steeds het **exacte, echte DWG-pad**
nodig uit de symboolindex; het commando raadt zelf niets.

Een alternatieve, lager-niveau route bestaat ook via
`TableOperation::BlockCreate` (`host.rs:277-283`), maar die bouwt een blok
**uit entiteiten die al in de actieve tekening staan** — niet geschikt om een
los DWG-bestand te importeren. Voor NLCS-symbolen is `-INSERT` dus de juiste
weg, niet `BlockCreate`.

---

## 4. Welke UI-mogelijkheden zijn er echt?

Dit is waar de opdracht-aanname het sterkst verouderd is. Allemaal bevestigd
aanwezig:

| Surface | Status | Bron |
|---|---|---|
| Ribbon-tab (eigen tab, groepen, grote/kleine tools) | ✅ | `docs/plugin-architecture.md:219-256` (`CadModule`, `RibbonGroup`, `RibbonItem::LargeTool`) |
| Extra ribbon-tabs + contextuele tabs | ✅ (API v31) | `plugin-architecture.md:348-360` |
| Quad-cursormenu (rechtsklik-menu op een entiteit) | ✅ (API v15) | `plugin-architecture.md:802-866`, `docs/quad-menu.md` |
| Commandline met keywords, genummerde lijsten, zoekprompt | ✅ | `execute_command`/`run_command` sturen willekeurige commandostrings; `InteractiveCommand` voor click-to-place |
| **Eigen dockable paneel (palette)** | ✅ | `HostApi::register_panel(PanelDef)` (`host.rs:2910`), zie `docs/plugin-panel-api.md` |
| **Eigen dialoogvenster** | ✅ — `PanelDef.style = PanelStyle::Form` ("dialog-like layout", `host.rs:1190-1192`) is precies dit | `docs/plugin-panel-api.md`, `docs/dialog-windows.md` |
| Boom-/lijstweergave, zoekveld, keuzelijst, kleurkiezer, bestandskiezer | ✅ — `DialogControl`-varianten binnen een paneel (`dialog.rs`), incl. `FilePicker`/`FolderPicker`/`Choice`/`Color` | `host.rs:1204-1207`, `dialog.rs` |
| Los bestandsdialoog (zonder paneel) | ✅ | `ModuleEvent::PluginFileDialog` / `PluginFolderDialog` (API v30), `plugin-architecture.md:288-292` |

**Conclusie voor `NLCS_LAAG`:** de InfraCAD-achtige stapsgewijze laagkiezer
(status → discipline/hoofdgroep → object met zoekveld → variant) kan als een
**eigen dockable paneel of dialoog** (`register_panel` met `PanelStyle::Form`,
gevuld met `Choice`/`Text`(zoekveld)/lijst-achtige controls), precies zoals in
InfraCAD. Dit is dus geen noodoplossing via de commandline nodig — de
opdracht-tekst ("Als er geen echt dialoog/paneel bestaat: bouw dit als
commandline-flow") is met de huidige API niet meer nodig. Mijn advies:
**bouw `NLCS_LAAG` als paneel/dialoog**, met een commandline-echo van het
resultaat (`push_info`) zoals de opdracht vraagt. Dit moet in fase 2 verder
uitgewerkt en in een live sessie getest worden (paneel-indeling, hoeveel
items een `Choice`-control praktisch aankan voor de NLCS-objectenboom, die
over de duizenden objecten gaat).

---

## 5. CLAYER zetten en een native commando met voorkeuze-laag starten

**CLAYER zetten:**
```rust
// host.rs:245-246
LayerSetCurrent { name: String }
```
via `table_operation(TableOperation::LayerSetCurrent { name })`. Dit is de
directe, aanbevolen weg — geen `SETVAR CLAYER ...`-commandostring nodig
(hoewel die via `execute_command` ook zou werken, zoals de doc-comment bij
`execute_command` zelf noemt: "`SETVAR PDMODE 3`" als voorbeeld van een
systeemvariabele-zetter).

**Native commando starten (bijv. PLINE) met de laag al goed gezet:** zet eerst
`LayerSetCurrent`, daarna `host.execute_command("PLINE")` of
`host.run_command(CommandRequest { .. })` om het native tekencommando te
starten — dat tekent dan automatisch op de net ingestelde CLAYER, exact zoals
een AutoCAD-gebruiker dat handmatig zou doen. Voor `NLCS_LIJN` is dit dus:
laag aanmaken/zetten (vraag 1) → CLAYER zetten (deze vraag) →
`execute_command("PLINE")`. Geen interactief `InteractiveCommand` nodig voor
dit specifieke commando, omdat we een *bestaand* nativ commando aanroepen in
plaats van zelf punten te verzamelen.

---

## 6. Licentie van `ocs_plugin_api`

**`ocs_plugin_api` staat op `license = "GPL-3.0-only"`**
(`crates/ocs_plugin_api/Cargo.toml:7`, geen dual-license, geen uitzondering
voor een van de twee feature-tiers).

Ter vergelijking: de NLCS-datarepo zelf (`data/nlcs`, nl-digigo/NLCS) staat op
CC BY 4.0 (`data/nlcs/LICENSE-CC-BY.txt`) — dat is geen probleem, dat is
losstaand van je eigen code. De transitieve `document`
(`opencaddocument`)-crate die de `host`-feature meetrekt staat op **MPL-2.0**
(bestandsniveau-copyleft, geen probleem voor closed-source linking) —
alleen `ocs_plugin_api` zelf is het aandachtspunt.

**Dit is je beslissing, dus ik leg hem expliciet voor, geen voorstel tot
keuze:**

Een Rust `cdylib`-plugin die tegen `ocs_plugin_api` compileert, bevat de code
van `ocs_plugin_api` (en, met de `host`-feature, van alle crates die het
meetrekt) **statisch gecompileerd in één binary** (de `.so`/`.dll` die je
distribueert). Dat is geen "los proces aanroepen", het is linken. Onder
GPL-3.0 betekent dat: het gedistribueerde binary (de plugin-`.so`/`.dll`) valt
onder de GPL-3.0-voorwaarden, ook al bevat het weinig eigen code. Concreet:
als je deze plugin als binary release verspreidt (zoals de opdracht vraagt,
via GitHub Releases/Plugin Manager), moet je **de broncode van die specifieke
plugin onder GPL-3.0-compatibele voorwaarden beschikbaar stellen** aan wie het
binary ontvangt. Dit raakt **alleen** `crates/nlcs_ocs_plugin` (en
`nlcs_core`/`nlcs_build_data` als die crates statisch meegelinkt worden in
dezelfde cdylib) — het raakt **niet** je bestaande BricsCAD/AutoLISP-code in
`src/`, `install/`, `brx/`, die blijft proprietary zoals nu.

Opties:
1. **De OCS-plugin-crates (`nlcs_core`, `nlcs_build_data`, `nlcs_ocs_plugin`)
   GPL-3.0 licentiëren**, los van de rest van de repo (een repo mag
   submappen met verschillende licenties hebben — zet een eigen
   `LICENSE`/`Cargo.toml license =` in die crates). Simpelst, vereist geen
   gesprek met upstream, en is wat vrijwel elke andere OCS-plugin ook doet.
2. **`nlcs_core` licentievrij houden en apart van `ocs_plugin_api`
   distribueren** (als bibliotheek zonder de `host`-feature, puur
   `std`-only, zoals de opdracht al vraagt — "geen OCS-afhankelijkheid").
   Dat deel hoeft dan niet GPL. Alleen de dunne `nlcs_ocs_plugin`-cdylib-crate
   zelf (die `ocs_plugin_api` met `host`-feature aanroept) wordt dan GPL-3.0.
   Dit is in feite optie 1 maar preciezer afgebakend: **mijn advies.**
3. Navraag doen bij de OpenCADStudio-maintainer of een niet-GPL dual-license
   voor `ocs_plugin_api` bespreekbaar is — onwaarschijnlijk dat dit snel
   gebeurt voor een nieuwe externe plugin, en niet iets om op te wachten.

**Mijn advies: optie 2** — `nlcs_core`/`nlcs_build_data` blijven
licentie-neutraal (geen `ocs_plugin_api`-dependency, puur `std`), en alleen de
dunne `nlcs_ocs_plugin`-crate (die de ribbon/`HostApi`-integratie bevat) krijgt
een eigen `GPL-3.0-only`-`LICENSE`-bestand in zijn eigen submap. Zo blijft het
meeste nieuwe werk (de NLCS-datamodel-logica, herbruikbaar voor een
toekomstige BricsCAD-herbouw) vrij van de GPL-verplichting, en is alleen het
OCS-specifieke koppelvlak GPL — precies het deel dat toch alleen samen met
`ocs_plugin_api` kan draaien.

**Dit is een keuze die jij moet maken, niet ik — ga pas door naar fase 1 na
jouw bevestiging van optie 1, 2 of 3 (of een andere afweging).**

---

## Openstaande keuzes voor jou (voordat fase 1 start)

1. **NLCS-submodule-pin**: huidige `main`-pin houden (geen `docs/archive`
   beschikbaar in de submodule, normatieve spec apart raadplegen) of de pin
   verzetten naar de `development`-branch van `nl-digigo/NLCS` (heeft wél
   `docs/archive/` en `docs/requirementssoftware/`, maar die branch kan
   instabieler zijn dan `main` qua CSV/symbooldata). **Advies: huidige pin
   houden**, normatieve teksten apart raadplegen zoals in dit rapport gedaan.
2. **Licentie van de OCS-plugin-crates**: optie 1, 2 (mijn advies) of 3
   hierboven, zie sectie 6.
3. **UI-aanpak voor `NLCS_LAAG`**: paneel/dialoog (mijn advies, nu dat dit
   écht kan) versus commandline-flow. Gezien de InfraCAD-vergelijkbaarheid
   die je wilt, en dat een paneel nu daadwerkelijk bestaat, stel ik het
   paneel/dialoog-pad voor.
4. **Statuslabel**: "Vervallen" (zoals de opdracht zegt) of "Verwijderen"
   (zoals de bestaande BricsCAD-UI zegt) voor de `V-`-prefix.

Zodra je hierover hebt beslist, ga ik verder met fase 1
(`nlcs_core`/`nlcs_build_data`/`nlcs-zoek`/installatiescripts) zoals
beschreven in de opdracht.
