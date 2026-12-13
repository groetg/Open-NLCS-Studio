# Changelog

In gewone taal, nieuwste bovenaan.

## Fase 1, uitbreiding — eigen kleurafwijkingen + RVV-verkeersborden

- **Eigen kleur-/lijndikte-/lijntype-afwijkingen**: je kunt nu voor een laag
  afwijken van de NLCS-standaardkleur (NLCS staat dat toe), op te slaan
  "globaal" (voor alle nieuwe tekeningen) of straks "per tekening" (die dan
  voorrang krijgt). Zo'n afwijking is altijd duidelijk zichtbaar als
  "aangepast" en in één commando terug te zetten naar de standaard.
  Instellen/bekijken/terugzetten kan nu al met `nlcs-zoek --override-...`
  (zie `TESTEN.md`); de echte, aparte afwijking per tekening komt met de
  Open CAD Studio-plugin in Fase 2.
- **Je eigen RVV-verkeersbordenbibliotheek is nu doorzoekbaar** via
  `nlcs-zoek --symbolen`, duidelijk gelabeld als "eigen bibliotheek" zodat
  je nooit kunt verwarren met de officiële NLCS-symbolen. 602 borden,
  overgenomen uit je eigen `RVV_borden.dwg`.
- Tijdens het bouwen hiervan bleek dat de laagnamen in je eigen
  RVV-tekening een extra onderdeel hebben (een "discipline", zoals "WE")
  dat de huidige laagnaam-ontleder nog niet herkent — zie
  `DEVELOPMENT_CONTEXT.md` voor details. Geen actie nu nodig; dit wordt in
  een latere fase opgelost.

## Fase 1, correctie — "A" en "M" zijn allebei echte, losse varianten

In het eerste Fase 1-rapport stond ten onrechte de suggestie dat de
variant-letter "A" (arcering) mogelijk een vergissing was en dat "M"
(maatvoering) eigenlijk bedoeld was, of andersom. Dat is onjuist: het zijn
**twee verschillende, allebei bestaande** varianten. Gecorrigeerd in de code
(commentaar en tests) en in `TESTEN.md`. Er is nu ook een test die het
specifieke echte object `(M)` (de maatvoering-markering in hoofdgroep ZZ)
controleert, naast de bestaande tests voor "A".

## Fase 1 — NLCS-data in Rust, nog geen tekenscherm

- Alle NLCS-tabellen (statussen, disciplines, hoofdgroepen, objecten,
  symbolen, arceringen) worden nu gelezen door nieuwe, geteste code
  (`nlcs_core`), rechtstreeks uit de officiële NLCS-data.
- Nieuw commandoregel-hulpje `nlcs-zoek` om objecten, laagnamen en symbolen
  op te zoeken zonder dat er al een tekenprogramma-scherm is.
- Export `test/output/lagenlijst.csv` met alle 27306 gegenereerde lagen en
  hun eigenschappen.
- Een paar dingen in de echte NLCS-data bleken anders dan verwacht — zie
  `DEVELOPMENT_CONTEXT.md` en `TESTEN.md` voor details: een zesde status
  (X), een hoofdgroep die niet in deze README stond (HoutConstructies), en
  symbolen die niet automatisch aan hun object te koppelen zijn voor de
  meeste objecten.
- De bestaande BricsCAD-plugin is niet aangeraakt en werkt nog precies
  hetzelfde.

## Fase 0 — onderzoek Open CAD Studio-plugin

- Uitgezocht hoe een plugin voor Open CAD Studio lagen, lijntypes,
  tekststijlen, arceringen en symbolen kan aanmaken, en welke
  schermmogelijkheden (menu's, panelen, dialogen) daarvoor beschikbaar zijn.
- Licentie-aandachtspunt gevonden en voorgelegd: de Open CAD Studio-plugin
  moet GPL-3.0 worden, los van de bestaande BricsCAD-plugin.
