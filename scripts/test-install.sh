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

# De back-up van de vorige versie staat NIET meer naast de echte pluginmap
# (zie BACKUP_DIR hieronder) - die stond tot v0.5.2 op
# "${PLUGIN_DIR}.backup", binnen dezelfde map die Open CAD Studio zelf
# aftast op elke submap met een eigen plugin.toml. Omdat die back-up een
# volledige kopie was - dus óók met plugin.toml, met hetzelfde plugin-id
# erin - werd hij soms zelf als een tweede, losse installatie van dezelfde
# plugin gezien. Welke van de twee de host dan echt laadt hangt af van de
# (niet-gegarandeerde) volgorde waarin het besturingssysteem mappen
# teruggeeft - soms de juiste, soms de oude back-up, zonder enige
# foutmelding. Dat verklaart een eerder gemeld raadsel: de plugin leek
# succesvol bijgewerkt (plugin.lock.json klopte, geen goedkeuringsdialoog),
# maar gedroeg zich toch als een oudere versie. Zie DEVELOPMENT_CONTEXT.md.
OLD_STYLE_BACKUP_DIR="${PLUGIN_DIR}.backup"
if [ -d "$OLD_STYLE_BACKUP_DIR" ]; then
  echo "Gevonden: een back-up op de oude (foutgevoelige) plek: $OLD_STYLE_BACKUP_DIR."
  read -r -p "Verwijderen? [j/N] " ANTWOORD
  case "$ANTWOORD" in
    [jJ]*) rm -rf "$OLD_STYLE_BACKUP_DIR" ;;
    *) echo "Overgeslagen: let op, deze map kan de plugin-installatie blijven verstoren." ;;
  esac
fi

if [ -d "$PLUGIN_DIR" ]; then
  BACKUP_DIR="$HOME/.config/open-nlcs-studio/backups/nl.groet.open_nlcs_studio"
  echo "Vorige versie back-uppen naar $BACKUP_DIR ..."
  mkdir -p "$(dirname "$BACKUP_DIR")"
  rm -rf "$BACKUP_DIR"
  cp -r "$PLUGIN_DIR" "$BACKUP_DIR"
fi

mkdir -p "$PLUGIN_DIR"
LIBRARY_NAME="libnlcs_ocs_plugin.so"
cp "$PLUGIN_SRC" "$PLUGIN_DIR/$LIBRARY_NAME"
RUSTC_VERSION="$(nix develop -c rustc --version)"
sed "s|__RUSTC_VERSION__|$RUSTC_VERSION|" "crates/nlcs_ocs_plugin/plugin.toml" > "$PLUGIN_DIR/plugin.toml"

# OpenCADStudio tracks a trusted sha256 per plugin in plugin.lock.json and
# only loads a changed binary as a subprocess once that hash is approved —
# an approval triggered by the host's own "wijziging goedkeuren"-dialog only
# takes effect on the *following* launch, so without this every version
# bump needs two restarts. Writing the freshly-built hash in ourselves lets
# the host treat it as already-approved on the very next launch. This is a
# best-effort step: if it fails for any reason, the install itself still
# succeeded, you'll just be back to the normal two-restart approval flow.
echo ""
echo "plugin.lock.json bijwerken (zodat één herstart volstaat) ..."
PLUGIN_ID="$(sed -n 's/^id = "\(.*\)"/\1/p' "$PLUGIN_DIR/plugin.toml")"
PLUGIN_VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$PLUGIN_DIR/plugin.toml")"
PLUGIN_REPOSITORY="$(sed -n 's/^repository = "\(.*\)"/\1/p' "$PLUGIN_DIR/plugin.toml")"
PLUGIN_SHA256="$(sha256sum "$PLUGIN_DIR/$LIBRARY_NAME" | cut -d' ' -f1)"
LOCK_FILE="$HOME/.config/OpenCADStudio/plugins/plugin.lock.json"
if nix develop -c cargo run -q -p nlcs_lock_update -- \
    "$LOCK_FILE" "$PLUGIN_ID" "$PLUGIN_SHA256" "$LIBRARY_NAME" "$PLUGIN_VERSION" "$PLUGIN_REPOSITORY"; then
  echo "Gelukt: $LOCK_FILE is bijgewerkt, één herstart zou genoeg moeten zijn."
else
  echo "Niet gelukt (zie hierboven): installatie is wel geslaagd, maar reken erop" >&2
  echo "dat je de wijziging in Open CAD Studio moet goedkeuren en daarna nog" >&2
  echo "een keer moet herstarten voordat de plugin echt laadt." >&2
fi


# Guard against the exact bug class above recurring from any other cause:
# Open CAD Studio discovers a plugin by scanning every *immediate* child
# folder of plugins/ for its own plugin.toml and keying purely on the id
# declared inside it - never on the folder's name. A second folder
# declaring our id (stray copy, manual experiment, ...) would silently and
# non-deterministically race this one. This only checks direct children,
# matching the host's own non-recursive scan exactly.
STRAY_DIRS=""
for dir in "$HOME/.config/OpenCADStudio/plugins/"*/; do
  [ -f "${dir}plugin.toml" ] || continue
  [ "$(cd "$dir" && pwd)" = "$(cd "$PLUGIN_DIR" && pwd)" ] && continue
  if grep -q "^id = \"$PLUGIN_ID\"\$" "${dir}plugin.toml" 2>/dev/null; then
    STRAY_DIRS="$STRAY_DIRS $dir"
  fi
