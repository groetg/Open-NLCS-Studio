# InfraCAD-vergelijking — Open NLCS Studio v0.8.0

Dit document vergelijkt wat de NLCS-module van InfraCAD doet met wat Open
NLCS Studio v0.8.0 op dit moment doet. Het is bedoeld als gedeelde taal:
"InfrCAD doet X" wordt hier concreet gemaakt met een bron, zodat er niet
geraden hoeft te worden wat "hetzelfde als in InfraCAD" betekent.

- Datum: 2026-12-16
- Open NLCS Studio: branch `opencad-studio`, v0.8.0 (`f8c0a7b`)
- Host: Open CAD Studio v2026.51, API 66 (pin `ea0f51e`, zie
  `crates/nlcs_ocs_plugin/plugin.toml` en
  `crates/ocs_plugin_api/src/manifest.rs:412` in die tag)
- InfraCAD-handleiding: InfraCAD v8.4, geraadpleegd op 2026-12-16

## Begrippenlijst

Gebruik deze namen voortaan consequent. De geschiedenis van "Variant" versus
"Elementcode" (v0.6.0 → v0.7.0) is precies waarom deze lijst bestaat.

| NLCS-begrip | Naam in ons paneel | Interne naam in de code | Naam bij InfraCAD |
|---|---|---|---|
| Status van werk | "Status" | `WizardState.status_index`, `STATUS_UI` | "Status" |
| Optioneel volgnummer 01-99 | "Sub" | `WizardState.substatus_value`, `LayerName::substatus` | "Substatus" |
| Vakdiscipline (WE/WA/...) | "Vakdiscipline" | `WizardState.discipline_index`, `LayerName::discipline` | "Discipline" |
| Hoofdgroep (VH, GW, ...) | niet als veld; komt uit het gekozen object | `NlcsObject::hoofdgroep`, `hoofdgroep_codes()` | "Hoofdgroep" |
| Het gekozen NLCS-object | "Object" (zoekresultaat) en "NLCS-objecten (boomstructuur)" | `NlcsObject`, `WizardState.object_ids` | "NLCS-object", "object" in de bibliotheek |
| G/A/S/M/T**-code van het object | sinds v0.7.1 geen zichtbaar veld meer | `WizardState.variant_codes`, `LayerName::variant` | op de pagina's die we lazen "elementcode van het NLCS-object" (G/A/S); een aparte knop "Variant" is daar niet genoemd — niet met zekerheid vastgesteld |
| Weergave-type: Bovenaanzicht / Doorsnede / Niet zichtbaar | "Elementcode" | `WizardState.weergave_index`, `WEERGAVE_UI` (combineert met variant tot `GD`/`AD`/`SD`/`GN`/`SN`) | "Elementcode" (Standaard / Doorsnede / Niet Zichtbaar) |
| Schaal | "Schaal" | `WizardState.schaal_index`, `SCHAAL_UI` | "Schaal" |
| Recent gebruikte objecten | ontbreekt | ontbreekt | "Historie" / "Historielijsten" |
| Vaste eigen objectlijsten | ontbreekt | ontbreekt | "Favorieten" |

Let op: in InfraCAD betekent "Elementcode" volgens de handleiding het
weergave-type (Standaard/Doorsnede/Niet Zichtbaar), en wordt de letter van
die keuze aan de elementcode van het object geplakt (`-GD`). Dat komt overeen
met onze `WEERGAVE_UI`, niet met wat wij in v0.6.0 tijdelijk "Elementcode"
noemden.

## Vergelijkingstabel

Statuslezing: ✅ aanwezig en in de bron aantoonbaar; 🟡 deels aanwezig of het
oordeel kan niet zonder nadere bron; ❌ ontbreekt.

