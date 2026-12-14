#!/usr/bin/env bash
# Zet de vorige versie van de Open CAD Studio-plugin terug vanuit de backup
# die test-install.sh maakte vóór de laatste installatie.
set -euo pipefail
PLUGIN_DIR="$HOME/.config/OpenCADStudio/plugins/nl.groet.open_nlcs_studio"
BACKUP_DIR="${PLUGIN_DIR}.backup"

if [ ! -d "$BACKUP_DIR" ]; then
  echo "Geen back-up gevonden ($BACKUP_DIR). Er is niets om terug te zetten." >&2
  exit 1
fi

if pgrep -x opencadstudio >/dev/null 2>&1; then
  read -r -p "Open CAD Studio draait nog. Afsluiten om terug te zetten? [j/N] " ANTWOORD
  case "$ANTWOORD" in
    [jJ]*) pkill -x opencadstudio; sleep 1 ;;
    *) echo "Gestopt: sluit Open CAD Studio zelf af en probeer het opnieuw."; exit 1 ;;
  esac
fi

rm -rf "$PLUGIN_DIR"
mv "$BACKUP_DIR" "$PLUGIN_DIR"
echo "Vorige versie teruggezet. Start Open CAD Studio opnieuw."
