# Open NLCS Studio

Een [Open CAD Studio](https://github.com/HakanSeven12/OpenCADStudio)-plugin
die tekent volgens de **Nederlandse CAD Standaard (NLCS)** — zonder dat je de
laagnamen, kleuren, lijntypes en lijngewichten uit je hoofd hoeft te kennen.

> **Ontwikkelingsfase:** Open NLCS Studio is nog volop in ontwikkeling.
> Functies, laagopbouw en instellingen kunnen wijzigen en er kunnen fouten in
> zitten. Gebruik de plugin voorlopig niet als enige bron voor productiewerk en
> controleer tekeningen altijd aan de officiële NLCS-tabellen. Feedback en
> testervaringen zijn welkom via de issues.

Open NLCS Studio wordt ontwikkeld door Guido Groet van
[Groet Infra](https://www.groet-infra.nl), civiel ontwerper in de Nederlandse
weg- en waterbouw.

<!--
LET OP (review): de sectie "Waarom dit project bestaat" hieronder is een
persoonlijke motivatietekst namens de maker, nog niet door hem goedgekeurd.
Niet aanpassen zonder dat terug te koppelen.
-->

## Waarom dit project bestaat

Ik ben civiel ontwerper in de Nederlandse weg- en waterbouw (binnenstedelijk
ontwerp). De NLCS is in dat vak de norm om tekeningen volgens af te leveren.
De bekende NLCS-tools — InfraCAD, InfraDesign en vergelijkbare plugins voor
AutoCAD en BricsCAD — draaien geen van alle native op Linux. Ik ben van
AutoCAD afgestapt omdat ik dat duur vind en het naar mijn mening niet goed
meer wordt ontwikkeld. BricsCAD draait wel op Linux, maar de beschikbare
NLCS-tools voor BricsCAD doen dat weer niet. Toen ontdekte ik Open CAD
Studio, en ging het snel: Open CAD Studio draait native op Linux, en Open
NLCS Studio maakt die bruikbaar voor NLCS-werk.

Gereedschap voor een nationale standaard die door de hele sector gebruikt
wordt, hoort naar mijn overtuiging niet achter een jaarlicentie. Dit project
is gratis en open source, en blijft dat.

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

## Wat het doet

- **NLCS laag kiezen**: een paneel met Status, Substatus, Elementcode,
  Vakdiscipline en Schaal. Je kiest een NLCS-object in een uitklapbare
  boomstructuur of via zoeken; één klik kiest het object. De bijpassende
  NLCS-laag wordt aangemaakt of actief gemaakt — met de juiste kleur,
  lijntype en lijndikte uit de officiële NLCS-tabellen.
- **Eerst gereedschap, dan object**: de zes modusknoppen (**Geometrie**,
  **Symbolen**, **Arcering**, **Vlakvulling**, **Tekst**, **Maatvoering**)
  staan als kleine vaste knoppen in één rij boven de tabbladen (buiten de
  boom), met een symbool en hover-uitleg; de actieve modus krijgt de
  Primary-kleurstijl. Dezelfde zes staan als groene icoonknoppen in de
  lintgroep **Tekenen**. De objectenboom houdt de volle breedte en de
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
  verschijnen onder de boom. De 5910 standaard NLCS-symbolen en je eigen DWG's
  uit `~/.config/open-nlcs-studio/symbolen/eigen` staan in het tabblad
  **Bibliotheek**, met vrije zoeklijst en invoegen via `_-INSERTFILE`.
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
- **Eigen afwijkingen**: een kleur/lijndikte/lijntype bewust laten afwijken
  van de NLCS-standaard, opgeslagen en herkenbaar gelabeld als "AANGEPAST" —
  precies zoals NLCS dat toestaat.
- **`nlcs-zoek`**: een command-line hulpmiddel om objecten, laagnamen en
  symbolen op te zoeken zonder Open CAD Studio te hoeven starten.

**Nog niet gebouwd** (gepland): het automatisch aanmaken van de NLCS-objecten
zelf (nu start het paneel het bijpassende native tekencommando of
`_-INSERTFILE` op de NLCS-laag) en de controle-/overname-commando's
(`NLCS_CHECK`/`NLCS_STATUS`/`NLCS_OVERNEMEN`). Zie `DEVELOPMENT_CONTEXT.md`
voor de volledige stand van zaken.

## Installeren

```bash
git clone --recurse-submodules https://github.com/groetg/Open-NLCS-Studio.git
cd Open-NLCS-Studio
./scripts/test-install.sh
```

Dit bouwt de plugin, draait alle automatische tests, en installeert hem naar
`~/.config/OpenCADStudio/plugins/nl.groet.open_nlcs_studio/`. Op Windows
gebruik je `scripts\test-install.ps1` (vereist de Rust-toolchain via
[rustup.rs](https://rustup.rs); het Linux-script gebruikt in plaats daarvan
een Nix-devShell, zie `flake.nix`).

**Alternatief, zonder zelf te bouwen**: Open CAD Studio → **PLUGINS**
(Plugin Manager) → zoek `groetg/Open-NLCS-Studio` → installeer de laatste
release. De plugin downloadt bij de eerste start vanzelf de Officiële
NLCS-bibliotheek (symbolen, arceringen en lettertypen, samen ongeveer 560 MB)
en installeert die op de juiste plek. Dat gebeurt eenmalig op de achtergrond;
de installer voor broncode hierboven kopieert de bibliotheek rechtstreeks uit
de submodule en heeft die download niet nodig.

Zie `TESTEN.md` voor een volledig stappenplan om te controleren of de
installatie werkt, en `scripts/terugzetten.*`/`scripts/verwijderen.*` om een
installatie terug te zetten of te verwijderen.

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

- **Guido Groet** — initiatief, eisen, praktijktests en beheer.
- **Hermes Agent** — AI-assistent voor onderzoek, code, tests en documentatie.

## Over Groet Infra

Open NLCS Studio is een initiatief van
[Groet Infra](https://www.groet-infra.nl) — civiel ontwerp in de Nederlandse
weg- en waterbouw. Meer over projecten en werkzaamheden staat op
[groet-infra.nl](https://www.groet-infra.nl).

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
