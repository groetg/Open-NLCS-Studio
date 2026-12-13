# NLCS Opentool - Development Context

## Project

Repository: `https://github.com/groetg/NLCS-Opentool`

The project is a BricsCAD plugin for NLCS. Development is being done on a
Windows Framework 16 laptop and tested on a Linux Mint LaptopRevive machine.
The Linux test machine runs BricsCAD Pro V26.2.07 x64.

## Current architecture

- The current implementation is AutoLISP plus DCL.
- `src/nlcs_main.lsp` is loaded through `APPLOAD`.
- `src/nlcs_layers.lsp` is generated from NLCS CSV data.
- `install/install.py` installs resources and LISP/DCL files into the BricsCAD
  support directory.
- The Lite fallback must remain pure AutoLISP and native BricsCAD Tool
  Palettes compatible.
- A separate BRX/C++ modeless interface is planned for BricsCAD Pro and higher.

## Important product decision

Do not replace the Lite fallback with BRX. The target is a shared NLCS/block
data model with two frontends:

1. Lite: AutoLISP and native Tool Palettes.
2. Pro+: Linux/Windows BRX modeless interface, similar to Infradesign.

## Implemented so far

- Linux support directory detection, including `V26x64/en_US/Support`.
- Installer option `--support-dir`.
- Installation of hatches, linetypes, plotstyles, DWG symbols and LISP/DCL
  plugin files.
- Dynamic path resolution when loading the LISP file through an absolute path.
- `defvar` removed because BricsCAD AutoLISP does not support it.
- NLCS CSV parser fixed for the quoted NLCS 5.02 export format.
- Correct basic property columns are used: `lw_b` column 6, `kl_b` column 7,
  and `lt_b` column 12.
- Object table filenames are found by discipline code plus their full suffix.
- `kind_van` is included in generated layer data.
- Layer browser supports an indented expandable tree with multiple expanded
  branches.
- Status prefixes are supported: `N-`, `B-`, `V-`, `T-`, and `R-`.
- Object suffix selection is supported: `-G`, `-S`, `-M`, and text suffixes
  `-T18`, `-T25`, `-T35`, `-T50`.
- Layer color, lineweight and linetype can be edited before creation.
- Created layers are set as `CLAYER`.
- A recursive callback bug that made BricsCAD flicker/freeze was fixed.

## NLCS data facts

- The repository submodule is `data/nlcs` from `https://github.com/nl-digigo/NLCS`.
- The included published data is NLCS 5.02, not the consultation document
  NLCS 5.1.
- The official consultation specification used for requirements is:
  `https://nl-digigo.github.io/NLCS/functionalspecification/reviewversies/CR-NLCS_functionalspecification-20241017.html`
- The object table contains `kind_van`, which forms the hierarchy.
- Example: `VH-KANTOPSLUITING_OPSLUITBAND` has children including
  `..._100X200`, `..._100X300`, `..._100X400`, `..._150X250`,
  `..._150X300`, `..._150X400`, `..._60X150`, `..._60X200`,
  `..._80X200`, and `...-OPNIEUW STELLEN`.
- The symbol table is `data/nlcs/tabellen/publicatie/5.02-symbolen.csv`.
- Symbol library metadata is `data/nlcs/tabellen/publicatie/5.02-sbibliotheken.csv`.
- There are about 3570 DWG files under `data/nlcs/symbolen/autocad/`.

## Current limitation

Standard AutoLISP/DCL is modal. It cannot provide a persistent modeless
Infradesign-like panel while the user draws. The BRX modeless frontend is not
built yet. The current LISP version closes after layer creation and makes the
new layer current.

## BRX plan

- Download the all-platform BRX SDK from Bricsys Developer Resources. The SDK
  is separate from BricsCAD and is available to registered developers.
- For BricsCAD V26.2.07 use the matching V26.2 all-platform SDK available from
  Bricsys, currently listed as `BRXSDK_Bcad_V26_2_03.zip`.
- Do not use the Windows `.msi` on Linux.
- Linux build prerequisites: `build-essential`, `cmake`, and `unzip`.
- The SDK is needed only to build the `.brx`; it is not installed into the
  user's BricsCAD support directory.
- BRX is available for BricsCAD Pro and higher, not Lite.

## Block integration plan

Do not guess block paths from object names alone. Build an index from the
NLCS symbol table and the actual DWG filenames. The intended workflow is:

