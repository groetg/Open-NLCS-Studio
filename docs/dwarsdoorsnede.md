# Dwarsprofiel — regels (experimenteel)

Bron: uitleg van de gebruiker, 2026-12-30, en een voorbeeldtekening.
De tool staat in `crates/nlcs_ocs_plugin/src/dwarsprofiel.rs`.

**Niet zichtbaar in een release** (keuze van Guido, 2027-01-01): de knoppen staan er alleen als in de map
met instellingen (`~/.config/open-nlcs-studio/`) een bestand `proef-dwarsprofiel.txt` staat. De inhoud telt
niet. Het is nog open of de tool in de plugin komt.

**Twee knoppen:** VO (voorontwerp) toont de functies, DO (definitief ontwerp) het materiaal en de opbouw.

## Wat we uit de situatie lezen
1. De doorsnede loopt langs de lijn A–A'. Links is links, rechts is rechts.
2. Aan de lagen van de lijnen zie je wat het is: as, kant verharding, band.
3. Elke hoogtemaat hoort bij de dichtstbijzijnde lijn (tot 1 m ernaast). Alleen de
   rij maten die het dichtst bij de doorsnede staat telt, met 2 m speling.
4. De arcering geeft het type verharding.

## Hoe we tekenen
5. Hoogte en breedte hebben dezelfde schaal.
6. Een band is 250 mm hoog als de laagnaam geen hoogte noemt.
7. Het zicht van de band volgt uit de hoogtematen (band min kant verharding).
8. Betonstraatstenen en straatbakstenen zijn 8 cm dik.
9. De verkanting volgt uit de hoogtematen, afgerond op een half procent.
   Gebruikelijk: elementen 2,5% (soms 3 of 3,5), asfalt 2% (soms 2,5),
   vliegvelden 1%. De vorm kan bol, hol of op één oor zijn.
10. De N.A.P.-lijn ligt boven de omschrijvingen, op de laagste hele meter die daar
    boven past, met de hoogte erbij: `N.A.P. +4.00 m`.
11. De balk bovenaan is een schematisch stukje bovenaanzicht: hij laat zien
    welke verharding waar ligt.

## Opbouw onder elementenverharding (rijbaan en parkeervak)
12. Straatlaag: 5 cm. De onderkant van de stenen, 5 cm naar beneden gekopieerd.
13. Fundering: 250 mm menggranulaat.
14. Zandbed: de onderkant is altijd vlak; de bovenkant wordt in het profiel van
    de fundering gebracht. De dikte is nergens minder dan 450 mm en gemiddeld
    nooit minder dan 500 mm (gemeten over de hele breedte van het zandbed).
15. Fundering en zandbed zijn breder dan de weg. Vanaf de onderste buitenhoek
    van de band loopt een denkbeeldige lijn onder 45 graden naar beneden. Een
    laag stopt, met een rechte zijkant, waar zijn onderkant die lijn kruist.
16. Buiten de band ligt de bovenkant van de fundering op de onderkant van de band.
17. De band staat in specie: 5 cm eronder, en achter de band 9 cm omhoog met een
    schuine kant onder 45 graden. De NLCS heeft geen eigen patroon voor specie;
    we gebruiken zandcement, fijner getekend. Dit geldt voor banden op menggranulaat.
    Banden op een zandfundering staan gewoon in zand; dat vermelden we niet.

## Omschrijving
18. De opbouw staat als tekst tussen de weg en de N.A.P.-lijn, met een staande
    lijn naar de verharding en een streep onder de eerste regel. Een regel per
    laag: stenen, straatlaag, menggranulaat, zandbed.
19. Steen, formaat en verband volgen uit de arcering (`bss, kf, kv`), de band
    uit de laagnaam (`tb 130/150x250`). De kleur komt uit de legenda of
    verklaring in de tekening. Staat die er niet, dan schrijven we `kleur: ###`.
    De tekst is een tekstvak (multiline). Het vak is hooguit zo breed als de
    ruimte die er is; past een regel niet, dan breekt hij af. De streep is zo
    breed als de langste van de eerste twee regels.
