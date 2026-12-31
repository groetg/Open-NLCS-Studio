# Officiële object → symboolkoppeling uit NLCS linked data

Sinds v0.14.0 gebruikt de plugin de object→symboolrelatie uit de NLCS
linked-data-publicatie. De gewone NLCS-CSV-tabellen bevatten die relatie niet:
de objecttabel noemt alleen de varianten (`G`, `A`, `S`, `T`, `M`) en
`symbolen-5-2.csv` noemt alleen de symbolen. De linked-data-publicatie koppelt
een object wel aan een symboolconcept; dat concept wordt via `rdfs:subClassOf`
uitgeklapt naar de losse symbool-DWG's.

## Bron

- Tot en met v0.16.0: NLCS 5.0.2 via het openbare SPARQL-endpoint
  `https://hub.laces.tech/digitalbuildingdata/nlcs/live/nlcs/versions/5_0_2/sparql`.
- Sinds v0.17.0: NLCS 5.2 (acceptatiepublicatie `75920eba`, tag
  `5-2-2-acceptance`). Het publieke SPARQL-endpoint voor 5.2 geeft nog
  `Publication not found`; daarom komt de koppeling uit
  `data/nlcs/code/nlcs/merged_publications-5-2-2.ttl` en de kolom `sobject`
  in `data/nlcs/tabellen/objectentabellen/objecten-*-5-2.csv`.
- Toelichting op de query's: <https://nl-digigo.github.io/NLCS/howtoquery/>
  (document "levend document", geraadpleegd 2026-12-18).
- De query hieronder is de `query objects`-vorm: een object heeft een
  `owl:Restriction` (`?bnodeSymbool`) met `owl:onClass` naar het symboolconcept.
