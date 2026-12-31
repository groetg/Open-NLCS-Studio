<p align="center">
  <img src="assets/banner.svg" alt="Open NLCS Studio — van initiatief naar tekening, volgens de NLCS" width="100%">
</p>

<p align="center">
  <strong>Minder zoeken, meer tekenen.</strong><br>
  Een <a href="https://github.com/HakanSeven12/OpenCADStudio">Open CAD Studio</a>-plugin die tekent volgens de
  <strong>Nederlandse CAD Standaard (NLCS)</strong>.<br>
  Een initiatief van <a href="https://opennlcs.studio">Open NLCS Studio B.V.</a>
</p>

<p align="center">
  <a href="https://opennlcs.studio"><img alt="Website" src="https://img.shields.io/badge/website-opennlcs.studio-15393b?style=flat-square"></a>
  <a href="https://matrix.to/#/%23opennlcs-studio:matrix.groet-infra.nl"><img alt="Matrix" src="https://img.shields.io/badge/Matrix-%23opennlcs--studio%3Amatrix.groet--infra.nl-15393b?logo=matrix&logoColor=white&style=flat-square"></a>
  <a href="https://github.com/groetg/Open-NLCS-Studio/releases"><img alt="Release" src="https://img.shields.io/github/v/release/groetg/Open-NLCS-Studio?style=flat-square&color=15393b&label=release"></a>
  <a href="https://github.com/groetg/Open-NLCS-Studio/issues"><img alt="Issues" src="https://img.shields.io/github/issues/groetg/Open-NLCS-Studio?style=flat-square&color=15393b"></a>
  <img alt="NLCS 5.2" src="https://img.shields.io/badge/NLCS-5.2-15393b?style=flat-square">
  <a href="https://ko-fi.com/opennlcs"><img alt="Support us on Ko-fi" src="https://img.shields.io/badge/Support%20us%20on%20Ko--fi-72A4F2?logo=kofi&logoColor=white&style=flat-square"></a>
</p>

<p align="center">
  <a href="https://github.com/groetg/Open-NLCS-Studio/releases"><img alt="Windows downloads" src="https://img.shields.io/github/downloads/groetg/Open-NLCS-Studio/nl.groet.open_nlcs_studio-windows-x86_64.dll?style=flat-square&color=15393b&label=Windows"></a>
  <a href="https://github.com/groetg/Open-NLCS-Studio/releases"><img alt="Linux downloads" src="https://img.shields.io/github/downloads/groetg/Open-NLCS-Studio/nl.groet.open_nlcs_studio-linux-x86_64.so?style=flat-square&color=15393b&label=Linux"></a>
  <a href="https://github.com/groetg/Open-NLCS-Studio/releases"><img alt="macOS downloads" src="https://img.shields.io/github/downloads/groetg/Open-NLCS-Studio/nl.groet.open_nlcs_studio-macos-aarch64.dylib?style=flat-square&color=15393b&label=macOS"></a>
  <a href="https://github.com/groetg/Open-NLCS-Studio/releases"><img alt="NLCS-bibliotheek downloads" src="https://img.shields.io/github/downloads/groetg/Open-NLCS-Studio/open-nlcs-studio-library.tar.gz?style=flat-square&color=15393b&label=NLCS-bibliotheek"></a>
</p>

> **Ontwikkelingsfase:** Open NLCS Studio is nog volop in ontwikkeling.
> Functies, laagopbouw en instellingen kunnen wijzigen en er kunnen fouten in
> zitten. Gebruik de plugin voorlopig niet als enige bron voor productiewerk en
> controleer tekeningen altijd aan de officiële NLCS-tabellen. Feedback en
> testervaringen zijn welkom via de issues.

## Minder zoeken, meer tekenen

