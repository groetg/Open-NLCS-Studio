#!/usr/bin/env python3
"""Generate the embedded NLCS object -> symbol mapping from linked data.

Two sources are supported:

- the public Laces SPARQL endpoint (`--version`, when the publication is
  live), which returns the object -> symbol concept relations and the symbol
  hierarchy directly;
- the acceptance publication's `merged_publications-*.ttl` (`--merged-ttl`),
  which has the same hierarchy offline. This is used for 5.2 while it is
  still acceptance-only: the concept labels come from the `sobject` column
  of `objecten-*-5-2.csv` and are expanded through the TTL subclass graph.

Only names that exist in the local NLCS symbol library are written. Standard
library only.
"""

from __future__ import annotations

import argparse
import collections
import csv
import json
import pathlib
import re
import urllib.parse
import urllib.request

PREFIXES = (
    "PREFIX skos: <http://www.w3.org/2004/02/skos/core#>\n"
    "PREFIX rdfs: <http://www.w3.org/2000/01/rdf-schema#>\n"
    "PREFIX owl: <http://www.w3.org/2002/07/owl#>\n"
)

OBJECTS_QUERY = """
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
"""

SYMBOLS_QUERY = """
SELECT DISTINCT ?symbool ?label ?parent
WHERE {
  ?SymboolTopConcept a owl:Class ;
    skos:prefLabel "Symbool" .
  ?symbool rdfs:subClassOf* ?SymboolTopConcept ;
    skos:prefLabel ?label .
  OPTIONAL { ?symbool rdfs:subClassOf ?parent . }
}
"""


def query(endpoint: str, sparql: str) -> list[dict[str, str]]:
    data = urllib.parse.urlencode({"query": PREFIXES + sparql}).encode()
    request = urllib.request.Request(
        endpoint,
        data=data,
        headers={
            "Accept": "application/sparql-results+json",
            "Content-Type": "application/x-www-form-urlencoded",
            "User-Agent": "Open-NLCS-Studio symbol mapping generator",
        },
    )
    with urllib.request.urlopen(request, timeout=300) as response:
        payload = json.load(response)
    rows = payload["results"]["bindings"]
    return [
        {key: value["value"] for key, value in row.items()}
        for row in rows
    ]


# Aanvullingen uit de praktijk (InfraDesign), 2026-12-19. In 5.2 hebben deze
# zeven symbolen geen objectrelatie in de linked data, terwijl InfraDesign ze
# wel onder bestaande objecten aanbiedt. Bron: controle van de maker in
# InfraDesign. Alleen aanvullen; de officiële relatie blijft leidend.
_HEESTER_SYMBOLS = (
    "SGR-HEESTERS-SO",
    "SGR-HEESTERS_KL-SO",
    "V-SGR-HEESTERS-SO",
    "V-SGR-HEESTERS_KL-SO",
)
_GESTABILISEERD_GRAS_SYMBOLS = (
    "SVH-GRAS_GESTABILISEERD_KL-SO",
    "V-SVH-GRAS_GESTABILISEERD_KL-SO",
)
_GRAS_OBJECTEN = (
    "GRAS",
    "GRAS_BERM",
    "GRAS_BLOEMRIJK",
    "GRAS_GAZON",
    "GRAS_GESTABILISEERD",
    "GRAS_GRAFVELD",
    "GRAS_KRUIDENRIJK",
    "GRAS_KUNSTGRAS",
    "GRAS_NATUURLIJKE OEVER",
    "GRAS_RUIGGRAS",
)
EXTRA_OBJECT_SYMBOLS: dict[tuple[str, str], tuple[str, ...]] = {
    ("GR", "HEESTER"): _HEESTER_SYMBOLS,
    ("GR", "HEESTER_SOLITAIR"): _HEESTER_SYMBOLS,
    ("VH", "HALFVERHARDING_GESTABILISEERD GRAS"): _GESTABILISEERD_GRAS_SYMBOLS,
    ("GR", "BOOM_OMLOOP_60JR"): ("SGR-BOOM-60JR-DYN",),
    **{("GR", obj): _GESTABILISEERD_GRAS_SYMBOLS for obj in _GRAS_OBJECTEN},
}


