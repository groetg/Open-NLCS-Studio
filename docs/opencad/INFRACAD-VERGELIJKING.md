# InfraCAD NLCS-module tegenover Open NLCS Studio v0.8.0

Datum: 2026-12-16. Alleen ter vergelijking en besluitvorming; dit document
beschrijft geen wijziging.

## Bronnen

- **InfraCAD-handleiding v8.4** (help.infracad.nl), gelezen op 2026-12-16.
  Hieronder afgekort met het paginadeel van
  `https://help.infracad.nl/infracad/topics/<naam>.htm`:
  - `nlcs-tekenmodule` — inleiding NLCS-module
  - `de-nlcs-module-gebruiken` — indeling van het paneel in zes delen
  - `actieve-instellingen` — Discipline, Schaal, Status, Substatus, Elementcode
  - `objectbibliotheek` — zoeken, bladeren, selecteren, tooltip, toepassen
  - `favorieten` — Favorietenlijsten
  - `eigenschappen-bijwerken` — de bijwerkknoppen
  - `eigenschappen-uitlezen` — NLCS-object van een Entity aflezen
  - `historielijsten` — Historie per NLCS-element, dubbelklik tekent
  - `nlcs-controle` — NLCS Controle en herstel, controlerapport
  - `nlcs-object-viewer` — NLCS-object Viewer en hoeveelheden
  - `de-nlcs-bibliotheek-laden` — bibliotheek laden en vernieuwen
- **Open NLCS Studio v0.8.0**, branch `opencad-studio`, commit `f8c0a7b`.
  Verwijzingen als `lib.rs:495` zijn regels in
  `crates/nlcs_ocs_plugin/src/lib.rs`; `object.rs:196` is
  `crates/nlcs_core/src/object.rs`.
- **Open CAD Studio v2026.51** (API 66), commit `ea0f51e`. Verwijzingen
  `dialog.rs:525`, `host.rs:2538`, `ribbon.rs:62` zijn bestanden in
  `crates/ocs_plugin_api/src/`; `update/mod.rs` is `src/app/update/mod.rs`.

**Statuslezing:** ✅ aanwezig en ruwweg gelijkwaardig · 🟡 aanwezig, maar met
een echt verschil of een beperking · ❌ niet aanwezig. Waar een oordeel een
bron mist die ik niet heb gelezen, staat dat er expliciet bij.

## Begrippenlijst

Dezelfde zaak kan in de spec, in het paneel, in de code en bij InfraCAD
anders heten. Deze lijst is de afspraak voor dit project; hernoemen alleen
samen met deze lijst.

| NLCS-term | UI-benaming (Open NLCS Studio) | Interne naam (code) | InfraCAD-benaming |
|---|---|---|---|
| Status (N/B/V/T/R/X) | Status | `STATUS_UI`, `status_index`, `status_code` (`lib.rs:135-142`) | Status |
| Substatus (01-99) | Sub | `substatus_value` (`lib.rs:515-522`) | Substatus |
| Element (G/A/S/V/M/T…) | geen apart veld; de zes tekenknoppen | `variant_codes`, `variant_index` | NLCS-element (Geometrie, Arcering, Symbool, Vlakvulling, Tekst, Maatvoering); voor de letter zelf gebruikt InfraCAD óók "elementcode" (`actieve-instellingen`) |
| Elementcode (weergave) | Elementcode (Bovenaanzicht/Doorsnede/Niet zichtbaar) | `WEERGAVE_UI`, `weergave_index` (`lib.rs:171-175`) | Elementcode (Standaard/Doorsnede/Niet Zichtbaar) — "Standaard" heet bij ons "Bovenaanzicht" |
| Discipline | Vakdiscipline | `discipline_index` (`lib.rs:349-364`) | Discipline |
| Schaal | Schaal | `SCHAAL_UI`, `schaal_index` (`lib.rs:187-208`) | Schaal |
| Hoofdgroep | geen veld; volgt uit het gekozen object | `obj.hoofdgroep` (`lib.rs:1147`) | Hoofdgroep |
| NLCS-object | NLCS-objecten (boomstructuur) / Object | `NlcsObject`, `ObjectTree` | NLCS-object |
| Bewerking | niet apart zichtbaar; zit in de objectnaam | `layer_name.rs:71-76` | Bewerking (cursief in de bibliotheek) |
| Laag | NLCS-laag (in het resultaatveld) | `LayerName` | laag / laagnaam |
| Historie | bestaat niet | — | Historie / Historielijsten |
| Favorieten | bestaat niet | — | Favorieten |
| Symbool | knop Symbolen (maakt alleen de laag) | `SymbolIndex` (`symbol.rs:155`) | Symbool (en Symboolnaam) |

