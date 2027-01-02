# Changelog

In gewone taal, nieuwste bovenaan.

## Nog niet uitgebracht

- **Annotatieve teksten en maten hebben de goede grootte.** In een nieuwe tekening in meters werden ze duizend keer te klein,
  zodat je ze niet zag. Nu is 2,5 mm op papier bij 1:200 gewoon 0,5 m in de tekening, ook bij schalen met een eigen naam
  zoals `M_1:200`.
- **Annotatieschaal in het paneel.** Zet je Schaal op **Annotatief**, dan verschijnt eronder de annotatieschaal van de
  tekening. Die kun je daar wijzigen; elke schaal staat één keer in de lijst, ook als je sjabloon dubbele heeft. Staat de tekening nog op 1:1, dan neemt de plugin je laatste vaste schaal over.
- **Venster tijdens het downloaden.** Bij BGT, Kadaster, GWSW, AHN en de luchtfoto zie je nu een venster zolang het ophalen
  duurt. Het sluit vanzelf, en met **Stoppen** breek je het af.
- **AHN: elke versie op een eigen laag.** Hoogtes uit AHN6 komen op `…-OG-HOOGTEPUNT_AHN6-S`, die uit AHN3 op
  `…-OG-HOOGTEPUNT_AHN3-S`. Zo haal je twee metingen van dezelfde plek op en vergelijk je voor en na.
- **Nieuw bij Tools: Arceringen losmaken.** Selecteer arceringen, en elk vlak krijgt een eigen arcering (separate hatch).
  Handig als iemand alles in één keer heeft gearceerd. Typ **ALL** om alles te kiezen. Een gat blijft een gat, en met één
  keer Ctrl+Z draai je alles terug. Arceringen op een laag op slot of annotatief blijven zoals ze zijn.
- Bij Arcering en Vlakvulling heet het vinkje nu **Los per vlak (separate hatch)**.
- **Kadaster: percelen als gesloten polylijn.** Elk perceel is nu één gesloten polylijn, met bij Eigenschappen de
  oppervlakte. Grenzen tussen twee secties staan er als lijn bij, op hun eigen laag. Wil je liever losse lijnen, kies dat
  dan in het venster bij **Perceelgrenzen**.
- **Niet meer per ongeluk dubbel.** Haal je BGT, Kadaster, GWSW of AHN-hoogtes op voor een gebied waar die al staan, of
  importeer je dezelfde KLIC-melding nog eens? Dan vraagt de plugin eerst wat je wilt: niets veranderen, vervangen of toch
  toevoegen. Bij vervangen blijft staan wat je zelf hebt verplaatst of op een andere laag hebt gezet, en ook wat buiten het
  nieuwe gebied ligt. Met één keer Ctrl+Z draai je alles terug. Downloads van voor deze versie kan de plugin niet vervangen;
  een eerder geïmporteerde KLIC-melding wel.
- **Draaipoort en schuifpoort in een hekwerk hebben de goede maat.** Ze kwamen zo'n 15 meter breed in de tekening. Nu volgen
  ze de schaal, zoals andere symbolen met een vaste maat op papier. De beheerder van de NLCS bevestigde dat.
- Alles wat je downloadt uit de BGT, het Kadaster, het GWSW en het AHN weet nu waar het vandaan komt. Selecteer een
  object en kijk bij Eigenschappen onder **Herkomst**: de bron, het nummer, wanneer het is opgehaald en voor welk gebied.
  Dat blijft bewaard als je de tekening opslaat, en ook als je een symbool door een ander vervangt. Wat je eerder
  hebt gedownload, heeft deze gegevens niet.
- **NLCS-controle: nieuw, kleurrijker scherm.** De bevindingen staan in gekleurde groepen die je open- en dichtklapt, in de
  volgorde waarin je ze het best oplost. Alleen de regel die je aanklikt, toont zijn knoppen. **Verplaats** heet nu
  **Zet op laag**.
- **NLCS-controle: vanzelf door naar de volgende fout.** Los je een fout op, dan opent de controle de volgende regel en zoomt
  ernaartoe. Je hoeft niet meer zelf te klikken.
- **Schaal in de laagnaam, als je dat wilt.** Op de tab Instellingen staat een vinkje. Zet je het aan, dan krijgen nieuwe
  lagen met symbolen, arceringen, tekst en maten de gekozen schaal achter hun naam, zoals `N-WE-VH-GOOT-M-200`. Bij
  geometrie en vlakvulling mag dat niet volgens de NLCS, en bij Annotatief is er geen vaste schaal: dan is het vinkje
  grijs. Bestaande lagen veranderen niet. Een eigen kleur of een afspraak van het bedrijf geldt voor de laag in elke schaal.
- **Instellingen: duidelijkere kaart Tekenen.** Elke instelling heeft een pictogram en een korte uitleg. Bij de schaal laat
  een voorbeeld zien hoe de laagnaam wordt.
- **NLCS-controle: schaal van de laag en van de stijl.** Staat er een maat of tekst voor 1:500 op een laag die eindigt op
  `-200`, dan meldt de controle dat als toegestane afwijking, met een knop om hem op de laag met de goede schaal te zetten.
- **NLCS-controle: annotatief op een laag met schaal is fout.** Een annotatieve maat, tekst, arcering, aanpijling of
  symbool schaalt mee, dus een laag als `N-WE-VH-M-200` klopt daar niet bij. De controle stelt dezelfde laag zonder schaal
  voor.
- **NLCS-controle: een schaal achter maatvoering of tekst is goed.** `X-XX-AL-M-200` en `N-WE-VH-T25-500` werden afgekeurd
  omdat er geen object in de naam staat. De schaal is een vrije keuze: met en zonder mag allebei.
- **NLCS-controle: altijd een voorstel voor de laag.** Herkent de controle geen precies object, dan kiest hij een algemeen
  object over hetzelfde onderwerp: een standleiding gaat naar `RI-OVERIG`, een balkon naar `OG-BEBOUWING` en kabels en
  leidingen naar `KL-STROOK`. Is ook het onderwerp onbekend, dan stelt hij `X-XX-AL-AANKLEDING` voor en staat dat erbij.
- **Zoomen werkt in elk assenstelsel.** Met een gedraaide of verplaatste UCS zoomden de NLCS-controle, de BGT, KLIC, AHN,
  luchtfoto en andere kaartbronnen naar de verkeerde plek. De UCS hoeft niet meer op World te staan.
- **Blokken met invulvelden naar een andere laag.** Een titelblok werd geweigerd met de vraag of de laag op slot stond. De
  NLCS-controle, Match en de statuswissel kunnen zulke blokken nu wel verplaatsen.
- **Het blauwe object telt.** Klikte je op een object dat niet bij de modus past, zoals TEKENBLAD bij Geometrie, dan
  gebruikte de plugin stil het vorige object. Nu staat onder de boom waarom het niet past en wat je kunt kiezen, en
  tekenen en Match wachten tot er een passend object is. De NLCS-controle en het wisselen van modus nemen het blauwe
  object over.
- **Match op een eigen blok.** Een blok dat niet in de bibliotheek zit en op een laag buiten de NLCS staat, gaat naar de
  laag van het gekozen object.
- **NLCS-controle: zoomen op een layout.** Staat een object op een layout, dan opent **Zoom** die layout. Staat iets op meer
  plekken, dan gaat nog een klik naar de volgende.
- **NLCS-controle: zoomen naar blokken.** De controle zoomt op wat er van een blok getekend is, niet op het invoegpunt.
- **NLCS-controle: wat al verplaatst is, wordt niet meer geselecteerd.** Ook niet als je het zelf op een andere laag zette.
- **NLCS-controle: blokken naast de symboollaag.** Ook een blok zonder NLCS-naam op een laag als `-G` wordt gemeld, als
  toegestane afwijking en met een knop om het naar `-S` te verplaatsen. Onderleggers (xrefs) en objecten zonder symbolen in
  de NLCS tellen niet mee.
- **Legenda: overal dezelfde schrijfwijze.** Materiaal en diameter staan altijd als `PVC Ø125`, zonder mm, en DWA en HWA
  altijd met hoofdletters. Duidelijkere namen: inlaat, ontstoppingsstuk, lichtmast, "straatkolk, type ###" en
  "trottoirkolk, type ###". Vul je het type in, dan blijft het staan als je de legenda opnieuw maakt.
- **Legenda:** stenen die met een reeks in een ring zijn gelegd, staan niet meer als grote cirkel in de legenda.
- **NLCS-controle: fouten meteen oplossen.** Bij elke fout staat nu een voorstel met een knop, zoals "Hernoem de laag naar
  N01-WE-RI-HWA_HULPSTUK-S" of "Verplaats naar N-WE-VH-VERHARDING_TEGEL-A". Je lost ze een voor een op, per soort of
  allemaal in één keer, en met een keer Ctrl+Z draai je het terug.
- **NLCS-controle: zien wat er op een verkeerde laag staat.** Per fout staat erbij wat er op de laag staat, met de knoppen
  **Zoom naar object** en **Isoleer laag**. De plugin schat op welk NLCS-object het hoort, op de woorden in de laagnaam en
  de symbolen en arceringen die erop staan. Je kunt een andere kiezen, of het object van de tab Tekenen. Lijnen, tekst,
  arceringen en symbolen gaan elk naar hun eigen laag. Een schatting wordt nooit vanzelf uitgevoerd.
- **Eigen dynamische symbolen houden hun parameters.** Heeft een symbool uit je eigen bibliotheek een flip of een andere
  parameter, dan werkt die ook nadat je het met de plugin hebt geplaatst. Het DWG-bestand moet die parameters dan wel
  bevatten.
- **Eigen symbool toevoegen: eerst controleren.** Het venster laat bovenaan zien bij welk object, welke status en welke
  weergave het symbool komt. Alleen daar is het later te vinden.
- **Legenda: bestaande situatie staat er altijd in.** Zat er een straatnaam uit de ondergrond in je selectie, dan viel
  die regel weg. Een constructielijn telt ook niet meer als bestaande situatie. Heeft je
  tekening zelf geen ondergrond, dan is de lijn grijs.
- **Legenda: geen vakje "m" meer.** Maatvoering op een laag zonder object, zoals `N-WE-AM-M`, wordt overgeslagen.
- **Legenda: een vlak staat er niet ook als lijn in.** Losse lijnen op een arceringslaag, zoals de rand van een
  tegelvak, krijgen geen eigen regel meer. De arcering zelf wel. Ook beplanting, bomengrond en gras zijn altijd een
  vlak; een haag en een wortelscherm altijd een lijn.
- **Legenda: arceringen liggen recht.** Tegels en elleboogverband staan evenwijdig aan de legenda en keperverband onder
  45 graden, hoe ze in de situatie ook gedraaid zijn.
- **Legenda: een regel per soort riool.** Staat de diameter bij de strengen in de tekening, dan komt er een regel zoals
  "HWA riool, incl. materiaal, diameter en b.o.b. maat", met die labels op de lijn. Elke diameter apart is dan niet
  meer nodig. Ook een put met zijn putnummer en dekselhoogte, en een huisaansluiting met de inlaat en het
  ontstoppingsstuk, staan samen op een regel per stelsel.
- **Legenda: inritbanden op een regel**, met links, midden en rechts tegen elkaar: "inritbanden 600x200x300".
- **Legenda: alleen lagen met een goede naam.** Wat op een laag ligt met een naam die niet volgens de NLCS is, komt er
  niet in. De melding noemt die lagen, zodat je ze kunt verbeteren.

## v2026.53.7 — bedrijfsmap inrichten, overzichtelijke instellingen en tekenen in een gedraaide tekening

- **Dwarsprofiel (experimenteel) is voorlopig uit de plugin.** De tool is nog in ontwikkeling en stond als proef
  op de tab Tools en in het lint. Profielen die je al hebt getekend, blijven gewoon staan.
- **Symbolen en legenda staan recht in een gedraaide tekening**: gebruik je een eigen assenstelsel (UCS), dan nemen een
  symbool en de legenda die hoek nu over. Voorheen stonden ze altijd langs de RD-assen.
- **Hoofdgroepen inklappen tijdens het zoeken**: zoek je op "goot", dan klap je met een klik RI — RIOLERING
  dicht en zie je alleen de andere treffers. Hij blijft dicht tot je het zoekveld leegmaakt.
- **Nieuw venster voor de kleur van een laag**: bij **Andere kleur...** staan alle 255 kleuren in één
  vlak. Klik op een kleur of typ het nummer, en kies **Toepassen**. Voorheen bleef een kleurenlijst over
  het venster heen staan en viel de knop OK buiten beeld.
- **Vraag naar de bedrijfsmap bij de eerste start**: open je voor het eerst een tekening, dan vraagt de
  plugin één keer of je bedrijf een bedrijfsmap heeft. Je kiest de map, richt hem in als beheerder, of
  werkt zonder. Bij **Later** blijft er een melding boven in de tab Tekenen staan. Is er al een map
  gekozen of door ICT vastgelegd, dan komt de vraag niet.
- **De tab Instellingen is overzichtelijker**: elk onderwerp heeft een eigen kaart met een gekleurd icoon.
  Bij de bedrijfsmap laat een teken meteen zien of alles in orde is (groen vinkje) of dat er iets te doen
  is (oranje uitroepteken).
- **Uitleg over de bedrijfsmap als PDF**: de blauwe knop in de tab Instellingen opent een stappenplan met
  plaatjes voor de beheerder, de tekenaar en ICT. Werkt ook zonder internet.

## v2026.53.6 — tekenen en controleren volgens NLCS 5.0.2 of 5.2

- **Tekenen volgens NLCS 5.0.2 of 5.2.** U kiest de versie in het paneel, tab **Instellingen**, voor de
  tekening die open staat en voor nieuwe tekeningen. De keuze wordt in de tekening bewaard. Boom, symbolen,
  arceringen, lijntypes, eigenschappen en de tools volgen die versie; ook als u van tekening wisselt.
  - **Let op:** nieuwe tekeningen beginnen nu met NLCS 5.0.2, want dat is de geldende versie. 5.2 is nog een
    acceptatieversie.
  - Staan er al NLCS-lagen in een tekening zonder versie, dan vraagt de plugin een keer welke het is.
  - Wat er al getekend is, verandert niet mee als u wisselt.
  - De symbolen die in 5.0.2 anders zijn (17 MB), worden een keer op de achtergrond gedownload.
- **Nieuw tabblad Ondergrond**: BGT, Kadaster, GWSW, KLIC, AHN, Luchtfoto en Stijl BGT staan nu op een
  eigen tabblad. Op **Tools** blijft staan wat u met uw tekening doet: Bewerken, Maken en Controleren.
  In het lint verandert niets.
- **Arceringen los per vlak**: bij Arcering en Vlakvulling staat een vinkje **Los per vlak**. Aan: klikt
  u in meer vlakken, dan wordt elk vlak een eigen arcering. Uit (de standaard): samen zijn ze één object,
  zoals het was. Een gat hoort altijd bij het vlak eromheen.
- **Arceringen associatief of niet**: het vinkje **Associatief** ernaast. Aan (de standaard): de arcering
  past zich aan als u de contour verandert. Uit: hij blijft zoals hij is.
- De plugin onthoudt beide keuzes, voor alle tekeningen.
- **Voor alle hoofdgroepen valt op**: de map en de objecten eronder hebben in de boom een paars streepje.
  Ze staan bij elke hoofdgroep, want volgens de NLCS horen ze op de laag van de hoofdgroep die u kiest.
- **Tekeningen uit andere programma's**: Status wijzigen, de pipet en de legenda herkennen symbolen met `N-`
  ervoor, zoals `N-SVW-MARKERING_PIJL_RD_2.5`. De pipet leest ook een tekststijl zonder schaal
  (`NLCS-ISO-T25`) en haalt de schaal uit de grootte van de tekst.
- **Dwarsprofiel**: een vlakvulling verbergt de arcering niet meer. Ligt er alleen een vulling, dan zegt de
  melding op welke laag en dat de arcering ontbreekt; die zegt welke verharding het is.
- **NLCS-controle: minder onterechte fouten.** Symbolen en arceringen met `N-` ervoor worden herkend, zoals
  `N-SVW-MARKERING_PIJL_RD_2.5`. Een tekststijl zonder schaal (`NLCS-ISO-T25`) is goed, en in de naam van
  een maatstijl mogen streepjes en underscores door elkaar staan, zoals in de NLCS zelf.
- **NLCS-controle: vlakvulling op een laag met -A** is nu een afwijking met het advies om -V te gebruiken,
  geen fout. De NLCS verbiedt het niet.
- **NLCS-controle volgens 5.0.2 of 5.2**: de controle vraagt een keer volgens welke NLCS de tekening is
  gemaakt en bewaart dat in de tekening. Bovenaan het paneel kunt u wisselen, en het rapport noemt de versie.
- **NLCS-controle kijkt naar meer**:
  - teksthoogte, ook als de schaal niet in de naam van de stijl staat, en de teksthoogte in maatstijlen;
  - lijntype en lijndikte van eigen lagen, waar de NLCS die per element vastlegt;
  - objecten met een vaste kleur of lijntype die nu nog gelijk is aan de laag;
  - symbolen op een laag die niet op -S eindigt, ook als ze niet in de NLCS-bibliotheek staan, of op de laag van een ander object;
  - een woord na het streepje dat geen bewerking is: gebruik voor een subobject een underscore.
- **NLCS-controle: duidelijker over lijndikte.** Bij een dikte die geen NLCS-pen is, staat er nu bijvoorbeeld
  "0.15 is geen NLCS-pendikte; kies 0.13, 0.18 of 0.25".
- **NLCS-controle zegt wat hij niet kon bekijken**, met aantallen, in het paneel en in het rapport. Het rapport
  noemt ook de uitgave van de NLCS-gegevens: 5.2.2-acceptance. "Mag wel" heet nu "toegestaan, wel gemeld".
- **Taluds**: het blok heet nu volgens de NLCS, zoals `SGW-TALUD_1`. Een ouder talud krijgt de nieuwe naam
  als u het bijwerkt.

## v2026.53.5 — KLIC-import getoetst aan de praktijk, legenda met netbeheerder

**KLIC importeren, getoetst aan de praktijk.** Netbeheerders vullen een KLIC-melding elk op hun eigen
manier in. Daarom hebben we 46 echte meldingen met ruim 138.000 punten van 48 netbeheerders
doorgenomen. Bij 37 daarvan legden we de import naast een bestaande tekening van dezelfde melding: er
ontbrak geen enkele kabel of leiding. Wat we onderweg leerden, zit in deze versie. Weten we iets niet
zeker, dan staat dat erbij.

- **KLIC: zien van wie een kabel of leiding is.** Selecteer een onderdeel uit de melding en kijk in het
  venster Eigenschappen onder **KLIC**: netbeheerder, soort net, status en, als de melding die geeft,
  materiaal, diameter, spanning, druk, ligging en nauwkeurigheid. De gegevens blijven in de DWG
  staan. Importeer een eerdere melding opnieuw om ze te krijgen.
