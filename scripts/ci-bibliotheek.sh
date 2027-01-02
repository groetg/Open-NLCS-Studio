#!/usr/bin/env bash
# Zet de NLCS-symbolen, -arceringen en -lettertypen uit de repo in een lege map
# met instellingen. Ruim twintig tests hebben ze nodig. Alleen voor GitHub
# Actions; op een eigen computer doet test-install.* dit.
set -euo pipefail
cd "$(dirname "$0")/.."

basis="${RUNNER_TEMP:?alleen voor GitHub Actions}/instellingen"
if [ "${RUNNER_OS:-}" = "Windows" ]; then
  basis="$(cygpath -u "$basis")"
  plugin="$basis/Open-NLCS-Studio"
  echo "APPDATA=$(cygpath -w "$basis")" >> "$GITHUB_ENV"
else
  plugin="$basis/open-nlcs-studio"
  echo "XDG_CONFIG_HOME=$basis" >> "$GITHUB_ENV"
fi
host="$basis/OpenCADStudio"

mkdir -p "$plugin/symbolen/nlcs" "$plugin/symbolen/nlcs-5.0.2" "$host/patterns" "$host/fonts"
cp -R data/nlcs/symbolen/autocad/. "$plugin/symbolen/nlcs/"
cp -R data/nlcs-5.0.2/symbolen/. "$plugin/symbolen/nlcs-5.0.2/"
cp -R data/nlcs/arceringen/. "$host/patterns/"
cp -R data/nlcs-5.0.2/arceringen/. "$host/patterns/"
find data/nlcs/font -maxdepth 1 -type f \( -iname '*.ttf' -o -iname '*.shx' \) \
  -exec cp {} "$host/fonts/" \;
echo "Symbolen: $(find "$plugin/symbolen" -name '*.dwg' | wc -l)"
echo "Arceringen: $(find "$host/patterns" -name '*.pat' | wc -l)"
