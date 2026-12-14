#!/usr/bin/env bash
# Verwijdert de Open CAD Studio-plugin volledig (ook de back-up).
set -euo pipefail
PLUGIN_DIR="$HOME/.config/OpenCADStudio/plugins/nl.groet.open_nlcs_studio"

if [ ! -d "$PLUGIN_DIR" ] && [ ! -d "${PLUGIN_DIR}.backup" ]; then
  echo "Er is geen Open NLCS Studio-plugin geïnstalleerd."
  exit 0
fi

if pgrep -x opencadstudio >/dev/null 2>&1; then
  read -r -p "Open CAD Studio draait nog. Afsluiten om te verwijderen? [j/N] " ANTWOORD
  case "$ANTWOORD" in
    [jJ]*) pkill -x opencadstudio; sleep 1 ;;
    *) echo "Gestopt: sluit Open CAD Studio zelf af en probeer het opnieuw."; exit 1 ;;
  esac
fi

rm -rf "$PLUGIN_DIR" "${PLUGIN_DIR}.backup"
echo "Open NLCS Studio-plugin verwijderd."
