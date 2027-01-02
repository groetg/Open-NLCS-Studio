# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

Open NLCS Studio — a plugin for [Open CAD Studio](https://github.com/HakanSeven12/OpenCADStudio)
that draws according to the Nederlandse CAD Standaard (NLCS), a Dutch
infrastructure-design CAD standard. Users pick an NLCS object from a tree/
search UI; the plugin creates/activates the correctly named, colored,
line-typed layer and starts the matching native draw command. Repo language
is Dutch (commit messages, docs, in-app strings); code identifiers are a mix
of Dutch domain terms and English Rust idiom.

The project was originally a BricsCAD/AutoLISP plugin (`NLCS-Opentool`). That
was dropped entirely in v0.3.0 — it is now exclusively a Rust-based Open CAD
Studio plugin. Don't resurrect BricsCAD/AutoLISP framing from old docs.

## Build, test, run

Everything goes through a Nix devShell (`flake.nix`) — plain nixpkgs
`cargo`/`rustc`/`clippy`, no exact version pin needed (OCS plugin API v14+
no longer requires the plugin's compiler to match the host's).

```bash
nix develop -c cargo build --release --workspace
nix develop -c cargo test --workspace
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
```

Single test: `nix develop -c cargo test -p nlcs_core layer_name::tests::parses_variant`
(package-scoped; tests live inline as `mod tests` in each source file, e.g.
`crates/nlcs_ocs_plugin/src/lib.rs` has one ~6000-line `mod tests` block).

Run the CLI inspection tool directly (useful for checking NLCS data/layer
logic without opening a CAD host):

```bash
nix develop -c cargo run -q -p nlcs_zoek -- <zoekterm>
nix develop -c cargo run -q -p nlcs_zoek -- --laag N-WE-VH-KANTOPSLUITING_OPSLUITBAND-G
nix develop -c cargo run -q -p nlcs_zoek -- --export-lagenlijst test/output/lagenlijst.csv
```

Full build+test+local-install cycle (what a human tester runs): `./scripts/test-install.sh`
(`.ps1` on Windows — Windows has no Nix shell, uses the Rust toolchain via
rustup directly). This builds the workspace, runs all tests, exports a full
`lagenlijst.csv`, then installs the built `.so`/`.dll` into Open CAD Studio's
plugin directory and writes a trusted hash via `nlcs_lock_update` so the next
launch doesn't need a manual approval dialog. `scripts/terugzetten.*` restores
a backup; `scripts/verwijderen.*` uninstalls.

CI: `.github/workflows/tests.yml` runs all tests on Linux, Windows and macOS
on every push (`scripts/ci-bibliotheek.sh` puts the NLCS library in place;
about twenty tests read it). `release.yml` runs on `v*` tags: the same tests,
then the `nlcs_ocs_plugin` cdylib per platform and the NLCS library
(symbols/hatches/fonts, ~560MB), and publishes everything in one step at the
end. A branch named `proef-*` rehearses a release without publishing. If macOS
keeps failing after a few reruns, Guido wants the release out anyway, with a
remark (2027-01-02): `gh workflow run release.yml --ref v<version> -f
zonder_macos=true`. CI does
not run clippy: run it with `-D warnings` locally before committing;
the last cleanup commit fixed all clippy warnings to keep that clean.

## Workspace layout

```
crates/nlcs_core/        # NLCS data model + CSV parsers. std-only, no OCS
                          # dependency, license-neutral (MIT, repo LICENSE).
crates/nlcs_ocs_plugin/  # the actual Open CAD Studio plugin (cdylib).
                          # GPL-3.0-only because it links ocs_plugin_api.
                          # Almost the entire plugin lives in one file:
                          # src/lib.rs (~13.5k lines, tests included).
tools/nlcs_zoek/         # CLI to inspect NLCS data/layers without a CAD UI.
tools/nlcs_build_data/   # reads data/nlcs/, writes a JSON snapshot (groundwork
                          # for loading pre-parsed data instead of ~3700 CSV
                          # rows + ~3500 symbol filenames at plugin startup).
tools/nlcs_lock_update/  # writes plugin.lock.json's trusted hash so
                          # test-install.* doesn't need two restarts.
data/nlcs/               # git submodule: official nl-digigo/NLCS publication
                          # data (CC BY 4.0). Never edit — read-only upstream.
data/nlcs-5.0.2/          # tables, linetypes and the symbols/hatches that differ
                          # from 5.2. Copied from tag v5.02def-clean; never edit.
                          # The user picks a version per drawing: src/versie.rs.
data/eigen/               # sibling dir for personal/project data additions
                          # that are NOT part of the official NLCS submodule.
                          # Always tagged as a distinct SymbolSource::Eigen,
                          # never mixed with official NLCS content in the UI.
                          # The first instance (an RVV-verkeersborden DWG
                          # library) was removed after turning out to be a
                          # third-party block library, not the user's own
                          # work — see DEVELOPMENT_CONTEXT.md.
docs/opencad/            # OCS plugin API research notes (FASE0.md etc.),
                          # cited against the real ocs_plugin_api source.
```

### License split (don't blur this)

`nlcs_core` and `tools/*` must stay free of any `ocs_plugin_api` dependency
so they remain MIT (the repo's own `LICENSE`). `nlcs_ocs_plugin` statically
links `ocs_plugin_api` (GPL-3.0-only, no dual license) and is therefore
GPL-3.0-only itself (`crates/nlcs_ocs_plugin/LICENSE`). When adding a
dependency, consider which side of this line it belongs on before adding it
to `nlcs_core`.

### `ocs_plugin_api` / `acadrust` pins

Both are pinned to exact git revisions in `crates/nlcs_ocs_plugin/Cargo.toml`
and `crates/nlcs_ocs_plugin/plugin.toml` (`api_version`, `acadrust_source`),
matched to whatever Open CAD Studio host version is actually installed and
tested against. These pins have caused real breakage before (a floating pull
resolved to a newer `API_VERSION` the host silently refused to load) — when
bumping, confirm the target API version against the real tagged
`ocs_plugin_api` source (`crates/ocs_plugin_api/src/manifest.rs::API_VERSION`
at that tag), not a GitHub issue comment or `main`'s HEAD. Update
`plugin.toml`'s `api_version`/`acadrust_source` and the `Cargo.toml` `rev`
together.

## Version numbers

Since v2026.53.2 (decision 2026-12-29) the plugin version is `<OCS version>.<n>`:
the Open CAD Studio release it is built for, plus our own counter for that
release, starting at 1. The next plugin release for OCS 2026.54 is 2026.54.1.
Never go back to 0.x: it would sort as older.

## Website

`website/` is opennlcs.studio: one static page, no build step. It must say the
same as the README. With every release, update the version (hero, step 3,
`softwareVersion`), the features, the date in `sitemap.xml` and, if the privacy
text changed, its date. No visitor data beyond what that text describes.

## Layer naming

Core domain logic lives in `crates/nlcs_core/src/layer_name.rs`. Grammar:
`{STATUS}[{SUBSTATUS}]-{DISCIPLINE}-{HOOFDGROEP}-{OBJECT}[-{VARIANT}[-{SCHAAL}]]`,
e.g. `N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G` or
`B-WE-OG-WEG-V` (fill-color layer, element `V`). `DISCIPLINE` (e.g. `WE` =
wegen) is a real, required segment — an earlier design note assumed it
wasn't; see `DEVELOPMENT_CONTEXT.md` ("v0.5.0") for the correction and why.
`LayerName::parse` stays lenient (doesn't validate hoofdgroep against real
NLCS data — many existing tests/exports depend on that); `parse_validated`
is the additive, stricter variant that rejects an unknown hoofdgroep.

Property overrides (user deviates from an NLCS table default color/lineweight/
linetype) follow precedence **per-drawing > global > NLCS default**, merged
per-field. Global overrides persist to
`~/.config/open-nlcs-studio/overrides.json` (`%APPDATA%\Open-NLCS-Studio\`
on Windows) — path resolution intentionally lives outside `nlcs_core` (kept
out of unit tests touching a real OS path) and must be kept identical
between `tools/nlcs_zoek/src/main.rs` and `crates/nlcs_ocs_plugin/src/lib.rs`
so overrides carry over between the CLI and the real plugin.

## Key docs — read before deep changes

- `DEVELOPMENT_CONTEXT.md` — the full decision log (architecture choices,
  API-version investigations, bug postmortems with their actual root cause,
  one dev-cycle per version). This is the primary source of "why", not
  comments in code. It's long; grep for the version/feature you're touching
  rather than reading start to end. The top ~150 lines are explicitly marked
  historical (BricsCAD era) — skip unless you need that history.
- `docs/opencad/FASE0.md` — Open CAD Studio plugin API research, cited
  against real `ocs_plugin_api` source rather than assumed.
- `CHANGELOG.md` — user-facing, per-version, newest first.
- `TESTEN.md` — manual testing walkthrough for non-developers.
- `README.md` — product description and Dutch hoofdgroep (discipline-group)
  reference table.

## Conventions observed in this repo

- Comments and commit messages favor citing the actual evidence ("confirmed
  against the tagged source", "cross-checked against X") over asserting a
  conclusion — follow that pattern when recording a non-obvious decision,
  especially around the `ocs_plugin_api`/`acadrust` pins where wrong
  assumptions have caused real breakage before.
- Don't guess symbol/block-to-object mappings from naming alone — build an
  index from the real NLCS tables/filenames (see `symbol_candidates_for_object`
  and neighbors in `nlcs_ocs_plugin/src/lib.rs`).
- Never edit `data/nlcs/` (the submodule) for project-specific additions —
  use `data/eigen/<name>/` instead, with its own README documenting
  provenance, and tag results with `SymbolSource::Eigen` so official vs.
  personal content is always visibly distinguishable in the UI.