1. Select an NLCS object in the hierarchy.
2. Show linked symbol/block choices.
3. Select a DWG symbol.
4. Apply the selected status and object layer.
5. Insert the DWG at the picked point and keep the correct layer current.

## Synchronization workflow

On Windows after changes:

```bash
git add src install README.md DEVELOPMENT_CONTEXT.md .gitignore
git commit -m "Describe the change"
git pull --rebase origin main
git push origin main
```

On Linux:

```bash
cd ~/NLCS-Opentool
python3 install/install.py
```

Never commit the BRX SDK ZIP. It is ignored by `.gitignore`.

## Open CAD Studio plugin (branch `opencad-studio`, Fase 0/1)

A second frontend is being built for Open CAD Studio
(github.com/HakanSeven12/OpenCADStudio), on branch `opencad-studio`. The
BricsCAD plugin above (`src/`, `install/`, `brx/`) is untouched by this work
and keeps working as-is.

### Workspace layout

```
Cargo.toml                 # workspace root
crates/nlcs_core/          # std-only, no OCS dependency, license-neutral
                            # (license-file = ../../LICENSE, i.e. MIT — same
                            # as the repo's own LICENSE; note: README.md
                            # claims "Proprietary" but the actual LICENSE
                            # file is MIT, a pre-existing mismatch this work
                            # did not introduce or fix)
crates/nlcs_ocs_plugin/    # cdylib for Open CAD Studio, GPL-3.0-only
tools/nlcs_build_data/     # reads data/nlcs/, writes a JSON snapshot
tools/nlcs_zoek/           # CLI to inspect NLCS data without a CAD UI
flake.nix                  # Nix devShell: plain nixpkgs rustc/cargo, no
                            # exact pin needed for OCS API v14+ (see FASE0.md)
docs/opencad/FASE0.md      # Fase 0 research report (6 questions on the OCS
                            # plugin API, cited against the real source)
TESTEN.md                  # non-developer testing guide, updated per fase
```

### Decisions locked in before Fase 1 (see `docs/opencad/FASE0.md` for the
### full reasoning behind each)

1. **Submodule pin**: kept on `main` (has the CSV/symbol/.pat/.lin/.shx data
   needed). The normative spec documents
   (`docs/archive/NLCS 5.0/...`, `docs/requirementssoftware/5-2/...`) only
   exist on the `development` branch of `nl-digigo/NLCS` — consulted
   separately when needed, not by repinning the submodule.