## Vergelijkingstabel

### 1. Actieve instellingen

| Functie | Wat InfraCAD doet (met bron) | Wat Open NLCS Studio v0.8.0 nu doet | Verschil / voorstel |
|---|---|---|---|
| Status kiezen | Zes statussen; een statuswijziging is "direct te zien in de NLCS-module" (`actieve-instellingen`) | ✅ Zes statussen in een keuzelijst (`lib.rs:497-505`, `135-142`), standaard "Bestaand" | Geen inhoudelijk verschil. InfraCAD toont het effect meteen in het paneel; bij ons staat er alleen een tekstregel onderaan (`resultaat`, `lib.rs:741-745`). 🟡 mogelijke verbetering, geen kernpunt |
| Substatus 01-99 | Ja, 2 posities; pijltjes, met Ctrl stappen van 10 (`actieve-instellingen`) | ✅ Getalveld 0-99, 0 = geen substatus (`lib.rs:515-522`, `1193-1205`) | Gelijkwaardig. Of de Ctrl-sneltoets werkt hangt van de host af; niet te beoordelen zonder echte sessie |
| Elementcode (weergave) | Standaard, Doorsnede, Niet Zichtbaar. Doorsnede beperkt de keuze tot symbolen met "-D" en staat alleen CONTINUOUS toe; Niet Zichtbaar geeft HIDDEN en geen arcering (`actieve-instellingen`) | ✅ Keuzelijst Bovenaanzicht/Doorsnede/Niet zichtbaar (`lib.rs:528-536`); alleen toegestane combinaties GD/AD/SD/GN/SN (`lib.rs:1212-1248`) | 🟡 Wij zetten de code in de laagnaam, maar filteren de objectenlijst niet op wat bij die code bestaat. InfraCAD doet dat wel. Voorstel: later de boom/zoekresultaten filteren |
| Discipline | Bepaalt binnen welke hoofdgroepen je objecten kunt kiezen; afkorting in de laagnaam (`actieve-instellingen`); lijst komt uit de bibliotheek | ✅ Vakdiscipline-keuzelijst, standaard WE, onthouden tussen heropeningen (`lib.rs:543-555`, `1696-1707`); afkorting in de laagnaaam; alleen de XX/AL-regel wordt afgedwongen (`lib.rs:1162-1174`) | 🟡 Wij beperken de kiesbare objecten niet per discipline. Hoe InfraCAD dat precies bepaalt ("de inhoud van de lijst wordt bepaald door de NLCS-bibliotheek") kan ik zonder die bibliotheek niet nabouwen; eerst uitzoeken, daarna pas een filter |
| Schaal | Lijst (aanvulbaar), "Annotatief" mogelijk, schaal in de laagnaam als gewenst (`actieve-instellingen`) | ✅ Vaste lijst van 19 waarden (`lib.rs:187-208`), Annotatief = geen schaal (`lib.rs:185-186`), schaal alleen samen met een element (`lib.rs:1251-1265`) | 🟡 Lijst is niet aan te passen. Geen standpunt of dat moet; eerst vragen |

### 2. Bibliotheek toepassen

