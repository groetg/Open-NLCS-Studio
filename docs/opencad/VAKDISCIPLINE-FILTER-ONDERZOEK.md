# Vakdiscipline → hoofdgroepen: hoe InfraCAD en InfraDesign dat regelen

Datum: 2026-12-16. Vraag van de maker: bij InfraDesign en InfraCAD worden bij
het kiezen van de Vakdiscipline een aantal hoofdgroepen aan- of uitgezet om
de NLCS-boomstructuur kleiner te maken; hoe hebben zij dat geregeld?

## InfraCAD (handleiding v8.4, geverifieerd)

Bronnen:
- <https://help.infracad.nl/infracad/topics/actieve-instellingen.htm>
- <https://help.infracad.nl/infracad/topics/instellingen-nlcs-overig.htm>
- <https://help.infracad.nl/infracad/topics/disciplines-en-hoofdgroepen.htm>

- De keuze voor een Discipline bepaalt binnen welke Hoofdgroepen je
  NLCS-objecten kunt selecteren. De inhoud van de disciplinelijst komt uit de
  NLCS-bibliotheek.
- Onder "Instellingen → Overig" staat een knop "Disciplines instellen…".
  Daarmee vink je per Discipline aan welke Hoofdgroepen erbij horen.
- Die keuze bepaalt welke Hoofdgroepen in de boomstructuur van de
  Objectbibliotheek verschijnen en in welke Hoofdgroepen een zoekopdracht
  zoekt.
- De standaardindeling zit in `NLCSDisciplines.xml` in de versiemap van de
  bibliotheek (bijv. `v3.2`). Wijzigingen van de gebruiker gaan naar
  `NLCSDisciplinesGebruiker.xml` in de Gebruiker-bibliotheek. "Beginwaarden"
  verwijdert dat gebruikersbestand, waarna `NLCSDisciplines.xml` weer geldt.
- De disciplinekeuze werkt ook door op tekenfuncties: bijvoorbeeld een
  Taludarcering is niet mogelijk als de gekozen Discipline de hoofdgroep
  "Grondwerk" niet toestaat.

Kortom: een **eigen, door de gebruiker aanpasbare tabel** (Discipline →
Hoofdgroepen) die standaard met de installatie meekoomt; niet iets wat uit de
NLCS-tabellen zelf wordt afgeleid.

## NLCS-bronnen zelf (geverifieerd in deze repo)

- `data/nlcs/tabellen/publicatie/5.02_disciplines.csv` bevat alleen code,
  verklaring en omschrijving; geen hoofdgroeprelatie.
- `data/nlcs/tabellen/publicatie/5.02_hoofdgroepen.csv` bevat alleen code,
  naam en afkorting; geen disciplinekolom.
- De objectentabellen hebben wel een `discipline`-kolom, maar die is vrijwel
  overal `**` (wildcard). `crates/nlcs_core/src/object.rs:20-23` zegt dat de
  parser die kolom bewaart maar niet als filter gebruikt; alleen de
  X/XX/AL-regel wordt afgedwongen (`conformance.rs`).

De indeling Discipline → Hoofdgroepen staat dus **niet** in de officiële
NLCS-bestanden. Elke leverancier levert zijn eigen standaardtabel mee.

## InfraDesign (niet gevonden)

- Op <https://cadkoop.nl/infradesign/> en in de zoekresultaten is alleen
  algemene productinformatie te vinden ("volledige officiële NLCS-bibliotheek",
  automatisch de juiste laag/kleur/benaming). Geen handleiding, geen
  schermafbeelding van een discipline/hoofdgroep-instelling, geen bestandsnaam.
- `infradesign.nl` was niet bereikbaar via de web-extractie (tunnel-fout).
- Dus: **niet geverifieerd** hoe InfraDesign dit regelt. Als het op dezelfde
  manier werkt, is het vermoedelijk ook een vaste of aanpasbare tabel
  Discipline → Hoofdgroepen; dat is een aanname, geen bevinding.

## Wat dit betekent voor Open NLCS Studio

Sinds v0.9.4 is dit filter als standaardtabel in de plugin gebouwd. Sinds
v0.16.0 is het ook aanpasbaar in het tabblad `Vakdisciplines`: per
vakdiscipline 31 vinkjes, knoppen **Alles aan** en **Standaard**, direct
toepassen op de boom, het zoeken en de tab `Symbolen`, en bewaren in
`~/.config/open-nlcs-studio/vakdisciplines.txt` (Windows:
`%APPDATA%\Open-NLCS-Studio\vakdisciplines.txt`). De vinkjes bepalen alleen de
zichtbaarheid; de laagregels van NLCS blijven afgedwongen.
