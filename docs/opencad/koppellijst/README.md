# Koppellijst object → symbool

**Niet meer nodig voor 5.2:** sinds v0.17.1 zijn alle 5.910 symbolen in de
bibliotheek aan een object gekoppeld via de officiële linked data plus zeven
aanvullingen uit InfraDesign (zie `../OFFICIELE-SYMBOOLKOPPELING.md`). Deze
Excel/CSV-lijst is alleen nog bedoeld voor eigen afwijkingen of extra keuzes
bovenop die koppeling; de rest van dit bestand beschrijft de oorspronkelijke
5.0.2-werkwijze en is niet nodig om de plugin goed te laten werken.

Deze map bevat de handmatige koppeling tussen NLCS-objecten en symbool-DWG's.
De NLCS-CSV-tabellen leggen die koppeling niet vast: de objecttabel heeft
alleen de varianten (`G`, `A`, `S`, `T`, `M`) en `5.02-symbolen.csv` bevat
alleen symbolen, zonder verwijzing naar een object. Sinds v0.14.0 gebruikt de
plugin wel de officiële object→symboolrelatie uit de NLCS
linked-data-publicatie (5.0.2; zie `../OFFICIELE-SYMBOOLKOPPELING.md`). Deze
handmatige lijst is bedoeld voor eigen aanvullingen en keuzes daar bovenop; de
kolom `gekozen_symbool` wordt nog niet door de plugin ingelezen.

## Bestand

`koppellijst.csv` heeft één rij per object met een `S`-variant (684 rijen).

Kolommen:

- `hoofdgroep` — hoofdgroepcode, bijvoorbeeld `RI` of `OG`.
- `id` — het id_nummer van het NLCS-object.
- `omschrijving` — de objectnaam zoals in de objecttabel.
- `elementen` — de varianten van het object, bijvoorbeeld `G/S`.
- `aantal_kandidaten` — hoeveel naamkandidaten de plugin nu automatisch vindt.
- `top_kandidaten` — de eerste maximaal 10 automatische kandidaten, gescheiden
  door ` | `. Dit is alleen een hulpmiddel om te kiezen; het is geen advies.
- `gekozen_symbool` — **deze kolom vult de gebruiker in.** Eén of meer paden,
  gescheiden door ` | `. Een pad is relatief ten opzichte van
  `data/nlcs/symbolen/autocad` (bijvoorbeeld `SRI/SRI-PUT_HWA-SO.dwg`) of
  `eigen/` voor een eigen symbool in de configuratiemap. Meerdere symbolen
  mogen bij hetzelfde object horen: bijvoorbeeld bij `AANKLEDING` horen een
  auto, bus en voetganger. De volgorde in de kolom is de volgorde waarin de
  plugin ze straks aanbiedt.
- `opmerking` — vrij veld voor twijfels of uitleg.

Laat `gekozen_symbool` leeg als je voor dat object (nog) geen keuze maakt; dan
blijft de automatische naamkoppeling als terugval bestaan. Vul je meerdere
symbolen in, scheid ze dan met ` | `, met dezelfde schrijfwijze als in
`top_kandidaten`.

## Hoe te bewerken

Open `koppellijst.csv` in Excel of LibreOffice, filter op `hoofdgroep` en vul
per object `gekozen_symbool` in. Bewaar als CSV (UTF-8, komma, velden tussen
dubbele aanhalingstekens) en laat de kopregel en kolomnamen ongewijzigd. Zet
geen extra kolommen tussen bestaande kolommen.

## Wat de plugin ermee gaat doen

De officiële linked-data-relatie staat sinds v0.14.0 als eerste in de kandidaten
voor de boom in **Symbolen** en voor de bijbehorende S-laag. De handmatige
`gekozen_symbool`-kolom is nog niet aangesloten; die volgt in een latere versie.
Zonder officiële koppeling of handmatige keuze blijft de naamheuristiek gelden;
de plugin gokt nooit stil een symbool als er geen koppeling is.