2. **License split**: `ocs_plugin_api` is `GPL-3.0-only` with no dual
   license (`crates/ocs_plugin_api/Cargo.toml` in the OCS repo). A compiled
   plugin cdylib statically contains that code, so `nlcs_ocs_plugin` is
   `GPL-3.0-only` (its own `LICENSE` file, copied from OpenCADStudio's own).
   `nlcs_core` and `tools/*` stay free of any `ocs_plugin_api` dependency so
   they remain usable by (or portable to) the proprietary BricsCAD side.
3. **UI approach**: `NLCS_LAAG` and similar pickers will be built as a real
   dockable panel/dialog via Open CAD Studio's `HostApi::register_panel`
   (`PanelStyle::Form` for a dialog-like layout), not a commandline keyword
   flow — the plugin API gained this since the opdracht's own
   assumption was written (confirmed against `ocs_plugin_api` 0.2.1,
   `API_VERSION = 66`).

### Fase 1 findings from writing parsers against the real NLCS data (not
### invented fixtures) — several surprises worth knowing before Fase 2/3

- **`5.02-Objectentabel-WH-Waterhuishouding.csv` uses a different CSV
  format** than all 30 other object tables: plain semicolon-delimited,
  unquoted, instead of the usual comma-delimited doubly-quoted format.
  `nlcs_core::csv::parse_row` detects this (a line not starting with `"`)
  and handles both. Confirmed by checking the first byte of all 31 files.
- **The real hoofdgroepen table has 32 entries, not the 31 in this
  README's own list** — `HC` ("HoutConstructies") is missing from
  README.md. It also has no `objectentabellen-verkort` file at all (every
  other hoofdgroep has exactly one).
- **Total real object count: 3707** (globally unique `id_nummer` across all
  31 files, verified — no collisions). The BricsCAD Python generator
  (`src/nlcs_generate_lisp.py`) hardcodes a 30-entry discipline→filename
  map that is missing `HC` entirely and would also mis-parse the WH file
  (it assumes the quoted format everywhere); `nlcs_core::database` instead
  discovers object table files by globbing and reads the hoofdgroep from
  each row's own `hoofdgroep` column.
- **The real statussen table has 6 statuses, not 5**: N, B, V, T, **X**
  ("onafhankelijk van status/fase", weergave_als B), R (revisie, weergave_als
  N). A revision layer (`R-...`) is checked/colored against the object's
  **nieuw** (`_n`) properties, not its own; status `X` against **bestaand**
  (`_b`). The opdracht's spec text only listed N/B/V/T/R.
- **RESOLVED (confirmed with the user): "A" and "M" are two distinct,
  independent element variants, not a typo/legacy pair.** `A` = arcering
  (hatching), `M` = maatvoering (dimensioning). Both are first-class in
  `nlcs_core` — `VARIANT_SUFFIXES` (`layer_name.rs`) and `NlcsObject::elementen`
  (`object.rs`) keep them as separate letters, and both round-trip through
  `LayerName::build`/`parse` (tested). Earlier revisions of this document and
  of `TESTEN.md` wrongly implied one might be a mistaken form of the other —
  that framing has been corrected. Across the whole dataset: `G` alone
  2753×, `G/S` 625×, `G/A` 111×, `G/S/A` 32×, `G/A/S` 22×, `M` exactly
  **once** (the dedicated marker object `(M)`, id 2699, in the universal
  `ZZ` hoofdgroep) — `M` is rare in this column because maatvoering is
  mostly a hoofdgroep-wide concept rather than a per-object one, not because
  it is deprecated or wrong.
- **Symbol↔object name matching barely works.** The object table's own
  object name (e.g. `GWA_KOLK_COMBIKOLK`) and the symbol table's symbol name
  (e.g. `SRI-KOLK_COMBINATIE-SO`) are evidently curated independently:
  measured on the riolering (RI) table, only 5 of 1078 objects have even one
  symbol whose name contains the object's own name as a substring. See the
  large comment in `crates/nlcs_core/src/symbol.rs`. This is the most
  important open problem for Fase 3's `NLCS_SYMBOOL` — a substring-matching
  "symbol index" built purely from these two tables is not a reliable way to
  offer symbols for a chosen object in the majority of cases.
- Symbol DWG filenames on disk carry **their own extra status prefix** not
  present in the symbol table's name column (e.g.
  `SRI-KOLK_COMBINATIE-SO.dwg`, `B-SRI-KOLK_COMBINATIE-SO.dwg`, and
  `V-SRI-KOLK_COMBINATIE-SO.dwg` all exist for the one symbol-table row).
  `SymbolIndex` records every status variant actually found on disk, per
  the opdracht's "never guess a block path — build an index from the table
  AND the real filenames" rule.
- The `kl_b_a`/`kl_b_gd`/`kl_b_gn`/`kl_b_v` secondary-color columns (and
  their `_n`/`_t`/`_v` equivalents) are parsed and stored but not yet
  interpreted — their exact meaning wasn't found in the documents read in
  Fase 0/1. Left as an open item rather than guessed.
- **RESOLVED** — the requirementssoftware checklist's `X-XX-AL` rule (status
  X only with discipline XX, discipline XX only with hoofdgroep AL) is not
  about layer-name string shape at all; it validates an object-table row's
  own `status_scope`/`discipline_scope` columns against its hoofdgroep.
  Implemented as `conformance::check_al_scope_rule` — see the "Eigen
  data-bronnen" section below for the full story (this was worked out while
  fixing a related, since-corrected misreading of the real RVV layer names).
- **LISP-generator migration to share `nlcs_core`**: not done in Fase 1,
  by choice — the opdracht allows this only "if safe", and the BricsCAD
  Python generator and `nlcs_core` currently disagree on object/hoofdgroep
  counts and on how to read the WH file (see above). Migrating now would
  either propagate those same gaps into the BricsCAD side or require
  re-validating the already-working BricsCAD plugin's output, which is out
  of scope for this fase. Revisit once Fase 1's data model has been
  reviewed and approved.

### Fase 3 decisions (recorded now, not implemented yet)

