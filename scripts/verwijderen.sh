#!/usr/bin/env bash
# Fase 1: er is nog geen geïnstalleerde Open CAD Studio-plugin om te
# verwijderen. Dit script bestaat nu als placeholder; vanaf Fase 2 verwijdert
# het de pluginmap (~/.config/OpenCADStudio/plugins/nl.groet.nlcs_opentool/).
set -euo pipefail
PLUGIN_DIR="$HOME/.config/OpenCADStudio/plugins/nl.groet.nlcs_opentool"
if [ -d "$PLUGIN_DIR" ]; then
  echo "Gevonden: $PLUGIN_DIR"
  echo "Dit zou in een latere fase verwijderd worden. In Fase 1 is deze map"
  echo "nog nooit door dit project aangemaakt — als hij toch bestaat, is hij"
  echo "niet door deze scripts neergezet en raak ik hem niet aan."
else
  echo "Er is in Fase 1 nog geen geïnstalleerde Open CAD Studio-plugin om te verwijderen."
fi
