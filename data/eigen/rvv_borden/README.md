# RVV-verkeersborden (eigen bibliotheek)

Bron: Guido's eigen AutoCAD-bibliotheek,
`/home/groetg/Nextcloud/AutoCAD/1 - instellingen/RVV_borden/RVV_borden.dwg`
(gekopieerd op 2026-12-13, sha256 `403b3cb259dd1dcf61174050d30a4470331b9e08ed42b8a0c3016dc650c3f81f`).

Dit is **geen onderdeel van de NLCS-standaard** (die staat in `data/nlcs/`,
een submodule die bij `nl-digigo/NLCS` hoort en nooit voor dit soort eigen
toevoegingen gebruikt wordt). `data/eigen/` is de plek voor dit soort
projecteigen uitbreidingen — zie `DEVELOPMENT_CONTEXT.md`, sectie "Eigen
data-bronnen naast de NLCS-submodule".

## `catalog.csv`

Gegenereerd uit een live inspectie van `RVV_borden.dwg` via Open CAD
Studio's automation-API (blokdefinities + hun laag), **niet** door de
blokdefinities zelf te raden. 602 bruikbare blokken, puntkomma-gescheiden,
kolommen `block_name;layer` — de laag zoals hij in de brontekening staat
(niet gevalideerd tegen de NLCS-hoofdgroepentabel; dat doet
`nlcs_core::eigen` bij het inlezen).

### Uitgesloten (5 blokken, niet in `catalog.csv`)

| Blocknaam | Laag in bron | Reden |
|---|---|---|
| `L10+C12` | `0` | Combinatiebord-achtige naam, maar staat op de generieke laag "0" i.p.v. een eigen laag — waarschijnlijk een invoerfout in de bronbestand, geen herkenbaar "decoratief" bord. Mogelijk alsnog een echt RVV-bord; handmatige controle nodig. |
| `J01-F` | `0` | Zelfde als hierboven. |
| `SVW-VERKEERSTEKEN_BORD_ZONEBORD BEGIN_A01_060BB15 2-SO` | `Goud-ontwerp` | Laagnaam "Goud-ontwerp" wijst op een decoratief/non-standaard ontwerp, geen reguliere RVV-catalogusnaam. |
| `SVW-VERKEERSTEKEN_BORD_ZONEBORD EINDE_A01_060BB15 2-SO` | `Goud-ontwerp` | Zelfde als hierboven. |
| `Dimstyle` | `N-WE-IE-VERKEERSTEKEN_BORD_S` | Geen RVV-bordcode — dit is vermoedelijk een overgebleven AutoCAD-dimensiestijl-blok dat toevallig in dezelfde tekening staat, geen verkeersbord. Gevonden tijdens het schrijven van de parser (niet in de oorspronkelijke analyse), drie keer voorkomend met lege `anonymous_name`. |

Als je een van deze alsnog wilt gebruiken: voeg hem met de hand toe aan
`catalog.csv` na controle in de tekening zelf.