- **Symbol↔object linking approach: parse the normative symbol-report PDF**
  (decided; this is NOT implemented in Fase 1 or Fase 2 — Fase 3 work only,
  after Fase 2 is approved). The alternative considered and rejected was a
  fallback UI where the user browses a hoofdgroep's whole symbol library
  directly (sbibliotheek-wide, no object filtering) instead of relying on
  automated name matching. The PDF to parse for the real object↔symbol
  mapping is the NLCS symbol report, under `docs/archive/NLCS 5.0/` (or the
  equivalent for whichever NLCS version is current then) on the
  `development` branch of `nl-digigo/NLCS` — see the "Fase 1 findings" note
  above on why `candidate_symbols`'s substring matching is not reliable
  enough (5/1078 RI objects matched).

### Status-label open question

The opdracht's spec text calls the `V-` prefix's status "Vervallen"; the
existing BricsCAD LISP (`src/nlcs_main.lsp:222-230`) calls it "Verwijderen".
Same prefix (`V-`), different Dutch UI label — not yet decided which the OCS
plugin should use.

## Layer property overrides (`crates/nlcs_core/src/overrides.rs`)

NLCS explicitly permits deviating from a table-default property (see the
requirementssoftware checklist read in Fase 0, on lineweight). The user
wants the same for color, under three conditions: visible, resettable,
remembered. Design, locked in:

- Two scopes, precedence **per-drawing > global > NLCS default**, merged
  per-field (an override need not set every one of kleur/lijndikte/lijntype).
- `GlobalOverrideStore`: on-disk, JSON (no new dependency — `serde_json` was
  already a dependency), one `PropertyOverride` per layer name. Path
  resolution is deliberately **not** in `nlcs_core` (path injection, so unit
  tests never touch a real OS config dir) — `tools/nlcs_zoek` resolves it to
  `~/.config/nlcs-opentool/overrides.json` (Linux/macOS) or
  `%APPDATA%\NLCS-Opentool\overrides.json` (Windows). **The Fase 2+ plugin
  must use this exact same path** so a user's overrides carry over between
  the CLI and the real plugin.
- `PerDrawingOverrides`: in-memory only in Fase 1 — reading/writing this
  from a live drawing's XDATA is Fase 2+ plugin work.
- `check_with_overrides` distinguishes a layer that matches a *recorded*
  override (fine, shown as "aangepast") from one that deviates from the
  NLCS default with **no** recorded override anywhere (`UnrecordedDeviation`
  — a real problem for Fase 4's `NLCS_CHECK` to flag). This distinction is
  the whole point of the module; conflating the two was the thing to avoid.
- `nlcs-zoek --override-set/--override-get/--override-clear/--override-list`
  exercises this without a UI (see `TESTEN.md`, Stap 4c). This is a
  Fase-1 inspection surface, not the real UX — Fase 2+ builds the actual
  dockable panel (see `docs/opencad/FASE0.md`, question 4, on
  `HostApi::register_panel`).

## Eigen data-bronnen naast de NLCS-submodule (`data/eigen/`, `crates/nlcs_core/src/eigen.rs`)

`data/nlcs/` is the upstream DigiGO submodule and must never be touched for
personal/project additions. `data/eigen/` is the designated place for those
— a sibling directory, never nested inside `data/nlcs/`. The first (and so
far only) one:

- **`data/eigen/rvv_borden/`**: the user's own RVV-verkeersborden AutoCAD
  block library, `RVV_borden.dwg` (copied in, sha256
  `403b3cb259dd1dcf61174050d30a4470331b9e08ed42b8a0c3016dc650c3f81f`,
  verified against the Nextcloud original at copy time) plus a generated
  `catalog.csv` (`block_name;layer`). The catalog was built from a **live**
  inspection of the DWG via Open CAD Studio's automation API (never guessed
  from block names) — 617 raw block entries, 602 usable after excluding 5
  non-RVV/outlier blocks. See `data/eigen/rvv_borden/README.md` for exactly
  which 5 and why — one of them (`Dimstyle`, a stray non-sign block found
  while writing the parser, not in the original analysis) wasn't flagged in
  the initial outlier list and was caught here.
- `nlcs_core::eigen::EigenSymbolTable` parses `catalog.csv` and tags every
  entry with the source DWG path. `NlcsDatabase::eigen_rvv` loads it
  automatically as a sibling of whatever `nlcs_root` points at (so
  `NlcsDatabase::load`'s signature didn't need to change) — `None` if the
  directory isn't there, which is not a load failure.