done
if [ -n "$STRAY_DIRS" ]; then
  echo "" >&2
  echo "WAARSCHUWING: nog meer map(pen) met plugin-id '$PLUGIN_ID' gevonden:" >&2
  echo "$STRAY_DIRS" >&2
  echo "Open CAD Studio kan per ongeluk een van deze in plaats van de" >&2
  echo "zojuist geïnstalleerde versie laden. Verwijder ze handmatig." >&2
fi

# NLCS-symbolen (blocks) en ruimte voor eigen symbolen (v0.10.0). De
# standaard-DWG's uit data/nlcs/symbolen/autocad gaan naar de configmap van
# de plugin; de map "eigen" is voor de gebruiker en wordt nooit overschreven
# of geleegd. De map "nlcs" wordt eerst geleegd: bij een NLCS-update (5.2
# hernoemt VWA naar DWA) mogen oude, niet meer uitgegeven symbolen niet in de
# bibliotheek blijven staan.
SYMBOL_ROOT="$HOME/.config/open-nlcs-studio/symbolen"
if [ -d "data/nlcs/symbolen/autocad" ]; then
  echo ""
  echo "NLCS-symbolen installeren naar $SYMBOL_ROOT/nlcs ..."
  rm -rf "$SYMBOL_ROOT/nlcs"
  mkdir -p "$SYMBOL_ROOT/nlcs" "$SYMBOL_ROOT/eigen"
  cp -R "data/nlcs/symbolen/autocad/." "$SYMBOL_ROOT/nlcs/"
  # Wat in NLCS 5.0.2 anders is, zie data/nlcs-5.0.2/README.md.
  rm -rf "$SYMBOL_ROOT/nlcs-5.0.2"
  mkdir -p "$SYMBOL_ROOT/nlcs-5.0.2"
  cp -R "data/nlcs-5.0.2/symbolen/." "$SYMBOL_ROOT/nlcs-5.0.2/"
  if [ ! -f "$SYMBOL_ROOT/eigen/LEESMIJ.txt" ]; then
    cat > "$SYMBOL_ROOT/eigen/LEESMIJ.txt" <<'LEESMIJ_EOF'
Eigen symbolen voor Open NLCS Studio
====================================

Zet hier je eigen DWG-bestanden (.dwg). De plugin toont ze in het tabblad
"Symbolen" van het NLCS-paneel, met het label [eigen]. Submappen mogen ook.

De standaardsymbolen van NLCS staan in de map "nlcs" hiernaast. Die map
wordt bijwerken van de plugin opnieuw gevuld; zet daar niets eigens in.
LEESMIJ_EOF
  fi
  NLCS_AANTAL="$(find "$SYMBOL_ROOT/nlcs" -type f -name '*.dwg' | wc -l | tr -d ' ')"
  EIGEN_AANTAL="$(find "$SYMBOL_ROOT/eigen" -type f -name '*.dwg' | wc -l | tr -d ' ')"
  echo "Symbolen beschikbaar: $NLCS_AANTAL NLCS, $EIGEN_AANTAL eigen. Eigen symbolen toevoegen kan in $SYMBOL_ROOT/eigen."
else
  echo "WAARSCHUWING: data/nlcs/symbolen/autocad ontbreekt; NLCS-symbolen niet gekopieerd." >&2
fi

# NLCS-arceringen (v0.21.0): Open CAD Studio leest .pat-bestanden bij het
# opstarten uit zijn patterns-configmap (eenmalig, OnceLock). Kopieer de 393
# NLCS-patronen daarheen; bestaande, niet-NLCS patronen van de gebruiker
# blijven staan.
PATTERN_DIR="$HOME/.config/OpenCADStudio/patterns"
if [ -d "data/nlcs/arceringen" ]; then
  echo ""
  echo "NLCS-arceringen installeren naar $PATTERN_DIR ..."
  mkdir -p "$PATTERN_DIR"
  cp -R "data/nlcs/arceringen/." "$PATTERN_DIR/"
  cp -R "data/nlcs-5.0.2/arceringen/." "$PATTERN_DIR/"
  PATROON_AANTAL="$(find "$PATTERN_DIR" -maxdepth 1 -type f -name '*.pat' | wc -l | tr -d ' ')"
  echo "Arceringen beschikbaar: $PATROON_AANTAL patronen in $PATTERN_DIR."
else
  echo "WAARSCHUWING: data/nlcs/arceringen ontbreekt; NLCS-arceringen niet gekopieerd." >&2
fi

# NLCS-lettertypen (v0.23.0): de maatvoeringsstijl NLCS-ISO gebruikt
# NLCS-ISO.ttf uit de fonts-configmap van Open CAD Studio. Kopieer de
# NLCS-ttf/shx-bestanden daarheen; bestaande bestanden met andere namen
# blijven staan.
FONT_DIR="$HOME/.config/OpenCADStudio/fonts"
if [ -d "data/nlcs/font" ]; then
  echo ""
  echo "NLCS-lettertypen installeren naar $FONT_DIR ..."
  mkdir -p "$FONT_DIR"
  for ext in ttf shx; do
    find "data/nlcs/font" -maxdepth 1 -type f -iname "*.$ext" -exec cp -f {} "$FONT_DIR/" \;
  done
  FONT_AANTAL="$(find "$FONT_DIR" -maxdepth 1 -type f \( -iname '*.ttf' -o -iname '*.shx' \) | wc -l | tr -d ' ')"
  echo "Lettertypen beschikbaar: $FONT_AANTAL in $FONT_DIR."
else
  echo "WAARSCHUWING: data/nlcs/font ontbreekt; NLCS-lettertypen niet gekopieerd." >&2
fi

echo ""
echo "Klaar. Start Open CAD Studio opnieuw."
