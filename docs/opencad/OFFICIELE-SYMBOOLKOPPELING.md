# Officiële object → symboolkoppeling uit NLCS linked data

Sinds v0.14.0 gebruikt de plugin de object→symboolrelatie uit de NLCS
linked-data-publicatie. De gewone NLCS-CSV-tabellen bevatten die relatie niet:
de objecttabel noemt alleen de varianten (`G`, `A`, `S`, `T`, `M`) en
`5.02-symbolen.csv` noemt alleen symbolen. De linked-data-publicatie koppelt een
object wel aan een symboolconcept; dat concept wordt via `rdfs:subClassOf`
uitgeklapt naar de losse symbool-DWG's.

## Bron

- Publicatie: NLCS 5.0.2, via het openbare SPARQL-endpoint
  `https://hub.laces.tech/digitalbuildingdata/nlcs/live/nlcs/versions/5_0_2/sparql`.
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

Het script `tools/nlcs_object_symbolen.py` haalt de objectrelaties en de
symboolhiërarchie op, klapt elk gekoppeld symboolconcept uit naar al zijn
onderliggende concepten en houdt alleen namen over die als DWG in
`data/nlcs/symbolen/autocad` bestaan. Het resultaat staat in
`crates/nlcs_ocs_plugin/data/object_symbolen.tsv` (kolommen `hoofdgroep`,
`object`, `symbool`) en wordt met `include_str!` in de plugin meegecompileerd.
De plugin doet tijdens gebruik geen netwerkverzoek.

Tellingen voor 5.0.2:

- 697 objecten met een linked-data-symboolrelatie;
- 5.588 object/symboolparen na uitklappen;
- 3.465 verschillende symbool-DWG's;
- 676 van de 684 objecten met een `S`-variant hebben een officiële relatie.
  De overige 8 vallen terug op naamkoppeling:
  `VH 2362 KANTOPSLUITING_AMSTELBAND`, `VH 2526 SPECIAAL_SPORT`,
  `GR 2887 BEPLANTING_CULTUUR_BOSPLANTSOEN`,
  `GR 2897 BEPLANTING_NATUUR_BOSPLANTSOEN`, `OG 3023 GRENS`,
  `IE 3413 MEUBILAIR_WEGMEUBILAIR_ZITBANK`, `KL 3427 ET_DVM` en
  `AM 41 AS_PUNTNUMMER`.
- De grootste groep is `VH OPENVERHARDING_TEGEL` met 310 symbolen. De officiële
  lijst wordt niet tot 50 afgekapt; de naamkoppeling als aanvulling wel.

## Bijwerken

Vanuit de repo-root:

```sh
python3 tools/nlcs_object_symbolen.py --version 5_0_2
```

Daarna de tellingen in de test `official_linked_data_maps_symbols_the_name_matcher_cannot_find`
en in dit document controleren, en de plugin bouwen en testen op de FW13.