| Functie | Wat InfraCAD doet (met bron) | Wat Open NLCS Studio v0.8.0 nu doet (met bron) | Verschil / voorstel | Status |
|---|---|---|---|---|
| Actieve instellingen | Paneelonderdeel 1: "Actieve instellingen" met Discipline, Schaal, Status, Substatus en Elementcode; kan per tekening worden bewaard. Bron: [de-nlcs-module-gebruiken](https://help.infracad.nl/infracad/topics/de-nlcs-module-gebruiken.htm), [actieve-instellingen](https://help.infracad.nl/infracad/topics/actieve-instellingen.htm) | Bovenin het paneel Status, Sub, Elementcode, Vakdiscipline en Schaal. Vakdiscipline wordt onthouden zolang het pluginproces leeft en start op WE; Status start op Bestaand. Geen opslag per tekening. Bron: `crates/nlcs_ocs_plugin/src/lib.rs:495-570, 1688-1716` | Zelfde soorten instellingen, maar niet per tekening en zonder keuze van de gebruiker voor de beginwaarden. | 🟡 |
| Bibliotheek toepassen: zoeken en selecteren | Paneelonderdeel 2: objecten zoeken, selecteren en beheren in de NLCS-objectbibliotheek. Bron: [de-nlcs-module-gebruiken](https://help.infracad.nl/infracad/topics/de-nlcs-module-gebruiken.htm) | Tekstveld "Zoek object" + knop "Zoek" en een uitklapbare meerlagige boomstructuur; één klik op een objectrij kiest het object. Bron: `lib.rs:578-665, 836-885, 1100-1125, 1811-1863` | Zoeken en selecteren bestaat; "beheren" van de bibliotheek niet. | 🟡 |
| Favorieten | Eigen favorietenlijsten met statische inhoud; dubbelklik of [Toepassen] zet het object in de Historie en start bij Arcering/Symbool/Vlakvulling meteen de plaatsing. Bron: [favorieten](https://help.infracad.nl/infracad/topics/favorieten.htm) | Ontbreekt volledig. | Groot verschil; voorstelbaar voor latere ronde. | ❌ |
| Object kiezen en direct tekenen | Object uit bibliotheek/historie/favorieten kiezen maakt het actief; bij Arcering/Symbool/Vlakvulling start de plaatsing, en in de historie kan het laatst gebruikte tekencommando opnieuw starten. Bron: [historielijsten](https://help.infracad.nl/infracad/topics/historielijsten.htm), [favorieten](https://help.infracad.nl/infracad/topics/favorieten.htm) | Object kiezen + native commando starten (bijv. `PLINE`) maakt automatisch de bijpassende laag aan en actief. De zes tekenknoppen maken alleen de laag aan/actief; ze starten zelf geen tekencommando. Bron: `lib.rs:1427-1461, 1489-1522, 1865-1886`; test alleen tegen `RecordingHost` (`lib.rs:3311-3377`) | Het automatisch klaarzetten van de laag bestaat; het zelf starten van het tekencommando niet. Dit is voorstelpunt 1. | 🟡 |
| Eigenschappen bijwerken | Paneelonderdeel 3: knoppen om geselecteerde Entities bij te werken (Discipline, Schaal, Status, Elementcode, actieve objecten, Oppervlak); herhaalbaar met Enter. Bron: [de-nlcs-module-gebruiken](https://help.infracad.nl/infracad/topics/de-nlcs-module-gebruiken.htm), [eigenschappen-bijwerken](https://help.infracad.nl/infracad/topics/eigenschappen-bijwerken.htm) | Niet gebouwd in de plugin. `nlcs_core` heeft wel controle/afwijkingen-logica, maar er is geen commando dat entities in de tekening bijwerkt. Bron: `README.md:57-61`; `crates/nlcs_core/src/conformance.rs` | Ontbreekt; grote Fase 4-functie. | ❌ |
| Eigenschappen uitlezen | Paneelonderdeel 4: selecteer een Entity in de tekening en deze verschijnt als actief NLCS-object in de Historie. Bron: [de-nlcs-module-gebruiken](https://help.infracad.nl/infracad/topics/de-nlcs-module-gebruiken.htm) | Ontbreekt. De plugin leest wel documentlagen/lijntypes (`host.document()`), maar zet geselecteerde entities niet om naar een actief NLCS-object. Bron: `lib.rs:1331-1337` | Ontbreekt. | ❌ |
| Eigenschappen bijwerken naar actieve objecten | Paneelonderdeel 5: geselecteerde Entities volledig bijwerken naar de actieve instellingen/objecten. Bron: [de-nlcs-module-gebruiken](https://help.infracad.nl/infracad/topics/de-nlcs-module-gebruiken.htm), [eigenschappen-bijwerken](https://help.infracad.nl/infracad/topics/eigenschappen-bijwerken.htm) | Ontbreekt. | Ontbreekt. | ❌ |
| Historielijsten | Per NLCS-element een lijst met eerder gebruikte objecten; het actieve object staat bovenaan; dubbelklik tekent het opnieuw, afhankelijk van de instelling "Commando uitvoeren na selectie object in lijst". Bron: [de-nlcs-module-gebruiken](https://help.infracad.nl/infracad/topics/de-nlcs-module-gebruiken.htm), [historielijsten](https://help.infracad.nl/infracad/topics/historielijsten.htm) | Geen historie/MRU. De boomstructuur onthoudt alleen welke takken uitgeklapt zijn (`tree_expanded`) en welke rij gekozen is (`tree_index`), geen recent gebruikte objecten. Bron: `lib.rs:391-404, 1065-1100` | Ontbreekt; wel verwant aan het automatisch starten van een commando (voorstelpunt 1). | ❌ |
| NLCS Controle / herstel / controlerapport | Scan van de tekening op laagnamen, arceringen, symbolen en stijlen; afwijkingen per tabblad, bekijken en (semi-)automatisch herstellen, of een PDF-controlerapport. Bron: [nlcs-controle](https://help.infracad.nl/infracad/topics/nlcs-controle.htm) | Niet gebouwd als plugincommando; `README.md:57-61` noemt `NLCS_CHECK`/`NLCS_STATUS`/`NLCS_OVERNEMEN` als nog niet gebouwd. `NLCS_DIAG` is alleen diagnose van de plugin zelf (`lib.rs:1524-1552`). | Ontbreekt. | ❌ |
| NLCS-object Viewer | Overzicht van NLCS-objecten in de tekening; activeren/selecteren, aan/uit, volgorde wijzigen, hoeveelheden tonen en naar Excel exporteren. Bron: [nlcs-object-viewer](https://help.infracad.nl/infracad/topics/nlcs-object-viewer.htm) | Ontbreekt. | Ontbreekt. | ❌ |
| NLCS-bibliotheek/linetypes laden | InfraCAD heeft de NLCS-bibliotheek laden als eigen stap. Bron: [nlcs-tekenmodule](https://help.infracad.nl/infracad/topics/nlcs-tekenmodule.htm) | De plugin maakt geen NLCS-linetypes aan; ontbreekt de linetype in de tekening, dan stopt het met een foutmelding. Bron: `lib.rs:1330-1350` | Ontbreekt; blokkeert laagaanmaak bij objecten met een eigen NLCS-linetype. | ❌ |
| Paneelindeling | Vijf vaste paneelonderdelen plus historielijsten, duidelijk gescheiden. Bron: [de-nlcs-module-gebruiken](https://help.infracad.nl/infracad/topics/de-nlcs-module-gebruiken.htm) | Eén paneel met `Fields`-secties en rijen; geen echte tabbladen. Bron: `lib.rs:477-746` | De vaste host-API heeft intussen wél `DialogControl::Tabs` (v57) en uitgrijzen (v56); zie `docs/opencad/VOLGENDE-RONDE.md`. | 🟡 |
| Knoppen en pictogrammen | Handleiding toont eigen pictogrammen/knoppen (o.a. het NLCS-logo en bijwerkknoppen). Bron: [nlcs-tekenmodule](https://help.infracad.nl/infracad/topics/nlcs-tekenmodule.htm), [eigenschappen-bijwerken](https://help.infracad.nl/infracad/topics/eigenschappen-bijwerken.htm) | Ribboniconen zijn letters `L`, `Z`, `?`, `G`, `S`, `A`, `V`, `T`, `M` via `IconKind::Glyph`. Bron: `lib.rs:1566-1650` | De gepinde host ondersteunt `IconKind::Svg` (`ribbon.rs:62-66`); de oude aanname dat het niet kan is verouderd. | 🟡 |

## Wat in dit onderzoek niet in een echte sessie is getest

Deze vergelijking is gebaseerd op het lezen van de InfraCAD-handleiding en de
gepinde broncode, niet op een live Open CAD Studio-sessie. Daarom zijn de
volgende punten expliciet **niet geverifieerd**:

- Of de automatische laagwissel bij een native commando (`CommandStateChanged`)
  in de praktijk echt betekent dat de daarna getekende lijn op die laag
  eindigt. De code toont aan dat de melding ná het starten van het commando
  komt (`src/app/update/mod.rs:1455-1476`), en de tests gebruiken een
  nagebootste host (`lib.rs:3311-3377`).
- Hoe snel de melding voor de gebruiker voelt en of de gebruiker merkt dat
  een ontbrekende variant het commando door laat lopen op de vorige laag.
- Of het paneel focus verliest of dichtklapt als een knop een native commando
  start.
- Hoe de echte host `DialogControl::Tabs`, `disabled`/`Enabled`, `searchable`,
  `tooltips`, `IconKind::Svg`, `DialogControl::Svg`/`ImageButton`/`Sketch` en
  `HostPicker` rendert. Dat ze in de vastgepinde API bestaan, is uit de bron
  bevestigd; de visuele werking niet.
- Alle InfraCAD-gedragingen die alleen in de handleiding staan en niet in een
  eigen sessie zijn nagebootst (met name de historie-dubbelklik en de
  eigenschappen-bijwerkfuncties).