- **KLIC: rioolputten herkend.** Veel gemeenten geven niet aan wat een punt in het riool is. Komen er
  twee of meer rioolleidingen samen, dan tekenen we nu het symbool van een inspectieput. In de
  Eigenschappen staat dat dit is afgeleid. Bij gemeenten die het type wel geven, klopt dit in 99% van
  de gevallen. Een put die dubbel in de melding staat, tekenen we een keer.
- **KLIC: onbekende punten op een eigen laag**, met `ONBEKEND` in de naam, zoals `B-OI-RI-OVERIG_ONBEKEND-G`.
  Het verslag na het importeren telt ze per netbeheerder.
- KLIC: maatlijnen die een netbeheerder als pijl levert, hebben nu pijlpunten.
- **Legenda: netbeheerder erbij.** Kabels en leidingen uit een KLIC-melding staan er nu als
  "laagspanning (Liander)" of "data glasvezel (KPN, Ziggo)". Codes als "et ls" zijn gewone woorden
  geworden, een hulpstuk zonder symbool is een rondje, en maatlijnen staan er niet meer in.
- Legenda: "(bestaand)" staat er alleen nog bij als dezelfde soort ook als nieuw in de legenda staat.
- Dubbelklikken op een tekst uit de KLIC opent nu gewoon de tekst.
- De map "Algemene objecten" in de boom heet nu **Voor alle hoofdgroepen**, zoals in de NLCS. De map is
  een kopje en komt niet in de laagnaam ([#2](https://github.com/groetg/Open-NLCS-Studio/issues/2)).
- Achter vakdiscipline `XX` staat nu "Onafhankelijk van discipline"; dat was leeg
  ([#3](https://github.com/groetg/Open-NLCS-Studio/issues/3)).

## v2026.53.4 — KLIC importeren, NLCS-controle, legenda en dwarsprofiel

- **NLCS-controle** (tab Tools en lint, of typ `NLCSCONTROLE`): controleert de tekening aan de
  checklist van de NLCS 5.2: laagnamen, kleuren, lijntypes, lijndiktes, de elementsoort, symbolen,
  arceringen, teksthoogtes, stijlnamen en lettertypes. De uitkomst staat in twee groepen: **Fout: mag
  niet** en **Afwijking: mag wel**, met bij elk onderdeel de regel uit de norm. Een lijndikte mag een
  stap dunner of dikker zijn, een andere kleur mag maar wordt ontraden, een ander lijntype mag niet.
  Klik op een regel en de tekening zoomt ernaartoe. De controle wijzigt niets.
- **Rapport opslaan (PDF)** in de NLCS-controle: zet een rapport naast de tekening, om mee te leveren.
  Vooraan staat hoeveel fouten en toegestane afwijkingen er zijn. Er staat ook in op welke
  NLCS-versie is gecontroleerd en wat niet is gecontroleerd.
- **Eigen tools strikter volgens de NLCS**: lijndikte en lijntype volgen nu voor elk element de
  Formele Beschrijving, zoals 0,18 mm voor een arcering en gestreept voor niet zichtbaar. Straatnamen
  uit de BGT krijgen de NLCS-kleur in plaats van groen, een cursieve tekststijl heet `_CURSIEF` en de
  stroomrichting van riool in 3D staat naast de buis in de kleur van de laag. Lagen die al in een
  tekening staan, veranderen niet vanzelf.
- **KLIC importeren** (tab Tools en lint, of typ `KLIC`): kies de zip van het Kadaster en de melding
  staat in de tekening. Uitpakken hoeft niet; een melding die al is uitgepakt, kan ook. Kabels en
  leidingen komen op bestaande NLCS-lagen, riool bij RI, en maatvoering en teksten elk op een eigen
  laag. Weesleidingen en leidingen buiten gebruik zijn herkenbaar, en een eis voorzorgsmaatregel is
  een doorzichtig vlak. U kiest zelf of de naam van de netbeheerder in de laagnaam komt en of u de
  kleuren van de NLCS of van de KLIC wilt. Na afloop ziet u per netbeheerder wat er getekend is.
- **Legenda maken (experimenteel)** (tab Tools en lint, of typ `LEGENDA`): selecteer een stuk situatie, klik een plek,
  en de verklaring wordt getekend. Elke soort komt er een keer in: lijnen als lijn, arceringen in
  een vakje, symbolen los. De algemene lijnen staan bovenaan, daarna per vakgebied. De afstand
  tussen de teksten is vast; wat daar te groot voor is, staat onderaan. Staat er al een legenda in
  de tekening, dan neemt de tool de kleuren daaruit over. Anders vult u ze in op de plek van `###`.
- **Stijl van de legenda** (tab Instellingen): kies een kant-en-klaar uiterlijk of maak er zelf een,
  met een voorbeeld dat meteen meeverandert. Instelbaar zijn de titel, teksthoogtes, maten,
  kopjes, de volgorde van de disciplines, eigen omschrijvingen (`btt = betontegel`) en vaste
  kleuren. Een beheerder kan een stijl voor het hele bedrijf bewaren, als standaard instellen en
  andere stijlen uitsluiten.
- **Eigen object direct onder een hoofdgroep**: klik in de boom op bijvoorbeeld OG en dan op
  **+ Eigen**. U kiest zelf de kleur, lijndikte en het lijntype. Voorheen kwam het object onder het
  vorige gekozen object terecht.
- **Hoe actueel is de BGT?** Na het downloaden staat in de melding wanneer de BGT in dat gebied voor
  het laatst is bijgewerkt, ook apart voor de wegen.
- **Dwarsprofiel (experimenteel)** (tab Tools en lint, of typ `DWARSPROFIEL`): klik op de doorsnedelijn
  of de letter A in de situatie en daarna op een lege plek, en het profiel komt daar recht onder op 1:50, met banden, opbouw, hoogtes,
  verkanting, maten, riool en nutstracé. Dit is een eerste versie: een weg van
  betonstraatstenen met trottoirbanden, eventueel met een trottoir van tegels, in een tekening in
  meters. Controleer de uitkomst altijd zelf. Kan de tool iets nog niet, dan zegt hij wat.
- **Diagnose** toont de hele tekst, met een schuifbalk als het venster te klein is. De nieuwste
  melding staat bovenaan.
- **Vervallen: Kantopsluitingen tekenen** bij Stijl van de BGT. Het resultaat was nog niet goed
  genoeg. Lijnen die al getekend zijn, blijven staan.

## v2026.53.3 — doorsneden, maatvoering en pipet verbeterd

- **Maatvoering houdt de nullen achteraan**: in een tekening in meters staat er nu 2.50 in plaats
  van 2.5. In millimeters blijft 2500 gewoon 2500.
- **Korte hulplijnen bij maten**: naast de maatlijn staat nu een kort streepje (2 mm aan elke kant,
  op papier) in plaats van een lijn tot aan het gemeten punt. Maten die al in de tekening staan,
  houden hun lange lijnen. Wilt u die ook kort: klik er een aan met de pipet, selecteer de maten,
  typ `DIMUPDATE`, sla de tekening op en open haar opnieuw.
- **Maten associatief of niet**: bij Maatvoering staat een vinkje **Associatief**. Uit (de standaard):
  een nieuwe maat blijft staan als u de lijn eronder verplaatst. Aan: hij beweegt mee. De plugin
  onthoudt uw keuze.
- **Pipet werkt ook op vullingen**: een klik in het grijs van een band of in een arcering raakte
  niets, dus de modus bleef staan. Nu gaat de tool ook dan naar de juiste modus en het object.
- **Symbolen kiezen is leesbaar**: bij lange namen toont de keuzelijst alleen het deel dat verschilt,
  zoals `130 150X250-D` in plaats van een afgekapte `SVH-KANTOPSLUITING_TROTTO...`.
- **Doorsnede met doorgetrokken lijn**: lagen voor doorsneden, symbolen en arceringen krijgen geen
  streepjeslijn meer, zoals de NLCS voorschrijft. Een trottoirband in een dwarsprofiel is dus strak.
- **Vulling van doorsnede-symbolen is lichtgrijs** (kleur 253) in plaats van de kleur van de laag.
  Lagen en symbolen die al in de tekening staan, worden goed gezet als u ze opnieuw gebruikt.
- **Zoeken naar een algemeen object** (hoogtelabel, hulplijn, peil) toont het nu bij uw huidige
  hoofdgroep en bij AL. Met **Volgende** springt u van de een naar de ander.
- **Symbolen bij een maat**: kiest u een object dat zelf geen symbolen heeft, zoals
  TROTTOIRBAND_130X150, dan stapt **Symbolen** over op het object erboven dat ze wel heeft.
- **Tekst en maatvoering in een doorsnede**: staat Elementcode op Doorsnede of Niet zichtbaar, dan
  kunt u gewoon tekst en maten plaatsen. Ze komen op de normale laag, zoals `-T25` of `-M`, want
  een `T25D` bestaat niet in de NLCS.
- **Maten niet meer te groot na heropenen**: in een tekening die was opgeslagen en weer geopend,
  kon een nieuwe maat 5x te groot zijn. Open CAD Studio gebruikte dan nog waarden van de vorige
  maatstijl. De plugin wist die nu.

## v2026.53.2 — luchtfoto van elk jaar, en alle tools in het lint

- **Nieuwe versienummers**: het nummer begint voortaan met de versie van Open CAD Studio waar
  de plugin voor is, hier 2026.53. Het laatste cijfer telt onze eigen versies. v0.35.0 was de
  eerste voor 2026.53, dus dit is de tweede.

- **Alle tools ook in het lint**, en het tabblad Tools opnieuw ingedeeld. Beide hebben dezelfde
  groepen: Ondergrond, Bewerken en Controleren. Op het tabblad staat bij elke tool in een paar
  woorden wat hij doet. De tekenknoppen (Geometrie, Symbolen en zo verder) staan niet meer in
  het lint, alleen nog op het tabblad Tekenen.
- **Diagnose opent een venster** met de tekst, die u daar kunt kopiëren.
- **Luchtfoto downloaden** (tab Tools): kies een gebied en de luchtfoto van PDOK komt op
  RD-coördinaten onder de tekening. Met pixels van 8 cm (tot 640 x 640 meter) of 25 cm (tot
  4 km²), en van elk jaar vanaf 2016; 8 cm is er vanaf 2021. De foto staat als bestand in de
  map `luchtfoto` naast de tekening, met het jaar in de naam. Stuur die map mee als u de
  tekening verstuurt.
- **Zien van wanneer de luchtfoto is**: de datum staat linksboven bij de foto in de tekening en
  op het tabblad Tools, zoals "29 april 2023". Van 2026 is alleen de laatste vliegdag van het
  gebied bekend; dan staat er "uiterlijk" voor.
- **Wisselen van jaar**: met de pijlen naast de datum, bij Luchtfoto op het tabblad Tools, komt
  dezelfde plek in een ander jaar in beeld, van 2016 tot nu. Een jaar dat u al bekeek, staat er meteen.
- **AHN-hoogtepunten zijn één object**: het kruisje en de hoogte zitten samen in één blok, met
  de hoogte als attribuut. Verplaatsen en verwijderen gaan dus in één keer.
- **Volledige perceelnummers**: bij Kadaster downloaden kiest u tussen verkort (D 3052) en
  volledig, met de kadastrale gemeente ervoor (HHG00 D 3052). Verkort is de standaard; de
  plugin onthoudt uw keuze.
- **Duidelijke melding als een gebied niet kan**: is het gebied te groot, of vraagt u bij het
  AHN te veel hoogtepunten, dan staat dat meteen in een rood kader onder de kaart.
- **Gebieden tot 4 km² downloaden**, eerst was dat 1 km². Vanaf 1 km² meldt het venster dat
  het enkele minuten kan duren.

## v0.35.0 — BGT, Kadaster, riolering en hoogtes downloaden

- **Kadaster downloaden** (tab Tools): perceelgrenzen, sectiegrenzen en perceelnummers,
  met een vinkje ook bebouwing, straatnamen en huisnummers. Bron: Kadaster via PDOK.
- **GWSW downloaden** (tab Tools): riolering in 2D of 3D. Bij elke put staat een
  verplaatsbare leader met putnummer en dekselhoogte, bij elke streng de BOB,
  stroomrichting, materiaal, diameter, strenglengte en verhang. De plugin zoekt zelf een
  plek waar de teksten leesbaar blijven. In 3D komen de buizen en putten erbij, op hoogte en
  met hun echte maat. Levert een gemeente geen rioolgegevens aan, dan zegt een venster dat.
  Bron: Stichting RIONED via PDOK.
- **Strengen gaan mee met de put**: verplaats een put uit het GWSW en de aangesloten buizen,
  BOB's, strenglengte, verhang en stroomrichting gaan mee, in 2D en in 3D. De BOB blijft
  gelijk; het verhang volgt uit de nieuwe lengte. Verschuift u het eind van een buis zelf of
  een put in 3D, dan werkt de plugin alles bij zodra u op Esc drukt. Eén keer ongedaan maken
  zet alles terug. Voor riolering die u eerder hebt gedownload, geldt dit niet.
- **AHN downloaden** (tab Tools): hoogtes op een vast raster, of alleen waar u klikt.
  Standaard uit de nieuwste versie die het gebied dekt; AHN1 tot en met AHN6 zijn te kiezen.
- **Kolken liggen langs de weg**: het symbool draait mee met de rand van de rijbaan of
  stoep. Ook in de BGT is een kolk nu het gewone kolksymbool van de riolering.
- **BGT downloaden** (tab Tools): zoek een plaats of adres, met aanvulling tijdens het
  typen, of klik op de kaart of luchtfoto, sleep
  het gebied op maat (tot 1 km²) en zet de bestaande topografie in RD-coördinaten in de
  tekening. Alles komt op NLCS-lagen met status Bestaand. Bomen, lichtmasten, putten en
  borden zijn NLCS-symbolen. Bron: PDOK.
- **BGT in NLCS-kleuren**: de lagen volgen de BGT-tabel van de NLCS. Asfalt, klinkers,
  groen, water en kunstwerken krijgen zo elk hun eigen laag, kleur en lijndikte.
- **Gevulde vlakken alleen als u dat wilt**: het vinkje staat uit. De plugin onthoudt uw
  keuze, ook na een herstart.
- **Stijl van de BGT** (tab Tools): kies per groep of onderdeel van de BGT een andere
  kleur, een stapje dunnere of dikkere lijn of een ander lijntype, en vervang symbolen door
  andere, ook eigen symbolen. Een beheerder bewaart de stijl voor het hele bedrijf. Daarna
  krijgt elke download die stijl. Ook straatnamen en huisnummers stelt u hier in; teksten en
  symbolen volgen de schaal. Met **Wijs aan** klikt u een object in de tekening en staat het
  juiste onderdeel meteen klaar.
- **Uitleg bij lijndikte**: overal waar u een lijndikte kiest, staat nu dat de NLCS hooguit
  1 stapje dunner of dikker toestaat.
- **Status wijzigen**: u kiest nu eerst van welke naar welke status, en selecteert daarna de
  objecten. De vorige keuze staat klaar.
- **Vlakken van de BGT op functie**: gevulde vlakken van wegen staan op de laag van hun
  functie, zoals rijweg, drempel, parkeerplaats, voetpad, inrit of berm. De lijnen blijven op
  de laag van het materiaal. Alles staat op ByLayer, en de vulkleur kiest u bij Stijl.
- **Na het kiezen van een gebied gaat alles vanzelf**: de BGT komt meteen in de tekening en
  het gebied komt ruim in beeld.
- **Gebied kiezen in de tekening**: selecteer bij BGT downloaden een rechthoek die u al
  getekend hebt, of wijs met twee klikken een venster aan. De tekening moet dan op
  RD-coördinaten staan.
- **Tekenblad in een layout**: op het papier van een layout komen symbolen en tekenbladen 1 op 1,
  zonder schaalfactor. In Model en in een viewport blijft de schaal gelden.
- **Kantopsluitingen uit de BGT**: de knop Kantopsluitingen tekenen bij Stijl van de BGT zet
  de voorkant van de band tussen een trottoir en een rijweg, drempel, parkeervak, fietspad,
  groen of erf, en tussen een fietspad en een parkeervak.
  De BGT kent zelf geen banden, dus het is een aanname; de laag wordt niet geplot. Een BGT
  uit een oudere versie moet u opnieuw downloaden.
- **Gevulde vlakken aan of uit**: een vinkje bij Stijl van de BGT bevriest de vlakken in de
  tekening of laat ze weer zien.
- **Lijntype kiezen uit getekende lijnen**: een klik op het lijntype opent een breder
  venster. Elke lijn staat er getekend, met de naam klein ernaast. U kunt zoeken en
  bladeren; de lijntypen van de eigen hoofdgroep staan vooraan. Lijntypen voor
  vervallen objecten staan er alleen als de status Vervallen is.
- **Objectenboom duidelijker**: elk niveau springt verder in en heeft een gekleurd
  streepje: groen voor het hoofdobject, mosterdgeel voor de subobjecten, steeds een tint
  lichter naarmate u dieper zit. De regels zijn lager, dus er passen er meer in beeld.
- **Voorbeelden van lijntypen verbeterd**: vervallen lijnen toonden een kruisje, dat is
  nu `//`, zoals in de NLCS. De lijnen in de tekening waren al goed.

## v0.34.1 — Paneel opent weer vanzelf

- **Het paneel opent weer vanzelf** bij het starten van Open CAD Studio. Dat lukte
  sinds Open CAD Studio 2026.53 niet altijd.

## v0.34.0 — Status wijzigen en meer ruimte in het paneel

- **De pipet heeft een nieuw icoon**, dat meer op een pipet lijkt.
- **Status wijzigen** (tab Tools): zet objecten over van bijvoorbeeld Nieuw naar
  Bestaand, of van Bestaand naar Vervallen voor een opbreektekening. De lagen en de
  symbolen gaan mee: een nieuwe boom wordt een bestaande boom. Klik op de
  knop, selecteer de objecten, druk op Enter en kies de nieuwe status. U ziet vooraf
  hoeveel objecten het zijn. Terug naar Nieuw kan niet, wel ongedaan maken.
- **Meer ruimte in het paneel**: de objectenboom vult de vrije hoogte en houdt het
  gekozen object in beeld. De tekenknoppen zijn kleiner; houd de muis erboven voor
  de naam. Een klik op het kopje Eigenschappen klapt het dicht, de laagnaam eronder
  blijft staan.
- **Kleur wijzigen met een klik op het kleurvakje** onder Eigenschappen. Er opent een
  klein palet; een andere kleur kan ook. Houd de muis op het vakje voor het nummer.
- **Voorbeeld van de lijn** voor elke naam in de lijst met lijntypen.
- **Eigen icoon** voor het paneel in de zijbalk.
- **Voor Open CAD Studio 2026.53.** Deze versie werkt niet in 2026.52 of ouder.

## v0.33.0 — Taluds, bedrijfsmap en eigen symbolen

- **Publieke identiteit bijgewerkt naar Open NLCS Studio B.V.**: README,
  licentie en pluginauteurschap noemen nu Open NLCS Studio B.V.
  (handelsnaam van Groet Infra B.V.). De plugin-id en repo-naam blijven
  ongewijzigd.
- **Eigen object verwijderen** heeft een eigen knop, "− Eigen". Die verschijnt
  als u in de boom een eigen object kiest. Na een bevestiging verdwijnt het
  object uit de boom, met de lege lagen ervan in de open tekening. Lagen waarop
  getekend is blijven staan.
- **Eigen symbolen toevoegen** kan nu met een knop, "+ Eigen" naast "Invoegen",
  in de modus Symbolen. U kiest een DWG-bestand en het symbool staat bij het
  gekozen object, alleen bij de status en elementcode waarin u het toevoegde. De naam begint vanzelf zoals de NLCS dat doet,
  bijvoorbeeld `SAL-AANKLEDING_`. Met "−" ernaast haalt u het weer weg; het bestand blijft
  bewaard in de map `symbolen/verwijderd`.
- **Bedrijfsmap**: eigen objecten en symbolen kunnen voor het hele bedrijf gelden.
  Ze staan bij iedereen in de lijst met `[bedrijf]` erachter, en alleen wie in de
  map mag schrijven kan ze toevoegen of verwijderen. Het mag een netwerkmap zijn,
  of een map die SharePoint, OneDrive of Nextcloud synchroniseert. Is de map niet
  bereikbaar, dan geldt de laatste kopie.
- **Kleur, lijndikte en lijntype voor het hele bedrijf**: een beheerder legt een
  laag vast met "Vastleggen voor het bedrijf..." onder Eigenschappen. Vast betekent
  dat niemand kan afwijken; bij standaard mag dat wel.
- **Taluds tekenen** (tab Tools): kies de afstand tussen de taludlijnen (standaard
  1 meter), klik de kruin en klik de teen. De lange en korte lijnen komen als één
  blok op `...-GW-TALUD-S`, met de lijnen zelf op de NLCS-lagen
  `TALUDARCERING_LANG` en `TALUDARCERING_KORT`. Liggen kruin en teen op hoogte, dan
  worden het 3D-polylijnen van hoog naar laag. Ook in een U-vorm kruisen de lijnen
  elkaar, de kruin en de teen niet.
- **Taluds bijwerken**: kruin of teen gewijzigd? Dubbelklik op het talud, of kies
  "NLCS talud bijwerken" met de rechtermuisknop. "Alles bijwerken" in de tab Tools
  doet alle taluds in de tekening.
- **Het paneel heeft tabbladen**: het tekenen staat in "Tekenen". De instellingen
  hebben een eigen tab rechts; het tandwiel is daarmee vervallen.

## v0.32.0 — Pipet, match, eigen subobjecten en algemene objecten

- **27 objecten die ontbraken staan nu in de boom**, zoals HULPLIJN, HARTLIJN,
  PEIL, NAP, GRENS en DETAIL1 t/m 5. Elke hoofdgroep heeft onderaan een tak
  "Algemene objecten". De laag krijgt de hoofdgroep waar u het object kiest:
  onder VH wordt het `N-WE-VH-HULPLIJN-G`, onder RI `N-WE-RI-HULPLIJN-G`.
- **Objecten onder AL (Algemeen) werken nu gewoon**: LEGENDA wordt vanzelf
  `X-XX-AL-LEGENDA-G`, zoals de NLCS voorschrijft. Eerst volgde een foutmelding.
  Uw eigen status en vakdiscipline blijven staan voor het volgende object.
- **Lijndikte en lijntype wijzigen** kan nu ook, onder Eigenschappen. Bij
  lijndikte kiest u een stap dunner of dikker; meer staat de NLCS niet toe. Bij
  lijntype kiest u uit alle NLCS-lijntypen, met een zoekveld. De standaard staat
  bovenaan met "(NLCS)" erachter.
- **Een wijziging werkt meteen door** op de laag in de open tekening, ook bij
  kleur en bij "Terug naar NLCS-standaard". Eerst gold die alleen voor nieuwe
  lagen.
- **Zoeken** op bijvoorbeeld "hulplijn" toont het algemene object alleen bij de
  hoofdgroep van het laatst gekozen object.
- **Meteen tekenen na het starten**: de tool staat in Geometrie met AL >
  AANKLEDING gekozen. De laag `X-XX-AL-AANKLEDING-G` ontstaat bij het eerste
  tekencommando.
- **De tekenknoppen van Open CAD Studio zelf volgen nu altijd het gekozen
  object**, ook de varianten zoals cirkel met 2 punten, boog met 3 punten,
  gedraaide rechthoek en polygoon. Tekst en maatvoering komen op de eigen laag
  van het object.
- **Actief dwingt de NLCS af**: is er geen NLCS-laag mogelijk, bijvoorbeeld een
  arcering op een object zonder arcering, dan stopt het commando met een uitleg.
  Zet Actief uit om vrij te tekenen. De tekst bij de knop en een melding bij het
  omzetten leggen dit uit.
- **Wel of niet plotten** met een printerknop onder Eigenschappen, zoals in het
  lagenvenster van Open CAD Studio. Met het rode kruisje blijft de laag zichtbaar
  op het scherm, maar komt hij niet op de plot. HULPLIJN plot standaard niet. Uw
  keuze geldt ook voor nieuwe tekeningen.
- **Bovenste rij uitgelijnd met de modusknoppen**: Sub staat boven Symbolen, pipet
  en match staan boven Arcering en Vlakvulling, even groot als Actief.
- **Status X wordt geweigerd buiten AL**, zoals de NLCS voorschrijft. Eerst kon
  een laag als `X-WE-GR-BEPLANTING-G` ontstaan.
- **De getoonde laagnaam klopt in elke modus**: bij Symbool staat er nu de
  symboollaag (S), bij Arcering de arceringslaag (A).
- **Duidelijke labels** onder Eigenschappen: Lijndikte, Kleur en Lijntype in plaats
  van lw, co en lt.
- **Grijze takken klappen vanzelf dicht** als u van modus wisselt, bijvoorbeeld AL
  bij Arcering. Takken waar wel iets bruikbaars onder zit, blijven open.
- **Wijzigingen uit het lagenvenster van Open CAD Studio** staan nu ook in het
  paneel: kleur, lijndikte, lijntype en plotten. Het paneel leest de laag opnieuw
  als u een modus of object kiest of begint te tekenen.
- **Waarschuwing bij een lijndikte die niet mag**: is een laag twee stappen of meer
  dikker of dunner dan de NLCS-standaard, dan staat dat in rood onder
  Eigenschappen, met de dikte die nog wel mag. Tekenen kan gewoon doorgaan.
- **De pipet werkt**: klik een object in de tekening en de tool neemt laag,
  modus, object en instellingen over (schaal, tekst- en maatstijl, symbool,
  arcering, vulkleur). Daarna tekent u op dezelfde manier verder. De objectenboom
  toont dan alleen het pad naar dat object; met de bovenste rij of een zoekwoord
  krijgt u de hele boom terug.
- **De matchknop werkt**: zet de laag en instellingen van de tool op objecten die
  u selecteert. Alleen objecten die bij de modus passen veranderen. Symbolen
  houden hun eigen object en krijgen de gekozen status: bij Vervallen komt de
  V-versie van het symbool ervoor in de plaats, op de V-laag.
- **Rustiger iconen voor pipet, match en instellingen**, uit Open CAD Studio zelf.
  Alleen de zes modusknoppen vallen nu nog op.
- **Eigen subobjecten**: met "+ Eigen" naast Volgende voegt u een niveau toe onder
  het gekozen object, bijvoorbeeld 250 onder TROTTOIRBAND_130X150. Kleur,
  lijndikte, lijntype en symbolen komen van het object erboven. In de boom staat er
  [eigen] achter. De pipet voegt zo'n onbekend subobject zelf toe, bijvoorbeeld uit
  een tekening die met een ander pakket is gemaakt.
- **Ongedaan maken blijft ongedaan**: na "Terug naar NLCS-standaard" en "u" voerde
  een extra Enter de knop opnieuw uit. Knoppen die alleen iets instellen, worden
  niet meer door Enter herhaald.
- **Een opengeklapte tak kan altijd dicht**, ook als er voor de gekozen modus
  niets bruikbaars onder zit.

## v0.31.0 — Terug naar een permanente objectenboom, grijze n.v.t.-rijen, icoonknoppen

- **De vaste objectenboom is TERUG** (na één versie popup-werken): één
  permanente, altijd zichtbare boom met schuifbalk direct in het paneel,
  met de zes modusknoppen als simpele schakelaars erboven — naar de
  schets van de gebruiker (2026-12-24). Een object kiezen laat de boom
  gewoon staan op zijn plek ("ik wil ook niet meer dat
  als je dubbelklikt de rest van de boom uit gaat"); de inklap-staat en
  de laatst-aangeklikte rij blijven bewaard, ook als u tussentijds het
  instellingenscherm opent of het paneel sluit en heropent.
- **Onbruikbare rijen zijn grijs in plaats van verborgen of "(n.v.t.)"**:
  in een actieve modus staat de hele boom er nog, maar objecten zonder
  die variant (en takken waaronder niets bruikbaars zit) zijn grijs en
  niet aanklikbaar; een tak met minstens één bruikbaar object blijft
  altijd doorklikbaar. Daarmee is de "Toon objecten met (n.v.t.)"-
  checkbox afgeschaft (gecheckt tegen de echte plugin-API-bron: rijen
  kunnen per-rij worden uitgeschakeld via `list_row_id`, API v78).
- **Zoeken met "Volgende"-knop**: één gedeeld "Zoek object"-veld boven
  de boom filtert live terwijl u typt, en de eerste treffer krijgt
  meteen focus; de knop "Volgende" ernaast stapt door de treffers
  (cyclisch, na de laatste weer terug naar de eerste). Dit is de bewuste
  benadering van "Enter loopt door de treffers": dit dialoog-API heeft
  géén Enter-toets-event op een tekstveld (gecheckt tegen de gepinde
  bron).
- **De zes modusknoppen zijn iconen geworden** (zelfgetekend, in dezelfde
  stijl als het tandwiel): OCS-pline, insert-block, hatch, hatch met
  grijze vulling, linear dimension en tekst. Hover toont de titel van de
  knop als tooltip, en de actieve modus krijgt een blauw gemarkeerde
  icoonvariant (OCS' eigen "Studio Dark"-accentkleur `#3EA6FF`, niet
  langer een zelfbedachte groene kleur — zie hieronder). De knoppen
  versturen dezelfde commando's als voorheen, dus de lintgroep "Tekenen"
  blijft ook ongewijzigd werken.
- **Instellingen met tabbladen, eenheden erbij**: het modale
  "NLCS Instellingen"-venster heeft nu echte tabbladen — tab
  "Vakdisciplines" (de bestaande hoofdgroep-configuratie, ongewijzigd)
  en tab "Eenheden" met de meter/millimeter-keuze (INSUNITS), verhuisd
  vanuit het hoofdpaneel. Er is ruimte voor een derde tab voor toekomstige
  instellingingen.
- **Eigenschappen-balk: ACTIEF + twee plaatsjes.** De schakelaar
  "ACTIEF" (was "Aut. meesturen", zelfde werking): aan = de tool zet
  altijd de laag van het gekozen object actief (groen stipje), uit = u
  kiest zelf de laag (rood stipje). Daarnaast twee uitgeschakelde
  icoonknoppen als plaatsje voor wat er straks bijkomt: een "pipet"
  (eigenschappen van een getekend object uitlezen) en "match
  properties" (eigenschappen naar een ander object overzetten) — de
  tooltips leggen uit wat ze gaan doen.
- *Bekende onzekere punten voor de echte host* (zelfde categorie als het
  tandwiel-icoon eerder): of zes icoonknoppen precies gelijk uitvallen
  (ImageButton heeft geen breedte-veld in dit API), en of het
  kleurstipje goed leest — beide zijn bewust gebenchmarked en moeten op
  een echte schermafbeelding gecontroleerd worden.
- **Achtste ronde (2026-12-24, op twee nieuwe echte schermafdrukken):**
  - **Terug naar één kolom**: de linker- en middenkolom naast elkaar zijn
    weg — alles staat nu onder elkaar, zoals de schets altijd al toonde.
  - **OCS' eigen blauwtint** (`#3EA6FF`, "Studio Dark"-accentkleur uit
    de echte OCS-hostbron) vervangt de zelfbedachte groene kleur overal
    in de UI — op de ACTIEF-schakelaar na, die blijft bewust groen/rood.
  - **Status is een pulldown** (`Choice`) geworden, niet langer
    aanvinkpunten (`RadioGroup`).
  - **Het zoekfilter slaat modus-ongeschikte treffers over**: zoeken
    tijdens bijv. Arcering laat geen objecten meer zien die wél op naam
    matchen maar grijs staan omdat ze die modus niet ondersteunen.
  - **Het tandwiel deelt nu een rij met Status/Sub** in plaats van zijn
    eigen volle rij, en Vakdiscipline/Elementcode/Schaal staan weer op
    één rij (een eerder mislukte aanpak, nu met de volle breedte van de
    ene kolom opnieuw geprobeerd) — samen om het blok boven de
    objectboom korter te maken, zodat de boom niet meer hoeft te
    scrollen.
  - **Geometrie markeert zich nu ook blauw** als actieve modus, net als
    de andere vijf — vroeger tekende Geometrie bijna altijd meteen (de
    knop was een 1-klik-snelkoppeling), waardoor de highlight nooit
    zichtbaar werd. Dat kost de 1-klik-snelkoppeling: Geometrie wacht nu
    net als Arcering op een boomkeuze (zie de negende ronde hieronder
    voor hoe u daarna tekent).
- **Negende ronde (2026-12-24):**
  - **De boom blijft altijd volledig zichtbaar.** Na het kiezen van een
    object verdwijnen de andere objecten niet meer uit de boom.
  - **Paneel lager gemaakt** om scrollen te voorkomen: lege ruimte boven
    Eigenschappen weg, objectenboom korter, iconen iets kleiner. Bij Symbolen,
    Arcering en Vlakvulling staat een kleiner voorbeeld nu naast de keuzelijst
    en startknop; bij Tekst en Maatvoering is het voorbeeld weg.
  - **Symbolen: dropdown** in plaats van een scrollijst, net als bij Arcering.
  - **Arcering en Vlakvulling starten direct**: klik in de contour en druk op
    Enter. Het Hatch-venster van Open CAD Studio blijft alleen weg zolang dit
    commando loopt.
  - **Actief/Inactief** is een losse knop geworden, rechtsboven naast het
    tandwiel.
  - **Symbolen krijgen de juiste schaal**, volgens de NLCS zelf. Symbolen op
    `-SO` hebben een vaste maat op papier: 0,2 bij 1:200 (was 5). Alle andere
    symbolen zijn op ware grootte getekend en worden niet meer vergroot.
  - **Arceringen krijgen dezelfde schaal**: `-SO` 0,2 bij 1:200 en 0,1 bij
    1:100. Patronen zonder `-SO`, zoals `AVH-TEGEL_300X300_BLOK`, zijn op ware
    grootte (tegels van 30 cm) en houden schaal 1.
  - **Laagnaam in kleur**: onder Eigenschappen heeft elk deel van de laagnaam
    (status, discipline, hoofdgroep, object, element) een eigen kleur, dezelfde
    als op de website.
  - **Nieuwe iconen in de huisstijl van www.nlcstool.nl**: groene tegels met
    gele lijnen en witte greeppunten, in het paneel en in het lint. De gekozen
    tekenknop is geel. Het N-logo opent het paneel, en het instellingenvenster
    heeft een kop met logo en versie.
  - **Kleurvakje bij Eigenschappen**: naast het kleurnummer staat altijd een
    vakje met de kleur van de laag, standaard of gewijzigd.
  - **Zoeken op symboolnaam**: in de Symbool-modus vindt het zoekveld nu ook
    de namen van de symbolen zelf, bijvoorbeeld bord "A01" of "A01 050". Kiest u
    daarna het object, dan staan de passende symbolen bovenaan in de lijst.
  - **Het paneel opent vanzelf** als Open CAD Studio start.
  - **Startknoppen** ("Start TEXT", "Start HATCH", "Symbool invoegen" enz.)
    zijn blauw als u kunt starten en grijs als er nog iets ontbreekt.
  - **Kleur in Eigenschappen**: volgens de standaard een rustige knop "Kleur
    wijzigen"; aangepast de blauwe kiezer, AANGEPAST en de herstelknop.
  - **Schaal staat nu vóór Elementcode**, het Sub-veld is smal en de pipet en
    "eigenschappen uitlezen" (nog zonder functie) staan ernaast. De boom is
    daardoor iets langer.
  - **Tekst vraagt geen draaihoek meer**: klik het punt en typ (hoek 0).
  - **Tekst: "Achtergrond maskeren"**. Start MTEXT in plaats van TEXT en
    zet bij het plaatsen een vlak in de achtergrondkleur achter de tekst.
  - **Vlakvulling-knoppen** bleven verborgen nadat een andere modus actief
    was geweest; hersteld.
  - **Geometrie staat bij het openen meteen aan**, met de knoppen Line, Pline,
    Circle en Arc in beeld.
  - **Eén klik kiest een object én klapt de tak open**; nog een klik klapt
    hem weer dicht. Dubbelklikken hoeft niet meer.
  - **Kiezen maakt nog geen laag aan**; dat gebeurt zodra u gaat tekenen.
  - **Knoppen Line, Pline, Circle en Arc onder de boom** in
    Geometrie-modus, met de iconen van Open CAD Studio zelf. Ze starten het
    commando op de laag van het gekozen object (of op uw eigen laag als
    ACTIEF uit staat).
  - **Testfout opgelost:** `test-install` zette bij elke run de zichtbare
    hoofdgroepen van Wegenbouw op "Alles aan" in uw eigen instellingen.

## v0.30.0 — Paneel-herindeling ronde 2+3, popup-boom, kleur wijzigen

- **De vaste objectenboom is vervangen door zes boom-popups, één per
  modusknop** (Geometrie/Symbolen/Arcering/Vlakvulling/Tekst/Maatvoering),
  precies de InfraCAD-achtige werkwijze uit
  [HakanSeven12/OpenCADStudio#5262](https://github.com/HakanSeven12/OpenCADStudio/issues/5262)
  (2026-12-22, opgelost met de nieuwe `DialogControl::Popup` uit
  plugin-API v79). Klik op een modusknop → de popup opent met die modus'
  eigen gefilterde boom; kies een object → de laag wordt aangemaakt, het
  tekencommando of de sub-UI start, en de popup klapt vanzelf dicht. Een
  hoofdgroep-rij aanklikken klapt alleen uit/in en laat de popup open.
- **Het paneel wordt er een stuk compacter door**: de permanent zichtbare
  lijst van 220 px hoog valt weg; de "NLCS-objecten"-pagina toont alleen
  nog de sub-UI van de actieve modus (symboolvoorbeeld, arceringen,
  vulkleur, tekst of maatvoering). Het label bovenin ("NLCS 5.2 — Modus:
  ...") blijft de doorlopende aanwijzing welke modus actief is; de
  modusknop zelf heeft geen blijvend "actief"-uiterlijk meer.
- **"Toon objecten met (n.v.t.)"** staat nu in elke popup onder de boom
  (zes checkboxen, zelfde gedeelde stand).
- **De lintgroep "Tekenen" werkt ongewijzigd**: de zes gereedschappen daar
  activeren dezelfde modus buiten het paneel om.
- **Kleur wijzigen + afwijking zien in de Eigenschappen-balk.** Een
  kleurkiezer, een "AANGEPAST"-indicator en een "Terug naar
  NLCS-standaard"-knop, als UI op het bestaande override-mechanisme
  (`nlcs_core::overrides`). Verborgen in Vlakvulling-modus (die zet de
  vulkleur, niet de contourkleur).
- **Paneel-herindeling, ronde 2 t/m 4** (naar aanleiding van echte
  schermafdrukken, telkens bijgesteld): smallere modusknoppen, de
  middenkolom breder en meer naar links, Status/Elementcode/Schaal/
  Vakdiscipline op een vaste plek (elk op een eigen regel — drie labels op
  één rij bleken zonder tussenruimte aan elkaar te plakken), "Zoek object"
  direct boven "Object", de Vakdisciplines-config verhuisd naar een los
  "NLCS Instellingen"-scherm (opent via een knop, geen eigen tab meer in
  het hoofdpaneel), lange labels ingekort met de volledige tekst als
  tooltip, en een layout-bugfix (de linkerkolom werd verticaal gecentreerd
  i.p.v. bovenaan uitgelijnd).
- **HATCH-preset voor Arcering: nu ook HPSCALE.** Naast het patroon
  (`HPNAME`, al sinds eerder) zet Arcering nu ook de NLCS-schaal van het
  gekozen patroon (`HPSCALE`) vóór HATCH start — zelfde val-terug-patroon
  naar `SETVAR` voor oudere hosts
  ([HakanSeven12/OpenCADStudio#5263](https://github.com/HakanSeven12/OpenCADStudio/issues/5263)).
- **Kleurvlakjes bij Status/Discipline/Element geprobeerd en weer
  teruggedraaid.** Op een echte schermafdruk bleken de losse kleurvlakjes
  (merkpalet van nlcstool.nl) zichtbaar los van hun label te zweven — deze
  API heeft geen manier om een kleurindicator echt aan een stuk tekst te
  hechten. Geen vervolg hierop zonder een andere, beter passende aanpak.
- **NLCS.SHX ontbreekt bij het openen van een tekening — uitgezocht, geen
  pluginbug.** Dit is een gat in de upstream NLCS-brondata zelf (zie
  `DEVELOPMENT_CONTEXT.md` voor het volledige onderzoek en
  [nl-digigo/NLCS#980](https://github.com/nl-digigo/NLCS/issues/980)).

## v0.29.0 — Lettertypen in de Symbolen-preview

- **Bugfix: tekst en attribuutwaarden in de Symbolen-preview.** De preview
  wist niet waar hij lettertypen moest zoeken, dus tekst met een
  niet-standaard lettertype (zoals de officiële NLCS-ISO/NLCS-RVV-fonts)
  bleef onzichtbaar. De preview zoekt nu in de NLCS-fontmap van Open CAD
  Studio zelf én in de standaard systeem-lettertypemappen (Windows/macOS/
  Linux).
- **Bewust geen Arial/Calibri/simplex.shx meegebundeld.** Die zijn
  eigendom van Microsoft respectievelijk Autodesk en mogen niet zomaar in
  een publieke open-source release zitten. Staan ze al (legitiem) op de
  machine van de gebruiker, dan worden ze via de systeem-fontmappen alsnog
  gevonden — er wordt alleen niets van bijgekopieerd of verspreid.

## v0.28.0 — RVV-verkeersbordenbibliotheek verwijderd

- **De eigen RVV-verkeersbordenbibliotheek (`data/eigen/rvv_borden/`,
  inclusief `RVV_borden.dwg` en `catalog.csv`) is verwijderd.** Bij nader
  inzien bleek dit geen eigen tekenwerk te zijn maar een bibliotheek van
  een derde partij, met mogelijk auteursrecht erop. Deze stond sinds
  2026-12-13 in de repository. De geschiedenis is herschreven zodat het
  bestand ook niet meer terug te vinden is in oudere commits/tags.
- Dit was uitsluitend Fase-1-infrastructuur in `nlcs_core`/`nlcs-zoek` (de
  `--symbolen`-zoekopdracht liet "eigen bibliotheek"-treffers zien); de
  echte Open CAD Studio-plugin gebruikte deze bibliotheek nog niet, dus dit
  heeft geen gevolgen voor de huidige plugin-functionaliteit.
- Het `data/eigen/`-mechanisme zelf (een generieke plek voor projecteigen
  symboolbibliotheken, los van de NLCS-submodule) blijft bestaan voor een
  toekomstige, schone vervanging.

## v0.27.0 — Werkt weer met Open CAD Studio v2026.52

- **Compatibiliteit hersteld met Open CAD Studio v2026.52.** Na een update
  van Open CAD Studio weigerde de host de plugin te laden: v2026.52 voegde
  een extra compatibiliteitscontrole toe (een "wire schema"-vingerafdruk,
  los van het API-versienummer) die de vorige build (gebouwd tegen v2026.51)
  niet meer doorkomt. De plugin is herbouwd tegen v2026.52 (API-versie 81)
  om dit op te lossen. Zie `docs/opencad/API-VERSIE-2026.52.md` voor het
  volledige onderzoek.
- **Geen functionele wijzigingen.** Dit is uitsluitend een herpin/herbouw
  tegen de nieuwe hostversie; er is geen eigen Rust-code aangepast. Alle 112
  automatische tests slagen en de build is clippy-schoon.
- **Nog niet getest in een echte v2026.52-sessie.** Deze build is geverifieerd
  met `cargo build`/`cargo test`/`cargo clippy`, maar nog niet interactief in
  een draaiende Open CAD Studio v2026.52. Als je deze versie installeert en
  iets niet werkt, meld dat alsjeblieft via de issues.
- Deze build **vereist Open CAD Studio v2026.52 of nieuwer** en laadt niet
  meer op v2026.51 of ouder (de wire-schema-controle werkt beide kanten op).

## v0.26.0 — Officiële release en automatische NLCS-bibliotheek

- **Officiële release:** de plugin is nu via GitHub Releases te downloaden voor
  Windows, Linux en macOS. Open CAD Studio → **PLUGINS** (Plugin Manager) →
  zoek `groetg/Open-NLCS-Studio` → installeer de nieuwste release.
- **Bibliotheek wordt vanzelf geïnstalleerd:** de Officiële NLCS-bibliotheek
  (symbolen, arceringen en lettertypen, samen ±560 MB) is te groot voor het
  pluginbestand. De release bevat daarom een apart archief
  `open-nlcs-studio-library.tar.gz`. Bij de eerste start nadat de plugin is
  geïnstalleerd, downloadt en installeert Open NLCS Studio die bibliotheek op
  de achtergrond naar de juiste mappen op Windows en Linux. Het NLCS-paneel
  blijft intussen bruikbaar.
- **Eenmalig en herkenbaar:** na een geslaagde installatie onthoudt de plugin
  welke NLCS-dataversie is geïnstalleerd, zodat een volgende start of update
  niet opnieuw downloadt. Een bestaande handmatige/testinstallatie wordt
  herkend en niet overschreven met een extra download.

## v0.25.0 — Vlakvulling

- **Vlakvulling werkt nu:** de knop (■) is niet langer uitgegrijsd. Kies de
  modus **Vlakvulling** en een object; dan hoort daarbij een eigen vulkleurlaag
  met element `V`, bijvoorbeeld `B-WE-OG-WEG-V` (status Bestaand) of
  `N-WE-OG-WEG-V` (Nieuw). De laag wordt aangemaakt, actief gezet en de
  vulkleur komt letterlijk uit de NLCS 5.2-objecttabel (`kl_b_v`, `kl_n_v`,
  `kl_t_v` of `kl_v_v`): RGB zoals `254,254,254` voor WEG Bestaand, of een
  ACI-index zoals `253` voor WEG Nieuw. De plugin gebruikt geen `255,255,255`.
- **NLCS-kleur of eigen kleur:** het palette heeft een keuze **NLCS-kleur** /
  **Eigen kleur**. Alleen bij Eigen kleur verschijnt een kleurenpalet; het
  start op de NLCS-vulkleur van het object. Een gekozen eigen kleur blijft
  bewaard zolang het paneel open is en wordt op de `-V`-laag gezet. ByLayer
  en ByBlock zijn geen geldige vulkleur en laten de keuze staan. Zonder eigen
  kleur valt de plugin terug op de NLCS-kleur.
- **Start HATCH tekent de vulling:** het palette noemt de laag en de vulkleur
  (bijvoorbeeld `B-WE-OG-WEG-V — NLCS-vulkleur RGB 254,254,254`). **Start
  HATCH** zet `HPNAME=SOLID` (op Open CAD Studio v2026.51 via
  `SETVAR HPNAME SOLID`) en start daarna de native `HATCH`. Klik de gesloten
  contour aan; de hatch staat op ByLayer, zodat de vulkleur uit de `-V`-laag
  komt. `SOLID` is een HATCH-patroon, geen apart tekenobject.
- **Arcering blijft apart:** `A` (arcering) en `V` (vlakvulling) zijn twee
  modi en twee lagen. Deze vulling is alleen een effen vulkleur (SOLID-hatch).
- **Afstemming met de NLCS:** geen enkele NLCS 5.2-objecttabelrij heeft
  elementcode `V` en de officiële laagnaamgeving voor vulling is nog open
  (`nl-digigo/NLCS#977`). De laagnaam `...-V` en de kleurkeuze zijn daarom een
  gekozen implementatie, geen door DigiGo bevestigde norm.

## v0.24.9 — Hatch-preview bij Arcering

- **Voorbeeld van het gekozen NLCS-patroon:** in de modus Arcering toont het
  palette nu een klein voorbeeldvak van het geselecteerde patroon, zodat je
  vooraf ziet of je bijvoorbeeld asfalt of beton kiest. Het voorbeeld wordt
  opgebouwd uit het echte `.pat`-bestand (lijnen, streepjes en stippen die
  HATCH ook gebruikt) en past zich aan de patroonschaal aan.
- **Compacte patroonkeuze:** de hoge lijst met patronen is vervangen door een
  uitklapkeuze met hetzelfde label; daardoor blijft het palette zonder
  scrollbalk passen. Het voorbeeld staat onder de arcering-info en boven de
  keuze.

## v0.24.8 — Arcering gebruikt echt het gekozen NLCS-patroon

- **HPNAME werkt ook op Open CAD Studio v2026.51:** die versie kent nog geen
  HPNAME via de plugin-API, waardoor HATCH met het oude of standaardpatroon
  startte in plaats van het gekozen NLCS-patroon (bijvoorbeeld asfalt).
  De plugin zet HPNAME nu via de opdrachtregel (`SETVAR HPNAME ...`) voordat
  HATCH start. Nieuwere hosts blijven de directe API-route gebruiken.
- **Werktekst aangepast:** de Start HATCH-uitleg belooft nu het gekozen
  patroon; de oude melding over zelf kiezen in het Hatch-paneel is vervallen.

## v0.24.7 — Vlakvulling tijdelijk uitgegrijsd

- **Vlakvulling-knop niet meer in te drukken:** de knop (■) blijft op zijn
  plek in de modusrij staan, maar is uitgegrijsd. Zweef je eroverheen, dan
  zegt de uitleg: "Vlakvulling — hier wordt nog aan gewerkt." De knop in het
  lint blijft zichtbaar; Open CAD Studio kent voor lintknoppen nog geen
  uitgegrijsde toestand. Aanklikken activeert de modus niet en geeft dezelfde
  melding.
- **Arcering blijft gewoon beschikbaar:** die modus (▨) is sinds v0.21.0
  ingebouwd en niet aangepast.

## v0.24.6 — Cursieve tekst en compactere Tekst-indeling

- **Cursief vinkje bij Tekst:** naast de teksthoogte staat nu een selectievakje
  `Cursief`. Aan betekent dat de plugin de cursieve tekststijl maakt en actief
  maakt, met `_ITALIC` in de naam volgens InfraDesign: bijvoorbeeld
  `NLCS-ISO-M200-T25_ITALIC` (15° schuin, NLCS-ISO-lettertype, dezelfde vaste
  hoogte als de rechte stijl). Uit gebruikt weer `NLCS-ISO-M200-T25`.
- **Geen scrollbalk meer in het palette:** de Tekst-bediening staat compacter
  (Cursief naast de stijlinfo, Start TEXT naast de hoogtekeuze) en de
  objectenboom is 20 px korter (220 px), zodat de knoppen onderin binnen het
  palette passen.

## v0.24.5 — Teksthoogtes en tekststijl zoals InfraDesign

- **Tekst werkt nu als Maatvoering:** de knop Tekst opent de modus met de vijf
  teksthoogtes van InfraDesign: 1,8 mm (bijschrift bestaand, peilmaat,
  schaal), 2,5 mm (bijschrift nieuw, peilmaat, schaal), 3,5 mm
  (NAP-aanduiding), 5,0 mm (onderschrift, titel, geografie) en 7,0 mm
  (speciale doeleinden). Standaard staat 2,5 mm; Start TEXT start pas na
  het kiezen van een object.
- **Objectgebonden tekstlaag:** het gekozen object krijgt de tekst op zijn
  eigen NLCS-laag met het bijbehorende T-element, bijvoorbeeld
  `N-WE-VH-MATERIAALGRENS-T25` of `...-T35`. De generieke ZZ `(T...)`-
  markering levert alleen de laag- en stijleigenschappen. Zonder gekozen
  object is Start TEXT geblokkeerd, dus er komt geen algemene
  `N-WE-ZZ-(T2.5)-T25`-laag meer.
- **Uitgebreide NLCS-tekststijl:** de plugin maakt en activeert stijlen als
  `NLCS-ISO-M200-T25` (dus met schaal en hoogte in de naam, zoals
  InfraDesign): `-T18`, `-T25`, `-T35`, `-T50` of `-T70`; voor mm-tekeningen
  `NLCS-ISO-MM200-...` en voor Annotatief `NLCS-ISO-ANNOTATIEF-...`. De
  stijl krijgt de vaste, naar tekeneenheden omgerekende hoogte; `TEXTSIZE`
  wordt voor de zekerheid meegezet.

## v0.24.4 — Maatvoeringslaag op het gekozen object

- **Laagnaam volgens InfraDesign:** bij maatvoering in een gekozen object
  wordt de laag nu het object zelf met element `M`. Materiaalgrens in VH
  krijgt `N-WE-VH-MATERIAALGRENS-M` (was `N-WE-VH-(M)-M`); Bebouwing in OG
  wordt `N-WE-OG-BEBOUWING-M`.
- De generieke ZZ `(M)`-markering levert nog steeds de `M`-laageigenschappen,
  maar `ZZ` komt niet meer in de laagnaam; de start zonder gekozen object
  blijft geblokkeerd.

## v0.24.3 — Maatvoering op de laag van het gekozen object

- **Laagnaam van maatvoering gefixt:** de `(M)`-markering uit de ZZ-tabel
  werd altijd als hoofdgroep `ZZ` in de laag gezet (`N-WE-ZZ-(M)-M`). Volgens
  NLCS §5.1.3f is `ZZ` geen hoofdgroep om objecten op te plaatsen; de
  standaardlaag volgt volgens §5.1.4j de hoofdgroep van het object waaraan
  wordt gemeten. Bij een object in Verhardingen wordt het nu bijvoorbeeld
  `N-WE-VH-(M)-M`.
- **Start zonder object geblokkeerd:** zolang er alleen de interne `(M)`-
  markering actief is, staat Start DIMLINEAR uit en meldt de plugin dat je
  eerst een object in de boom kiest; zo ontstaat nooit meer een ongeldige
  `-ZZ-`-maatvoeringslaag.

## v0.24.2 — Alle NLCS-teksthoogtes en compacte Maatvoering-indeling

- **Teksthoogte-keuze uitgebreid** met alle algemene NLCS-teksthoogtes:
  1,8 / 2,5 / 3,0 / 3,5 / 5,0 / 7,0 mm. Standaard blijft 2,5 mm; 1,8 mm
  blijft de hoogte voor BESTAAND volgens NLCS §4.5.7. De onduidelijkheid over
  welke hoogtes voor maatvoering zijn toegestaan is gemeld als
  nl-digigo/NLCS#978.
- **Compacte indeling:** Teksthoogte en Symbool staan naast elkaar, de twee
  decimalen-keuzes naast elkaar en Cursief/Achtergrond maskeren op één rij.
  De objectenboom is van 300 naar 240 px verkleind, zodat Start DIMLINEAR
  zonder scrollen bereikbaar is.

## v0.24.1 — Maatvoering: hoogte en symbool als keuzes

- **Teksthoogte en maatvoeringssymbool zijn aparte keuzelijsten.** In plaats
  van de hoge lijst met acht volledige stijlnamen kies je nu **Teksthoogte**
  (2,5 mm of 1,8 mm bestaand) en **Maatvoeringssymbool** (Pijl, Schrap, Bol,
  Open bol). De volledige NLCS-stijlnaam staat op één regel in de regel
  erboven, bijvoorbeeld `NLCS-M200-T25-PIJL_L2_H2`.
- Daarmee is het veld Maatvoeringsstijl geen hoge lijst meer en blijft het
  paneel compact.

## v0.24.0 — Maatvoering: stijl direct actief en extra opties

- **Gekozen stijl wordt meteen de actieve maatvoeringsstijl.** Zodra je de
  Maatvoering-modus opent of een andere stijl kiest, stelt de plugin die stijl
  in als current. Daardoor gebruikt ook de gewone `DIMLINEAR`-knop van Open
  CAD Studio de NLCS-stijl, niet alleen **Start DIMLINEAR**. Zo krijg je niet
  ongemerkt de stijl `Standard` met een teksthoogte van 2,5 tekeningeenheden
  (bij 1:200 in meters vijf keer te groot).
- **Bestaande NLCS-stijl wordt bijgewerkt.** Stond een stijl al in de tekening,
  dan werkt de plugin de eigenschappen bij in plaats van de oude definitie te
  laten staan.
- **NLCS-naamgeving met decimalen.** Stijlnamen krijgen de achtervoegsels uit
  NLCS §4.5.12, bijvoorbeeld `NLCS-M200-T25-PIJL_L2_H2`. `L` is het aantal
  decimalen van de lengtemaat, `H` het aantal decimalen van de hoekmaat.
- **Extra stijl-opties zoals in InfraDesign:** vinkjes **Cursief** en
  **Achtergrond maskeren**, en keuzes voor **Decimalen lengtemaat** en
  **Decimalen hoekmaat** (0 tot 4, standaard 2). Cursief gebruikt de
  tekststijl `NLCS-ISO_CURSIEF`; maskeren zet `DIMTFILL` aan.

## v0.23.0 — Maatvoering: niet direct starten en met NLCS-stijlen

- **De Maatvoering-knop start niets meer vanzelf.** Een klik op de modusknop
  Maatvoering (↔) opent alleen de modus, kiest zo nodig het algemene
  maatvoeringsobject `(M)` en toont de NLCS-maatvoeringsstijlen. Er wordt nog
  geen laag aangemaakt en nog geen `DIMLINEAR` gestart. Dat gebeurt pas bij
  een klik op **Start DIMLINEAR**, nadat je status, discipline, schaal en
  stijl hebt gekozen.
- **Objecten waarop je maatvoering mag zetten.** Volgens NLCS §3.5.1a mag
  elk object dat als geometrie, arcering of symbool wordt getekend met
  maatvoering worden verduidelijkt. De modus Maatvoering toont daarom voortaan
  al die gewone objecten in de boom; eerder bleef alleen de verborgen
  algemene markering `(M)` over en was de boom leeg. De maatvoering krijgt
  nog steeds de generieke NLCS-maatvoeringlaag, bijvoorbeeld
  `N-WE-ZZ-(M)-M`.
- **Maatvoeren op een andere laag.** Met **Laag automatisch meesturen** uit
  laat Start DIMLINEAR de huidige laag in de tekening staan; de gekozen
  NLCS-maatvoeringsstijl wordt wel ingesteld en `DIMLINEAR` start. Met het
  vinkje aan wordt de NLCS-maatvoeringlaag volgens de gekozen status,
  discipline en schaal aangemaakt en actief gemaakt.
- **NLCS-maatvoeringsstijlen.** De lijst toont per schaal en tekeningeenheid
  acht stijlen: `PIJL`, `SCHRAP`, `BOL`, `OPENBOL` in teksthoogte `T25` en
  `T18` (bestaand). De namen volgen NLCS §4.5.12, bijvoorbeeld
  `NLCS-M200-T25-PIJL`, `NLCS-MM20-T18-SCHRAP` of
  `NLCS-ANNOTATIEF-T25-OPENBOL`. Bij Start maakt de plugin de gekozen stijl
  aan (met `NLCS-ISO` als tekststijl en `NLCS-ISO.ttf`) en maakt die actief.
- **Afmetingen volgens NLCS.** Pijl 2,5 mm, schrap 2 mm, bol 1 mm, maatlijn en
  hulplijnen 2 mm doorgetrokken, tekst 1 mm boven de maatlijn; hoogte 2,5 mm
  of 1,8 mm, omgerekend naar de tekeningeenheid en schaal. Lineaire maten
  krijgen 2 decimalen bij meters en 0 bij millimeters.
- **Lettertypen installeren.** De installatiescripts kopiëren `NLCS-ISO.ttf`
  en de NLCS-`.shx`-bestanden naar de fonts-map van Open CAD Studio. Daarna
  één keer Open CAD Studio herstarten.
- **Tekst ongewijzigd.** De knop Tekst werkt zoals in v0.22.0: zonder keuze
  `(T2.5)` en direct `TEXT` met de geschaalde `TEXTSIZE`.

## v0.22.0 — Tekst en Maatvoering starten ook zonder gekozen object

- **Tekst zonder vooraf gekozen object.** Een klik op de modusknop Tekst (T)
  kiest automatisch de algemene tekstmarkering `(T2.5)` uit de objectenboom en
  start `TEXT` op de bijbehorende NLCS-laag met status Nieuw. Had je eerder al
  een tekstobject gekozen (bijvoorbeeld `(T1.8)` of `(T5.0)`), dan gebruikt de
  plugin dat object weer. Zo kun je ook teksten plaatsen voordat je iets in de
  boom hebt aangeklikt.
- **Teksthoogte volgt de schaal.** Bij het starten van `TEXT` zet de plugin
  `TEXTSIZE` op de NLCS-hoogte van het gekozen tekstobject, omgerekend naar de
  tekeningeenheid en de gekozen schaal. Voorbeeld: `(T2.5)` bij 1:200 en
  tekeningeenheid meters wordt 0,5; bij millimeters 500. Bij Annotatief blijft
  de bestaande `TEXTSIZE` staan.
- **Maatvoering zonder vooraf gekozen object.** Een klik op de modusknop
  Maatvoering (↔) kiest automatisch de algemene maatvoeringsmarkering `(M)` en
  start `DIMLINEAR` op de bijbehorende NLCS-laag. Een eerder gekozen
  maatvoeringsobject wordt weer gebruikt.
- **Nog niet in deze stap:** een NLCS-tekststijl met het NLCS-font aanmaken en
  kiezen, en een NLCS-maatvoeringsstijl met de juiste schaal. De stijlen zijn
  nog niet in de NLCS-dataset aanwezig; dat is een eigen vervolgstap.

## v0.21.1 — HATCH start direct met het gekozen NLCS-patroon

- **Patroon vooraf instellen.** Open CAD Studio accepteert sinds commit
  `d4ae5516` (issue #5263) `HPNAME` via `set_system_variable`. De knop Start
  HATCH zet nu eerst `HPNAME` op het gekozen NLCS-patroon en start daarna
  `HATCH`; het Hatch-paneel opent met dat patroon en de arcering krijgt het
  meteen. De schaal en hoek blijven zoals ze in de sessie staan.
- Op een oudere host, die `HPNAME` nog weigert, blijft de vorige werking
  gelden: `HATCH` start op de juiste laag en de melding vraagt het getoonde
  patroon in het Hatch-paneel te kiezen.

## v0.21.0 — arcering kiezen bij een object

- **Arcering-modus toont NLCS-patronen.** In de modus Arcering (▨) blijft het
  paneel actief, net als bij Symbolen. Zodra je een object met element A kiest,
  toont het paneel de arceringen die bij dat object horen: exacte `aobject`-
  match eerst, anders de hele familie (bijvoorbeeld alle ACO-patronen bij
  `ACO` of alle AGW-GROND-patronen bij `AGW-GROND`). De lijst toont de korte
  Nederlandse naam met het volledige patroon erachter.
- **Patronen installeren.** Het installatiescript kopieert de 393 NLCS-`.pat`-
  bestanden naar de patterns-map van Open CAD Studio (`~/.config/OpenCADStudio/
  patterns` op Linux, `%APPDATA%\OpenCADStudio\patterns` op Windows). Na de
  installatie één keer Open CAD Studio herstarten; de host leest de patronen
  bij het opstarten in.
- **Start HATCH.** De knop Start HATCH maakt de arceringlaag actief en start
  `HATCH`. De host-API laat nog niet toe dat de plugin het patroon vooraf
  instelt; het paneel noemt daarom het te kiezen NLCS-patroon dat je in het
  Hatch-paneel selecteert. Een kleine host-uitbreiding daarvoor is aangevraagd
  in HakanSeven12/OpenCADStudio#5263.

## v0.20.2 — modusknoppen houden hun vaste plek

- De normale en Primary-variant van elke modus staan nu direct naast elkaar
  in de knoppenrij. Wordt een modus actief, dan wisselt alleen de knop op
  die plek van stijl; de andere vijf en de volgorde blijven staan. Geometrie
  springt daardoor niet meer naar het rechtereind als hij geselecteerd is.

## v0.20.1 — compacte knoppenrij boven de tabs, weer zichtbaar

- **De zes modusknoppen staan nu in het NLCS-paneel**, direct boven de
  tabbladen en buiten de boom. Het zijn vaste, kleine knoppen van 38 pixels
  breed met een symbool (△ Geometrie, ◆ Symbolen, ▨ Arcering, ■ Vlakvulling,
  T Tekst, ↔ Maatvoering) en uitleg bij hover. De actieve modus krijgt de
  Primary-kleurstijl van de host. De host-API heeft geen breedteveld voor
  `ImageButton`; daarom zijn het gewone vaste knoppen. De lintgroep
  **Tekenen** houdt de zes groene icoonknoppen ernaast.
- De boom houdt de volle breedte; alleen de compacte knoppenrij staat erboven.

## v0.20.0 — modusknoppen naar het lint, geen `-200` meer op de laagnaam

- **Modusknoppen uit het NLCS-paneel.** De zes knoppen (Geometrie, Symbolen,
  Arcering, Vlakvulling, Tekst, Maatvoering) stonden in een icoonkolom naast
  de boom, maar de host rekt `ImageButton`s uit tot de volle kolombreedte.
  Ze staan nu alleen nog in de lintgroep **Tekenen** — buiten het
  NLCS-boomvak — als groene icoonknoppen met naam. Het paneel houdt de
  volle breedte voor de objectenboom. De actieve modus staat in de
  statusregel boven de boom. De per-modus herinnering van het laatst
  gekozen object blijft werken.
- **Geen schaalsegment meer in de laagnaam.** NLCS §5.1.6/§5.1.7 noemt
  SCHAAL optioneel en alleen voor schaalafhankelijke of
  schaalonafhankelijke weergave na `A`, `S`, `T` of `M`. De plugin laat dat
  optionele stuk nu weg: een symboollaag heet bijvoorbeeld
  `N-WE-OG-BEBOUWING_ENTREE-S` in plaats van `...-S-200`. Arcering, Tekst
  en Maatvoering krijgen ook geen `-200` meer. De Schaal-keuzelijst blijft
  wel de schaalfactor voor symboolinvoeging bepalen (`S 5` bij 1:200).

## v0.19.0 — compacte icoonkolom en onthoudt het laatst gekozen object per modus

- **Zes modusknoppen onder elkaar links.** Geometrie, Symbolen, Arcering,
  Vlakvulling, Tekst en Maatvoering staan nu in een smalle verticale kolom
  naast de objectenboom in plaats van in twee brede rijen erboven. De knoppen
  zijn icoon-only met hover-uitleg (bijvoorbeeld "Geometrie — objecten met
  element G"); de actieve knop licht nog steeds blauw op. De boom staat rechts
  van de kolom en houdt dezelfde hoogte.
- **Elke modus onthoudt zijn laatst gekozen object.** Kies je een object in
  Geometrie, dan wordt dat object voor Geometrie bewaard. Klik je later op
  Geometrie terwijl het huidige object niet past of er nog geen selectie is,
  dan herstelt de plugin dat laatste object en gaat verder met de normale
  laag- en tekenstap (`PLINE`, `HATCH`, `TEXT`, `DIMLINEAR`). Bij Symbolen
  blijft de modus actief en verschijnen de kandidaten en de preview. Elke
  modus heeft een eigen plek; object eerst kiezen en dan de modus klikken
  werkt nog steeds en werkt de herinnering bij.
- De herinnering geldt zolang Open CAD Studio draait (plugin-sessie). Ze wordt
  niet per tekening opgeslagen en verdwijnt bij een herstart.
- De echte InfraCAD-variant — per onderdeel een uitklapmenu met de boom erin —
  vraagt een paneel-API met een popup aan een knop; die is gevraagd in
  HakanSeven12/OpenCADStudio#5262 en kan pas worden gebouwd als de host die
  biedt.

## v0.18.2 — alleen passende objecten, en `(n.v.t.)` achter de rest

- **Standaard alleen passende objecten.** Zodra een modus actief is, toont de
  objectenboom alleen objecten die dat element kunnen bevatten, plus de
  bovenliggende rijen die naar zo'n object leiden. Hoofdgroepen zonder passend
  object verdwijnen; zijn er helemaal geen passende objecten, dan staat er
  `(geen passende objecten)`.
- **Vinkje "Toon objecten met (n.v.t.)".** Zet je dit aan, dan verschijnt de
  volledige boom weer. Objecten en hoofdgroepen die niet passen krijgen dan
  `(n.v.t.)` achter de naam in plaats van `⊘` ervoor. De statusregel boven de
  boom past zich aan de stand van het vinkje aan; een klik op een object met
  `(n.v.t.)` geeft nog steeds een melding zonder uitvoering.
- Open CAD Studio 2026.51 kan ListBox-regels nog niet afzonderlijk uitgrijzen
  (gevraagd in HakanSeven12/OpenCADStudio#5257). Zodra dat kan, wordt
  uitgrijzen de standaardweergave en blijft het vinkje bestaan om de rest al
  dan niet te tonen.
- **Vlakvulling:** in de NLCS 5.2-objectentabellen heeft geen enkel object
  elementcode `V` (vlakvulling). Die modus toont daarom geen passende objecten.

## v0.18.1 — actieve modusknoop blauw gemarkeerd

- Klik je een modusknop (bijvoorbeeld **Symbolen**), dan wisselt die knop naar
  de blauwe geselecteerde stand: een blauw vlak met wit icoon. De overige
  modusknoppen blijven hun eigen kleur houden. Na een eenmalige actie (Object
  eerst kiezen, dan modus) gaat de markering weer uit.
- De host-API van Open CAD Studio 2026.51 kan in een ListBox geen afzonderlijke
  regels uitgrijzen of van kleur voorzien; alle regels krijgen dezelfde
  tekstkleur. Het `⊘`-teken vóór niet-passende objecten blijft daarom staan tot
  de host per regel een uitgeschakelde stijl ondersteunt.

## v0.18.0 — eerst gereedschap kiezen, en `-D`-symbolen alleen bij Doorsnede

- **Zes modusknoppen boven de objectenboom**, in twee rijen van drie:
  Geometrie, Symbolen, Arcering, Vlakvulling, Tekst en Maatvoering. Elke knop
  heeft een eigen kleurrijk icoon; de lintknoppen en de Geometrie-knop zijn
  Groet Infra-groen (`#03C001`). Je kunt nu eerst een gereedschap aanklikken
  en daarna een passend object in de boom kiezen — zoals in InfraDesign.
- **Niet-passende objecten herkenbaar.** Zodra een modus actief is, blijft de
  hele boom zichtbaar; objecten die dat element niet kunnen bevatten (en
  hoofdgroepen zonder enig passend object eronder) krijgen het teken `⊘` en
  een legendaregel boven de boom. Een klik erop geeft een melding zonder iets
  uit te voeren; een klik op een passend object zet direct de NLCS-laag klaar
  en start het tekencommando. Bij **Symbolen** verschijnen de preview,
  **Volgende** en **Symbool invoegen** onder de boom. Het oude tabblad
  **Symbolen** is vervallen; **Zoeken**, **Bibliotheek** en **Vakdisciplines**
  blijven. Object eerst kiezen en dan een modusknoppen klikken werkt nog
  steeds.
- **`-D`-symbolen horen alleen bij Doorsnede.** Van de 5.910 symbolen hebben
  452 de `-D`-suffix (NLCS `optie` met D). Die varianten worden in
  **Bovenaanzicht** en **Niet zichtbaar** niet meer getoond; in **Doorsnede**
  staan ze bovenaan. Een object waarvan alle symbolen `-D` zijn (163 objecten,
  zoals de `AS`-objecten met alleen `SAM-AS_GENERIEK-D`) telt buiten Doorsnede
  als object zonder symbool en krijgt dus `⊘` in de Symbolen-modus.
- **Officiële benaming.** In de NLCS-documentatie heet het elementcode-concept
  `ELEMENT`, met `S` voor symbolen in bovenaanzichten (`G`/`A`/`S`) en `SD` voor
  symbool in doorsnedes (`GD`/`AD`/`SD`). De termen "Elementcode" en
  "Dwarsaanzicht" komen in de NLCS-documentatie niet voor; NLCS gebruikt
  "doorsnede". De plugin houdt daarom de UI-term **Doorsnede** aan; het
  InfraDesign-woord "Dwarsaanzicht" is niet overgenomen.

## v0.17.1 — zeven extra symboolkoppelingen uit InfraDesign

- **Alle 5.910 symbolen in de bibliotheek zijn nu aan een object gekoppeld.**
  In de 5.2-linked-data ontbrak bij zeven symbolen de objectrelatie. Volgens
  InfraDesign horen ze er wel bij; die koppelingen zijn als aanvulling in de
  generator opgenomen:
  - `SGR-HEESTERS-SO`, `SGR-HEESTERS_KL-SO`, `V-SGR-HEESTERS-SO` en
    `V-SGR-HEESTERS_KL-SO` bij `GR HEESTER` en `GR HEESTER_SOLITAIR`.
  - `SVH-GRAS_GESTABILISEERD_KL-SO` en `V-SVH-GRAS_GESTABILISEERD_KL-SO`
    bij `VH HALFVERHARDING_GESTABILISEERD GRAS`, en bij `GR GRAS` en alle
    negen objecten eronder (Berm tot en met Ruiggras).
  - `SGR-BOOM-60JR-DYN` bij `GR BOOM_OMLOOP_60JR`, tezamen met de andere
    60-jaar-boom-symbolen.
- De officiële linked-data-relatie blijft leidend; de 31 extra paren
  (7 symbolen) brengen het totaal op 78.881 paren over 1.424 objecten.
- Een handmatige Excel-koppellijst is hiervoor niet nodig; de generator houdt
  de aanvullingen bij. `koppellijst.csv` blijft alleen voor eigen afwijkingen.

## v0.17.0 — NLCS 5.2: statusfilter op symbolen en de 5.2-symboolkoppeling

- **De plugin gebruikt nu de NLCS 5.2-data.** De submodule `data/nlcs` staat
  op de acceptatiepublicatie `75920eba` (5.2.2-acceptance). Daarin zitten
  4.602 objecten in 35 hoofdgroepen, 11 vakdisciplines en 5.909 symbolen
  met de nieuwe namen `DWA` in plaats van `VWA`, plus `_01`-varianten.
- **De officiële object→symboolkoppeling is volledig 5.2.** Alle 1.424 objecten
  met een `S`-variant hebben een officiële relatie (78.850 paren naar 5.903
  symbolen). De 5.2-publicatie is nog niet live op het SPARQL-endpoint; de
  koppeling is daarom uit `code/nlcs/merged_publications-5-2-2.ttl` gehaald.
  `DWA_RIOOLPUT_INSPECTIEPUT` hoort nu bij de INSPECTIE-familie
  (`SRI-PUT_INSPECTIE-SO`, `SRI-PUT_INSPECTIE_01-SO` en de `V-`varianten),
  `DWA_RIOOLPUT` bij de DWA-familie inclusief `KUNSTSTOF`.
- **Het tabblad Symbolen filtert de symbolen op Status.** Status **Nieuw**
  toont de onvoorvoegde symbolen; **Bestaand**, **Vervallen** en **Tijdelijk**
  tonen alleen de bij die status horende `B-`/`V-`/`T-`symbolen, en vallen
  terug op de onvoorvoegde symbolen als zo'n statusvariant niet bestaat
  (bijvoorbeeld `Tijdelijk` of `Revisie`). Bij het wisselen van Status in het
  paneel wordt de symbolenlijst direct bijgewerkt.
- **34 echte hoofdgroepen** in de vinkjes van het tabblad Vakdisciplines:
  `ES`, `IS` en `SB` zijn nieuw in 5.2. Ook `Vakdisciplines`-standaard voor
  `SB` (SpoorBaan) is aangevuld.
- De NLCS-symbolen in de bibliotheek gaan van 3.570 naar 5.910 DWG's; de
  lijntypedefinities komen uit `NLCS-concept-5-2_linetypes.lin`. Het
  installatiescript leegt de map `symbolen/nlcs` vóór het kopiëren, zodat oude
  5.0.2-symbolen zoals `VWA` niet in de bibliotheek achterblijven; `eigen`
  blijft onaangeroerd.

## v0.16.0 — zelf aanvinken welke hoofdgroepen bij een Vakdiscipline horen

- **Nieuw tabblad `Vakdisciplines`.** Kies een vakdiscipline, vink de 31
  hoofdgroepen aan of uit die je wilt zien, en klik eventueel **Alles aan** of
  **Standaard**. De wijziging geldt direct voor de boom onder
  `NLCS-objecten`, het zoeken en de tab `Symbolen`.
- **Je keuze wordt per vakdiscipline bewaard** in
  `~/.config/open-nlcs-studio/vakdisciplines.txt` (Windows:
  `%APPDATA%\Open-NLCS-Studio\vakdisciplines.txt`), naast `overrides.json`.
  Alleen disciplines die afwijken van de meegeleverde tabel staan in het
  bestand; **Standaard** haalt de eigen keuze weg.
- De vinkjes bepalen alleen wat je ziet. De NLCS-regel dat discipline `XX`
  alleen met hoofdgroep `AL` mag en `AL` alleen met status `X` blijft bij het
  maken van een laag afgedwongen.
- De vaste standaardtabel blijft ongewijzigd: `AL` bij elke discipline en
  `XX` met alle 31 echte hoofdgroepen; `ZZ` (Voor alle hoofdgroepen) is geen
  vinkje en blijft verborgen.
- Het paneel is iets breder (460 px) zodat de vijf tabbladen naast elkaar
  passen.

## v0.15.0 — AL-Algemeen bij elke Vakdiscipline, XX toont alles

- **`AL` (Algemeen) staat nu bij alle Vakdisciplines in de boom en in de
  zoekresultaten.** Eerder stond AL alleen bij `XX`, waardoor het bij
  bijvoorbeeld `WE` wegviel.
- **Bij `XX` (Onafhankelijk van discipline) zijn nu alle 31 echte
  hoofdgroepen zichtbaar.** De metarij `ZZ` blijft verborgen zolang een
  expliciete hoofdgroeplijst actief is.
- De Vakdiscipline-lijst is nog steeds een vaste tabel in de plugin; er is
  geen apart aanvinkvenster. De NLCS-regel dat discipline `XX` alleen met
  hoofdgroep `AL` mag en `AL` alleen met status `X` blijft bij het maken van
  een laag afgedwongen; het filter bepaalt alleen wat je in de boom en bij
  zoeken ziet.
- In `README.md` staat nu een sectie **Bijdragen** met de maker en Hermes
  Agent als contributors.

## v0.14.0 — officiële object-symboolkoppeling uit NLCS linked data

- **De tab Symbolen gebruikt nu de officiële object→symboolrelatie uit de
  NLCS linked-data-publicatie.** De publicatie 5.0.2 noemt 697 objecten, met
  samen 5.588 symboolkoppelingen naar 3.465 symbolen uit de bibliotheek. Van de
  684 objecten met een `S`-variant hebben er 676 zo'n officiële koppeling; de
  overige 8 vallen terug op naamkoppeling.
- **Officiële symbolen staan vooraan en worden niet tot 50 afgekapt.** Bij
  `RI-Riolering - DWA - Rioolput` verschijnen nu
  `SRI-PUT_INSPECTIE-SO` en `V-SRI-PUT_INSPECTIE-SO`, ook al lijken die namen
  niet op elkaar. Bij `DWA_STROMINGSRICHTING` staan alle drie de
  stromingsrichting-symbolen vooraan. Groepen uit de linked data worden
  uitgeklapt naar de losse DWG's.
- **Naamkoppeling blijft bestaan** voor de 8 objecten zonder officiële
  koppeling en als aanvulling wanneer de officiële relatie niet alle lokale
  varianten noemt.
- De koppeling is vooraf uit het SPARQL-endpoint gehaald en meegecompileerd in
  `crates/nlcs_ocs_plugin/data/object_symbolen.tsv`; de plugin doet geen
  netwerkverzoek tijdens gebruik. Zie
  `docs/opencad/OFFICIELE-SYMBOOLKOPPELING.md` voor bron en query.

## v0.13.0 — attributen vragen en stromingsrichting-symbolen vinden

- **Bij een blok met attributen vraagt de plugin nu om de waarde.** Na het
  klikken van het invoegpunt vraagt de opdrachtregel per attribuut om een
  waarde, met de standaardwaarde erbij. Typ je niets en druk je op Enter, dan
  blijft de standaardwaarde staan. Constante en vooraf ingestelde attributen
  worden overgeslagen, net als bij de gewone INSERT van Open CAD Studio.
- **`RI-Riolering - DWA - Stromingsrichting` toont nu de drie symbolen.**
  De objecttabel schrijft `STROMINGSRICHTING`, terwijl de symbool-DWG's
  `STROOMRICHTING` schrijven en daarnaast `_LINKS` en `_RECHTS`-varianten
  hebben. Die spellings- en variantverschillen worden nu bij het matchen
  gelijkgetrokken, zodat `SRI-STROOMRICHTING-SO`,
  `SRI-STROOMRICHTING_LINKS-SO` en `SRI-STROOMRICHTING_RECHTS-SO` alle drie
  als kandidaat verschijnen. Dit blijft een naamhulp, geen officiële
  NLCS-koppeling.

## v0.12.0 — symbolen direct als blok invoegen

- **Een NLCS-symbool wordt nu één keer als blok gedefinieerd en daarna als
  gewone `Insert` geplaatst.** De plugin leest het symbool-DWG, zet de
  model-space-entiteiten met `BlockCreate` in een blok
  `NLCS_SYM_<bestandsnaam>` en laat je met één klik het invoegpunt kiezen.
  De `Insert` krijgt direct de gekozen laag en schaalfactor mee; er wordt geen
  `-INSERTFILE`-commandreeks meer gestart.
- **Attribuutdefinities blijven behouden.** `AttributeDefinition`s uit het
  symbool-DWG worden attributen op de `Insert`, zodat bijvoorbeeld een
  `VERWIJZING`-label zijn standaardwaarde houdt.
- **Eén undo-stap voor het maken van het blok.** Blokaanmaken en de
  tijdelijke entiteiten opruimen zitten samen in één undo-groep.
- **Bestaande blokken worden hergebruikt.** Heeft een ander blok al dezelfde
  naam, dan krijgt het nieuwe blok ` (2)`, ` (3)` enzovoort.
- **De oude `_-INSERTFILE`-route blijft als terugval bestaan** voor
  onleesbare bestanden, geneste blokken of een symbool dat de host niet
  direct accepteert.
- Werkt zowel vanuit **Symbolen** als via de objectgekoppelde knop in de
  objectenboom.

## v0.11.2 — schaalfactor volgens 1000 / schaalnoemer

- **Invoegen gebruikt nu `1000 / schaalnoemer` als scale factor.** Bij
  **1:200** is dat **5**, bij **1:100** **10**, bij **1:500** **2**, bij
  **1:1000** **1** en bij **1:50** **20**. Bij **Annotatief** blijft de
  factor 1. De plugin stuurde in v0.11.1 nog de noemer zelf (bij 1:200 dus
  200); dat was fout.
- Geldt voor invoegen vanuit zowel **Symbolen** als **Bibliotheek**.

## v0.11.1 — schaalfactor bij invoegen en meer symboolkandidaten

- **Blokken worden met de ingestelde schaal ingevoegd.** Na
  `_-INSERTFILE "<pad>"` stuurt de plugin direct `S <noemer>` naar het
  actieve INSERT-commando: bij schaal 1:200 dus `S 200`, bij 1:50 `S 50`.
  Bij `1:1` en `Annotatief` blijft de standaardschaal 1 gelden. Dit werkt
  voor invoegen vanuit zowel **Symbolen** als **Bibliotheek**.
- **Meer objecten vinden een symbool.** De naamkoppeling kijkt nu ook de
  andere kant op: een korter symbolenaam die volledig in de objectnaam past
  telt mee (`OVERIG_PUTNUMMER` → `SRI-PUTNUMMER-SO`, `DWA_AFSCHEIDER` →
  `SRI-AFSCHEIDER-SO`). De eigen bibliotheek (`S<hoofdgroep>`) blijft vooraan
  staan en exacte namen blijven bovenaan.
- Dat verhoogt de dekking van 211 naar 455 van de 684 `S`-objecten (was 31%, nu
  67%); 1799 verschillende symbolen kunnen als kandidaat verschijnen. De
  overige 229 hebben geen naamovereenkomst in de 3570 NLCS-DWG's (vooral RI
  154 en KL 25); die vallen terug op **Bibliotheek**.

## v0.11.0 — symboolbrowser zoals InfraDesign (voorstel A)

- **Tabblad Symbolen is nu een gefilterde objectenboom.** Alleen objecten
  waarvan de NLCS-objecttabel een `S`-variant heeft (symbool) zijn zichtbaar;
  takken zonder symboolobject eronder worden weggelaten. Objecten zonder
  symbool worden niet gegrijsd maar verborgen, omdat de lijstwidget geen
  uitgrijzen per rij kent.
- **Preview van het symbool.** Kies een object in de boom; onder de lijst
  verschijnt een tekening (Sketch) van de bijpassende DWG, gemaakt uit de
  echte DWG-geometrie met acadrust (werkt ook als een DWG geen ingebedde
  thumbnail heeft). Met **Volgende** blader je door meerdere naamkandidaten.
  De naamkoppeling is een hulpmiddel, niet de officiële InfraCAD-koppeling:
  NLCS legt object→bestand niet vast. Zonder kandidaten staat er een melding
  en verwijst de plugin naar de tab Bibliotheek.
- **Symbool invoegen** maakt eerst de S-laag van het gekozen object aan
  (dezelfde regels als de rest van het paneel) en start daarna
  `_-INSERTFILE "<pad>"`.
- **Tabblad Bibliotheek** bevat de vrije zoeklijst over alle 3570 NLCS-symbolen
  plus eigen DWG's uit `symbolen/eigen` (de vroegere Symbolen-tab).
- De plugin gebruikt hiervoor `acadrust` met de `render`-feature (dezelfde
  revisie als de host al in de lockfile heeft) voor het lezen/omzetten van
  DWG-geometrie naar Sketch-lijnen.

## v0.10.0 — symbolen (blocks): standaard NLCS-symbolen en eigen symbolen

- **Tabblad Symbolen** in het NLCS-paneel: zoek een symbool op naam en klik
  op **Symbool invoegen**. De plugin start dan `_-INSERTFILE "<pad>"`; Open
  CAD Studio maakt van het DWG-bestand een blok en vraagt om het invoegpunt.
  Objecten en symbolen zijn niet 1-op-1 aan elkaar gekoppeld, daarom een
  zoek- en keuzelijst in plaats van een vaste koppeling per object.
- **Standaard NLCS-symbolen komen mee bij installatie.** `scripts/test-install.sh`
  (en `.ps1`) kopiëren de 3570 DWG-bestanden uit `data/nlcs/symbolen/autocad`
  naar `~/.config/open-nlcs-studio/symbolen/nlcs` (Windows:
  `%APPDATA%\Open-NLCS-Studio\symbolen\nlcs`). Ze worden niet in de plugin
  ingebed (samen 193 MB).
- **Eigen symbolen toevoegen**: zet je DWG-bestanden in
  `~/.config/open-nlcs-studio/symbolen/eigen` (submappen mogen). Ze staan
  bovenaan in de Symbolen-lijst met het label `[eigen]`. De map krijgt bij
  installatie een `LEESMIJ.txt` en wordt bij een nieuwe installatie niet
  geleegd. De knop **Zoek** in het tabblad Symbolen scant de mappen opnieuw.
- De lijst toont maximaal 200 treffers; boven de lijst staat hoeveel NLCS- en
  eigen symbolen er zijn en hoeveel er gevonden werden. Zonder treffer blijft
  **Symbool invoegen** uitgeschakeld.

## v0.9.6 — geen schaal meer achter geometrie, alleen gebruikte lijntype laden, Drawing units

- **Geen `-200` meer achter een geometrie-laag.** Volgens NLCS §5.1.7 mag een
  schaal alleen achter arcering (A), symbool (S), tekst (T), maatvoering (M)
  en bepaalde lijntypen. De plugin zette de schaal altijd achter de variant,
  waardoor een laag als `...-G-200` ontstond. Bij G (en andere varianten
  zonder schaal) wordt de schaal nu weggelaten. De keuze in de dropdown
  Schaal blijft werken voor A/S/T/M.
- **Alleen de lijntype van de laag wordt geladen.** v0.9.5 laadde in één keer
  alle ontbrekende NLCS-lijntypes zodra er één nodig was; nu gaat alleen het
  blok van de gevraagde lijntype naar de host, zoals InfraCAD/InfraDesign
  pas een lijntype laden wanneer een laag het gebruikt.
- **Nieuw: `Drawing units`-keuze (Meters / Millimeters), standaard Meters.**
  Bij het openen van het paneel toont de keuze de eenheid van de tekening
  (4 = mm, 6 = m). Heeft de tekening geen meters/mm-instelling, dan zet de
  plugin hem op de standaard Meters. Wisselen van de keuze zet de
  drawing units van de tekening direct om via de host-opdracht `INSUNITS 6`
  (meters) of `INSUNITS 4` (millimeters). Een bestaande mm-tekening blijft
  mm tot je zelf Meters kiest.

## v0.9.5 — NLCS-lijntypes worden automatisch geladen

- **NLCS-5.0.lin zit nu in de plugin.** Bij het aanmaken van een laag met een
  NLCS-lijntype dat nog niet in de tekening staat, laadt de plugin de
  ontbrekende definities uit de ingebedde `NLCS-5.0.lin` (via
  `TableOperation::LinetypeLoad`) en maakt daarna de laag met dat lijntype
  aan. Alleen definities die de tekening nog niet heeft worden meegestuurd,
  omdat de host een lading met een bestaande naam weigert.
- Een lijntype dat niet in `NLCS-5.0.lin` bestaat (of waarvan het laden
  mislukt) geeft nog steeds een duidelijke foutmelding; de laag wordt dan
  niet aangemaakt.
- De `NLCS.SHX` voor de vormpjes in complexe lijntypes zit niet in de plugin;
  die moet in de fontmap van Open CAD Studio staan.

## v0.9.4 — Vakdiscipline filtert de boom en het zoeken; diep gekozen object blijft zichtbaar

- **Vakdiscipline beperkt de boom en het zoeken.** Bij elke discipline hoort
  een vaste lijst hoofdgroepen (eigen standaardtabel, zoals InfraCAD's
  "Disciplines instellen..."). Hoofdgroepen die niet bij de gekozen discipline
  horen verdwijnen uit de boom onder "NLCS-objecten", en zoeken kijkt alleen
  in de toegestane hoofdgroepen. Wisselen van discipline tekent de boom
  direct opnieuw.
- **Gekozen object blijft zichtbaar na wisselen van palet.** Wordt een blad
  (niet-uitklapbaar object) diep in de boom gekozen, dan toont de boom daarna
  het korte pad naar dat object. Kom je terug van een ander palet, dan staat
  dat korte pad er nog steeds en zie je het gekozen object. Eén klik op een
  rij toont weer de hele boom.

## v0.9.3 — Vakdiscipline bovenin, Elementcode in de bovenste rij, boom langer en blijft bij het gekozen object

- **Indeling:** bovenste rij is nu Status, Sub, Elementcode en Schaal (Schaal
  rechts). Vakdiscipline staat direct daaronder (op de plek waar Elementcode
  stond). Daardoor is er een rij vrijgekomen en is de boomlijst gegroeid van
  340 naar 380.
- **Terugkomen van een ander palet (bijv. Blocks) zoomt weer naar het
  gekozen object.** De tabbladen en het heropenen van het paneel tonen nu
  allebei het korte pad naar het gekozen object, met dat object
  geselecteerd, in plaats van bovenaan de boom te beginnen. Eén klik op een
  rij toont weer de hele boom.

## v0.9.2 — knoppen met kleur, altijd zichtbare onderdelen, indelingswijziging

- **Teken-knoppen met een variant krijgen een kleur.** De knop licht op in
  de blauwe accentkleur (net als het geselecteerde tabblad) als het gekozen
  object die variant heeft. Heeft het object de variant niet, dan staat er
  een uitgegrijsde, niet-klikbare knop met dezelfde naam (de host heeft geen
  aparte kleur-instelling per knop, vandaar twee verwisselde knoppen).
- **"NLCS-objecten" en "Tekenen direct vanuit een object" zijn altijd
  zichtbaar**, zonder inklap-pijltje. De boom staat direct in het tabblad,
  de teken-knoppen staan gewoon altijd onder elkaar.
- **Indeling:** bovenin Status, Sub en Schaal (Schaal rechts), daaronder
  Elementcode, de schakelaar en de tabbladen; Vakdiscipline staat helemaal
  onderaan. De boomlijst is hoger geworden (340 in plaats van 260).
- **Sub niet smaller geworden:** de plugin-API van de host kent geen breedte
  voor tekstvelden (alleen knoppen hebben een breedte), dus Sub is even
  breed als de andere twee velden in de bovenste rij.

## v0.9.1 — knoppen alleen aan als het kan, boomzoom, standaardwaarden

- **Teken-knoppen zijn voortaan per stuk aan of uit.** De knop licht op als
  het gekozen object die variant heeft (Geometrie bij G, Symbolen bij S,
  Arcering bij A, Vlakvulling bij V, Tekst bij T…, Maatvoering bij M) en is
  uitgegrijsd en niet aanklikbaar als de variant ontbreekt. Voorheen stonden
  ze alle zes aan zodra er een object gekozen was, met een foutmelding na de
  klik.
- **Terug naar het tabblad "NLCS-objecten" zoomt naar het gekozen object.**
  De boom toont dan alleen het pad van de hoofdgroep naar dat object, met
  het object geselecteerd. Eén klik op een rij toont weer de hele boom.
  (De host onthoudt de scrollstand van een lijst niet na een tabwissel;
  daarom deze korte weergave.)
- **Standaardwaarden:** Status staat op "Nieuw" (was "Bestaand"), Schaal op
  "1:200" (was "Annotatief"), en het veld "Sub" is leeg met de hint "01-99"
  (was een getalveld met een 0 erin). Let op: door Schaal 1:200 krijgen
  nieuwe laagnamen standaard `-200` erachter.
- **"Laag automatisch meesturen"** staat standaard aan: als je zelf een
  tekencommando typt (PLINE, HATCH, TEXT, INSERT, DIMLINEAR, …) wordt de
  laag van het gekozen object aangemaakt en actief. Uit = alleen de knoppen
  zetten de laag, zelf getypte commando's laten de laag staan.

## v0.9.0 — één klik tekent meteen, waarschuwing als de laag niet lukt, tabbladen en pictogrammen

- **Eén klik op een teken-knop start nu ook het tekencommando.** Voorheen
  zette de knop alleen de laag klaar en moest je daarna zelf `PLINE` e.d.
  typen. Nu start de knop direct het bijbehorende commando (`PLINE`,
  `INSERT`, `HATCH`, `TEXT`, `DIMLINEAR`); de automatische laagwissel slaat
  daarbij niet nog een keer aan.
- **Als de laag niet automatisch gezet kan worden, staat er nu in gewone
  woorden op welke laag je op dat moment tekent** (bijv. "u tekent nu op
  laag '0'"). Het tekencommando zelf loopt namelijk gewoon door.
- **Het paneel laat vooraf zien welke laag er komt** (bijv. "Laag:
  N-WE-VH-…-G") en waarom het nog niet kan.
- **Schakelaar "Laag automatisch meesturen"** (standaard aan) om de
  automatische laagwissel bij een zelf getypt commando uit te zetten.
- **Rustiger meldingen**: als een laag al bestond én al actief was, verschijnt
  geen melding meer in het meldingenvenster; het paneel zegt het wel.
- **Het paneel heeft nu echte tabbladen**: "NLCS-objecten" (de boom) en
  "Zoeken". De zes teken-knoppen staan uitgegrijsd tot je een object kiest,
  hebben tooltips, de objectlijst is doorzoekbaar, en de lintknoppen hebben
  eigen pictogrammen in plaats van letters.

## v0.8.0 — laag aanmaken helemaal automatisch, "Kies dit object" en "Laag aanmaken" weg

- **Laag aanmaken gebeurt nu vanzelf.** Kies een object (zoeken of de
  boomstructuur) en geef gewoon een gewoon teken-commando (`PLINE`,
  `HATCH`, `DIMLINEAR`, `TEXT`, `INSERT`, ...) — de bijbehorende NLCS-laag
  wordt automatisch aangemaakt en actief, zonder ook maar één knop. Dit
  bestaat dankzij een echte functie van Open CAD Studio zelf (gevonden
  door de broncode na te lezen, niet aangenomen); zie
  `DEVELOPMENT_CONTEXT.md` voor precies welke commando's dit herkent en
  de ene echte beperking die daarbij hoort (als het gekozen object de
  bijbehorende variant niet heeft, krijg je een duidelijke foutmelding,
  maar het teken-commando zelf gaat dan gewoon door op de laag die al
  actief was).
- **"Kies dit object" is weg** — één klik op een rij in de boomstructuur
  kiest het object al, een aparte knop was overbodig.
- **"Laag aanmaken" is weg** — de zes teken-knoppen en de automatische
  afhandeling hierboven dekken samen alles wat deze knop deed.
- **Boomstructuur onthoudt waar je was** bij het opnieuw openen van het
  paneel (bijv. na het bekijken van het lagenmenu) — geen reset naar
  bovenaan meer. Let op: dit werkt alleen als het paneel opnieuw via het
  lint-commando opent; rechtstreeks wisselen tussen docktabbladen kan de
  plugin niet waarnemen (geen hiervoor geschikte melding bestaat in Open
  CAD Studio's eigen plugin-API).

## v0.7.1 — Variant-veld weg, paneel compacter, boom altijd open, dubbelklik maakt laag

- **Het "Variant"-veld is weg.** Onderzocht (niet zomaar verwijderd, niet
  zomaar afgedaan als verwarring): bij 3 op de 4 echte NLCS-objecten was
  er toch maar één variant om uit te kiezen (bijna altijd "G") — het veld
  deed dus vaak écht niets. "Laag aanmaken" gebruikt nu automatisch de
  eigen standaardvariant van het gekozen object (niet zomaar "-G" — dat
  zou fout zijn voor bijvoorbeeld het maatvoeringsobject "(M)"). De zes
  teken-knoppen werken ongewijzigd door.
- **Substatus staat dichter tegen Status aan en is een smaller getalveld**
  (01-99) in plaats van een los tekstveld. **Elementcode en Schaal staan
  nu bovenaan**, naast Status/Substatus en Vakdiscipline.
- **De boomstructuur staat voortaan altijd open** bij het openen van het
  paneel, geen extra klik meer nodig.
- **Dubbelklikken op een laag (een echt object, geen hoofdgroep of
  tussenniveau) in de boomstructuur maakt die laag nu meteen aan** — geen
  aparte "Kies dit object" + "Laag aanmaken" meer nodig.

## v0.7.0 — Variant/Elementcode rechtgezet, paneel past op één scherm, Schaal als lijst, en de eerste teken-knoppen

- **"Elementcode G is niet goed" — rechtgezet.** "Variant" (G/A/S/M/T18-T50)
  is weer gewoon "Variant", zoals vóór v0.6.0. De écht bedoelde
  "Elementcode" is iets anders: een weergavetype (Bovenaanzicht/Doorsnede/
  Niet zichtbaar) dat met Variant combineert tot een van de bestaande
  NLCS-codes (`G`+Doorsnede wordt `GD`, enzovoort) — nét zoals de echte
  spec-tekst het beschrijft, niet als los toegevoegd teken achter de hele
  laagnaam. Zie `DEVELOPMENT_CONTEXT.md` voor de twee kleine verschillen
  met de eigen beschrijving die daarbij aan het licht kwamen.
- **Paneel-indeling**: Substatus staat nu naast Status, en de boomstructuur
  ("NLCS-objecten") staat nu vóór "Zoeken" — beide zodat het paneel in één
  keer op het scherm past, zonder scrollen.
- **Schaal is nu een keuzelijst**, niet meer een los in te typen getal — met
  precies de echte lijst (Annotatief, 1:1 t/m 1:100.000) in de juiste
  volgorde.
- **Nieuw: zes teken-knoppen** (Geometrie, Symbolen, Arcering, Vlakvulling,
  Tekst, Maatvoering) — kies een object, klik een knop, en de bijpassende
  laag wordt meteen aangemaakt én actief. Daarna teken je gewoon met Open
  CAD Studio's eigen commando's (PLINE, CIRCLE, ...), die vanzelf op de
  juiste laag terechtkomen. Dit is het begin van Fase 3.

## v0.6.0 — Substatus, Elementcode en Schaal

- De paneeltitel toont nu het versienummer ("NLCS laag kiezen — v0.6.0"),
  zodat je nooit meer hoeft te gokken welke versie er draait.
- Nieuw veld **Substatus** (optioneel, 01-99, naast Status) — wordt direct
  achter de statusletter geplakt (bijv. `N03`), zoals de echte NLCS-spec
  voorschrijft.
- Het veld **"Variant"** heet nu **"Elementcode"** — de echte NLCS-term
  voor dit begrip (G/A/S/M/...). Hetzelfde geldt voor de knop "Vernieuw
  variant" (nu "Vernieuw elementcode") en de `variant`-kolom in
  `lagenlijst.csv` (nu `elementcode`).
- Nieuw veld **Schaal** (optioneel, alleen samen met een elementcode, bijv.
  `200` voor 1:200).
- **Bijvangst, een echte correctie:** twee lagen uit je eigen
  RVV-verkeersbordenbibliotheek (`N-WE-VW-VERKEERSTEKEN_BORD_A-S-200` en
  `B-WE-VW-VERKEERSTEKEN_BORD_ONDERBORD-S-500`) werden hierdoor voor het
  eerst goed ontleed — een `-S-200`/`-S-500`-staart werd er eerst
  onterecht in zijn geheel bij het objectdeel getrokken. Zie
  `DEVELOPMENT_CONTEXT.md`.

## v0.5.2 — echte oorzaak van "goedgekeurd, maar draait toch de oude versie" opgelost

Na het installeren van v0.5.0 en een bevestigde volledig verse herstart
bleek de geladen plugin toch de oude binary te zijn — zonder dat er ooit
een goedkeuringsvenster verscheen. De oorzaak bleek niet te zitten in het
vooraf wegschrijven van de goedgekeurde hash (zoals eerst gedacht), maar
in de back-upmap die `test-install.sh` zelf maakte: die stond als volle
kopie (mét een `plugin.toml` met hetzelfde plugin-id) rechtstreeks naast
de echte pluginmap, binnen precies de map die Open CAD Studio zelf aftast
op elke submap met een eigen plugin.toml. Welke van de twee mappen de
host dan laadt hangt af van een niet-gegarandeerde besturingssysteem-
volgorde — soms de juiste, soms de oude back-up, zonder foutmelding.
Vastgesteld door de echte broncode van Open CAD Studio zelf te lezen op
de exacte vastgepinde versie (v2026.51), niet door te gokken.

Opgelost in alle vier de installatie-/terugzetscripts: de back-up staat
nu buiten de map die Open CAD Studio aftast, een oude back-up op de
foutgevoelige plek wordt bij de volgende installatie herkend en mag
verwijderd worden, en elk installatiescript eindigt met een controle die
waarschuwt als er toch nog een andere map met hetzelfde plugin-id
gevonden wordt. Zie `DEVELOPMENT_CONTEXT.md` voor de volledige analyse.

## v0.5.1 — boomregels tonen alleen hun eigen naamdeel

Een regel in de boomstructuur toonde de volledige, onderstreepte objectnaam,
die bij elk niveau dieper de hele naam van alle voorouders herhaalde (bijv.
`KANTOPSLUITING_GELEIDEBAND` onder `KANTOPSLUITING`, en daaronder weer
`KANTOPSLUITING_GELEIDEBAND_50X200`) — niet wat Infradesign's eigen
NLCS-boom doet (daar toont elke regel alleen zijn eigen stuk: `GELEIDEBAND`,
dan `50X200`). Dat is nu gecorrigeerd: een regel laat alleen het deel zien
dat ná zijn bovenliggende regel komt. Gecontroleerd tegen de hele echte
NLCS-objecthiërarchie (niet alleen de ene tak uit het rapport): van de 3289
echte ouder/kind-paren gebruikt 3182 een liggend streepje (`_`) als
scheidingsteken en 107 een koppelteken (`-`, alle "...-OPNIEUW STELLEN"-
objecten) — geen enkele wijkt af. Puur een wijziging van wat een boomregel
LAAT ZIEN: de echte objectnaam (zoeken, laagnaam-opbouw, ...) blijft overal
ongewijzigd het volledige woord.

## v0.5.0 — discipline is een echt laagnaamsegment: een correctie, geen gewone feature

Dit is geen nieuwe functie maar het rechtzetten van een eerdere, foute
conclusie uit dit project zelf (zie `DEVELOPMENT_CONTEXT.md`).

- **Laagnamen hebben nu écht `STATUS-DISCIPLINE-HOOFDGROEP-OBJECT[-VARIANT]`**
  als opbouw (bijv. `N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G`) —
  eerder dacht dit project dat discipline geen eigen segment in de laagnaam
  was. Dat bleek gebaseerd op het verkeerde deel van de NLCS-spec: het
  document waar dat op gebaseerd was (`functionalspecification`) noemt
  discipline nergens, maar zégt ook nergens dat het geen segment is — een
  ander, gedetailleerder document (`requirementscadmodels`) legt de
  volgorde expliciet vast, met discipline erin. Vastgesteld met de echte
  spec-tekst én twee van je eigen echte laagnamen.
- **De RVV-verkeersbordenlagen zijn altijd al gewoon geldig geweest.**
  Een eerdere conclusie dat `N-WE-IE-VERKEERSTEKEN_BORD_S` en vergelijkbare
  lagen "niet-NLCS-conform" waren, was dus ook fout — dat was precies
  gebaseerd op de verkeerde aanname hierboven. Dat is nu gecorrigeerd in
  `nlcs_core` zelf: alle 602 laagnamen in je eigen RVV-bibliotheek
  valideren nu als geldige NLCS-laagnamen.
- **Het Hoofdgroep-veld in "NLCS laag kiezen" is vervangen door
  "Vakdiscipline".** Hoofdgroep komt voortaan altijd automatisch van het
  object dat je kiest (via zoeken of de boomstructuur) — dit repareert ook
  een echte bug waarbij een laag met de verkeerde hoofdgroep kon worden
  aangemaakt als je over hoofdgroepen heen zocht zonder het oude
  Hoofdgroep-veld bij te werken. Vakdiscipline staat standaard op **WE
  (Wegenbouw)** (jouw eigen gebruikelijke keuze), onthouden tussen
  heropeningen van het paneel, en je kunt hem altijd zelf aanpassen (bijv.
  bij een rioleringstekening). De knop "Toon hoofdgroep in boom" is
  vervallen, samen met het veld dat hij verbond.
- **De `X-XX-AL`-regel wordt nu ook echt afgedwongen bij het aanmaken van
  een laag**, niet alleen achteraf gecontroleerd: discipline `XX` wordt
  geweigerd tenzij hoofdgroep `AL` en status `X` allebei kloppen, en
  andersom.
- `nlcs-zoek` heeft een nieuwe `--discipline <code>`-vlag (standaard `WE`)
  voor `<zoekterm>` en `--export-lagenlijst`; `--laag` en de
  afwijkingen-opdrachten (`--override-*`) verwachten nu laagnamen mét
  discipline-segment.
- 75 tests (allemaal herzien voor de nieuwe laagnaamopbouw, niet alleen
  aangepast om te slagen) slagen, inclusief een nieuwe test met je eigen
  echte voorbeeld-laagnaam. Niet getest: hoe het "Vakdiscipline"-veld er
  echt uitziet in een live Open CAD Studio-paneel.

## v0.4.0 — boomstructuur reageert nu direct, "Boom verversen" vervalt

Wat je bij het begin van dit project al wilde: een regel in de
boomstructuur kiezen en meteen het resultaat zien, zonder een aparte knop.
Mogelijk geworden doordat Open CAD Studio zelf is bijgewerkt (v2026.51,
API v66) — niet door iets slims aan onze kant, zie hieronder.

- **Vereist Open CAD Studio v2026.51 of later (API v66).** De plugin
  pint nu `ocs_plugin_api` op de echte `v2026.51`-tag (was v2026.49/API
  46) — nagetrokken in de officiële broncode zelf, niet aangenomen op
  basis van een GitHub-issue-reactie (zie hieronder waarom dat ertoe
  deed).
- **De knop "Boom verversen" is verwijderd.** API v65 voegde
  `on_notification_with_host` toe aan `ocs_plugin_api` — een
  meldingen-callback die (in tegenstelling tot de oude
  `on_notification`) wél toegang tot de host heeft. Een regel kiezen in
  de boomstructuur klapt hem nu niet alleen open/dicht, maar tekent de
  boom ook meteen opnieuw, in dezelfde klik — precies de modeless,
  Infradesign-achtige ervaring die aan het begin van dit project werd
  gevraagd.
- **Dubbelklikken blijft correct**: nagetrokken dat de twee meldingen die
  een echte dubbelklik oplevert ("change" dan "double_click") nog steeds
  maar één keer toggelen én hertekenen, niet twee keer — anders zou een
  dubbelklik zichzelf teniet doen of twee keer flikkeren.
- Twee andere knoppen ("Toon hoofdgroep in boom", "Vernieuw variant")
  hadden dezelfde onderliggende beperking en zouden nu ook automatisch
  kunnen — bewust **niet** meegenomen in deze ronde, dat was niet wat er
  gevraagd werd.
- Hoe de juiste API-versie (66, niet de "v67" uit de GitHub-issue-reactie
  of de v68 die `main` inmiddels had) is vastgesteld: rechtstreeks uit de
  getagde hostbroncode gelezen, en gekruiscontroleerd tegen de al
  bijgewerkte `openaec.open-infra-civiel`-plugin op dit systeem (dezelfde
  `api_version = 66`). Zie `DEVELOPMENT_CONTEXT.md` voor de volledige
  onderbouwing, inclusief de bijbehorende `acadrust_source`-pin.
- 75 tests (was 74 vóór deze ronde — twee tests vervangen door twee
  nieuwe die de automatische herteken-stap zelf controleren) slagen.
  Gecontroleerd met een dry-run-installatie naar een tijdelijke map (niet
  de echte installatie): de bijgewerkte plugin bouwt, de hash in
  `plugin.lock.json` klopt, `api_version = 66` staat in de geïnstalleerde
  `plugin.toml`. Niet getest: een echte herstart-cyclus in een live Open
  CAD Studio-sessie (zelfde beperking als altijd).

## Ontwikkelhulpmiddel — `test-install.*` schrijft de plugin-hash nu zelf weg

Geen pluginwijziging, dus geen nieuwe versie — dit verandert alleen hoe
`scripts/test-install.sh`/`.ps1` installeren, niet wat de plugin doet.

Open CAD Studio onthoudt per plugin een vertrouwde sha256 in
`plugin.lock.json`. Omdat het installatiescript het plugin-bestand steeds
in dezelfde map overschrijft, klopte die hash na elke nieuwe build niet
meer — Open CAD Studio toonde dan een goedkeuringsdialoog die pas bij de
*volgende* herstart inging, dus elke versie-bump kostte twee herstarts in
plaats van één. Het installatiescript berekent nu zelf de sha256 van de
zojuist gebouwde plugin en schrijft die direct in `plugin.lock.json`
(via een nieuw, niet voor gebruikers bedoeld hulpprogramma,
`nlcs-lock-update`), zodat één herstart voortaan genoeg is. Lukt dat om
wat voor reden dan ook niet, dan meldt het script dat expliciet en val je
terug op het oude twee-herstarts-gedrag — er wordt nooit geraden aan een
`plugin.lock.json` met een onverwachte vorm.

## v0.3.0 — hernoemd naar Open NLCS Studio, BricsCAD-kant vervallen

Een bewuste koerswijziging, geen bugfix-ronde. De BricsCAD/AutoLISP-kant
van dit project is helemaal losgelaten; alle aandacht gaat voortaan naar
Open CAD Studio. Het project heet vanaf nu **Open NLCS Studio** (was
NLCS-Opentool).

- GitHub-repository hernoemd: `groetg/NLCS-Opentool` →
  `groetg/Open-NLCS-Studio`.
- Plugin-id, naam en XDATA-app-naam overal hernoemd
  (`nl.groet.nlcs_opentool` → `nl.groet.open_nlcs_studio`,
  "NLCS-Opentool" → "Open NLCS Studio"). De commando's zelf
  (`NLCS_LAAG`, `NLCS_DIAG`, ...) blijven **ongewijzigd** — alleen de
  identiteit eromheen is hernoemd.
- De map voor eigen afwijkingen is meeverhuisd:
  `~/.config/nlcs-opentool/` → `~/.config/open-nlcs-studio/`
  (`%APPDATA%\NLCS-Opentool\` → `%APPDATA%\Open-NLCS-Studio\` op Windows).
  Een bestaande afwijking op de oude plek wordt niet automatisch
  overgezet — dat is een lichte, snel opnieuw in te stellen voorkeur, geen
  data die een migratie verdient.
- De hele BricsCAD/AutoLISP-codebase is verwijderd (`src/`, `install/`,
  `brx/`) — dit project is nu uitsluitend nog de Open CAD Studio-plugin.
- `scripts/test-install.sh`/`.ps1` bieden nu aan om de oude, wees geworden
  pluginmap (`nl.groet.nlcs_opentool`) op te ruimen bij een nieuwe
  installatie.
- Positionering aangescherpt: Open NLCS Studio is bedoeld als aanvulling op
  [Open Infra Studio](https://github.com/OpenAEC-Foundation/Open-Infra-Studio)
  — die laatste regelt de GIS-/locatiekant (BGT, kadaster, KLIC), Open NLCS
  Studio de teken-/laagnaamkant. Er is nu geen technische koppeling tussen
  de twee, dat wordt eerlijk zo benoemd.
- `README.md` helemaal herschreven rond de nieuwe naam en positionering,
  inclusief een persoonlijke motivatietekst — die laatste is bewust nog
  niet meegenomen in deze push zonder jouw akkoord, zie het bijbehorende
  terugkoppelbericht.

**Wat niet veranderd is**: het NLCS-datamodel, de laagnaamregels, de
status-workflow — kortom, alles wat de plugin daadwerkelijk doet. Dit was
een naam-/documentatieronde, geen gedragswijziging. Geen nieuwe
geautomatiseerde tests nodig voor een pure hernoeming; dat de bestaande
70 tests gewoon blijven slagen ná de hernoeming is de controle dat er
niets kapot is gegaan.

## Fase 2, v0.2.6 — een regel kiezen klapt hem meteen open/dicht

Goed nieuws eerst: de herbouwde boomstructuur uit v0.2.5 werkt — bevestigd
door jou. Dit is dus een verfijning, geen reparatie.

Je vroeg om dubbelklikken op een regel (zoals in elke bestandsverkenner)
in plaats van eerst een regel kiezen en dan een aparte knop ergens anders
in het paneel aanklikken. Ik heb dit onderzocht en kan eerlijk zeggen:
**dubbelklikken rechtstreeks iets laten doen is bij deze versie van Open
CAD Studio niet mogelijk** — niet omdat ik het niet geprobeerd heb, maar
omdat de programmeerkoppeling die ik moet gebruiken letterlijk geen
toegang tot het scherm geeft op het moment dat een regel (dubbel)geklikt
wordt; alleen een knop kan dat. Dat gold al voor zoveel andere dingen in
deze plugin en geldt hier ook.

**Wat wel kan, en nu is gebouwd**: een regel KIEZEN klapt hem al meteen
open of dicht (geen aparte beslissing meer nodig over welke knop daarbij
hoort) — alleen het ZICHTBAAR maken van die wijziging op het scherm
vereist nog altijd één druk op de knop (nu "Boom verversen" genoemd, was
"Open/dichtklappen"). Je hoeft dus niet meer te bedenken "is dit de juiste
knop voor deze regel" — dat gebeurt nu vanzelf zodra je de regel kiest; je
klikt alleen nog op "Boom verversen" om het resultaat te zien, en dat mag
ook pas nadat je meerdere regels achter elkaar hebt aan-/uitgeklapt. "Kies
dit object" blijft precies zoals hij was.

**Eerlijk gezegd**: ook dit kon ik niet live tegen de draaiende plugin
testen (zelfde reden als altijd — ik verander niets aan jouw installatie
zonder dat je zelf opnieuw installeert). Wel heb ik tijdens het bouwen
zelf een echte fout gevonden en opgelost vóórdat die ooit bij jou terecht
was gekomen: een dubbelklik stuurt techisch gezien twee meldingen achter
elkaar (eerst "klik", dan "dubbelklik"), en een eerste, voor de hand
liggende aanpak zou die regel daardoor twee keer omklappen — per saldo
dus niets doen bij een dubbelklik, terwijl een enkele klik wél zou werken.
Dat is nu getest en opgelost.

## Fase 2, v0.2.5 — de boomstructuur helemaal opnieuw gebouwd

Je stuurde de exacte klikvolgorde ("ik klik op Hoofdgroep, selecteer
Riolering, wil dan naar RI-Riolering en dan weer een stapje lager naar
DRAINAGE, maar dat kan ik dan niet") plus een schermafbeelding van
Infradesign's eigen NLCS-boomstructuur. Dat maakte twee dingen duidelijk:

1. **Er zat een echte dieptebeperking in de vorige versie**: dieper dan
   één niveau onder een hoofdgroep openklappen werkte niet. Bevestigd en
   opgelost.
2. **Het echte probleem was het ontwerp zelf, niet een bug.** De vorige
   boomstructuur verving steeds de hele lijst door één niveau (met
   "Terug" om weer omhoog te gaan) — Infradesign's boom laat juist
   meerdere takken TEGELIJK openstaan, in één doorlopende, ingesprongen
   lijst. Dat is wat je probeerde te gebruiken, en het kon niet, want zo
   werkte het niet.

**Daarom is dit geen patch, maar een echte herbouw**: de boomstructuur is
nu een echte, aanhoudende uitklapbare boom, met ▸/▾-tekens per regel, net
als in Infradesign. Een tak openklappen laat nooit een andere al-open tak
ergens anders in de boom dichtklappen — precies het gedrag uit je
schermafbeelding. "Terug" is daardoor niet meer nodig (dichtklappen doet
je door nogmaals op dezelfde regel te klikken) en is vervangen door een
nieuwe knop **"Toon hoofdgroep in boom"**, die het Hoofdgroep-veld bovenin
en de boomstructuur voor het eerst echt met elkaar verbindt.

Werkend voorbeeld, met jouw eigen casus nagebouwd tegen de echte data:
**RI ▸ DRAINAGE ▸ DRAINAGE_PUT ▸ DRAINAGE_PUT_DOORSPUITPUT ▸
DRAINAGE_PUT_DOORSPUITPUT_PE** (laag `N-RI-DRAINAGE_PUT_DOORSPUITPUT_PE-G`)
— vier niveaus diep, precies zoals in jouw schermafbeelding (BOB/
DRAINAGE/PUT/DOORSPUITPUT/BETON-PE). Zie `TESTEN.md` voor de uitgeschreven
stappen.

**Eerlijk gezegd**: dit heb ik dit keer niet live tegen de draaiende
plugin kunnen uittesten — jouw eigen sessie draaide nog de vorige versie
toen ik hiermee bezig was (ik heb niets op jouw draaiende installatie
veranderd, zoals altijd). Alle genoemde diepte-/niet-dichtklappen-gedrag
is wel gedekt door nieuwe, geautomatiseerde tests tegen de echte RI-tabel
(inclusief de hierboven genoemde viervoudige diepte). Graag opnieuw
installeren en de stappen in `TESTEN.md` proberen.

## Fase 2, v0.2.4 — leeg lijntype, boomstructuur opnieuw onderzocht, variant-ververs-knop

- **Een leeg lijntype blokkeerde "Laag aanmaken" onterecht.** Bij objecten
  waarvan de NLCS-tabel voor een status helemaal geen eigen lijntype
  opgeeft (zoals `KANTOPSLUITING_TROTTOIRBAND_130X150-OP DE KOP` bij
  status Nieuw) gaf de plugin de onzinnige melding "linetype '' is niet
  geladen". Dat was onterecht: een leeg lijntype in de NLCS-tabel betekent
  gewoon "geen eigen lijntype, gebruik de standaard" — niet "een lijntype
  dat ontbreekt". Dit bleek **geen zeldzame uitzondering**: 84 van de 3707
  objecten hebben ergens een leeg lijntype, waarvan 53 alleen al bij status
  Nieuw. Nu wordt een leeg lijntype gewoon als "gebruik de standaard"
  behandeld.
- **De boomstructuur opnieuw grondig onderzocht**, na een derde melding dat
  hij niet verder komt dan de hoofdgroep. Ik heb dit keer niet alleen de
  knoppen aangestuurd en teruggelezen wat de plugin zelf zegt, maar ook
  **echt een laag laten aanmaken** voor een object dat alleen via de
  boomstructuur te kiezen was, en gecontroleerd of die laag écht in de
  tekening staat — en dat klopte, twee keer. Ik kan dit probleem dus nog
  steeds niet zelf reproduceren; zie "Eerlijk gezegd" hieronder.
- **Nieuwe knop "Vernieuw variant"** naast het Variant-veld. Als je na het
  zoeken een ánder object uit de lijst "Object" kiest dan het eerste
  resultaat, bleef het Variant-veld de varianten van het EERSTE resultaat
  tonen — dat kon zomaar de reden zijn dat een variant als Arcering (-A)
  onbereikbaar leek, terwijl die wel degelijk bestaat voor het object dat
  je net gekozen had. Klik na het wisselen van object op "Vernieuw
  variant" om de lijst kloppend te maken.
- Beslissing vastgelegd: het kiezen van een specifiek arceringspatroon
  gebeurt pas in Fase 3's `NLCS_ARCERING`, niet hier in `NLCS_LAAG` — zie
  `DEVELOPMENT_CONTEXT.md`.

**Eerlijk gezegd, over de boomstructuur**: dit is de derde melding dat hij
vastloopt bij de hoofdgroep, en ik kan het zelf — met de meest
betrouwbare test die ik kon bedenken (een laag écht laten aanmaken en de
tekening zelf nakijken, niet alleen een tekstmelding teruglezen) — niet
reproduceren. Ik kan ook geen schermafbeelding van het paneel zelf maken
(mijn screenshot-gereedschap kan alleen de tekening zelf vastleggen, niet
de zijpanelen). Ik heb daarom de code nogmaals helemaal doorgelezen en kan
geen fout vinden die "Open" zou kunnen blokkeren. Kun je me de **exacte
volgorde van klikken** doorgeven die bij jou vastloopt? Bijvoorbeeld: klik
je eerst op een regel in de lijst vóórdat je op "Open" klikt, of klik je
meteen op "Open"? Gebruik je het toetsenbord of de muis om een regel te
selecteren? Dat helpt enorm om dit verder te kunnen uitzoeken.

## Fase 2, v0.2.3 — zoeken niet meer beperkt tot één hoofdgroep, boomstructuur duidelijker

Twee dingen, gevonden na jouw test van v0.2.2 ("ik kan alleen de hoofdgroep
kiezen" en zoeken op "kantopsluiting" dat niets vond):

- **"Zoek object" doorzoekt nu weer alles**, ongeacht wat er op dat moment
  in het Hoofdgroep-veld staat — precies zoals `nlcs-zoek` op de
  commandoregel altijd al deed. De vorige versie filterde zoekresultaten
  stilletjes op de op dat moment gekozen hoofdgroep; met Hoofdgroep nog op
  de standaardwaarde ("AL") leverde zoeken op "kantopsluiting" dan niets
  op, terwijl die objecten gewoon bestaan (ze horen bij hoofdgroep VH). Dit
  heb ik live tegen de draaiende plugin bevestigd: dezelfde zoekopdracht
  vond pas iets zodra Hoofdgroep op VH stond — en vindt nu, met deze fix,
  meteen iets ongeacht het Hoofdgroep-veld.
- **De boomstructuur werkte in werkelijkheid al correct** — dat heb ik ook
  live bevestigd: hoofdgroep VH kiezen en op **Open** klikken liet wel
  degelijk de objecten daaronder zien. Het echte probleem was dat "Kies dit
  object" óók al op het hoofdgroep-niveau aanklikbaar was, en daar altijd
  een foutmelding gaf die makkelijk over het hoofd te zien is (onderaan de
  commandoregel, niet in het paneel zelf). Nu is "Kies dit object" (en
  "Terug") pas aanklikbaar zodra je ook echt binnen een hoofdgroep zit —
  op het hoofdgroep-niveau is alleen **Open** nog beschikbaar, zodat de
  verkeerde knop niet meer per ongeluk te kiezen is.

**Eerlijk gezegd, en dit keer met beter nieuws dan de vorige rondes**: deze
twee dingen kon ik dit keer wél live tegen de echte, draaiende plugin
narekenen — niet alleen in een geïsoleerde testomgeving. Via de
automatiseringskoppeling kon ik precies dezelfde knoppen en velden
aansturen als jijzelf, en zag ik de precieze foutmelding die jij waarschijnlijk
over het hoofd had gezien. Dat is een verbetering ten opzichte van v0.2.1/
v0.2.2, waar ik dat soort directe bevestiging niet kon krijgen.

## Fase 2, v0.2.2 — laag-aanmaken-fout, hoofdgroep-weergave en boomstructuur

Drie dingen in één keer, allemaal in "NLCS laag kiezen":

- **De fout bij "Laag aanmaken" is opgelost.** Bij een nieuw object waarvan
  het lijntype nog niet in de tekening geladen is (zoals
  `KANTOPSLUITING_GAZONBAND_150X400`, met het eigen NLCS-lijntype
  "VH-GAZONBAND-SO") probeerde de plugin de laag toch meteen actief te
  maken, ook al was hij niet echt aangemaakt — dat gaf de verwarrende
  melding "...does not exist". Nu controleert de plugin eerst zelf of de
  laag al bestaat en of het lijntype beschikbaar is, vóórdat er iets
  geprobeerd wordt, en krijg je bij een ontbrekend lijntype een duidelijke
  Nederlandse melding in plaats van een halve laag. Lijntypes zelf laden
  hoort bij een latere fase.
- **De Hoofdgroep-lijst onthoudt nu je keuze.** Elke keer dat je het
  paneel opnieuw opende, sprong het Hoofdgroep-veld terug naar de eerste
  letter van het alfabet op het scherm, terwijl je eigen keuze van eerder
  in diezelfde sessie intern gewoon nog gebruikt werd voor de laagnaam —
  dus de laag klopte, maar het scherm loog. Dat is nu gesynchroniseerd.
- **Nieuw: een boomstructuur om objecten te kiezen**, naast de bestaande
  zoekbalk — net als "Objecten beheren" in InfraCAD. Klap een hoofdgroep
  open, dan een objectgroep, tot je bij het gewenste object bent, en kies
  het. Dit paneel heeft geen echte boom-widget zoals in InfraCAD; dit is
  de dichtstbijzijnde haalbare vorm (één niveau tegelijk, met "Open" en
  "Terug"-knoppen) — zie `DEVELOPMENT_CONTEXT.md` voor waarom en wat een
  betere oplossing zou vergen.

**Eerlijk gezegd**: dezelfde beperking als bij v0.2.1 geldt nog steeds — ik
kan dit niet volledig zelf in een levende Open CAD Studio-sessie
uittesten, omdat mijn testomgeving niet betrouwbaar laat zien of een
plugin echt laadt. Alle drie veranderingen zijn wel gedekt door
geautomatiseerde tests tegen de echte NLCS-data (zoals het exacte object
uit jouw foutmelding), maar dat is geen vervanging voor een echte test in
Open CAD Studio zelf.

## Fase 2 — de echte Open CAD Studio-plugin

- Er is nu een echte, installeerbare plugin voor Open CAD Studio: een
  **NLCS-tab** op het lint met **NLCS laag kiezen** (een paneel dat je door
  status → hoofdgroep → object zoeken → variant leidt), **NLCS diagnose**
  (kopieerbare technische info in plaats van een screenshot), **Zoek
  object** en **Laag aanmaken**.
- Je eigen kleurafwijkingen uit Fase 1 werken nu ook automatisch mee in de
  plugin.
- Tijdens het bouwen bleek dat de plugin per ongeluk tegen een nieuwere
  versie van Open CAD Studio's eigen programmeerkoppeling was gebouwd dan
  de versie die hier geïnstalleerd staat — opgelost door exact aan te
  sluiten bij wat je al werkende andere plugins (zoals Land Survey)
  gebruiken.
- **Belangrijk, nog niet afgerond**: ik kon de plugin dit keer niet volledig
  zelf in een levende Open CAD Studio-sessie uittesten zonder jouw eigen
  profiel te gebruiken (dat mocht niet, om je lopende werk niet te
  verstoren) — mijn geïsoleerde testmethode laadde zelfgeïnstalleerde
  plugins om een onbekende reden helemaal niet. Alle bouw- en
  codecontroles zijn wel gedaan en groen; de echte proef op de som is aan
  jou via `TESTEN.md`.

## Fase 1, correctie — de "rare" laagnamen in je RVV-bibliotheek uitgezocht

Vorige keer meldde ik dat de laagnamen in je eigen RVV-verkeersborden
(bijv. `N-WE-IE-VERKEERSTEKEN_BORD_S`) een nog-niet-ondersteunde, geldige
NLCS-laagvorm leken te zijn. Dat bleek na echt onderzoek in de officiële
NLCS-documentatie **niet te kloppen** — het zijn gewoon oudere laagnamen uit
je eigen bronbestand die niet aan de huidige NLCS-standaard voldoen (het
juiste bord `VERKEERSTEKEN_BORD` hoort bij hoofdgroep `VW`, niet `IE`, en
`WE` is geen hoofdgroep). Niets stuk, niets te "repareren" in de laagnaam-
ontleder zelf: die werkte al goed voor echte NLCS-laagnamen. Wel toegevoegd:
een strengere controle (`LayerName::parse_validated`) die dit soort
afwijkende laagnamen voortaan expliciet en duidelijk afkeurt in plaats van
ze stilzwijgend verkeerd te lezen.

Ook de nog openstaande regel over laag "X-XX-AL" uit de officiële eisen is
nu uitgezocht en geïmplementeerd: dat bleek geen regel over hoe een
laagnaam eruitziet, maar een regel over welke combinaties objecten zoals
een tekenblad of titelblok in de tabel mogen hebben.

Niets in je eerdere testresultaten (`--laag`-voorbeelden, de
27306-regelige `lagenlijst.csv`) is veranderd door deze correctie — die
blijven precies hetzelfde werken.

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

## Fase 2, v0.2.1 — het vastlopen bij opstarten aangepakt

Je meldde dat Open CAD Studio volledig vastliep na het installeren van de
plugin (geen crash, gewoon een bevroren scherm, en de plugin kwam zelfs niet
in het opstartlog voor). Ik heb dit onderzocht en **één concreet, reëel
risico gevonden en verholpen**: de plugin las bij het opstarten (tijdens het
moment dat Open CAD Studio zelf op de plugin wacht) meteen alle NLCS-data in
om de hoofdgroepenlijst te vullen voor het paneel. Dat hoort daar niet thuis
— nu wordt die lijst pas opgehaald op het moment dat je echt op "NLCS laag
kiezen" klikt, niet meer tijdens het opstarten zelf.

**Eerlijk gezegd**: ik kon dit vastlopen niet zelf exact naspelen. Mijn
testomgeving bleek namelijk een eigen probleem te hebben — zelfs een plugin
waarvan we al wéten dat hij bij jou gewoon werkt (Land Survey) liep in mijn
testomgeving op precies dezelfde manier vast. Dat betekent dat mijn
testmethode hier niets zinnigs over kan zeggen, in beide richtingen. De fix
hierboven is dus gebaseerd op grondig doorlezen van de code, niet op "ik zag
het probleem verdwijnen". De echte proef is aan jou: installeer deze versie
(0.2.1) en test opnieuw.