20. Dezelfde opbouw of band wordt maar een keer omschreven.
21. Bij het zandbed noemen we de gemiddelde dikte: `dik 500`.
22. Omschrijvingen van vlakken staan altijd hoger dan die van smalle onderdelen
    (banden, goten), zodat teksten niet door elkaar komen.
23. Is er te weinig ruimte, dan gaat de N.A.P.-lijn een meter omhoog.
24. Alle dwarsprofielen in een tekening zijn even hoog: balk en maten
    liggen overal op dezelfde afstand van de N.A.P.-lijn. Het profiel dat de
    meeste ruimte nodig heeft, bepaalt de maat. (De tool tekent er nog maar een per keer.)

## Riool
25. De bob bij de doorsnede volgt uit de putten aan weerszijden, in een rechte
    lijn: `bob1 + (bob2 - bob1) x afstand1 / (afstand1 + afstand2)`.
26. T/m rond 400 is de buis PVC, daarboven meestal beton.
27. De buis is een zwarte lijn van 0,35 mm (aanname: op papier).
28. Sleuf: 10 cm zand onder de buis, 20 cm aan beide zijden, en dan 2:1 (twee
    omhoog, een opzij) tot het maaiveld of de onderkant van het zandbed.
29. Naast de buis staan naam, diameter en bob op een streep.

## Nutstrace
30. Grijs, doorschijnend vlak met streeplijn. Plaats en breedte volgen uit de
    strook in de situatie. De hoogte is 0,80 m en de bovenkant ligt 0,20 m onder
    het maaiveld, de onderkant dus op ongeveer 1 m.

## Uit de situatie
31. Riool: de leiding die de doorsnedelijn kruist. Diameter en materiaal staan
    in de laagnaam, de bob in de bob-maat die het dichtst bij de put staat.
32. Hoogtematen tellen alleen mee langs de doorsnedelijn zelf, en komen ook in de
    doorsnede te staan.
33. Een opsluitband zonder hoogtemaat ligt gelijk met de verharding ernaast.
    Andersom ook: staat de maat alleen bij de band, dan geldt die voor beide.

## Trottoir
34. De dikte van betontegels komt uit de legenda (`btt 300x300x50`), anders 5 cm, met 5 cm straatlaag en daaronder standaard 300 mm
    zand, zonder menggranulaat. Het zand loopt tot de buitenkant van de
    opsluitband en sluit aan op het zandbed van de rijbaan.
35. Een trottoir watert meestal af richting de rijbaan. Loopt het andersom, dan
    tekenen we wat de hoogtematen zeggen, met een waarschuwing.
36. De opbouw van de rijbaan gaat voor. Komen de funderingen van rijbaan en
    trottoir bij elkaar, dan loopt die van de rijbaan door en stopt het zand van
    het trottoir ertegenaan. Bij een smal trottoir ligt het zand dus helemaal op
    de opbouw van de rijbaan.

## Aannames als de situatie het niet zegt
Bron: de gebruiker, 2026-12-31. De tool meldt elke aanname na het tekenen. Een aanname
over een maat komt niet als tekst in het profiel.

37. Geen arcering: de strook met de as, tot aan de goot of band, is rijbaan (`bss, kf`,
    keperverband). Wat daar tussen de banden naast ligt is parkeren (`bss, kf`,
    elleboogverband). Buiten de banden is het trottoir, van betontegels, dik 50. Een
    arcering die er wel ligt, gaat altijd voor.
38. Geen hoogtemaat bij een lijn: een rechte lijn tussen de maten links en rechts, maar
    niet over een trottoirband heen. De kanten van een goot liggen even hoog. Alleen
    gemeten hoogtes komen als maat in het profiel.
39. Riool zonder maten: rond 250 met 1,20 m dekking. Persleiding: rond 90 met 1,00 m
    dekking. Dekking is van het maaiveld tot de bovenkant van de buis. Zonder diameter
    of bob in de situatie staat er alleen de naam bij: HWA, VWA of persleiding.
40. Buizen die dicht bij elkaar liggen, delen een sleuf met een getrapte bodem. Een
    persleiding mag in het zandbed liggen; een riool nog niet.