Open NLCS Studio werkt met de officiële **NLCS 5.2**-publicatie van
[digiGO](https://www.digigo.nu/standaarden/nlcs/). Je kiest wat je wilt
tekenen; de plugin zet de juiste laag klaar en heeft de NLCS-symbolen bij de
hand.

<p align="center">
  <img src="assets/plugin.jpg" alt="Open CAD Studio met het NLCS-lint, het paneel NLCS laag kiezen van Open NLCS Studio en een wegontwerp met bovenaanzicht en dwarsprofiel" width="100%">
</p>

<p align="center"><em>Open NLCS Studio in Open CAD Studio: links kies je het object, de plugin zet de juiste laag klaar.</em></p>

### Zes knoppen om te tekenen

<table align="center">
  <tr>
    <td align="center" width="110"><img src="assets/iconen/geometrie.svg" alt="" width="48"><br>Geometrie</td>
    <td align="center" width="110"><img src="assets/iconen/symbolen.svg" alt="" width="48"><br>Symbolen</td>
    <td align="center" width="110"><img src="assets/iconen/arcering.svg" alt="" width="48"><br>Arcering</td>
    <td align="center" width="110"><img src="assets/iconen/vlakvulling.svg" alt="" width="48"><br>Vlakvulling</td>
    <td align="center" width="110"><img src="assets/iconen/tekst.svg" alt="" width="48"><br>Tekst</td>
    <td align="center" width="110"><img src="assets/iconen/maatvoering.svg" alt="" width="48"><br>Maatvoering</td>
  </tr>
</table>

Kies eerst wat je gaat tekenen, dan het object.

<p align="center">
  <img src="assets/paneel.png" alt="Het paneel NLCS laag kiezen, met de zes tekenknoppen, de objectenboom en de eigenschappen van de gekozen laag" width="440">
</p>

### Kies, en de laag staat klaar

Zoek het object in gewone woorden of blader erdoorheen. Kleur, lijntype en
lijndikte komen uit de officiële NLCS-tabellen.

<p align="center">
  <a href="https://opennlcs.studio"><img src="assets/laagnaam.svg" alt="Opbouw van de laagnaam N-WE-VH-KANTOPSLUITING_OPSLUITBAND-G: status (N, nieuw), discipline (WE, wegen), hoofdgroep (VH, verhardingen), object en subobject (kantopsluiting, opsluitband) en element (G, geometrie)" width="100%"></a>
</p>

<p align="center"><em>Dezelfde kleuren zie je in het paneel. Op <a href="https://opennlcs.studio">opennlcs.studio</a> kun je zelf een laagnaam samenstellen.</em></p>

### 5910 symbolen bij de hand

De standaard NLCS-symbolen met voorbeeld, geschaald naar je tekening. Je eigen
DWG-symbolen kunnen erbij.

### Alleen wat jij nodig hebt

Zet per vakdiscipline hoofdgroepen aan of uit, zodat de lijst kort blijft.

### Afwijken mag, zichtbaar

Wijzig bewust een kleur, lijndikte of lijntype. De plugin labelt dat als
"AANGEPAST" — precies zoals de NLCS dat toestaat.

## Zo werkt de NLCS

De NLCS is de 2D-tekenstandaard voor de grond-, weg- en waterbouw. Niet alleen
lagen, ook symbolen (blokken), arceringen, lijntypes en tekst- en maatstijlen
hebben een standaardnaam die vertelt wat het is. Daardoor ziet tekenwerk er bij
elke opdrachtgever en ieder bureau hetzelfde uit.

Voorbeelden:

- **Laagnaam:** `N-WE-VH-KANTOPSLUITING_OPSLUITBAND-G`
- **Symbool:** `SRI-AFSCHEIDER_OLIE_BENZINE-SO`
- **Arcering:** `AVH-ASFALT-A`
- **Lijntype:** `RI-DRAINAGE-V`
- **Maatvoeringsstijl:** `NLCS-M100-T25-PIJL`

**Met Open NLCS Studio stel je dit niet zelf samen.** Je kiest status en
object; de plugin zet de laag klaar en heeft de NLCS-symbolen bij de hand. Lees
de volledige standaard bij [digiGO](https://www.digigo.nu/standaarden/nlcs/).

## Waarom dit project bestaat

De maker is civiel ontwerper in de Nederlandse weg- en waterbouw
(binnenstedelijk ontwerp). De NLCS is in dat vak de norm om tekeningen volgens
af te leveren. De maker gelooft in **open standaarden en laagdrempeligheid**:
gereedschap voor een nationale standaard die door de hele sector gebruikt
wordt, hoort toegankelijk te zijn en te kunnen bouwen op open data en open
source.

De bekende NLCS-tools voor AutoCAD en BricsCAD draaien geen van alle native op
Linux. BricsCAD draait wel op Linux, maar de beschikbare NLCS-tools voor
BricsCAD doen dat weer niet. Open
CAD Studio draait native op Linux, Windows en macOS; Open NLCS Studio maakt die
bruikbaar voor NLCS-werk. Dit project is open source en blijft dat.

## Zes manieren van tekenen, één klik

**Geometrie · Symbolen · Arcering · Vlakvulling · Tekst · Maatvoering**

- **NLCS laag kiezen**: een paneel met Status, Substatus, Elementcode,
  Vakdiscipline en Schaal. Je kiest een NLCS-object in een uitklapbare
  boomstructuur of via zoeken; één klik kiest het object. De bijpassende
  NLCS-laag wordt aangemaakt of actief gemaakt — met de juiste kleur,
  lijntype en lijndikte uit de officiële NLCS-tabellen.
- **Eerst gereedschap, dan object**: de zes modusknoppen (**Geometrie**,
  **Symbolen**, **Arcering**, **Vlakvulling**, **Tekst**, **Maatvoering**)
  staan als kleine vaste knoppen in één rij boven de tabbladen (buiten de
  boom), met een symbool en hover-uitleg; de actieve modus krijgt de
  Primary-kleurstijl. De objectenboom houdt de volle breedte en de
  statusregel boven de boom noemt de actieve modus. Elke modus onthoudt het
  laatst gekozen object; klik je de modus opnieuw terwijl het huidige object
  niet past, dan pakt de plugin dat laatste object en start het commando.
  Klik een modus en een passend object; dat zet de NLCS-laag klaar en start het
  bijbehorende commando (`PLINE`, `INSERT`, `HATCH`, `TEXT`, `DIMLINEAR`).
  Objecten die niet passen zijn standaard verborgen. Zet het vinkje "Toon
  objecten met (n.v.t.)" aan om de volledige boom te zien; niet-passende
  objecten krijgen dan `(n.v.t.)` achter de naam. Een klik op zo'n object geeft
  een melding zonder uitvoering. Object eerst kiezen en dan een modus klikken
  werkt ook. Typ je zelf een tekencommando, dan maakt de plugin de laag van
  het gekozen object automatisch aan en actief — met de schakelaar "Laag
  automatisch meesturen" kun je dat uitzetten.
- **Vlakvulling**: kies de modus **Vlakvulling** en een object; dat krijgt
  een eigen vulkleurlaag met element `V`, bijvoorbeeld `B-WE-OG-WEG-V`. De
  laagkleur komt letterlijk uit de NLCS 5.2-objecttabel (`kl_b_v`, `kl_n_v`,
  `kl_t_v` of `kl_v_v`, per status): RGB zoals `254,254,254` of ACI-index
  zoals `253`. Je kunt daarnaast **Eigen kleur** kiezen; alleen dan verschijnt
  een kleurenpalet. Het palette noemt de laag en de gekozen vulkleur. **Start
  HATCH** maakt de `-V`-laag aan, zet die actief, zet `HPNAME=SOLID` en start
  de native `HATCH`; klik daarna de gesloten contour aan. De hatch staat op
  ByLayer, zodat de vulkleur uit de `-V`-laag komt. Arcering (`A`) blijft een
  aparte modus en een aparte laag. De officiële NLCS-naamgeving voor een
  vullinglaag in 5.2 is nog niet vastgelegd (open punt in `nl-digigo/NLCS`);
  de `...-V`-laag is daarom een gekozen implementatie.
- **Symbolen (blocks)**: kies de modus **Symbolen** en een object met een
  NLCS `S`-variant; de preview, **Volgende** en **Symbool invoegen**
  verschijnen onder de boom. Met **+ Eigen** ernaast zet je een eigen DWG bij het
  gekozen object; die staat daarna in elke tekening in de lijst, bij de status en
  elementcode waarin je hem toevoegde.
  Eigen symbolen staan in `~/.config/open-nlcs-studio/symbolen/eigen`, in een map
  per hoofdgroep en object.
  Symbolen met `-D` in de naam zijn doorsnede-symbolen: ze verschijnen alleen
  bij Elementcode **Doorsnede**, niet bij **Bovenaanzicht** of **Niet
  zichtbaar** (NLCS 5.2 noemt dit `SD`, tegenover `S` in bovenaanzichten).
  Bij invoegen volgt de schaalfactor uit de naam (Formele beschrijving NLCS
  §5.2.3): `-SO` heeft een vaste maat op papier (0,2 bij 1:200 in meters),
  de rest is op ware grootte getekend (factor 1). De schaal komt niet in de
  laagnaam: een symboollaag eindigt op `-S` (NLCS §5.1.6/§5.1.7 maakt het
  schaalsegment optioneel). De symbolenlijst volgt de
  gekozen **Status**: Nieuw toont de onvoorvoegde symbolen, Bestaand/
  Vervallen/Tijdelijk de bijpassende `B-`/`V-`/`T-`varianten (met terugval
  op de onvoorvoegde als die statusvariant ontbreekt).
- **Vakdisciplines aanpassen**: op het tabblad **Vakdisciplines** kies je een
  vakdiscipline en vink je de 34 hoofdgroepen aan of uit die je wilt zien voor
  de boom, het zoeken en de Bibliotheek. Knoppen **Alles aan** en
  **Standaard** helpen daarbij; je keuze wordt per vakdiscipline bewaard in
  `~/.config/open-nlcs-studio/vakdisciplines.txt` (Windows:
  `%APPDATA%\Open-NLCS-Studio\vakdisciplines.txt`).
- **NLCS diagnose**: kopieerbare technische info (versie, databron, laatste
  meldingen) voor als er iets misgaat.
- **Tools in het paneel en in het lint**: beide met dezelfde groepen: Ondergrond, Bewerken en
  Controleren.
- **Kadaster, GWSW en AHN downloaden** (tab Tools): perceelgrenzen en -nummers, riolering in
  2D of 3D en maaiveldhoogtes, op dezelfde manier als de BGT. Verplaatst u een put, dan gaan de
  aangesloten buizen mee.
- **NLCS-controle** (tab Tools): controleert de tekening aan de checklist van de NLCS 5.2 en zoomt naar
  elke fout. Wat fout is en wat afwijkt maar mag, staat apart. Het rapport komt als PDF naast de tekening, om mee te leveren.
- **KLIC importeren** (tab Tools): kies de zip van het Kadaster, of een melding die al is uitgepakt,
  en de kabels en leidingen staan op bestaande NLCS-lagen, met symbolen, maatvoering en teksten.
  Bij Eigenschappen ziet u van elk onderdeel de netbeheerder, en als de melding het geeft het
  materiaal en de diameter. Getoetst aan 46 echte meldingen van 48 netbeheerders.
  Zie [docs/klic.md](docs/klic.md).
- **Luchtfoto downloaden** (tab Tools): de luchtfoto van PDOK, van 2016 tot nu, op
  RD-coördinaten onder de tekening, met de datum erbij. Met de pijlen ernaast ziet u dezelfde
  plek in een ander jaar. Het bestand komt in een map naast de tekening.

  <img src="assets/tools.jpg" alt="Het tabblad Tools en het NLCS-lint met dezelfde tools, en een luchtfoto met de datum erboven in de tekening" width="100%">

  <em>Luchtfoto: Beeldmateriaal Nederland via PDOK, CC BY 4.0.</em>

- **BGT downloaden** (tab Tools): kies een gebied op de kaart of luchtfoto en zet de
  bestaande topografie van PDOK op NLCS-lagen, met NLCS-symbolen. De opmaak is per
  gebruiker of bedrijf in te stellen.
- **Taluds** (tab Tools): taludlijnen tussen een kruin en een teen, in 2D of 3D, op de
  NLCS-lagen. Na een wijziging van de kruin of teen werkt u het talud bij met een
  dubbelklik.
- **Legenda (experimenteel)** (tab Tools): selecteer een stuk situatie en de plugin tekent de verklaring, met
  lijnen, arceringen en symbolen op een vaste afstand onder elkaar, en bij een KLIC de netbeheerder. Het uiterlijk en de
  omschrijvingen stelt u zelf in, of voor het hele bedrijf. Controleer de uitkomst zelf.
- **Dwarsprofiel (experimenteel)** (tab Tools): klik een doorsnedelijn en de plugin tekent het profiel op
  1:50 uit de hoogtematen, banden en verharding in de situatie. Controleer de uitkomst zelf.
- **Bedrijfsmap** (tab Instellingen): objecten, symbolen, kleuren, lijndikten en
  lijntypen die voor het hele bedrijf gelden, uit een netwerkmap of een gesynchroniseerde map van SharePoint,
  OneDrive of Nextcloud. **Kies een map die gebruikers alleen kunnen lezen en
  beheerders kunnen bewerken**; die rechten bepalen wie de afspraken kan wijzigen.
  Lees de [uitleg over de bedrijfsmap](docs/BEDRIJFSMAP.md).
- **Eigen afwijkingen**: een kleur/lijndikte/lijntype bewust laten afwijken
  van de NLCS-standaard, opgeslagen en herkenbaar gelabeld als "AANGEPAST" —
  precies zoals NLCS dat toestaat.
- **`nlcs-zoek`**: een command-line hulpmiddel om objecten, laagnamen en
  symbolen op te zoeken zonder Open CAD Studio te hoeven starten.

**Nog niet gebouwd** (gepland): het automatisch aanmaken van de NLCS-objecten
zelf (nu start het paneel het bijpassende native tekencommando of
`_-INSERTFILE` op de NLCS-laag) en het in één keer
herstellen van wat de NLCS-controle vindt. Zie `DEVELOPMENT_CONTEXT.md`
voor de volledige stand van zaken.

## Installeren in drie stappen

1. **Installeer Open CAD Studio.** Neem de desktopversie voor Windows, Linux
   of macOS via [opencadstudio.com](https://www.opencadstudio.com/nl-NL/download/).
2. **Open de Plugin Manager.** Klik in Open CAD Studio op **PLUGINS**.
3. **Voeg NLCS toe.** Zoek op `groetg/Open-NLCS-Studio` en installeer de
   laatste release. De plugin haalt bij de eerste start eenmalig de officiële
   NLCS-bibliotheek op (symbolen, arceringen en lettertypen, samen ongeveer
   560 MB) en installeert die op de achtergrond.

Liever zelf bouwen? Dat kan vanaf de broncode:

```bash
git clone --recurse-submodules https://github.com/groetg/Open-NLCS-Studio.git
cd Open-NLCS-Studio
./scripts/test-install.sh
```

Dit bouwt de plugin, draait alle automatische tests en installeert hem naar
`~/.config/OpenCADStudio/plugins/nl.groet.open_nlcs_studio/`. Op Windows
gebruik je `scripts\test-install.ps1` (vereist de Rust-toolchain via
[rustup.rs](https://rustup.rs); het Linux-script gebruikt een Nix-devShell,
zie `flake.nix`). De installer voor broncode kopieert de bibliotheek
rechtstreeks uit de submodule en heeft de download niet nodig.

Zie `TESTEN.md` voor een volledig stappenplan om te controleren of de
installatie werkt, en `scripts/terugzetten.*`/`scripts/verwijderen.*` om een
installatie terug te zetten of te verwijderen.

## Open CAD Studio

Open NLCS Studio werkt in [Open CAD Studio](https://github.com/HakanSeven12/OpenCADStudio),
een open source CAD-programma voor 2D en 3D dat native draait op Windows, Linux
en macOS. Je tekent er met vertrouwde commando's zoals `LINE`, `OFFSET` en
`TRIM`, werkt met lagen, blokken en externe verwijzingen en opent en bewaart
DWG en DXF. Open NLCS Studio zorgt voor de NLCS-laag, de juiste kleur, het
lijntype en de symbolen.

<p align="center">
  <img src="assets/plugin-ontwerp.jpg" alt="Wegontwerp met legenda in Open CAD Studio, met links het paneel van Open NLCS Studio" width="100%">
</p>

<p align="center"><em>Het paneel staat links of rechts naast het ontwerp, of los erboven.</em></p>

## Verhouding tot Open Infra Studio

Dit project is bedoeld als **aanvulling op
[Open Infra Studio](https://github.com/OpenAEC-Foundation/Open-Infra-Studio)**,
niet als vervanging. Open Infra Studio regelt de GIS- en
projectlocatie-kant (BGT, kadaster, KLIC en andere NLCS-basisdata). Open NLCS
Studio regelt de teken-kant: de juiste laag, met de juiste kleur/lijntype/
lijndikte, het juiste symbool en de juiste status-workflow, zonder dat je
laagnamen zelf hoeft te onthouden of op te zoeken.

Er is op dit moment **geen technische koppeling** tussen de twee plugins —
ze zijn onafhankelijk van elkaar te installeren en te gebruiken. Dit is een
bewuste positionering, geen claim dat ze nu al samenwerken.

## Ontwikkelen

Rust-workspace, getest via Nix (`flake.nix`):

```bash
nix develop -c cargo test --workspace
nix develop -c cargo build --release --workspace
```

- `crates/nlcs_core` — NLCS-datamodel en CSV-parsers (license-neutral, geen
  CAD-afhankelijkheid).
- `crates/nlcs_ocs_plugin` — de Open CAD Studio-plugin zelf (GPL-3.0-only,
  omdat hij `ocs_plugin_api` linkt).
- `tools/nlcs_zoek` — het command-line hulpmiddel.
- `tools/nlcs_build_data` — bouwhulpmiddel voor de ingebedde NLCS-snapshot.
- `data/nlcs` — git-submodule naar de officiële NLCS-publicatiedata
  ([`nl-digigo/NLCS`](https://github.com/nl-digigo/NLCS)).

Zie `DEVELOPMENT_CONTEXT.md` voor de volledige technische beslissingenlog
(API-onderzoek, architectuurkeuzes, bugfixes met hun onderbouwing) en
`CHANGELOG.md` voor een leesbaar overzicht per versie.

## Ondersteunde NLCS-hoofdgroepen

| Code | Naam |
|---|---|
| `AL` | Algemeen |
| `AM` | Assen en metrering |
| `BC` | Betonconstructies |
| `BV` | Bermbeveiliging |
| `ES` | Energievoorziening Spoor |
| `FC` | Funderingsconstructies |
| `FV` | Faunavoorzieningen |
| `GC` | Grondkerende constructies |
| `GK` | Grondkeringen |
| `GR` | Groen |
| `GW` | Grondwerken |
| `HC` | HoutConstructies |
| `HU` | Hulpconstructies |
| `IE` | Inrichtingselementen |
| `IS` | Installaties Spoor |
| `IV` | Installaties Vaarweg |
| `IW` | Installaties Wegen |
| `KC` | Kunststofconstructies |
| `KG` | Kadastrale grenzen |
| `KL` | Kabels en leidingen |
| `KW` | Kunstwerken |
| `MC` | Mechanische constructies |
| `MO` | Milieuonderzoek |
| `MW` | Metselwerk |
| `OB` | Oever- en bodembescherming |
| `OG` | Ondergrond |
| `OV` | Openbare verlichting |
| `RI` | Riolering |
| `SB` | SpoorBaan |
| `SC` | Staalconstructies |
| `VH` | Verhardingen |
| `VV` | Verkeersmaatregelen Vaarweg |
| `VW` | Verkeersmaatregelen Weg |
| `WH` | Waterhuishouding |
| `ZZ` | Diversen (algemeen) |

(Alle 35 hoofdgroepen uit de officiële NLCS 5.2-publicatie, rechtstreeks
ingelezen — niet met de hand overgetypt.)

## Bijdragen

- **[Open NLCS Studio B.V.](https://opennlcs.studio)** — initiatief, eisen,
  praktijktests en beheer; de maker van Open NLCS Studio. Handelsnaam van
  [Groet Infra B.V.](https://www.groet-infra.nl).
- **[SEGSO-InfraBuild](https://www.segso.nl/)** — ontwerp van de huisstijl en
  van de website [opennlcs.studio](https://opennlcs.studio) (map `website/`).
- **Hermes Agent** — AI-assistent voor onderzoek, code, tests en documentatie.
- **[Claude](https://claude.com/claude-code)** (Anthropic) — AI-assistent voor
  onderzoek, code, tests en documentatie.
- **Feedback en testervaringen** zijn welkom via de
  [issues](https://github.com/groetg/Open-NLCS-Studio/issues) of in de
  openbare Matrix-kamer
  [#opennlcs-studio:matrix.groet-infra.nl](https://matrix.to/#/%23opennlcs-studio:matrix.groet-infra.nl).

## Downloads

<p align="center">
  <a href="https://github.com/groetg/Open-NLCS-Studio/blob/statistieken/downloads.csv"><img src="https://raw.githubusercontent.com/groetg/Open-NLCS-Studio/statistieken/downloads.svg" alt="Grafiek met het aantal downloads van Open NLCS Studio" width="760"></a>
</p>

De grafiek wordt elke dag bijgewerkt en telt alleen de plugin zelf. Een download
is niet hetzelfde als een gebruiker: wie een nieuwe versie installeert, telt
opnieuw mee. De plugin verstuurt zelf geen gebruiksgegevens.

## Steun het project

Je kunt Open NLCS Studio kosteloos gebruiken. De ontwikkeling kost wel tijd en
geld. Helpt de plugin je bij je werk, dan kun je vrijwillig doneren via
[Ko-fi](https://ko-fi.com/opennlcs). 💚

De donaties worden op twee manieren gebruikt:

- een deel dekt de kosten van de ontwikkeling van Open NLCS Studio;
- een deel wordt weer gedoneerd aan de makers en beheerders van
  [Open CAD Studio](https://github.com/HakanSeven12/OpenCADStudio).

### Steun ook de NLCS zelf

Zonder de NLCS zou deze plugin er niet zijn. digiGO beheert de standaard en
vraagt daarvoor een bescheiden, kostendekkende bijdrage per werkplek. Gebruik je
de NLCS in je werk, meld je dan bij digiGO aan als supporter. Dat staat los van
een donatie aan Open NLCS Studio.

<p>
  <a href="https://www.digigo.nu/standaarden/nlcs/beheer/#support%20NLCS"><img alt="Word supporter van de NLCS bij digiGO" src="https://img.shields.io/badge/Word%20supporter%20van%20de%20NLCS-digiGO-15393b?style=for-the-badge"></a>
</p>

## Over het initiatief

Open NLCS Studio is een onafhankelijk initiatief van
[Open NLCS Studio B.V.](https://opennlcs.studio), handelsnaam van
[Groet Infra B.V.](https://www.groet-infra.nl) — civiel ontwerp in de Nederlandse
weg- en waterbouw. Meer over projecten en werkzaamheden staat op
[groet-infra.nl](https://www.groet-infra.nl). De projectpagina staat op
[opennlcs.studio](https://opennlcs.studio).

## Over NLCS

De Nederlandse CAD Standaard (NLCS) is de nationale standaard voor
infrastructuurontwerp in Nederland, beheerd door DigiGO. Zie
https://github.com/nl-digigo/NLCS voor meer informatie. De NLCS-data zelf
valt onder CC BY 4.0 (DigiGO) en wordt hier als git-submodule meegenomen,
niet overgenomen.

## Licentie

- `crates/nlcs_ocs_plugin` (de Open CAD Studio-plugin): **GPL-3.0-only**
  (`crates/nlcs_ocs_plugin/LICENSE`) — vereist omdat de plugin
  `ocs_plugin_api` linkt, die zelf ook GPL-3.0-only is.
- Al het overige in deze repository (`nlcs_core`, de command-line
  hulpmiddelen, build-scripts): **MIT** (`LICENSE`), bewust
  license-neutraal zodat ze ook los van de GPL-verplichting te gebruiken
  zijn.
