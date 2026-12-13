#!/usr/bin/env bash
# Bouwt het Rust-workspace en test het. Op NixOS/Linux is er in Fase 1 nog
# geen echte Open CAD Studio-plugin om te installeren (crates/nlcs_ocs_plugin
# is nog een leeg scaffold) — dat komt in Fase 2. Dit script doet daarom nu:
# gereedschap controleren, bouwen, testen, en de resultaten tonen die je met
# TESTEN.md kunt vergelijken.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

if ! command -v nix >/dev/null 2>&1; then
  echo "FOUT: 'nix' is niet gevonden. Dit project gebruikt een Nix-devShell" >&2
  echo "(flake.nix) zodat je zelf geen Rust hoeft te installeren. Installeer" >&2
  echo "Nix via https://nixos.org/download en probeer het opnieuw." >&2
  exit 1
fi

echo "Bouwen (cargo build --workspace via de Nix devShell) ..."
nix develop -c cargo build --workspace

echo ""
echo "Testen (cargo test --workspace) ..."
nix develop -c cargo test --workspace

echo ""
echo "Lagenlijst.csv exporteren (voor controle in een spreadsheet) ..."
nix develop -c cargo run -q -p nlcs_zoek -- --export-lagenlijst test/output/lagenlijst.csv

echo ""
echo "Klaar. Er is in Fase 1 nog geen Open CAD Studio-plugin om te"
echo "installeren — dat komt in Fase 2. Gebruik 'nlcs-zoek' om de data te"
echo "controleren, zie TESTEN.md voor voorbeelden."