41. Een voorkant band met een lijn op `KANTVERHARDING` ernaast is een opsluitband. De
    hoogte volgt uit de breedte: 100 breed is 100x200.

## Alleen kant verharding, zonder banden
Bron: de gebruiker, 2027-01-01: neem aan wat je denkt te zien. Geldt alleen waar geen band
in de situatie staat; staat die er wel, dan gaat die voor. Nummers lopen door na 47.

48. Twee lijnen op `KANTVERHARDING` tot 30 cm uit elkaar zijn een band, met de voorkant aan
    de kant van de as. Smaller dan 12 cm: opsluitband. Breder: trottoirband, behalve als de
    hoogtematen zeggen dat hij gelijk ligt; dan is het een opsluitband.
49. Een losse lijn is een grens, zoals tussen rijbaan en parkeren. Is het de buitenste
    lijn, dan nemen we er een opsluitband 100x200 buiten aan, zonder maat in het profiel.
50. De breedte zegt waar een strook voor is. Tussen de banden: smaller dan 1,70 m hoort bij
    de rijbaan, anders parkeren. Daarbuiten: smaller dan 0,90 m is tegels, tot 4 m
    trottoir, breder beplanting.
51. Ontbreken hoogtes ook aan een van beide kanten, dan loopt het door met 2,5% van de as
    af, 2% trottoir naar de weg toe en 10 cm zicht bij een trottoirband. Zonder enige
    hoogtemaat binnen 15 m staat er "hoogte onbekend" in plaats van N.A.P. Aangenomen
    maten, hoogtes en percentages staan niet in het profiel, alleen in de melding.

## Voorontwerp: functies in plaats van materiaal
Bron: de gebruiker, 2027-01-01. Geldt bij de knop **VO**, ook als er al arceringen in de
situatie staan. Bij **DO** tekent de tool altijd materiaal en opbouw, zo nodig met de
aannames hierboven.

52. Geen omschrijving van materiaal, geen fundering, zandbed, specie of rioolsleuf. Banden
    en goten staan er met alleen hun naam, een leiding met de maten die in de situatie staan.
53. De functies staan in de profielbalk. Erop staan symbolen van de NLCS, op ware grootte en
    op laag `X-XX-AL-AANKLEDING-SD`: auto en fietser op de rijbaan, een auto op een
    parkeervak (van opzij bij haaks parkeren, van voren bij langs parkeren) en een
    voetganger op het trottoir. Een goot langs het vak telt mee als ruimte voor
    de auto. Past een symbool niet, dan blijft het weg.
54. De omschrijvingen staan minstens 2 m boven de weg, vrij van de symbolen; de
    verkanting staat onder de verharding.

## Molgoot
42. Streks van betonstraatstenen van 0,105 m breed en 8 cm hoog. Het aantal volgt uit de
    breedte in de situatie. De middelste liggen 1 cm lager dan de buitenste.
43. Straatlaag, fundering en zandbed lopen onder de goot door.

## Haag, groen en platen
44. Een haag is een rechthoek van 0,80 m hoog op het maaiveld, met 500 mm teelgrond. Twee
    lijnen op `GW-WAL` tot 1,5 m uit elkaar lezen we ook als haag, met een melding.
45. Betonplaten en mammoettegels volgen uit hun blok, zo breed als ze getekend zijn. De
    dikte (120 mm) is een aanname. Wijkt de tekening af van de maat in de bloknaam, dan
    laten we de maat weg en melden we dat.
46. De rest van een strook met platen, en een strook met een boom, is beplanting met
    500 mm teelgrond.
47. In de maatlijnen staat bij elke strook waar hij voor is.

## Lagen
Altijd uit de NLCS-tabellen, niet uit oudere profielen: die zijn niet netjes
volgens de NLCS getekend. Een `-AD`-laag mag alleen als de tabel bij het object
een A noemt; het programma controleert dat. Lijnen worden zwart geplot (kleur 1 t/m 8).

