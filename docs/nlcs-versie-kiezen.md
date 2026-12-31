# Meer versies van de NLCS

Status: stap 1 is klaar (2026-12-31), stap 2 is een voorstel.

NLCS 5.0.2 is de geldende versie. 5.2 is een acceptatieversie; digiGO verwacht die op 2 maart 2027 actueel te
maken (release `5-2-acceptance` van nl-digigo/NLCS). Er komen vaker nieuwe versies, dus de plugin moet er
meer naast elkaar aankunnen.

## Verschil tussen 5.0.2 en 5.2

Beide lagenlijsten naast elkaar (`nlcs-zoek --export-lagenlijst`, zonder WH): 25.344 lagen bestaan in allebei.
Daarvan verschilt de kleur bij 2413, het lijntype bij 505 en de lijndikte bij 170. Andersom telt ook: een laag
die in 5.2 goed is, kan in 5.0.2 fout zijn.

## Stap 1: klaar

- `versie.rs` heeft de lijst met versies en de actieve versie. `snapshot()`, `object_tree()`, `hoofdgroep_codes()`
  en de rest kijken daarnaar, dus code die daarmee werkt hoeft zelf niets van versies te weten.
- De tabellen van 5.0.2 staan in `data/nlcs-5.0.2` en zitten in de plugin zelf (2,4 MB groter).
- De controle vraagt per tekening een keer naar de versie en bewaart die in de tekening (XRecord `NLCS_VERSIE`
  in het woordenboek `OPEN_NLCS_STUDIO`).
- De symbolen en arceringen van een andere versie komen op naam uit de tabel, niet uit bestanden.

## Stap 2: ook tekenen volgens de gekozen versie

1. Boom, zoeken, eigenschappen, pipet en status wijzigen onder de versie van de tekening laten draaien.
2. Symbolen (ongeveer 170 MB), arceringen en lijntypes van 5.0.2 los te downloaden.
3. BGT, KLIC, GWSW en dwarsprofiel: per object nagaan of het in 5.0.2 bestaat, anders een vervanger.
4. Een nieuwe tekening krijgt 5.0.2, en 5.2 vanaf de dag dat digiGO die actueel maakt.
5. De tests van de eigen tools voor beide versies draaien.

Een tekening omzetten van 5.0.2 naar 5.2 hoort hier niet bij.

## Een versie erbij

Zet de tabellen in `data/`, en voeg een regel toe in `build.rs` en in `VERSIES`. Hebben de tabellen een andere
opzet, pas dan `NlcsDatabase::load` aan.
