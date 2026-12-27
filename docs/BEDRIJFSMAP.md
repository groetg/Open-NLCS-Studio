# De bedrijfsmap

Met een bedrijfsmap maak je tekenafspraken voor het hele bedrijf. Eigen objecten
en symbolen in die map staan bij alle tekenaars in de lijst, met `[bedrijf]`
erachter. Alleen de beheerders kunnen er iets aan veranderen.

> De bedrijfsmap zit in de eerstvolgende versie na v0.32.0.

## Welke map kies je?

> [!IMPORTANT]
> Kies een map waarvoor deze rechten gelden:
>
> | Wie | Recht op de map en alle submappen |
> |---|---|
> | **Gebruikers** (alle tekenaars) | **alleen lezen** |
> | **Beheerders** (een paar mensen) | **lezen en bewerken**: bestanden en mappen maken, wijzigen en verwijderen |
>
> De plugin heeft zelf geen accounts of wachtwoorden. De rechten op de map bepalen
> wie beheerder is. Kan iedereen in de map schrijven, dan is iedereen beheerder.

Het mag elke map zijn die op de computer van de tekenaar te openen is:

- **Een netwerkmap**, bijvoorbeeld `N:\CAD\NLCS-bedrijf` of `\\server\cad\NLCS-bedrijf`.
- **Een map van SharePoint, OneDrive of Nextcloud.** Laat het programma van die
  dienst de map naar elke computer synchroniseren en kies die map op de computer.
  Een webadres (`https://...`) werkt niet.

Gebruik een aparte map, alleen voor dit doel.

## Rechten instellen

Maak bij voorkeur een groep, bijvoorbeeld *NLCS-beheer*. Een beheerder toevoegen of
weghalen is dan alleen een wijziging in die groep.

| Waar staat de map? | Gebruikers | Beheerders |
|---|---|---|
| Windows-netwerkmap | Lezen | Wijzigen |
| SharePoint of OneDrive | Kan weergeven | Kan bewerken |
| Nextcloud | Delen zonder bewerkrechten | Delen met rechten voor maken, bewerken en verwijderen |

De namen kunnen per versie iets verschillen. Op een Windows-netwerkmap gelden de
rechten van de share en van de map samen: de strengste van de twee telt.

## In gebruik nemen

**De beheerder doet dit één keer:**

1. Maak de map en stel de rechten in.
2. Open in het NLCS-paneel de tab **Instellingen** en kies de map bij
   **Bedrijfsmap**.
3. Klik op **Inrichten**. De plugin zet er een kenmerkbestand en twee submappen in.

**Elke gebruiker daarna:**

1. Kies in de tab **Instellingen** dezelfde map.
2. Onder de knoppen staat hoeveel objecten en symbolen er in gebruik zijn.

### Controleer de rechten

Onder de knoppen staat ook wat je met de map mag:

- Bij een **beheerder**: "U kunt deze map beheren."
- Bij een **gebruiker**: "Alleen een beheerder kan ze wijzigen."

Ziet een gewone gebruiker de eerste tekst, dan heeft die te veel rechten op de map.
Controleer dit bij minstens één gebruiker voordat je de map breed inzet.

## Afspraken toevoegen en verwijderen

Dit kan alleen als beheerder.

- **Een object:** kies in de boom het object waar het onder komt en klik op
  **+ Eigen**.
- **Een symbool:** kies de modus Symbolen en een object, en klik op **+ Eigen**
  naast **Invoegen**.

Zet in het venster het vinkje bij **Voor het hele bedrijf**. Zonder dat vinkje is
het object of symbool alleen voor jezelf.

Verwijderen gaat met **− Eigen** bij een object en **−** bij een symbool. Een
verwijderd symbool gaat naar de submap `verwijderd` van de bedrijfsmap. Wat al in
een tekening staat, blijft staan.

## Wanneer zien anderen een wijziging?

De plugin werkt de afspraken bij als Open CAD Studio start, en als je in de tab
Instellingen op **Bijwerken** klikt. Bij SharePoint, OneDrive en Nextcloud moet de
wijziging eerst op de computer gesynchroniseerd zijn.

Elke computer houdt een kopie bij. Is de map niet bereikbaar, bijvoorbeeld
onderweg, dan geldt de laatste kopie.

## De map vastleggen (voor ICT)

ICT kan de map op een computer vastleggen. Gebruikers kunnen dan in de plugin geen
andere map kiezen. Zet het pad op één regel in dit bestand:

| Systeem | Bestand |
|---|---|
| Windows | `%ProgramData%\Open-NLCS-Studio\bedrijfsmap.txt` |
| Linux en macOS | `/etc/open-nlcs-studio/bedrijfsmap.txt` |

Zorg dat alleen een systeembeheerder dit bestand kan wijzigen. Een gesynchroniseerde
map staat bij elke gebruiker ergens anders. Gebruik daarom `~` of een
omgevingsvariabele:

```text
%USERPROFILE%\Bedrijfsnaam\CAD - NLCS-bedrijf
```

De map moet al ingericht zijn door een beheerder. Doe dat voordat je hem vastlegt:
daarna werkt **Inrichten** op die computer niet meer.

## Wat staat er in de map?

```text
open-nlcs-bedrijf.json     kenmerk; laat dit bestand staan
objecten/                  één bestand per object
symbolen/                  één DWG per symbool, in een map per object
verwijderd/                verwijderde symbolen
```

Zonder het kenmerkbestand werkt de plugin niets bij. Zo raakt niemand zijn afspraken
kwijt als een netwerkmap even niet gekoppeld is en daardoor leeg lijkt.

## Wat het niet doet

- **Kleuren, lijndiktes en lijntypen** voor het hele bedrijf kunnen nog niet.
- De plugin houdt niemand tegen die in Open CAD Studio zelf een laag aanpast of de
  plugin uitzet.

## Problemen oplossen

| Melding of probleem | Oplossing |
|---|---|
| "Dit is nog geen bedrijfsmap." | De beheerder klikt eerst op **Inrichten**. Of je hebt een submap gekozen: kies de map waar `open-nlcs-bedrijf.json` in staat. |
| "Deze map is niet te vinden." | Controleer of de netwerkmap gekoppeld is, of het synchronisatieprogramma draait. |
| "Niet bijgewerkt (...)" | De map is niet bereikbaar. De laatste kopie blijft gelden; klik later op **Bijwerken**. |
| Het vinkje "Voor het hele bedrijf" ontbreekt | Je hebt geen schrijfrechten op de map, of er is geen bedrijfsmap in gebruik. |
| "ICT heeft de bedrijfsmap voor deze computer vastgelegd." | Alleen ICT kan de map op deze computer wijzigen. |
