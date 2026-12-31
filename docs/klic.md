# KLIC importeren

Typ `KLIC` of klik op **KLIC** bij Tools, groep Ondergrond. Kies de zip van het Kadaster, of het
bestand `GI_gebiedsinformatielevering_….xml` als de melding al is uitgepakt. Het pad van een map
intypen kan ook.

## Laagnamen

Vast zijn status `B` (bestaand) en discipline `OI` (ondergrondse infrastructuur). Objecten komen uit
de NLCS-tabellen; kleur, dikte en lijntype ook.

| In de melding | Laag |
|---|---|
| Datatransport | `KL-DATA`, `DATA_GLASVEZEL`, `DATA_CAI`, `DATA_KABELBUNDEL`, `DATA_KABELKOKER` |
| Elektriciteit | `KL-ET_LS`, `ET_MS`, `ET_HS`, `ET_ZHS` |
| Gas | `KL-GAS_LD`, `GAS_HD` |
| Water, warmte | `KL-WATER`, `WARMTENET` |
| Riool | `RI-DWA_…`, `HWA_…`, `GWA_RIOOLLEIDING`, `PERSLEIDING`, `HWA_KOLK`, putten |
| Mantelbuis | `…_MANTELBUIS` van het net |
| Weesleiding | `KL-WEESLEIDING`, met de tekst WEESLEIDING |
| Gebied van de melding | `KL-GRENS_ONDERZOEK`, graafgebied `KL-GRENS_WERK` |

Element `G` is de lijn, `S` het NLCS-symbool, `M` maatvoering, `T18` tekst en `V` het vlak van een
eis voorzorgsmaatregel. Een hulpstuk waar de NLCS geen symbool voor heeft, is een rondje op `G`.

## Punten zonder type

Een netbeheerder hoort bij een punt te zeggen wat het is, maar doet dat vaak niet.

- Komen er twee of meer leidingen van het vrijvervalriool samen, dan wordt het punt een inspectieput
  op `…_RIOOLPUT`. Bij **Soort** staat dan "put (afgeleid: …)". Dit gebeurt alleen als die gemeente
  zelf nergens putten benoemt.
- Eindigt er maar een leiding, dan blijft het punt onbekend: dat is ongeveer even vaak een kolk als
  een put.
- Onbekende punten zijn een rondje op een laag met `ONBEKEND`, zoals `RI-OVERIG_ONBEKEND`. Het
  verslag telt ze per netbeheerder.

## Eigen aanvullingen

De NLCS heeft hier geen object voor. Het verslag na het importeren noemt ze:

- `…_LOZE LEIDING` bij water, gas en warmte (bij data, elektra en riool bestaat het wel);
- `…_EIS VOORZORGSMAATREGEL`;
- `OVERIG`;
- `…_ONBEKEND`;
- de naam van de netbeheerder, als u daarvoor kiest. De NLCS staat dat bij de KLIC toe.

## Gegevens per onderdeel

Elk onderdeel krijgt de gegevens uit de melding mee, ook als de netbeheerder niet in de laagnaam
staat. Open CAD Studio toont ze in het venster Eigenschappen onder **KLIC**: netbeheerder, net, soort,
status, materiaal, diameter, breedte, spanning, druk, product, aantal kabels, ligging,
nauwkeurigheid, geldig vanaf, bijschrift, omschrijving, kenmerk en meldnummer. Wat de netbeheerder
niet invult, staat er niet. De maten staan er zoals geleverd; sommige netbeheerders vergissen zich in
de eenheid. In andere programma's zijn het uitgebreide gegevens (XDATA) onder `OPEN_NLCS_KLIC`.

De legenda (`LEGENDA`) zet de netbeheerder achter de omschrijving. Netbeheerders op dezelfde laag
staan samen op een regel; met de naam in de laagnaam krijgt elk een eigen regel.

Contactgegevens die een netbeheerder in een toelichting zet, nemen we niet over.

## Kleuren

Met KLIC-kleuren krijgt de laag de kleur; de objecten blijven op "Volgens laag". Lagen die al in de
tekening staan, houden hun kleur.

## Wat niet wordt getekend

Topografie van een netbeheerder, en plekken met een profielschets of andere pdf. Het verslag telt ze.
