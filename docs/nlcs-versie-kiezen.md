# Plan: NLCS 5.0.2 of 5.2 kiezen bij de controle

Status: voorstel, nog niet gebouwd. Guido beslist.

## Waarom

De controle toetst nu altijd aan NLCS 5.2. Een tekening van voor 5.2 krijgt daardoor meldingen over dingen
die in 5.0.2 goed waren.

## Hoe groot is het verschil

Beide versies ingelezen met onze eigen code (`nlcs-zoek --export-lagenlijst`, 2026-12-31):

| | 5.0.2 | 5.2 |
|---|---|---|
| Objecten | 3691 (zonder WH, zie onder) | 4602 |
| Alleen in deze versie | 140 | 1051, WH telt hierin mee |

Van de 25.344 lagen die in beide versies bestaan, verschilt de kleur bij 2413, het lijntype bij 505 en de
lijndikte bij 170. Een andere kleur is toch al een toegestane afwijking. Een ander lijntype is een fout,
dus daar zit de meeste winst.

## Waar de gegevens vandaan komen

De tag `v5.02def-clean` van nl-digigo/NLCS, map `tabellen/publicatie`. Zelfde uitgever en licentie
(CC BY 4.0). Voor de controle zijn 41 CSV-bestanden nodig, samen ongeveer 2,5 MB.

## Wat het doet met de grootte

- Alleen de controle: ongeveer 2,5 MB erbij in de bibliotheek van 560 MB. De symbolen en arceringen van 5.0.2
  (de hele tag is 206 MB) hoeven niet mee; de controle kijkt alleen naar namen, en die staan in de tabellen.
- Ook tekenen volgens 5.0.2: wel alle symbolen erbij. Dat raden we af.

## Wat er in de code verandert

1. `NlcsDatabase::load` kan de mappen en namen van 5.0.2 al lezen. De tabel WH heeft daar puntkomma's in
   plaats van komma's en wordt nu verkeerd gelezen; dat moet eerst goed.
2. De symboolnamen komen nu uit de map met DWG-bestanden. Voor 5.0.2 moeten ze uit de tabel komen.
3. `controle.rs` en `controle_inhoud.rs` vragen de tabellen nu aan de plugin zelf. Ze krijgen de gekozen
   database mee. Dit is het meeste werk.
4. Een keuze **Controleren aan: NLCS 5.2 / 5.0.2** in het paneel. De plugin onthoudt die, en het rapport
   noemt de versie.
5. De vaste regels per element en de T-hoogtes nalopen: die verschillen op punten, zoals T30 en de kleur
   van T35.
6. De plugin blijft tekenen volgens 5.2.

## Advies

Bouwen, maar alleen voor de controle, met 5.2 als standaard. Niet zelf raden welke versie een tekening
heeft: dat staat niet betrouwbaar in het bestand.

## Te beslissen

- Bouwen, ja of nee?
- Eén keuze voor alle tekeningen (eenvoudig, ons advies) of per tekening onthouden?