| Functie | Wat InfraCAD doet (met bron) | Wat Open NLCS Studio v0.8.0 nu doet | Verschil / voorstel |
|---|---|---|---|
| NLCS-objecten zoeken | Tabblad "Zoeken"; meerdere woorden met spatie; zoekt in de volledige naam; ook in symbool- en arceringsnamen (`objectbibliotheek`) | ✅/🟡 Zoekveld + knop; één zoekterm als deel van de omschrijving (`object.rs:196-202`), maximaal 50 treffers (`lib.rs:836-882`), resultaten in een keuzelijst | 🟡 Eén term, geen meerwoordige zoekopdracht, geen symboolnamen. Voorstel: meerdere woorden ondersteunen |
| Boomstructuur | Tabblad "NLCS-objecten"; per NLCS-element eigen inhoud; Bewerkingen cursief; "(Diversen)" per hoofdgroep; bladeren in afgemeten porties (`objectbibliotheek`) | ✅ Eén boom voor alle objecten, uitklapbaar op meerdere niveaus, eigen stukje naam per regel (`lib.rs:578-631`, `1025-1064`) | 🟡 Geen aparte weergave per element, geen cursieve bewerkingen, geen "(Diversen)"-groep. Wij hebben één bibliotheek voor alles; InfraCAD kiest eerst het element |
| Object kiezen | Object blauw markeren en [Toepassen]; dubbelklik op symbool selecteert en start plaatsen (`objectbibliotheek`) | ✅ Eén klik op een boomregel kiest het object meteen (`lib.rs:1845-1850`); dubbelklik op een blad maakt ook de laag aan (`lib.rs:1851-1861`) | Gelijkwaardig in bediening; dubbelklik maakt bij ons de laag aan in plaats van te gaan plaatsen (plaatsen bestaat nog niet) |
| Favorieten | Eigen, statische lijsten per element, te filteren en te doorzoeken; dubbelklik zet in Historie en start plaatsen (`favorieten`) | ❌ | Niet aanwezig. Voorstel: later, na de Historie |
| Entity selecteren | Knop linksonder; NLCS-object van een Entity wordt opgezocht en actief gemaakt (`objectbibliotheek`) | ❌ | Niet aanwezig. Hangt samen met "Eigenschappen uitlezen" |
| Symbool, arcering of vlakvulling kiezen en plaatsen | Bibliotheek gefilterd op het element; dubbelklik start de plaatsingsfunctie (`objectbibliotheek`) | ❌ De knoppen maken alleen de laag aan en zetten die actief (`lib.rs:1427-1461`) | Nog niet gebouwd (Fase 3). Grootste inhoudelijke gat |
| Tooltip met symboolweergave of eigenschappen | Ja, vergrote symboolweergave en volledige eigenschappen (`objectbibliotheek`) | ❌ | Niet aanwezig. De host heeft sinds API 59 wél tooltips (`dialog.rs:1048-1051`) |
| Bibliotheek laden/vernieuwen | Automatisch bij start, "Vernieuwen" via rechtsklikmenu, melding bij nieuwe versie (`de-nlcs-bibliotheek-laden`) | ❌ Bibliotheek zit bij het bouwen ingebakken in de plugin; geen vernieuwen in de applicatie | 🟡 Andere aanpak. Niet zonder meer een fout; wel een verschil om te benoemen |

### 3. Tekenen vanaf het paneel

| Functie | Wat InfraCAD doet (met bron) | Wat Open NLCS Studio v0.8.0 nu doet | Verschil / voorstel |
|---|---|---|---|
| Object kiezen start tekenen | "Commando uitvoeren na selectie object in lijst" (instelling): het laatst toegepaste AutoCAD-commando voor dat object wordt opnieuw gestart; voor Geometrie apart uit te zetten (`historielijsten`) | 🟡 De zes knoppen maken de laag aan en zetten die actief, maar starten geen commando (`lib.rs:1427-1461`, commentaar `1422-1426`) | Voorstel als optie: één klik = laag klaarzetten + commando starten (zie `VOORSTEL-VOLGENDE-RONDE.md`, punt 1) |
| Vanaf commando naar laag | Uit de gelezen pagina's niet op te maken of InfraCAD bij het starten van een native commando zelf de laag zet | ✅ Start je PLINE, HATCH, DIMLINEAR, TEXT of INSERT met een gekozen object, dan maakt de plugin de NLCS-laag aan en zet die actief (`lib.rs:1877-1886`, `1489-1522`) | Eigen toevoeging van ons. Niet vastgesteld in een echte sessie (zie `DEVELOPMENT_CONTEXT.md`, v0.8.0) |

