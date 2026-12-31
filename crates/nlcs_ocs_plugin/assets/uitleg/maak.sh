#!/usr/bin/env bash
# Maakt bedrijfsmap.pdf uit bedrijfsmap.html. Nodig na elke wijziging van de tekst.
set -euo pipefail
cd "$(dirname "$0")"
bouw() { nix build --no-link --print-out-paths "nixpkgs#$1" | head -1; }
chromium=$(bouw chromium)/bin/chromium
werk=$(mktemp -d)
trap 'rm -rf "$werk"' EXIT
# Alleen de gewone Inter: de variabele versie komt als losse vormen in de PDF.
mkdir "$werk/letters"
find "$(bouw inter)" -name 'Inter.ttc' -exec ln -s {} "$werk/letters/" \;
find "$(bouw dejavu_fonts.minimal)" "$(bouw dejavu_fonts)" -name 'DejaVuSansMono.ttf' -exec ln -sf {} "$werk/letters/" \;
echo "<?xml version=\"1.0\"?><fontconfig><dir>$werk/letters</dir><cachedir>$werk/cache</cachedir></fontconfig>" > "$werk/fonts.conf"
env -u LD_LIBRARY_PATH FONTCONFIG_FILE="$werk/fonts.conf" "$chromium" --headless --disable-gpu \
  --user-data-dir="$werk/chroom" --no-pdf-header-footer \
  --print-to-pdf="$PWD/bedrijfsmap.pdf" "file://$PWD/bedrijfsmap.html" 2>/dev/null