- Achtergrond bij de vraag waarom de CSV's geen koppeling hebben en waarom
  groeps- en individuele koppelingen door elkaar lopen: NLCS-issue
  [#584](https://github.com/nl-digigo/NLCS/issues/584).

```sparql
PREFIX skos: <http://www.w3.org/2004/02/skos/core#>
PREFIX rdfs: <http://www.w3.org/2000/01/rdf-schema#>
PREFIX owl: <http://www.w3.org/2002/07/owl#>

SELECT DISTINCT ?hoofdgroep ?object ?symbool ?symboollabel
WHERE {
  ?NLCSObjectTopConcept a owl:Class ;
    skos:prefLabel "NLCS-object" .
  ?hoofdgroepURI rdfs:subClassOf ?NLCSObjectTopConcept ;
    skos:prefLabel ?hoofdgroep .
  ?objectURI rdfs:subClassOf+ ?hoofdgroepURI ;
    skos:prefLabel ?object .
  ?objectURI rdfs:subClassOf ?bnodeSymbool .
  ?bnodeSymbool owl:onClass ?symbool .
  ?SymboolTopConcept a owl:Class ;
    skos:prefLabel "Symbool" .
  ?symbool rdfs:subClassOf* ?SymboolTopConcept ;
    skos:prefLabel ?symboollabel .
}
```

## Verwerking

Het script `tools/nlcs_object_symbolen.py` leest de objectrelaties en de
symboolhiërarchie, klapt elk gekoppeld symboolconcept uit naar al zijn
onderliggende concepten en houdt alleen namen over die als DWG in
`data/nlcs/symbolen/autocad` bestaan. Het resultaat staat in
`crates/nlcs_ocs_plugin/data/object_symbolen.tsv` (kolommen `hoofdgroep`,
`object`, `symbool`) en wordt met `include_str!` in de plugin meegecompileerd.
De plugin doet tijdens gebruik geen netwerkverzoek.

Tellingen voor 5.2:

- 1.424 objecten met een `S`-variant en een officiële linked-data-relatie
  (100% van de `S`-objecten; geen terugval op naamkoppeling nodig);
- 78.850 object/symboolparen uit de officiële linked-data-relatie, plus 31
  aanvullingen uit InfraDesign (7 symbolen zonder objectrelatie in 5.2);
  totaal 78.881 paren over 1.424 objecten;
- 5.910 verschillende symbool-DWG's — alle 5.910 DWG's in de bibliotheek zijn
  nu aan een object gekoppeld;
- de grootste groep is `VW VERKEERSTEKEN_BORD` met 1.105 symbolen. De officiële
  lijst wordt niet tot 50 afgekapt; de naamkoppeling als aanvulling wel.

## Aanvullingen uit InfraDesign

In de 5.2-acceptatiepublicatie hebben zeven symbolen geen objectrelatie,
terwijl InfraDesign ze wel onder bestaande objecten aanbiedt. Deze aanvullingen
staan in `tools/nlcs_object_symbolen.py` (`EXTRA_OBJECT_SYMBOLS`) en worden
bij het genereren aan de koppeling toegevoegd:

- `SGR-HEESTERS-SO`, `SGR-HEESTERS_KL-SO`, `V-SGR-HEESTERS-SO`,
  `V-SGR-HEESTERS_KL-SO` → `GR HEESTER` en `GR HEESTER_SOLITAIR`.
- `SVH-GRAS_GESTABILISEERD_KL-SO`, `V-SVH-GRAS_GESTABILISEERD_KL-SO` →
  `VH HALFVERHARDING_GESTABILISEERD GRAS`, `GR GRAS` en alle negen GRAS-objecten
  daaronder (`BERM`, `BLOEMRIJK`, `GAZON`, `GESTABILISEERD`, `GRAFVELD`,
  `KRUIDENRIJK`, `KUNSTGRAS`, `NATUURLIJKE OEVER`, `RUIGGRAS`).
- `SGR-BOOM-60JR-DYN` → `GR BOOM_OMLOOP_60JR`.

De officiële linked-data-relatie blijft leidend; deze aanvullingen vullen alleen
de gaten waar de publicatie (nog) geen relatie heeft.

Tellingen voor de vorige publicatie (5.0.2): 697 objecten, 5.588 paren,
3.465 DWG's; 676 van de 684 `S`-objecten hadden een officiële relatie en de
overige 8 vielen terug op naamkoppeling.

## Statusfilter

De officiële relatie levert alle statusvarianten (`SRI-…-SO`, `B-SRI-…-SO`,
`V-SRI-…-SO`). De plugin filtert die lijst daarna op de gekozen NLCS-status:
zonder prefix hoort bij **Nieuw**, `B-` bij **Bestaand**, `V-` bij
**Vervallen**, `T-` bij **Tijdelijk** en `R-` bij **Revisie**. Bestaat de
statusvariant van een object niet, dan valt de plugin terug op de
onvoorvoegde symbolen (bijvoorbeeld voor `DWA_RIOOLPUT_INSPECTIEPUT` bij
Bestaand, want die familie heeft in 5.2 alleen `SRI-PUT_INSPECTIE-SO`,
`SRI-PUT_INSPECTIE_01-SO` en de `V-`varianten).

## Doorsnede-symbolen

Van de 5.910 symbolen eindigen 452 op `-D`, `-DMM` of `-SOD`; precies die 452
hebben in `symbolen-5-2.csv` een `optie` met D. De plugin toont deze
doorsnede-symbolen alleen bij **Doorsnede** (NLCS-elementcode `SD`), niet bij
**Bovenaanzicht** (`S`) of **Niet zichtbaar** (`SN`). In Doorsnede staan ze
bovenaan. Van de 1.424 objecten met symbolen hebben er 306 minstens één
doorsnede-symbool; 163 hebben er uitsluitend zulke symbolen (bijvoorbeeld de
`AM AS`-objecten met alleen `SAM-AS_GENERIEK-D`); in Bovenaanzicht zijn ze in
de Symbolen-modus standaard verborgen en krijgen ze met het vinkje **Toon
objecten met (n.v.t.)** de toevoeging `(n.v.t.)`.

## Bijwerken

Voor 5.2 (acceptance, offline via de merged TTL):

```sh
python3 tools/nlcs_object_symbolen.py \
  --merged-ttl data/nlcs/code/nlcs/merged_publications-5-2-2.ttl \
  --nlcs-symbolen data/nlcs/tabellen/symbolen-5-2.csv \
  --objectentabellen data/nlcs/tabellen/objectentabellen
```

Zodra 5.2 live staat op het SPARQL-endpoint kan hetzelfde zonder lokale TTL:

```sh
python3 tools/nlcs_object_symbolen.py --version 5_2 \
  --nlcs-symbolen data/nlcs/tabellen/symbolen-5-2.csv
```

Daarna de tellingen in de test `official_linked_data_maps_symbols_the_name_matcher_cannot_find`
en in dit document controleren, en de plugin bouwen en testen op de FW13.

## Per versie (2026-12-31)

`object_symbolen.tsv` hoort bij NLCS 5.2, `object_symbolen_5.0.2.tsv` bij 5.0.2 (de tabel uit v0.14.0).
De plugin kiest de tabel van de versie van de tekening.