- `nlcs_core::eigen::SymbolSource` (`Nlcs` vs `Eigen { bron }`) is the type a
  future UI uses to always show official NLCS content and personal additions
  as visibly distinct — a safety requirement from the user, not just a
  cosmetic label.
- **RESOLVED — the real RVV layers are non-conformant legacy layers, not a
  second valid NLCS grammar.** An earlier version of this note speculated
  that layers like `N-WE-IE-VERKEERSTEKEN_BORD_S` and
  `N-WE-VW-VERKEERSTEKEN_BORD_A-S-200` revealed an undocumented 4-segment
  `{STATUS}-{DISCIPLINE}-{HOOFDGROEP}-{OBJECT}` grammar, the same mechanism
  as the `X-XX-AL` checklist rule. **That was wrong** — an inference from
  two examples, not verified against the spec, exactly the mistake the user
  then asked to have redone properly. The actual verified finding:
  - `docs/functionalspecification/5-2/2.md` ("Objectgerichte laagnamen"):
    NLCS layer names are built one-per-object from the object's own
    identity — there is no general, optional discipline segment.
  - Cross-checking the real object table proves it: `VERKEERSTEKEN_BORD`
    exists under hoofdgroep **`VW`** (`5.02-Objectentabel-VW-VerkeersmaatregelenWeg.csv`,
    id 2638, elementen `G/S`) — not `IE` as the RVV layers claim — and NLCS
    has no hoofdgroep `WE` at all (`WE` is a *discipline* code, "wegen",
    `5.02_disciplines.csv`). The conformant layer would be
    `B-VW-VERKEERSTEKEN_BORD-S`, not what the RVV DWG actually uses.
  - `docs/functionalspecification/5-2/4.md` ("VW Verkeerskunde Wegen")
    explains why: NLCS's own *standard* convention for traffic signs is one
    shared layer per sign *category*, not one per object type, and
    explicitly says conformant per-object layering is optional for signs
    ("Het staat de gebruikers en softwareleveranciers vrij..."). The user's
    own `RVV_borden.dwg` is simply an older/office-specific drawing that
    predates or diverges from NLCS's own per-object layering — a real,
    permitted deviation, not a parser bug.
  - The `X-XX-AL` checklist rule turned out to be **completely unrelated**:
    it is not about layer-name shape at all. It validates the
    `status_scope`/`discipline_scope` *columns* an object-table row itself
    carries (`object.rs`, objectentabel columns 4/5), confirmed against the
    real `AL` object table: all 33 `AL` rows have `status_scope == "X"` AND
    `discipline_scope == "XX"` (e.g. `TEKENBLAD`, `TITELBLOK`, `VERWIJZING`,
    `LEGENDA` — generic drawing furniture), and no other hoofdgroep uses that
    combination. Implemented as `conformance::check_al_scope_rule`.
  - **What changed in code**: `LayerName::parse` is unchanged (still
    lenient, so no previously-passing behavior/tests regressed — confirmed:
    `--laag B-VH-KANTOPSLUITING_OPSLUITBAND-G` and the 27306-row
    `lagenlijst.csv` are byte-identical before/after). New, additive
    `LayerName::parse_validated(name, &HoofdgroepTable)` also rejects an
    unreal hoofdgroep with a new `LayerNameError::UnknownHoofdgroep`.
    `eigen.rs` now uses `parse_validated`, so `EigenSymbool::layer_name` is
    `None` for every real RVV entry for an honest, specific reason (their
    claimed hoofdgroep doesn't validate) rather than a silent mis-decompose.
- A handful of RVV block names repeat across multiple rows with the exact
  same layer (e.g. `OB-R2` ×4) — these are multiple **inserts** of the same
  block definition, not duplicate definitions; the catalog deduplicates by
  `block_name` (confirmed no row disagreed with another on the layer value
  for the same name before deduplicating).

This `data/eigen/` pattern is the precedent for any future personal
additions beyond RVV (e.g. another in-house symbol or linetype library):
new subdirectory under `data/eigen/`, its own README documenting
provenance/exclusions, its own `nlcs_core` module tagging results with
`SymbolSource::Eigen { bron }`, never touching `data/nlcs/`.

## Fase 2 — the real plugin, and the API-version correction

`crates/nlcs_ocs_plugin` is now a real, loadable `cdylib`. Key decisions and
corrections made while bringing it up:

- **`ocs_plugin_api` is pinned to commit `b261dd3cec12fae011c9560deeac9fa09ecbc1a7`**,
  the exact commit the installed host (Open CAD Studio v2026.49) was built
  from — confirmed by reading `opencad.landsurvey`'s own installed
  `plugin.toml` (`~/.config/OpenCADStudio/plugins/opencad.landsurvey/`,
  a plugin already working on this exact host) and matching its
  `host_commit`. At that commit, `API_VERSION = 46`, not the v65+ surface a
  floating `git = "...OpenCADStudio"` dependency (no `rev`) resolves to
  today — **Fase 0's "API v14+ needs no rustc_version/acadrust_source"
  finding was accurate for the *current* `ocs_plugin_api` source, but wrong
  for what this *particular installed host build* actually accepts.** A
  plugin declaring a newer `api_version` than the host's own compiled-in
  max is silently refused — no error, no log line, the plugin simply never
  appears in the loaded-plugins list. This cost real debugging time; a
  plugin targeting a specific installed OCS version should always pin
  `ocs_plugin_api` to that host's own build commit and copy an
  already-working installed plugin's `plugin.toml` fields
  (`api_version`, `acadrust_source`) rather than trust the latest upstream
  docs.
- At API v46, `dispatch(&self, ...)` (not `&mut self`) and plain
  `on_notification(&mut self, command_id, notification)` with **no**
  `HostApi` reference (`on_notification_with_host` is a v65+ addition).
  Consequence: panel "change" events can only update in-memory state;
  anything host-visible (search results, layer creation) must happen in
  `dispatch`, which needs interior mutability — `Mutex<PluginState>`, not
  `RefCell` (`BuiltinPlugin: Send + Sync`).
- `docs/automation/README.md` confirms (line ~441): "A button in a plugin
  panel runs the command its plugin declared for it" — so a panel
  `Button`'s `action: Some("NLCS_ZOEKEN")` does reach `dispatch`, the same
  path a ribbon tool's click does. The ribbon also exposes "Zoek object" and
  "Laag aanmaken" directly as a second, independently-working path to the
  same two commands, since this in-panel-button behavior could not be
  confirmed with a live interactive session in this environment (see below).
- The compiled plugin cannot parse `data/nlcs` CSVs at runtime (it's
  installed far from this repo) — `nlcs_core::snapshot::NlcsSnapshot` is
  built at compile time by `build.rs` (using `nlcs_core` as a
  build-dependency) and embedded via `include_str!`. Added `Deserialize` to
  `Status`/`Hoofdgroep`/`NlcsObject`/`Eigenschappen`/`StatusEigenschappen`
  for this — additive, no existing behavior changed.
- Ribbon: only "Laag" (NLCS laag kiezen, Zoek object, Laag aanmaken) and
  "Controle" (NLCS diagnose) groups exist. "Tekenen"/"Instellingen" are
  Fase 3/4 scope, left off entirely rather than shown disabled (`RibbonItem`
  has no disabled state).

### Verification done, and an honest gap

Build-level verification is solid: `cargo test`/`clippy -D warnings`/`fmt`
all clean (53 `nlcs_core` tests), the compiled `.so` exports the three
required C symbols (`ocs_plugin_api_version`, `ocs_plugin_register`,
`ocs_plugin_run`), and its `plugin.toml` fields match an already-working
installed plugin's exactly.

**Live interactive loading inside Open CAD Studio was not confirmed in this
session.** Per the explicit safety instruction, testing used an isolated
`HOME` and the headless `--http` automation server (`OpenCADStudio --http
<port>`) rather than the user's real profile/running instance. That
isolated headless server never loaded the plugin (`/api/v1/state`'s
`plugins` list stayed `["opencad.lisp_and_ide"]`, the one first-party
plugin bundled with the app itself) even after the API-version fix above —
with no error logged anywhere findable (stdout, `~/.config/OpenCADStudio`,
no `gui.log` present in headless mode). The most likely explanation,
not confirmed: `--http`/headless mode may not load third-party
(`~/.config/OpenCADStudio/plugins/`) plugins at all by design, independent
of anything fixable in this plugin — `opencad.lisp_and_ide` is a
first-party plugin bundled with the binary itself, not read from that
directory. The real, authoritative test is the user's own interactive
session via `scripts/test-install.sh` (`TESTEN.md`, Fase 2 section) — this
has not happened yet as of this commit.

## Fase 2 hang — investigation, fix, and an important limit on what was verified

**Symptom (reported by the user, real machine, real OpenCADStudio, not an
isolated test):** after installing via `test-install.sh` and restarting,
the app froze completely — no crash dump (`journalctl`, `dmesg`, OCS's own
crashpad dir all checked and clean), `nl.groet.nlcs_opentool` never appeared
in the startup log (not even a failure line) while the 5 pre-existing
plugins loaded and acked `ChannelReady` normally. The process later
disappeared without a force-kill.

### What was actually proven by reproduction

Built an isolated-`HOME`, full-GUI (not headless) reproduction using Xvfb
(`xvfb-run opencadstudio`, under a hard `timeout`), since headless `--http`
mode (used for earlier Fase 2 testing) never loads third-party plugins at
all and so can't exercise this code path. This reproduced a hang (`timeout`
killed it, exit 124) — **but a decisive control test also hung**: copying
the user's own already-working `opencad.landsurvey` plugin (verbatim, its
real installed `.so` and `plugin.toml`) into the same isolated profile
produced the **identical** hang. A plugin that works correctly for the user
every day hung in this test harness exactly like `nl.groet.nlcs_opentool`
did. **This proves the Xvfb/isolated-profile reproduction method cannot
validate third-party plugin loading in this environment at all** — the hang
it reproduces is an artifact of Xvfb/this sandboxed test setup, not evidence
about any specific plugin's correctness. The real bug therefore could not be
confirmed by direct reproduction in this session; the fix below is based on
static code review and the coordinator's own hypotheses, not on watching the
exact failure happen and then not happen.