| Onderdeel | Laag | Arcering |
|---|---|---|
| Straatlaag | `N-WE-GW-GROND_ZAND-GD` (NLCS kent geen straatlaag) | geen |
| Menggranulaat | `N-WE-VH-FUNDERING_GRANULAAT_MENG-GD` / `-AD` | `AVH-FUNDERING_GRAN-SOD` |
| Zandbed | `N-WE-GW-GROND_ZAND_CUNETZAND-GD` / `-AD` | `AGW-GROND_ZAND_CUNETZAND-SOD` |
| Specie | `N-WE-VH-FUNDERING_STELSPECIE-GD` / `-AD` | `AVH-FUNDERING_ZANDCEMENTSTA-SOD` |
| Rioolsleuf | `N-WE-GW-SLEUF-GD`; het zand op `N-WE-GW-GROND_ZAND_CUNETZAND-AD`, want een sleuf kent geen arcering | `AGW-GROND_ZAND_CUNETZAND-SOD` |
| Buis | `N-WE-RI-DWA-GD` (NLCS kent geen VWA), `N-WE-RI-HWA-GD`, `N-WE-RI-PERSLEIDING-GD` | geen |
| Naam en bob | dezelfde laag met `_BOB-T25`, zonder bob `-T25`; lijn `N-WE-RI-AANPIJLING-GD` | |
| Molgoot | `N-WE-RI-HWA_GOOT_MOLGOOT-GD` | geen |
| Haag | `N-WE-GR-HAAG-GD` | geen |
| Teelgrond | `N-WE-GW-GROND_TEELAARDE-GD` / `-AD` | `AGW-GROND_TEELAARDE-SOD` |
| Maaiveld | `N-WE-GW-MAAIVELD-GD` | geen |
| Groen in de balk | `N-WE-GR-BEPLANTING-AD` | `AGR-BEPLANTING_SOORT_01-SO`, haag `AGR-HEESTERS-SO` |
| Nutstrace | de laag uit de situatie, met `-GD` / `-V` / `-T25` | geen; vulkleur 252 |
| Omschrijving | `N-WE-VH-AANPIJLING-T25`, bij het riool `N-WE-RI-AANPIJLING`, lijnen `-GD` | |

## Plus en min
Bron: de gebruiker, 2027-01-01.

55. Een hoogtemaat en een bob staan altijd met + of - in het profiel, ook `+0.00`.

## Tegels en kleuren
Bron: de gebruiker, 2027-01-01.

56. Tegels liggen in de balk met de doorgaande voeg haaks op de looprichting, en beginnen met een hele tegel
    aan de kant van de weg. Zo is te zien of de breedte van het trottoir een tegelmaat is.
57. Uit een legenda komt alleen de kleur: van `mm, beton, kleur grijs -d = kleur donkergrijs` wordt dat `grijs`.

## Later
Betonbuizen, asfaltlagen, tegels of platen in de rijbaan, tekeningen in millimeters. De tool meldt het als hij iets nog niet kan.

## Indeling
Bron: een profiel dat de gebruiker als voorbeeld gaf, 2027-01-01.

58. Van boven naar beneden: de balk met `as-weg` erboven, de maten, de N.A.P.-lijn, de
    omschrijvingen in twee rijen (vlakken boven, smalle onderdelen onder), het profiel,
    en linksonder de titel met de schaal.
59. De maten staan in vier rijen: de breedte van rijbaan en parkeervakken, de naam van
    elke strook, de maat van elk onderdeel, en de banden. De rijbaan telt zijn goten mee.
    Een band hoort bij de strook die verder van de weg af ligt. In een VO staan de namen
    in de balk, dus niet ook in een maatlijn.
60. Een hoogtemaat is een driehoekje met de punt op de plek en de maat op een streep.
61. De fundering van de rijbaan en die van elk parkeervak zijn aparte vlakken, want een
    parkeervak kan een andere (waterbergende) fundering krijgen. Die van de rijbaan loopt
    0,30 m door onder het parkeervak (45 graden), net als buiten een band. Het zandbed is een geheel.
62. Een omschrijving van een band staat op twee regels: de maat, en daaronder de kleur.
63. Het profiel staat recht in het assenstelsel (UCS) waarin de gebruiker tekent.
