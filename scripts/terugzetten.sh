#!/usr/bin/env bash
# Zet de vorige versie van de Open CAD Studio-plugin terug vanuit de backup
# die test-install.sh maakte vóór de laatste installatie.
set -euo pipefail
PLUGIN_DIR="$HOME/.config/OpenCADStudio/plugins/nl.groet.open_nlcs_studio"
BACKUP_DIR="$HOME/.config/open-nlcs-studio/backups/nl.groet.open_nlcs_studio"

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

# Zonder dit zou plugin.lock.json nog de hash van de nieuwere (net
# teruggedraaide) versie bevatten, zodat Open CAD Studio de teruggezette
# (oudere) binary als "gewijzigd" ziet en een goedkeuringsdialoog +
# dubbele herstart vereist - zie test-install.sh voor dezelfde logica.
LIBRARY_NAME="libnlcs_ocs_plugin.so"
if command -v nix >/dev/null 2>&1 && [ -f "$PLUGIN_DIR/plugin.toml" ] && [ -f "$PLUGIN_DIR/$LIBRARY_NAME" ]; then
  echo ""
  echo "plugin.lock.json bijwerken naar de teruggezette versie ..."
  PLUGIN_ID="$(sed -n 's/^id = "\(.*\)"/\1/p' "$PLUGIN_DIR/plugin.toml")"
  PLUGIN_VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$PLUGIN_DIR/plugin.toml")"
  PLUGIN_REPOSITORY="$(sed -n 's/^repository = "\(.*\)"/\1/p' "$PLUGIN_DIR/plugin.toml")"
  PLUGIN_SHA256="$(sha256sum "$PLUGIN_DIR/$LIBRARY_NAME" | cut -d' ' -f1)"
  LOCK_FILE="$HOME/.config/OpenCADStudio/plugins/plugin.lock.json"
  if (cd "$(dirname "${BASH_SOURCE[0]}")/.." && nix develop -c cargo run -q -p nlcs_lock_update -- \
      "$LOCK_FILE" "$PLUGIN_ID" "$PLUGIN_SHA256" "$LIBRARY_NAME" "$PLUGIN_VERSION" "$PLUGIN_REPOSITORY"); then
    echo "Gelukt: $LOCK_FILE is bijgewerkt, één herstart zou genoeg moeten zijn."
  else
    echo "Niet gelukt (zie hierboven): terugzetten is wel geslaagd, maar reken erop" >&2
    echo "dat je de wijziging in Open CAD Studio moet goedkeuren en daarna nog" >&2
    echo "een keer moet herstarten voordat de teruggezette versie echt laadt." >&2
  fi
fi

echo "Vorige versie teruggezet. Start Open CAD Studio opnieuw."