A second isolating experiment (plugin directory containing only a
`plugin.toml`, no `.so` at all) hung identically too, under the same broken
harness — so that data point is also inconclusive for the same reason, not
evidence that `plugin.toml` content was the culprit.

### The fix (static-analysis based, not reproduction-confirmed)

The most concrete, well-founded risk in the Fase 2 code: `on_load(&mut self,
host: &mut dyn HostApi)` called `Self::panel_def()`, which built the
"hoofdgroep" Choice control's options via `hoofdgroep_labels()` →
`snapshot()` — the first access to the embedded NLCS JSON, triggering a lazy
`OnceLock` parse of the whole dataset (statuses + hoofdgroepen + ~3700
objects). `on_load` is a **host-waited call** during the plugin's init
handshake (`crates/ocs_plugin_api/src/process.rs`, read in this
investigation): the host blocks on manifest/ribbon/init requests while
bringing a plugin process up. Doing real parsing work — however fast it
normally is — on that specific blocking path is the kind of thing that can
turn into "host waits on plugin, plugin hasn't replied yet" if it's ever
slower than expected, panics, or interacts badly with the handshake timing,
exactly matching the "froze, no crash, no log line for this plugin at all"
symptom (the host's own "Loaded plugin: X" line
(`process.rs:1020`) only prints *after* the manifest/ribbon exchange
succeeds — if that exchange never completes, that line never prints, which
matches what was observed exactly).