def local_symbol_names(csv_path: pathlib.Path) -> set[str]:
    names: set[str] = set()
    text = csv_path.read_text(encoding="utf-8-sig")
    if text.lstrip().startswith("symboolURI,"):
        for row in csv.DictReader(text.splitlines()):
            if row.get("symbool"):
                names.add(row["symbool"])
        return names
    lines = text.splitlines()
    for line in lines[1:]:
        fields = line.split(",")
        if len(fields) >= 6:
            name = fields[5].strip('"')
            if name:
                names.add(name)
    return names


def generate_from_merged_ttl(
    ttl_path: pathlib.Path,
    objective_tabellen_dir: pathlib.Path,
    local_names: set[str],
) -> dict[tuple[str, str], set[str]]:
    """Read the official acceptance `merged_publications-*.ttl` hierarchy.

    The 5.2 table export has a `sobject` column with the symbol concept
    labels from the linked-data publication; expanding those concepts to
    their symbol-DWG leaves needs the `rdfs:subClassOf` hierarchy. This is
    the same information the SPARQL query reads on the live endpoint, just
    taken from the publication bundle while 5.2 is still acceptance-only.
    """
    ttl = ttl_path.read_text(encoding="utf-8")
    label: dict[str, str] = {}
    parent: dict[str, list[str]] = {}
    for block in ttl.split("\n\n"):
        match = re.match(r"\s*ns1:([A-Za-z0-9_-]+)\s+a\s+owl:Class\s*;", block)
        if not match:
            continue
        subject = match.group(1)
        label_match = re.search(r'skos:prefLabel\s+"([^"]*)"', block)
        if label_match:
            label[subject] = label_match.group(1)
        parent[subject] = re.findall(
            r"rdfs:subClassOf\s+ns1:([A-Za-z0-9_-]+)", block
        )
    children: dict[str, set[str]] = collections.defaultdict(set)
    for subject, parents in parent.items():
        for p in parents:
            children[p].add(subject)
    symbol_root = next(key for key, value in label.items() if value == "Symbool")
    symbol_nodes: set[str] = set()
    stack = [symbol_root]
    while stack:
        uri = stack.pop()
        if uri in symbol_nodes:
            continue
        symbol_nodes.add(uri)
        stack.extend(children.get(uri, ()))

    # Every local symbol URI maps a leaf to its concept ancestors. The table
    # export carries the URI too in 5.2, but the TTL labels are sufficient
    # because symbol names are unique in the published symbol table.
    # The caller passes local names; map labels from the TTL and the CSV
    # symbol table is handled below via concept labels.
    concept_leaves: dict[str, set[str]] = collections.defaultdict(set)
    label_to_uris: dict[str, set[str]] = collections.defaultdict(set)
    for uri, name in label.items():
        label_to_uris[name].add(uri)
    for name, uris in label_to_uris.items():
        if name not in local_names:
            continue
        for uri in uris:
            if uri not in symbol_nodes:
                continue
            seen: set[str] = set()
            pending = [uri]
            while pending:
                current = pending.pop()
                if current in seen:
                    continue
                seen.add(current)
                if current in label:
                    concept_leaves[label[current]].add(name)
                pending.extend(parent.get(current, ()))

    mapped: dict[tuple[str, str], set[str]] = collections.defaultdict(set)
    for path in sorted(objective_tabellen_dir.glob("objecten-*-5-2.csv")):
        with path.open(encoding="utf-8-sig", newline="") as handle:
            for row in csv.DictReader(handle):
                concepts = [
                    item.strip()
                    for item in row.get("sobject", "").split(";")
                    if item.strip()
                ]
                for concept in concepts:
                    mapped[(row["hoofdgroep"], row["omschrijving"])].update(
                        concept_leaves.get(concept, set())
                    )
    return mapped


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", default="5_0_2", help="NLCS publication, e.g. 5_0_2")
    parser.add_argument(
        "--endpoint",
        default=None,
        help="SPARQL endpoint URL (default: Laces live versions/<version>/sparql)",
    )
    parser.add_argument(
        "--merged-ttl",
        default=None,
        help="acceptance publication merged TTL (offline alternative to SPARQL)",
    )
    parser.add_argument(
        "--objectentabellen",
        default="data/nlcs/tabellen/objectentabellen",
        help="directory with objecten-*-5-2.csv tables (used with --merged-ttl)",
    )
    parser.add_argument(
        "--nlcs-symbolen",
        default="data/nlcs/tabellen/publicatie/5.02-symbolen.csv",
        help="path to the local NLCS symbol CSV",
    )
    parser.add_argument(
        "--out",
        default="crates/nlcs_ocs_plugin/data/object_symbolen.tsv",
        help="output TSV path",
    )
    args = parser.parse_args()

    repo_root = pathlib.Path(__file__).resolve().parent.parent
    csv_path = pathlib.Path(args.nlcs_symbolen)
    if not csv_path.is_absolute():
        csv_path = repo_root / csv_path
    local_names = local_symbol_names(csv_path)
    if not local_names:
        raise SystemExit(f"no symbol names found in {csv_path}")

    if args.merged_ttl:
        ttl_path = pathlib.Path(args.merged_ttl)
        if not ttl_path.is_absolute():
            ttl_path = repo_root / ttl_path
        obj_dir = pathlib.Path(args.objectentabellen)
        if not obj_dir.is_absolute():
            obj_dir = repo_root / obj_dir
        linked = generate_from_merged_ttl(ttl_path, obj_dir, local_names)
        unresolved: set[str] = set()
        object_rows = []
        print(f"reading {ttl_path} + {obj_dir}", flush=True)
    else:
        endpoint = args.endpoint or (
            "https://hub.laces.tech/digitalbuildingdata/nlcs/live/nlcs/"
            f"versions/{args.version}/sparql"
        )
        print(f"querying {endpoint}", flush=True)
        object_rows = query(endpoint, OBJECTS_QUERY)
        symbol_rows = query(endpoint, SYMBOLS_QUERY)

        labels = {row["symbool"]: row["label"] for row in symbol_rows}
        children = collections.defaultdict(list)
        for row in symbol_rows:
            parent_uri = row.get("parent")
            if parent_uri:
                children[parent_uri].append(row["symbool"])

        def leaf_symbols(symbol_uri: str) -> set[str]:
            found: set[str] = set()
            stack = [symbol_uri]
            seen = set()
            while stack:
                uri = stack.pop()
                if uri in seen:
                    continue
                seen.add(uri)
                label_name = labels.get(uri)
                if label_name in local_names:
                    found.add(label_name)
                stack.extend(children.get(uri, ()))
            return found

        linked = collections.defaultdict(set)
        unresolved = set()
        for row in object_rows:
            key = (row["hoofdgroep"], row["object"])
            leaves = leaf_symbols(row["symbool"])
            if leaves:
                linked[key].update(leaves)
            else:
                unresolved.add(row["symboollabel"])

    for (hoofdgroep, obj), extra_symbols in EXTRA_OBJECT_SYMBOLS.items():
        linked[(hoofdgroep, obj)].update(extra_symbols)

    out_path = pathlib.Path(args.out)
    if not out_path.is_absolute():
        out_path = repo_root / out_path
    out_path.parent.mkdir(parents=True, exist_ok=True)
    lines = ["hoofdgroep\tobject\tsymbool"]
    for hoofdgroep, obj in sorted(linked):
        if not linked[(hoofdgroep, obj)]:
            continue
        for symbol in sorted(linked[(hoofdgroep, obj)], key=str.lower):
            lines.append(f"{hoofdgroep}\t{obj}\t{symbol}")
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")

    unique_symbols = set().union(*linked.values()) if linked else set()
    relation_rows = len(object_rows) if object_rows else 0
    print(
        f"wrote {out_path}: {len(linked)} objects, "
        f"{sum(len(v) for v in linked.values())} pairs, "
        f"{len(unique_symbols)} unique symbols, "
        f"{relation_rows} relation rows, {len(unresolved)} unresolved labels"
    )


if __name__ == "__main__":
    main()
