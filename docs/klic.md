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
| Gebied van de melding | `ZZ-GRENS_ONDERZOEK`, graafgebied `ZZ-GRENS_WERK` |

Element `G` is de lijn, `S` het NLCS-symbool, `M` maatvoering, `T18` tekst en `A` het vlak van een
eis voorzorgsmaatregel. Een hulpstuk waar de NLCS geen symbool voor heeft, is een rondje op `G`.

## Eigen aanvullingen

De NLCS heeft hier geen object voor. Het verslag na het importeren noemt ze:

- `…_LOZE LEIDING` bij water, gas en warmte (bij data, elektra en riool bestaat het wel);
- `…_EIS VOORZORGSMAATREGEL`;
- `OVERIG`;
- de naam van de netbeheerder, als u daarvoor kiest. De NLCS staat dat bij de KLIC toe.

## Kleuren

Met KLIC-kleuren krijgt de laag de kleur; de objecten blijven op "Volgens laag". Lagen die al in de
tekening staan, houden hun kleur.

## Wat niet wordt getekend

Topografie van een netbeheerder, en plekken met een profielschets of andere pdf. Het verslag telt ze.