**Fix**: `panel_def()` no longer touches the snapshot at all — the
"hoofdgroep" Choice is registered with a static placeholder
(`["(laden...)"]`). The real list is populated via `host.update_panel(...)`
from `dispatch`'s `NLCS_LAAG` handler instead — an ordinary, later command
dispatch, not part of the init handshake. `on_load` is now pure static
string/struct construction with zero NLCS data access.

**Regression test added** (`crates/nlcs_ocs_plugin/src/lib.rs`,
`tests::panel_def_never_touches_the_embedded_snapshot`): asserts the
`SNAPSHOT`/`OBJECT_TREE`/`HOOFDGROEP_CODES` statics are still uninitialized
after calling `panel_def()` — a structural guarantee against reintroducing
this exact mistake, plus a timing sanity check
(`panel_def_is_fast`, < 50 ms).

### What is honestly still unverified

This fix removes the single most concrete risk found by code review, and is
good practice regardless of whether it was the exact cause (host-blocking
calls should never do non-trivial work). **It has not been confirmed to
fix the user's exact hang**, because this session's test harness cannot
reliably test third-party plugin loading at all (proven by the landsurvey
control test above). The only environment that can actually verify this is
the user's own real, interactive Open CAD Studio via `scripts/test-install.sh`
— version bumped to 0.2.1 specifically so a successful vs. failed retest is
unambiguous.