### 4. Eigenschappen uitlezen en bijwerken

| Functie | Wat InfraCAD doet (met bron) | Wat Open NLCS Studio v0.8.0 nu doet | Verschil / voorstel |
|---|---|---|---|
| Eigenschappen uitlezen | Entity's selecteren; herkend NLCS-object wordt in de Historie actief (`eigenschappen-uitlezen`) | ❌ | Niet aanwezig |
| Discipline bijwerken | Geselecteerde Entity's naar laag met actieve discipline (`eigenschappen-bijwerken`) | ❌ | Niet aanwezig |
| Schaal bijwerken | Laag met actieve schaal; arceringen, symbolen, tekst en maatvoering worden ook verschaald (`eigenschappen-bijwerken`) | ❌ | Niet aanwezig |
| Status bijwerken | Laag met actieve status; kleur/lijntype aangepast; symbolen vervangen door de statusversie (`eigenschappen-bijwerken`) | ❌ | Niet aanwezig |
| Elementcode bijwerken | Laag met actieve elementcode; niet-passende symbolen blijven staan (`eigenschappen-bijwerken`) | ❌ | Niet aanwezig |
| Bijwerken naar actieve objecten | Entity's volledig bijwerken naar alle actieve instellingen (`eigenschappen-bijwerken`) | ❌ | Niet aanwezig |
| Geometrie ↔ Oppervlak | Omzetten (`eigenschappen-bijwerken`) | ❌ | Niet aanwezig |

### 5. Controle

| Functie | Wat InfraCAD doet (met bron) | Wat Open NLCS Studio v0.8.0 nu doet | Verschil / voorstel |
|---|---|---|---|
| NLCS Controle en herstel | Scan op namen en eigenschappen van lagen, arceringen, symbolen en stijlen; afwijkingen per tabblad, bekijken en (semi-)automatisch herstellen (`nlcs-controle`) | ❌ | Niet aanwezig; `NLCS_CHECK` staat als gepland in de README |
| Controlerapport (PDF) | Rapport maken van de afwijkingen (`nlcs-controle`) | ❌ | Niet aanwezig |
| Eigen afwijkingen (AANGEPAST) | Niet genoemd in de gelezen pagina's | ✅ In `nlcs_core` en `nlcs-zoek`; de plugin leest ze bij het aanmaken (`lib.rs:1295-1298`) | Geen UI om ze te bekijken of in te stellen; vergelijk met InfraCAD niet te beoordelen zonder bron |

### 6. NLCS-object Viewer

| Functie | Wat InfraCAD doet (met bron) | Wat Open NLCS Studio v0.8.0 nu doet | Verschil / voorstel |
|---|---|---|---|
| Tekening als NLCS-objecten tonen | Dialoogvenster met scanresultaten (`nlcs-object-viewer`) | ❌ | Niet aanwezig |
| Actief maken, selectie tonen, aan/uit, volgorde | Object actief maken, selectie tonen, aan- en uitschakelen, DRAWORDER wijzigen (`nlcs-object-viewer`) | ❌ | Niet aanwezig |
| Hoeveelheden | Per object, groep, hoofdgroep of totaal; export naar Excel (`nlcs-object-viewer`) | ❌ | Niet aanwezig |

## Wat niet te beoordelen is zonder nadere bron

- Hoe InfraCAD's Discipline-filter precies werkt; de handleiding zegt alleen dat
  de bibliotheek de lijst bepaalt.
- Of InfraCAD bij het starten van een native AutoCAD-commando zelf de laag
  zet. De gelezen pagina's beschrijven het omgekeerde (paneel → commando).
- Of de Ctrl-sneltoets bij Substatus in Open CAD Studio werkt; dat is
  hostgedrag, niet plugin-code.
- Wat de standaardwaarde van "Commando uitvoeren na selectie object in lijst"
  is (aan of uit). De handleiding zegt alleen dat de optie bestaat.
- De precieze schermweergave van InfraCAD (de plaatjes in de handleiding zijn
  niet als tekst gelezen; alleen de teksten eromheen).
