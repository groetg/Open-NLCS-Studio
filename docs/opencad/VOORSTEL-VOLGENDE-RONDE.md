# Voorstel voor de volgende ronde (maximaal drie punten)

Datum: 2026-12-16. Bedoeld om uit te kiezen; er is nog niets gebouwd of
gecommit. De onderbouwing staat in `INFRACAD-VERGELIJKING.md` en
`REVIEWPUNTEN-2026-12-16.md`.

## 1. Eén klik: laag klaarzetten én tekencommando starten

- **Wat er verandert:** de zes tekenknoppen (Geometrie, Symbolen, Arcering,
  Vlakvulling, Tekst, Maatvoering) maken de laag aan en starten daarna zelf
  een tekencommando. De host heeft daarvoor `execute_command`
  (`host.rs:2525-2538`). Er komt een rem op dubbele afhandeling, omdat een
  gestart commando de `CommandStateChanged`-melding opnieuw laat afgaan.
- **Klaar wanneer:** ik kies in de boom TROTTOIRBAND, klik op "Geometrie",
  en meteen is laag `…-TROTTOIRBAND-G` actief en loopt `PLINE`; ik teken twee
  punten en de lijn staat op die laag. Niet klaar als alleen de laag actief
  wordt en ik zelf nog moet typen.
- **Niet te verifiëren zonder echte sessie:** of de toetsenbordfocus na een
  klik op het paneel terug naar de tekening gaat, of een tweede commando
  geweigerd wordt als er al iets loopt, en welk standaardcommando per familie
  het beste werkt (vandaag is er geen "laatst gebruikt"-geschiedenis zoals
  InfraCAD heeft).

## 2. Duidelijk aangeven op welke laag je tekent (en rustiger meldingen)

- **Wat er verandert:** het paneel toont vóór het tekenen de laag die eruit
  komt; start je een commando waarvoor geen passende variant bestaat, dan
  verschijnt een duidelijke waarschuwing "u tekent nu op laag X" (de host
  laat `CLAYER` uitlezen, `host.rs:2435-2451`). Daarbij een schakelaar
  "laag automatisch meesturen", zodat een zelfgekozen laag niet stil wordt
  overschreven. De melding "bestond al, nu actief gemaakt" verdwijnt als er
  niets verandert (`lib.rs:1394-1402`).
- **Klaar wanneer:** bij het starten van een commando zonder passende variant
  zie ik binnen hetzelfde moment een waarschuwing met de laag waarop ik nu
  teken; bij een normaal commando op een bestaande NLCS-laag komt er geen
  extra regel in het meldingenvenster bij. Met de schakelaar uit blijft mijn
  eigen laag staan.
- **Niet te verifiëren zonder echte sessie:** of de melding op tijd komt
  (de host meldt het commando pas nadat het actief is, `update/mod.rs:1455`,
  `1470-1476`), en of de waarschuwing bij de eerste klik zichtbaar is.

## 3. Paneel dichter bij InfraCAD: tabbladen, pictogrammen, uitgrijzen

- **Wat er verandert:** echte tabbladen "NLCS-objecten" en "Zoeken" (kan
  sinds API 57, `dialog.rs:516-525`), pictogrammen in plaats van de letters
  L/Z/G/A/V/T/M (sinds API 59/64 en `IconKind::Svg`, `ribbon.rs:62-68`), en
  knoppen uitgegrijsd zolang er geen object gekozen is (sinds API 56,
  `dialog.rs:1032-1042`). De verouderde commentaren over ontbrekende
  tabbladen (`lib.rs:571-573`, `DEVELOPMENT_CONTEXT.md:737`) gaan weg.
- **Klaar wanneer:** het paneel twee tabbladen heeft die met één klik
  wisselen; de tekenknoppen hebben pictogrammen en zijn niet aanklikbaar
  zonder gekozen object. De bestaande tests blijven groen of worden samen
  met de indeling bijgewerkt.
- **Niet te verifiëren zonder echte sessie:** hoe de tabbladen en pictogrammen
  er in Open CAD Studio uitzien en of de doorzoekbare keuzelijst
  (`dialog.rs:1052-1055`) de boom kan vervangen of alleen de objectkeuze
  onder de boom kan versnellen.

## Buiten deze drie, voor later

- `main` bijwerken en een release maken (punt 6 van de reviewpunten) — pas
  na goedkeuring, en samen met de README-bijwerking.
- `DEVELOPMENT_CONTEXT.md` inkorten met een "stand van zaken" bovenaan en
  `lib.rs` opsplitsen (punt 7) — huishoudelijk, geen zichtbaar resultaat in
  de tekening.
- De grote gaten uit de vergelijking (symbolen, arceringen, tekst en
  maatvoering echt plaatsen; Controle; object-viewer) — dat zijn eigen
  rondes, niet iets voor één vervolgstap.
