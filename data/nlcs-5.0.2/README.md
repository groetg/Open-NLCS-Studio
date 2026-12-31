# NLCS 5.0.2

Wat de plugin nodig heeft om volgens NLCS 5.0.2 te tekenen en te controleren, ongewijzigd overgenomen uit
[nl-digigo/NLCS](https://github.com/nl-digigo/NLCS), tag `v5.02def-clean` (2026-12-31). Uitgever: digiGO. Licentie: CC BY 4.0, zie `LICENSE`.

Niet bewerken.

- `tabellen`: uit `tabellen/publicatie`.
- `lijntypes`: `lijntypes/autocad/NLCS-5.0.lin`.
- `symbolen`: alleen de 829 bestanden die in 5.2 (de submodule `data/nlcs`) niet bestaan of anders zijn. De
  andere 2741 zijn byte voor byte gelijk, en komen dus uit de bibliotheek van 5.2.
- `arceringen`: de 86 die in 5.2 niet bestaan. Van de andere 350 is er een anders, `AVH-SBS_DIKFORMAAT_HALFST`
  (steenmaat 200 in plaats van 207 mm); daarvan gebruikt de plugin die van 5.2, want Open CAD Studio heeft
  een map voor alle arceringen.
