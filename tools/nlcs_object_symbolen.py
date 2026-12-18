#!/usr/bin/env python3
"""Generate the embedded NLCS object -> symbol mapping from linked data.

Queries the public Laces SPARQL endpoint for one NLCS publication, expands
symbol groups to their leaf symbol concepts, and writes a TSV with only names
that exist in the local NLCS symbol library. Standard library only.
"""

from __future__ import annotations

import argparse
import collections
import json
import pathlib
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


def local_symbol_names(csv_path: pathlib.Path) -> set[str]:
    names: set[str] = set()
    lines = csv_path.read_text(encoding="utf-8-sig").splitlines()
    for line in lines[1:]:
        fields = line.split(",")
        if len(fields) >= 6:
            name = fields[5].strip('"')
            if name:
                names.add(name)
    return names


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", default="5_0_2", help="NLCS publication, e.g. 5_0_2")
    parser.add_argument(
        "--endpoint",
        default=None,
        help="SPARQL endpoint URL (default: Laces live versions/<version>/sparql)",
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

    endpoint = args.endpoint or (
        "https://hub.laces.tech/digitalbuildingdata/nlcs/live/nlcs/"
        f"versions/{args.version}/sparql"
    )
    repo_root = pathlib.Path(__file__).resolve().parent.parent
    csv_path = pathlib.Path(args.nlcs_symbolen)
    if not csv_path.is_absolute():
        csv_path = repo_root / csv_path
    local_names = local_symbol_names(csv_path)
    if not local_names:
        raise SystemExit(f"no symbol names found in {csv_path}")

    print(f"querying {endpoint}", flush=True)
    object_rows = query(endpoint, OBJECTS_QUERY)
    symbol_rows = query(endpoint, SYMBOLS_QUERY)

    labels = {row["symbool"]: row["label"] for row in symbol_rows}
    children: dict[str, list[str]] = collections.defaultdict(list)
    for row in symbol_rows:
        parent = row.get("parent")
        if parent:
            children[parent].append(row["symbool"])

    def leaf_symbols(symbol_uri: str) -> set[str]:
        found: set[str] = set()
        stack = [symbol_uri]
        seen: set[str] = set()
        while stack:
            uri = stack.pop()
            if uri in seen:
                continue
            seen.add(uri)
            label = labels.get(uri)
            if label in local_names:
                found.add(label)
            stack.extend(children.get(uri, ()))
        return found

    linked: dict[tuple[str, str], set[str]] = collections.defaultdict(set)
    unresolved: set[str] = set()
    for row in object_rows:
        key = (row["hoofdgroep"], row["object"])
        leaves = leaf_symbols(row["symbool"])
        if leaves:
            linked[key].update(leaves)
        else:
            unresolved.add(row["symboollabel"])

    out_path = pathlib.Path(args.out)
    if not out_path.is_absolute():
        out_path = repo_root / out_path
    out_path.parent.mkdir(parents=True, exist_ok=True)
    lines = ["hoofdgroep\tobject\tsymbool"]
    for hoofdgroep, obj in sorted(linked):
        for symbol in sorted(linked[(hoofdgroep, obj)], key=str.lower):
            lines.append(f"{hoofdgroep}\t{obj}\t{symbol}")
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")

    unique_symbols = set().union(*linked.values()) if linked else set()
    print(
        f"wrote {out_path}: {len(linked)} objects, "
        f"{sum(len(v) for v in linked.values())} pairs, "
        f"{len(unique_symbols)} unique symbols, "
        f"{len(object_rows)} relation rows, {len(unresolved)} unresolved labels"
    )


if __name__ == "__main__":
    main()
