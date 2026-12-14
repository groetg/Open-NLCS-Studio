#!/usr/bin/env bash
# Bouwt het Rust-workspace, test het, en installeert de Open CAD Studio-
# plugin lokaal zodat je hem meteen kunt uitproberen (Fase 2).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

if ! command -v nix >/dev/null 2>&1; then
  echo "FOUT: 'nix' is niet gevonden. Dit project gebruikt een Nix-devShell" >&2
  echo "(flake.nix) zodat je zelf geen Rust hoeft te installeren. Installeer" >&2
  echo "Nix via https://nixos.org/download en probeer het opnieuw." >&2
  exit 1
fi

echo "Bouwen (cargo build --release --workspace via de Nix devShell) ..."
nix develop -c cargo build --release --workspace

echo ""
echo "Testen (cargo test --workspace) ..."
nix develop -c cargo test --workspace

echo ""
echo "Lagenlijst.csv exporteren (voor controle in een spreadsheet) ..."
nix develop -c cargo run -q -p nlcs_zoek -- --export-lagenlijst test/output/lagenlijst.csv

PLUGIN_SRC="target/release/libnlcs_ocs_plugin.so"
if [ ! -f "$PLUGIN_SRC" ]; then
  echo "FOUT: $PLUGIN_SRC niet gevonden na het bouwen." >&2
  exit 1
fi

PLUGIN_DIR="$HOME/.config/OpenCADStudio/plugins/nl.groet.open_nlcs_studio"
OLD_PLUGIN_DIR="$HOME/.config/OpenCADStudio/plugins/nl.groet.nlcs_opentool"

if pgrep -x opencadstudio >/dev/null 2>&1; then
  read -r -p "Open CAD Studio draait nog. Afsluiten om de plugin te installeren? [j/N] " ANTWOORD
  case "$ANTWOORD" in
    [jJ]*) pkill -x opencadstudio; sleep 1 ;;
    *) echo "Gestopt: sluit Open CAD Studio zelf af en probeer het opnieuw."; exit 1 ;;
  esac
fi

# De plugin-id is in v0.3.0 veranderd (nl.groet.nlcs_opentool ->
# nl.groet.open_nlcs_studio, samen met de projectnaam NLCS-Opentool ->
# Open NLCS Studio) - de oude map wordt niet meer gebruikt en blijft anders
# als wees achter.
if [ -d "$OLD_PLUGIN_DIR" ]; then
  echo "Gevonden: oude pluginmap $OLD_PLUGIN_DIR (vóór de hernoeming naar Open NLCS Studio)."
  read -r -p "Verwijderen? [j/N] " ANTWOORD
  case "$ANTWOORD" in
    [jJ]*) rm -rf "$OLD_PLUGIN_DIR" ;;
    *) echo "Overgeslagen: de oude map blijft staan, Open CAD Studio zal hem niet meer laden." ;;
  esac
fi

if [ -d "$PLUGIN_DIR" ]; then
  BACKUP_DIR="${PLUGIN_DIR}.backup"
  echo "Vorige versie back-uppen naar $BACKUP_DIR ..."
  rm -rf "$BACKUP_DIR"
  cp -r "$PLUGIN_DIR" "$BACKUP_DIR"
fi

mkdir -p "$PLUGIN_DIR"
cp "$PLUGIN_SRC" "$PLUGIN_DIR/libnlcs_ocs_plugin.so"
RUSTC_VERSION="$(nix develop -c rustc --version)"
sed "s|__RUSTC_VERSION__|$RUSTC_VERSION|" "crates/nlcs_ocs_plugin/plugin.toml" > "$PLUGIN_DIR/plugin.toml"

echo ""
echo "Klaar. Start Open CAD Studio opnieuw."
