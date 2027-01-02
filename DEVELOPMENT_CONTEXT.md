# Open NLCS Studio - Development Context

> **Historical note (v0.3.0, project renamed to Open NLCS Studio):** the
> project was originally a BricsCAD/AutoLISP plugin, with the Open CAD
> Studio plugin added later as a second frontend alongside it. In v0.3.0
> the user decided to drop BricsCAD/AutoLISP entirely and focus 100% on
> Open CAD Studio; the `src/`, `install/` and `brx/` directories this
> section describes have been deleted. Everything below up to "Open CAD
> Studio plugin (branch `opencad-studio`, Fase 0/1)" describes that
> removed codebase — kept here as history, not as a description of the
> current project. In particular, any "the BricsCAD plugin stays
> unaffected"/"don't break the BricsCAD build" language below (e.g. the
> note right before that heading) was a real constraint at the time and
> no longer applies — it is not something to re-honor. The purely
> operational BricsCAD-era planning sections — the BRX SDK build plan,
> the AutoLISP modal-UI limitation, and the `install/install.py` sync
> workflow — were moved into a single clearly-labeled "Historical" block
> further down in this cleanup, since they no longer describe anything
> live and the sync workflow actively referenced a now-deleted file.

## Project

Repository: `https://github.com/groetg/Open-NLCS-Studio` (renamed from
`groetg/NLCS-Opentool` in v0.3.0)

The project was originally a BricsCAD plugin for NLCS. Development was done on a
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

## NLCS_SYMBOOL design notes (forward-looking, Fase 3)

This started life as BricsCAD-era "block integration" planning, but the
underlying idea is still relevant design thinking for the future
`NLCS_SYMBOOL` command on the Open CAD Studio plugin side (not implemented
yet — see "Fase 3 decisions" further below). Rewritten here without the
BricsCAD-specific framing:

Do not guess block/symbol paths from object names alone. Build an index from
the NLCS symbol table and the actual DWG filenames (the same kind of
object-to-data index `NLCS_LAAG` already builds for layers). Intended
workflow:

1. Select an NLCS object (via the same hierarchy picker as `NLCS_LAAG`).
2. Show the linked symbol/block choices for that object.
3. Select a DWG symbol.
4. Apply the selected status and object layer.
5. Insert the symbol at the picked point and keep the correct layer current.

## Historical: dead BricsCAD-era sections (removed v0.3.0)

The three sections below described operational guidance for the
BricsCAD/AutoLISP codebase (`src/`, `install/`, `brx/`) deleted in v0.3.0 (see
the historical note at the top of this document). None of it describes this
project's current state — the install workflow in particular referenced
`install/install.py`, a file that no longer exists in this repository.
Preserved here as history, not as current guidance.

### Current limitation (historical)

Standard AutoLISP/DCL is modal. It cannot provide a persistent modeless
Infradesign-like panel while the user draws. The BRX modeless frontend is not
built yet. The current LISP version closes after layer creation and makes the
new layer current.

### BRX plan (historical)

- Download the all-platform BRX SDK from Bricsys Developer Resources. The SDK
  is separate from BricsCAD and is available to registered developers.
- For BricsCAD V26.2.07 use the matching V26.2 all-platform SDK available from
  Bricsys, currently listed as `BRXSDK_Bcad_V26_2_03.zip`.
- Do not use the Windows `.msi` on Linux.
- Linux build prerequisites: `build-essential`, `cmake`, and `unzip`.
- The SDK is needed only to build the `.brx`; it is not installed into the
  user's BricsCAD support directory.
- BRX is available for BricsCAD Pro and higher, not Lite.

### Synchronization workflow (historical)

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

## Open CAD Studio plugin (branch `main`, Fase 0/1)

A second frontend was built for Open CAD Studio
(github.com/HakanSeven12/OpenCADStudio), on branch `opencad-studio` (now
`main`; the `opencad-studio` branch was merged and removed). At the
time this was written, the BricsCAD plugin above (`src/`, `install/`,
`brx/`) was a hard constraint: untouched by this work, kept working as-is.
**That constraint no longer exists as of v0.3.0** — the user chose to drop
BricsCAD/AutoLISP entirely, those three directories are deleted, and this
project is now exclusively the Open CAD Studio plugin.

### Workspace layout

```
Cargo.toml                 # workspace root
crates/nlcs_core/          # std-only, no OCS dependency, license-neutral
                            # (license-file = ../../LICENSE, i.e. MIT — same
                            # as the repo's own LICENSE; README.md was
                            # fixed in v0.3.0 to say so correctly, it used
                            # to claim "Proprietary" — a pre-existing
                            # mismatch from the original BricsCAD-only
                            # README that nothing had corrected until then)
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
   they stay usable under their own, more permissive MIT license (the
   repository's own `LICENSE`) rather than inheriting the plugin's GPL-3.0
   terms — this reasoning was never about BricsCAD portability specifically
   (that was simply true at the time too) and stands unchanged after the
   v0.3.0 BricsCAD removal.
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
- **MOOT as of v0.3.0** — "LISP-generator migration to share `nlcs_core`":
  not done in Fase 1, by choice — the opdracht allowed this only "if
  safe", and the BricsCAD Python generator and `nlcs_core` disagreed on
  object/hoofdgroep counts and on how to read the WH file (see above).
  Migrating then would have either propagated those same gaps into the
  BricsCAD side or required re-validating the already-working BricsCAD
  plugin's output. There is no BricsCAD side left to migrate or revisit
  this for — the whole question is moot now that `src/`/`install/`/`brx/`
  are deleted.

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

### Status-label open question — MOOT as of v0.3.0

The opdracht's spec text called the `V-` prefix's status "Vervallen"; the
since-removed BricsCAD LISP called it "Verwijderen" instead. Same prefix
(`V-`), different Dutch UI label — this was an open question about which
label to use while both frontends existed, so one choice wouldn't
contradict the other. With the BricsCAD side gone, there is no second
frontend to stay consistent with: the OCS plugin's `STATUS_UI` already
uses "Vervallen" (per the opdracht's own text), and that's simply the
answer now, not a pending decision.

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
  `~/.config/open-nlcs-studio/overrides.json` (Linux/macOS) or
  `%APPDATA%\Open-NLCS-Studio\overrides.json` (Windows; renamed with the
  project in v0.3.0, was `nlcs-opentool`/`NLCS-Opentool`). **The OCS plugin
  must use this exact same path** so a user's overrides carry over between
  the CLI and the real plugin — both copies of `override_store_path()`
  (`tools/nlcs_zoek/src/main.rs` and `crates/nlcs_ocs_plugin/src/lib.rs`)
  were updated together.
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

> **Historisch (v0.28.0): deze concrete RVV-bibliotheek is verwijderd**, zie
> "v0.28.0 — RVV-verkeersbordenbibliotheek verwijderd: auteursrecht" verderop
> in dit document voor waarom. De `data/eigen/`-aanpak zelf (hieronder
> beschreven) blijft het patroon voor een toekomstige vervanging; alleen de
> RVV-casus is niet meer actueel.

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

**Update: confirmed.** A real-machine retest of v0.2.1 loaded the plugin
successfully alongside the other 5 plugins, no freeze, and the full
`NLCS_LAAG` panel flow worked through to the Variant dropdown. The fix
above was the actual cause.

## Fase 2, v0.2.2 — three fixes in one round

Three changes, worked on together per an explicit instruction not to treat
them as separate phases: a real logic bug in layer creation, a display/state
desync in the Hoofdgroep dropdown, and a new tree-browser object picker.

### Bug 1 — `add_layer`/`LayerSetCurrent` sequencing

**Symptom (real machine, real report):** clicking "Laag aanmaken" for
status Nieuw, object `KANTOPSLUITING_GAZONBAND_150X400`, no variant, failed
with `NLCS laag kiezen: kon laag 'N-VH-KANTOPSLUITING_GAZONBAND_150X400'
niet actief maken: layer "N-VH-KANTOPSLUITING_GAZONBAND_150X400" does not
exist`.

**Root cause:** `HostApi::add_layer`'s own doc comment (confirmed by reading
the exact pinned v46 source, `~/.cargo/git/checkouts/opencadstudio-*/b261dd3/crates/ocs_plugin_api/src/host.rs`)
says it "Returns `None` if the layer already exists or `config.name` is
invalid" — two different causes, indistinguishable from the return value.
The old code read every `None` as "already existed" and then *always* went
on to call `LayerSetCurrent`, regardless of which was actually true. For
`KANTOPSLUITING_GAZONBAND_150X400`, status Nieuw, the object's own NLCS
properties set `lijntype` to `"VH-GAZONBAND-SO"` — a custom NLCS linetype,
not a default AutoCAD one (confirmed against
`data/nlcs/tabellen/publicatie/objectentabellen-verkort/5.02-Objectentabel-VH-verhardingen.csv`,
row id 2377/`KANTOPSLUITING_GAZONBAND`, `lt_n` column). Loading NLCS `.lin`
resources into a drawing is Fase 3 scope ("Resources laden"), not built
yet, so a fresh drawing never has this linetype defined — `add_layer`
almost certainly refuses a `LayerConfig` naming an undefined linetype,
which looks identical to "already exists" from the return value alone.

This exact live-session mechanism (does `add_layer` really refuse an
undefined linetype, specifically) was **not empirically confirmed** this
round — the live, sanctioned non-production OCS session's query tools
(`ocs_read`/`ocs_inspect`/`ocs_query`) returned "Connection refused" for
every call during this investigation (while `ocs_sessions` itself kept
working, returning live, current panel state) — a transport-level problem
with that bridge at the time, unrelated to this plugin. The fix below does
not depend on that confirmation: it reads the *document's own* layer/
linetype tables directly before calling `add_layer` at all, so it is
correct regardless of why `add_layer` would have refused.

**Fix:** `create_layer` now reads `host.document().layers.contains(&layer_name)`
and `host.document().line_types.contains(&effective.lijntype.value)`
*before* calling any mutating host method (`Document`/`CadDocument` expose
these as plain public fields — `pub layers: Table<Layer>`, `pub line_types:
Table<LineType>` — confirmed in the pinned `acadrust` checkout,
`~/.cargo/git/checkouts/acadrust-*/a527686/src/document.rs`; `Table::contains`
is a case-insensitive, O(1)-ish `IndexMap` lookup). A small pure function,
`plan_layer_creation(already_existed, linetype_available) -> LayerPlan`,
turns those two facts into exactly one of three outcomes:

- `AlreadyExists` → skip `add_layer` entirely, go straight to
  `LayerSetCurrent`.
- `Create` → call `add_layer` for real; if it still somehow returns `None`,
  surface a clear "kon laag niet aanmaken (ongeldige naam of
  eigenschappen)" error instead of proceeding.
- `MissingLinetype` → fail clearly ("linetype '...' is niet geladen in deze
  tekening...") *before* ever calling `add_layer` or `LayerSetCurrent`.

Factoring the decision into its own pure function (rather than inlining the
branches) made it testable without a `HostApi` mock: the trait has 17
methods with no default body (`document`, `document_mut`, `add_entity`,
`push_undo`, `document_reader` → its own nested trait, ...), so a faithful
mock would be substantial boilerplate for comparatively little value over
testing the actual decision point directly.

**Regression tests** (`crates/nlcs_ocs_plugin/src/lib.rs`):
`plan_layer_creation_distinguishes_missing_linetype_from_already_exists`
covers all three outcomes, and
`kantopsluiting_gazonband_nieuw_uses_a_custom_nlcs_linetype` pins the real
data fact that makes `MissingLinetype` reachable for this exact reported
object/status, not just a hypothetical.

### Bug 2 — stale Hoofdgroep dropdown

**Symptom:** after searching for and creating a layer for an object
actually in hoofdgroep VH, the Hoofdgroep dropdown still visually showed
"AL — ALgemeen". The layer name itself was correct (`N-VH-...`), so this
looked like a pure display bug.

**Root cause:** `dispatch`'s `CMD_LAAG` arm (added in the v0.2.1 hang fix,
to move snapshot parsing off the `on_load` path) sent the real hoofdgroep
list with a **hardcoded** `selected_index: 0` every time — and `CMD_LAAG`
runs again every time the user reopens the panel. `state.wizard.hoofdgroep_index`
(the *internal* value `create_layer` actually reads) is only ever changed by
the user picking a different option (`on_notification`'s "change" handler)
— `host.update_panel`'s own display push never touches it. So: open panel
→ pick VH → search → create layer (correct, uses VH) → close and reopen
the panel (or just click the ribbon button again) → `CMD_LAAG` re-sends the
list with index 0 ("AL") → the *display* resets to AL while the *internal*
state silently keeps VH. Not a one-off cosmetic glitch — a real,
deterministic display/state desync reachable by the ordinary act of
reopening the panel, independent of any host display-API limitation.

**Fix:** `CMD_LAAG` now reads `state.wizard.hoofdgroep_index` first and
sends it (clamped into bounds) as `selected_index`, instead of a hardcoded
`0`. The tree browser's "Open" on a hoofdgroep row does the same sync in
the other direction (picking a hoofdgroep via the tree also updates the
Hoofdgroep dropdown's displayed value and the shared index).

**Regression test:** `hoofdgroep_index_clamps_into_bounds_instead_of_resetting_to_zero`
pins the bounds-clamping half directly (a stale index past the end of the
list must clamp to the last real option, not panic or silently become 0).
The "index is preserved, not reset to 0" half of the fix lives in
`dispatch`, which needs a live host to exercise end-to-end — not verified
by an automated test this round, same category of limit as the rest of
`dispatch`.

### Feature — "NLCS-objecten" tree browser (superseded — see the v0.2.5
### section near the end of this document for the real design it was
### rebuilt into, and why)

Requested as an addition to the same `NLCS_LAAG` panel, matching InfraCAD's
"Objecten beheren" dialog: an expandable hoofdgroep → object hierarchy,
alongside the existing search box, converging on the same "selected
object" state either way.

**No native tree/outline widget exists in this dialog API**, checked
against the exact pinned host API version (v46,
`crates/ocs_plugin_api/src/dialog.rs`'s `DialogControl` enum in the pinned
checkout). The closest primitive is `ListBox` (API v37, scrollable,
single/multi-select, confirmed to accept dynamic `DialogValue::ChoiceOptions`
updates at this exact host version via `crates/ocs_ui/src/ui/window/plugin_panel.rs`
in the pinned checkout) — but its "change"/"double_click" events carry **no**
`HostApi` reference at this API version (only a `Button`'s declared
`action` string reaches `dispatch`, which has host access). That rules out
true in-place expand/collapse rows: a row click by itself can never
re-render the list, so a flat indented list with per-row ▷/▴ toggles would
be fragile (only the first click of any session could ever do anything).

**Chosen approximation: a drill-down**, one level's children visible at a
time (`WizardState::tree_path` as the breadcrumb, `tree_node_ids`/`tree_index`
as the current level), navigated with two explicit buttons — "Open"
(descend) and "Terug" (back up) — both `Button`s with an `action`, so both
reach `dispatch`. This is the second fallback option the brief explicitly
allowed when a true tree isn't available ("a drill-down list with back
navigation"). A real tree/outline widget in this dialog API — one whose row
clicks reached `dispatch` directly, or an `on_notification_with_host`
equivalent at this API version — would be a better fit and is noted here as
a candidate upstream OCS feature request.

**"Open" and picking are two separate buttons, not one "open-or-pick"
action** — this needed a second pass after the real NLCS data turned out
not to match the obvious design. The naive design, matching a search result
exactly ("has children → descend, else → pick as the object"), breaks on
real rows like `KANTOPSLUITING_OPSLUITBAND` (id 2397, hoofdgroep VH): it is
simultaneously a complete, drawable NLCS object (full `eigenschappen`,
`elementen`) **and** the parent of more specific size-variant children
(`KANTOPSLUITING_OPSLUITBAND_150X400`, `_60X200`, ..., confirmed in the VH
object table CSV) — exactly the node the spec's own worked example picks.
Under "has children ⇒ descend", that object could never be picked directly,
only its leaf children could. So "Open" (`CMD_BOOM_OPEN`, always descends
into children when present, otherwise reports there are none) and "Kies dit
object" (`CMD_BOOM_KIES`, always picks the current row outright, children
or not) are separate actions.

**Tabs vs. coexistence:** the dialog API has no tab widget either, so
"Zoeken" and "NLCS-objecten" are two `DialogControl::Fields` sections in
the same panel (the simplest coexistence the brief allowed) — "Zoeken"
expanded by default, "NLCS-objecten (boomstructuur)" collapsed by default
so the panel doesn't open dominated by the tree. `Fields`'s own
expand/collapse disclosure is rendered and handled entirely by the host; the
plugin does not need to (and does not) wire up any event for it.

**Performance:** `tree_level_entries` only ever filters/sorts the
already-built `OBJECT_TREE`/`HOOFDGROEP_CODES` statics (`ObjectTree::roots`/
`children_of`, both index lookups over the same `ObjectTree` built once at
first use) — it never re-parses the embedded snapshot, the exact mistake
fixed for `on_load` in v0.2.1. Regression test:
`tree_level_entries_never_touches_the_embedded_snapshot_a_second_time`.

**Convergence with search:** picking a tree leaf (`pick_object_from_tree`)
sets `state.wizard.object_ids`/`object_index` and refreshes the "object" and
"variant" dropdowns exactly as `do_search`'s "hits found" branch does — the
same function other code should keep using rather than duplicating this
logic again. Regression test (the spec's own worked example):
`tree_drill_down_reaches_kantopsluiting_opsluitband_and_converges_with_search`
— VH ▸ KANTOPSLUITING ▸ KANTOPSLUITING_OPSLUITBAND, picked via "Kies dit
object" despite having its own children, resolving identically to a search
pick via `selected_object`.

### What is honestly still unverified, this round

Same limitation as v0.2.1, restated because it was flagged again explicitly
for this round: the panel-button → `dispatch` path (CMD_BOOM_OPEN,
CMD_BOOM_KIES, CMD_BOOM_TERUG, and the CMD_LAAG hoofdgroep-index fix) can
only be exercised end-to-end against a live, real OpenCADStudio instance —
this session's isolated/headless test harness has repeatedly been shown
unable to validate third-party plugin loading at all (see the v0.2.1
section above), and this round's live, sanctioned non-production session
additionally had its `ocs_read`/`ocs_inspect`/`ocs_query` transport refuse
connections throughout, so not even a read-only live check was possible
this time. Everything in this round that *could* be pinned by a pure-logic
test (the `add_layer` decision, the index-clamping, the tree's data
traversal against the real NLCS dataset) has a passing test; the actual
on-screen behavior of all three fixes — does the Hoofdgroep dropdown really
stay in sync on a real reopen, does "Laag aanmaken" really succeed now for
`KANTOPSLUITING_GAZONBAND_150X400`, does the tree browser render and
respond to clicks the way it's meant to — still needs a real retest via
`scripts/test-install.sh`, same as before.

## Fase 2, v0.2.3 — a real live-testing breakthrough, and what it actually found

v0.2.2 was retested by the user on the real machine. Two things came back:
searching "kantopsluiting" found nothing (Bug A), and the tree browser
never seemed to descend past the hoofdgroep level ("ik kan alleen de
hoofdgroep kiezen") (Bug B). This round is the first time this plugin's
panel interactions were confirmed — not just hypothesized — against the
live, running plugin, using a previously-unexplored MCP tool surface
(`ocs_execute` with `op: panel_action` / `panel_button` / `command`).
That changes the honesty calculus for this round: both bugs below have
live, reproduced evidence, not static-analysis guesses.

### The live-testing methodology that actually worked

`ocs_read`/`ocs_inspect`/`ocs_query` (the tools used, and found broken,
earlier in this session) are read-only inspection tools. `ocs_execute`'s
`op: panel_action`, `op: panel_button` and `op: panel_input` fire the
*exact* `Message` a real click/selection-change would send into this
host's own panel update loop — not a simulation of it. Running
`NLCS_LAAG`/`NLCS_DIAG`/etc. via `op: command` (not `op: run`) also
reliably reached `dispatch`, and critically, `op: command`'s `result.output`
array captures everything the command pushed via `push_info`/`push_error`
— including `recent_messages`, the plugin's own ring buffer from
`NLCS_DIAG`. That ring buffer turned out to be the single most useful
instrument available this round: it is shared by the one long-running
plugin process behind a session, so it captured a mix of the user's own
prior real clicks *and* this round's live-driven test clicks in one
place, letting messages from the user's actual session be read back
after the fact.

**A read-side pitfall found along the way, worth flagging but not fixable
from here:** `ocs_sessions`/`ocs_read`'s `plugin_panels` field reflects
this plugin's `PanelDef` roughly as *registered*, not as later
`update_panel` calls change it — the "hoofdgroep" Choice's options stayed
`["(laden...)"]` across this entire investigation, even right after a
confirmed-successful live `CMD_LAAG` dispatch (confirmed successful via
the message-based test below), and anything nested inside a
`DialogControl::Fields` group is serialized as a raw Rust `Debug` string
(e.g. `"Fields { id: \"groep_boom\", ... }"`) rather than structured JSON
at all. Both are bugs in the MCP bridge's own panel-state serialization,
not in this plugin, and they are why this round's verification had to go
through `recent_messages`/`NLCS_DIAG` instead of reading panel state
directly — a secondary, real finding worth reporting upstream separately
from this plugin's own issue tracker.

### Bug A — "Zoek object" was scoped to the Hoofdgroep dropdown

**Live reproduction:** with the Hoofdgroep dropdown at its default (index
0, alphabetically "AL"), dispatching `NLCS_ZOEKEN` with search text
"kantopsluiting" (via `panel_action`/`panel_button`, then confirmed via
`NLCS_DIAG`'s `recent_messages`) produced "geen objecten gevonden voor
'kantopsluiting'" three times in a row. After driving the tree browser to
select hoofdgroep VH (see below), the *exact same* search immediately
produced "50 object(en) gevonden voor 'kantopsluiting'" — proving the
Hoofdgroep dropdown's value, not the search text or the data, was the
cause.

**Root cause:** `do_search` filtered `object_tree().search(&needle)` hits
by `o.hoofdgroep == hoofdgroep_codes()[hoofdgroep_index]`. The Hoofdgroep
dropdown is a *naming* choice — which hoofdgroep code goes into the
laagnaam about to be built — not a search filter, and was never meant to
restrict the object search. `tools/nlcs_zoek`'s own search
(`db.objecten.search(zoekterm)`) has never been scoped this way.

**Fix:** removed the hoofdgroep filter from `do_search` entirely; it now
searches exactly like `nlcs-zoek`, across every hoofdgroep.

**Regression test:** `search_finds_objects_outside_the_currently_selected_hoofdgroep`
goes through the real `dispatch` path (not a direct call to a traversal
helper) with the Hoofdgroep dropdown deliberately left at its default, and
asserts "kantopsluiting" is still found — this would have failed exactly
as it failed live, before the fix.

### Bug B — the tree browser's real bug was a UX trap, not a wiring bug

**Live reproduction, methodically:** selecting hoofdgroep VH (index 27 —
confirmed against `data/nlcs/tabellen/publicatie/5.02_hoofdgroepen.csv`,
32 real hoofdgroepen, not the 31 guessable from object-table filenames
alone — `HC` has no object table of its own) and dispatching
`NLCS_BOOM_OPEN` **did** advance `tree_path` to `["VH"]` and rebuild the
tree's options with VH's real root objects. Selecting the new list's first
entry and dispatching `NLCS_BOOM_KIES` **did** converge on a real object
("BEDRIJFSVLOERPLAAT") exactly as a search pick would. In other words:
**the tree genuinely descends correctly, end to end, through the real
dispatch/notification pipeline** — the drill-down mechanism added in
v0.2.2 was never broken.

What *was* broken, found by reading `recent_messages`'s accumulated
history (which mixed the user's own real clicks with this round's test
clicks, since both hit the same long-running plugin process): an entry
reading `FOUT: NLCS laag kiezen: een hoofdgroep is geen object — open
eerst een hoofdgroep.` — `do_tree_pick`'s own error for clicking "Kies dit
object" while still at the hoofdgroep level. That error has existed since
v0.2.2 and is correct, but it is a command-line message, easy to miss when
attention is on the panel itself, and nothing in the panel visually
signals that "Kies dit object" is the wrong button at that level. The
most likely explanation for "ik kan alleen de hoofdgroep kiezen": the user
tried "Kies dit object" (the more final-sounding of the two labels) before
"Open" at the hoofdgroep level, got a silent-feeling refusal, and had no
visual cue to try the other button instead.

**Fix:** `render_tree_level` now sends `DialogValue::Enabled(false)` for
both "Kies dit object" and "Terug" whenever `tree_path` is empty (the
hoofdgroep-picker level), and `Enabled(true)` once inside a hoofdgroep —
confirmed these dynamic `Enabled` updates are honored for a `Button`
nested inside a `Fields` group, the same way `ChoiceOptions` on a nested
`ListBox` was confirmed for v0.2.2 (checked against the exact pinned host
API v46 source). The existing `do_tree_pick`/`do_tree_back` error messages
stay as defense in depth — disabling a button is advisory UI state; this
round's own `ocs_execute` testing proved that, so a scripted caller (or an
unrelated control bypassing `disabled_controls`) could still reach them.

**Regression test:**
`tree_descends_via_the_real_dispatch_path_and_disables_kies_at_hoofdgroep_level`
is the first test in this plugin to exercise `dispatch`/`on_notification`
together through a real `HostApi` implementation (`RecordingHost`, a
minimal mock recording every `update_panel` call) rather than calling an
internal helper directly — closing exactly the gap the previous round's
`tree_drill_down_reaches_...` test left open (it only called
`tree_level_entries`, never `dispatch`/`on_notification`, and so could not
have caught a wiring bug even if one had existed). It asserts, in order:
"Kies dit object" starts disabled at the hoofdgroep level; selecting VH
and dispatching `NLCS_BOOM_OPEN` both advances `tree_path` and re-enables
"Kies dit object"; selecting the new level's first entry and dispatching
`NLCS_BOOM_KIES` converges on exactly one selected object. `RecordingHost`
implements the full `HostApi` trait's required methods (17 of them, since
`BuiltinPlugin`'s `dispatch`/`on_notification` need a real `&mut dyn
HostApi`/the real notification enum, not a stand-in) with trivial bodies
except `update_panel`, which records every call for assertions — a
`Document::default()` satisfies `document()`/`document_mut()` since
`acadrust::CadDocument` derives `Default`.

### What is honestly still unverified, this round

The live `ocs_execute` testing above is real evidence from the real
plugin process, running the real `--ocs-plugin-runner` subprocess — a
step up from every previous round's static-analysis-only verification.
It is still not identical to a mouse click in the GUI: `panel_action`'s
own description calls it "the same Message the rendered widget would
send," which is accurate for the *logical* event, but says nothing about
whether the real GUI's own rendering of a `Fields`-nested, now-disabled
button actually looks and behaves as the user expects (greyed out,
unclickable) — `Enabled` being honored structurally (the host's event
router respects it) was confirmed via the `view_field_item`/
`view_control_inner` source read, not by looking at an actual rendered
screen. The user's own retest via `scripts/test-install.sh` is still the
only check that closes that last gap.

## Fase 2, v0.2.4 — an empty linetype, a third tree report, and a real stale-dropdown fix

### Bug — empty linetype treated as a missing one

**Symptom:** creating a layer for `KANTOPSLUITING_TROTTOIRBAND_130X150-OP
DE KOP`, status Nieuw, failed with `linetype '' is niet geladen in deze
tekening`. Checked against the real data (`nlcs-zoek --laag`): this object
genuinely has a blank `lt_n` column — NLCS-conform, meaning "no custom
linetype for this status, use the default," not a data error.

**Root cause:** v0.2.2's `plan_layer_creation` fix (see above) checked
`doc.line_types.contains(&effective.lijntype.value)` unconditionally,
reading an *empty* value the same as a *specific, missing* one. The two
are different: `HostApi::add_layer`'s own doc comment says `LayerConfig.
linetype: None` ("standard CAD defaults are applied") is exactly how to
say "no particular linetype" — the bug was forwarding `Some("")` instead
of using that existing, correct mechanism.

**Blast radius, measured, not guessed** (`nlcs_core::database::tests::
eighty_four_real_objects_have_an_empty_linetype_for_some_status`,
scanning the real submodule): 84 of 3707 objects (2.3%) have an empty
linetype for at least one status; broken down per status — bestaand 26,
nieuw 53, tijdelijk 68, vervallen 61. 53 objects affected at "Nieuw" alone
is nowhere near a rare edge case, confirming this was a significant,
not cosmetic, regression from the v0.2.2 fix.

**Fix:** `create_layer` now treats a blank (after `.trim()`) linetype as
always "available" (skipping the loaded-linetype check entirely) and
passes `linetype: None` to `add_layer` in that case, instead of
`Some(effective.lijntype.value.clone())`.

**Regression tests**: the real object's blank "Nieuw" linetype is pinned
directly (`kantopsluiting_trottoirband_op_de_kop_nieuw_has_an_empty_
linetype`), and `create_layer_succeeds_for_a_real_object_with_an_empty_
linetype` goes through the real `dispatch(CMD_AANMAKEN)` path with a
`RecordingHost` whose `line_types` table is completely empty (the worst
case — nothing loaded at all) and asserts no "niet geladen" error occurs
and the layer is actually created.

### Bug 2, reported a third time — still not reproduced, even with document-level proof

**What changed about how this was investigated this round:** previous
rounds treated a `panel_action`/`panel_button` call completing with
`"ok": true` and a matching follow-up message in `recent_messages` as
sufficient proof. The coordinator correctly flagged that this is a
round-trip through code this plugin wrote and reads back itself — it
proves the *dispatch* path works, not that the *real rendered GUI*
behaves the way the user experiences it. Two things were tried this round
specifically because of that:

1. **`ocs_capture` with `scope: "window"`**, to screenshot the actual
   docked panel before/after a click, was attempted and refused outright:
   `"scope 'window' requires a live GUI window; use scope 'viewport' for
   off-screen layout/aspect_fit capture"`, regardless of parameters tried
   (with/without `document_id`, with/without an active session). This MCP
   capture tool can only render the drawing *viewport* off-screen — it has
   no access to the application's window chrome or docked side panels at
   all, in this environment. **This is a hard capability limit, not
   something retried differently would fix** — visually verifying this
   plugin's actual rendered panel is not possible through any tool
   available in this session.

2. **Document-level ground truth instead of a text-message round-trip.**
   Rather than trusting `recent_messages` again, the tree was driven live
   (`panel_action` select hoofdgroep VH → `panel_button` "Open" → select a
   child → `panel_button` "Kies dit object" → set status → `panel_button`
   "Laag aanmaken"), and the result was checked via `ocs_read op: layers`
   — the actual DWG layer table, a data source this plugin cannot
   influence the correctness of by itself misreporting success. Twice,
   with different objects (`BEDRIJFSVLOERPLAAT`, root-level under VH; and
   a second run right after deliberately reproducing the Bug 1 linetype
   error first, to test the coordinator's specific hypothesis that a
   failed `create_layer` call leaves the panel "in an odd state"), the
   layer that only the tree browser could have produced
   (`B-VH-BEDRIJFSVLOERPLAAT`, color 170, Continuous — exactly the real
   CSV's "Bestaand" properties for that object) genuinely existed in the
   document afterward, with `current` set to it. This is about as strong
   evidence as this session's tools can produce that "Open"/"Kies dit
   object" reach `dispatch`, mutate `tree_path`/`tree_node_ids` correctly,
   and converge on the right object — **it is not a simulated
   self-report, it is the actual resulting document state.**

   Along the way, a separate false lead was ruled out: a `op: command`
   call immediately after the (deliberately reproduced) Bug 1 error
   started returning an empty `result.output` for every subsequent
   command, including unrelated ones (`NLCS_ZOEKEN`), which briefly looked
   like it might indicate a poisoned `Mutex` or a dead dispatch path.
   Re-verifying via `ocs_read op: layers` instead (document ground truth,
   not text output) showed dispatch was working fine throughout — the
   empty `output` was a bridge/host-side artifact of the output-capturing
   mechanism after a failed command, unrelated to this plugin's own
   correctness. Noted here so a future investigation doesn't re-chase it.

   Also re-read `render_tree_level`'s `Enabled` toggling line by line,
   specifically checking the coordinator's hypothesis that it might
   accidentally also gate "Open": it does not — only `"boom_kies"` and
   `"boom_terug"` are ever touched by `DialogValue::Enabled`; `"boom_open"`
   is never disabled anywhere in this plugin's code.

**Honest conclusion:** the tree-browser mechanism itself is, as far as
this session's tools can establish, proven correct — through the real
`dispatch`/`on_notification` pipeline, confirmed by the actual resulting
document state, not merely a self-consistent round-trip. What remains
unverified, and cannot be checked with any tool available here, is
whether the *real, rendered GUI* behaves identically — in particular
whether the ListBox's visible rows actually redraw when `update_panel`
replaces its options (a plausible UI-framework-level rendering/redraw gap
that would be invisible to every check performed this round, since all
of them observe the *data*, not the *pixels*). Per the coordinator's
instruction, the next step is not another round of this same kind of
test — it's the user's own exact click sequence (do they click a row
before "Open", or expect selection alone to advance the list; mouse or
keyboard; does scrolling play a role) communicated back through the
coordinator, since this round's repro attempts, however thorough, did not
reproduce the symptom.

### Stale "Variant" dropdown after picking a different search result

**Found while checking the coordinator's request to verify the Variant
dropdown offers every element `nlcs_core` allows.** `nlcs_core`/
`refresh_variants` themselves are complete — confirmed with a real VH
object carrying three elements, `GESLOTENVERHARDING_BENTONIET` (G/S/A) —
`refresh_variants` reads `obj.elementen` directly with no narrowing.

The real gap was elsewhere: `refresh_variants` is only ever called from
`do_search`'s "hits found" branch and `pick_object_from_tree`'s
convergence. Selecting a *different* entry from the "object" dropdown
directly (e.g. after a search returns several hits and the first isn't
the wanted one) is a pure `on_notification` Choice "change" event with no
host access at this API version — it updates `object_index` but could
never refresh "variant" for the newly-selected object. The dropdown kept
showing whichever object was selected *first*, which is a very plausible
explanation for "I'm not confident I can reach G/A/M" — the data was
always there, the displayed list just wasn't for the object actually
selected.

**Fix:** a new button, "Vernieuw variant" (`CMD_VARIANT_VERVERSEN`), next
to the Variant dropdown — the same button-reaches-`dispatch` pattern
already used throughout this panel — calls `refresh_variants` for
whichever object is currently selected.

**Regression tests**: `refresh_variants_offers_every_element_nlcs_core_
allows` pins the data-completeness half (G/S/A all present for the real
fixture object). `variant_ververs_fixes_a_stale_variant_list_after_
changing_the_object_dropdown` reproduces the exact bug through the real
dispatch/notification path — two real objects with different element
sets, select the second via a simulated `on_notification` Choice change
(no refresh happens, confirming the bug), then dispatch
`CMD_VARIANT_VERVERSEN` and confirm "variant" now shows the second
object's real elements including "A".

### Decision: no hatch-pattern picker in `NLCS_LAAG`

Asked and confirmed by the user: choosing a *specific* hatch pattern for
an Arcering (`-A`) variant happens later, in Fase 3's planned
`NLCS_ARCERING` command (which will apply a chosen pattern to actual
geometry). `NLCS_LAAG`'s scope stays exactly what it already is —
creating/activating the correct `-A` layer with its correct color/
lineweight/linetype from the NLCS tables. No hatch-pattern selector
belongs in this panel. Recorded here so it isn't re-litigated.

## Fase 2, v0.2.5 — the tree browser was never a bug to patch, it was the wrong design

A third report of "the tree only lets me choose the hoofdgroep" came back
with two things that changed the diagnosis completely: the user's exact
click sequence, and a screenshot of InfraDesign's own NLCS object browser
— a real competing tool they already use day to day.

### What the exact repro actually showed

> "Ik klik op Hoofdgroep en selecteer riolering en wil dan in de dropdown
> NLCS-objecten (boomstructuur) op zoek gaan naar RI-Riolering en dan weer
> een stapje lager naar DRAINAGE, maar dat kan ik dan niet."

Translated: expanding RI and seeing its children (including DRAINAGE)
worked. Expanding DRAINAGE *itself*, to see DRAINAGE's own children, did
not. That is a real, confirmable depth bug in the v0.2.4 drill-down: its
"Open" determined what to show next from `tree_path` — a breadcrumb that
only grew correctly for exactly the shape "hoofdgroep, then one object
level" that earlier testing happened to exercise. Nothing in the old code
was actually anchored to "depth 1 only"; the bug was never isolated and
root-caused on its own, because the second half of this report changed
what was worth fixing.

### The InfraDesign screenshot: this was a design mismatch, not a bug

The screenshot showed RI-Riolering `[−]` expanded, with BOB, DRAINAGE
`[−]` *also* expanded inside it, with PUT `[−]` *also* expanded inside
*that*, down to BETON/PE. Every ancestor stays visibly expanded while you
drill into a descendant — a classic persistent, multi-level expand/
collapse tree, with every branch's state independent of every other
branch's. The v0.2.2/v0.2.3/v0.2.4 drill-down was a fundamentally
different model: it replaced the ENTIRE visible list with one level's
children at a time, with "Terug" to go back up. Even with the depth bug
fixed, a user trying to use it the way the screenshot's tree behaves —
expecting RI and DRAINAGE to both stay visible and expanded while looking
at DRAINAGE's children — would keep experiencing it as "stuck", because
drilling down about always hid the level above. This explains all three
reports better than a depth-limit bug alone does: the complaint was never
really about depth, it was about losing context on every step down.

### The rebuild

No native tree/outline widget exists in this dialog API at the pinned
host API version (v46) — unchanged from the original Fase 0/v0.2.2
finding. What changed is which approximation to build on top of
`ListBox`. The real multi-level behavior IS buildable on it:

- **Expand state moved from a single breadcrumb (`tree_path: Vec<String>`)
  to a persistent set (`tree_expanded: HashSet<String>`)** keyed by node
  id — a hoofdgroep code or an `NlcsObject::id` (the two id spaces never
  collide: hoofdgroep codes are always two letters, object ids are always
  numeric strings, confirmed against the real data). Toggling one node's
  membership in this set can never affect any other node's — that
  structural property is what gives "expanding DRAINAGE must not collapse
  RI" for free, rather than needing special-case logic to preserve
  sibling state.
- **`flatten_tree` renders the WHOLE visible tree in one pass**: for every
  hoofdgroep, recursively include its children only if the hoofdgroep (or,
  recursively, each descendant) is present in `tree_expanded`, indenting
  by depth and prefixing a `▸` (collapsed, has children) / `▾` (expanded)
  / blank (leaf) marker per row — a single flattened `(id, label, depth)`
  list fed straight into the "boom" `ListBox`'s options. Depth is bounded
  only by the real `kind_van` chain length (confirmed up to 4 levels deep
  in real data, see the worked example below) — no depth limit is encoded
  anywhere in `flatten_tree`/`push_tree_node`, unlike the old
  `tree_level_entries`, which only ever handled exactly "empty path",
  "one hoofdgroep", or "one more object" as its three match arms.
- **"Open/dichtklappen" (`CMD_BOOM_OPEN`) is now a toggle**, not a
  descend: `do_tree_open` removes the selected node from `tree_expanded`
  if present, inserts it otherwise, and re-renders the whole flattened
  tree — collapsing is clicking the same row again, exactly like
  InfraDesign's `[−]`/`[+]`. "Terug" (`CMD_BOOM_TERUG`) no longer has a
  reason to exist (there is no single "current level" to go back from) and
  was removed.
- **A real native-tree-widget gap note, since one was asked for again**:
  `ListBox`'s "change"/"double_click" events still carry no `HostApi`
  reference at this API version, so a row click alone still cannot
  re-render the list by itself — every expand/collapse still needs the
  explicit "Open/dichtklappen" button click to reach `dispatch`. This is
  the same fundamental limitation as before; what changed is that the
  *rendering* this limitation sits in front of is now a real persistent
  tree instead of a single level. If a future host API version adds
  `on_notification_with_host` (or an equivalent), the "Open" button could
  be dropped and a `ListBox` row click alone could toggle expand state
  directly — worth re-checking whenever the pinned API version is next
  bumped.
- **"Toon hoofdgroep in boom" (`CMD_BOOM_HOOFDGROEP_TONEN`) connects the
  "hoofdgroep" dropdown to the tree**, which the user's phrasing suggested
  might not exist at all — checked, and it didn't: selecting a different
  hoofdgroep in the dropdown is a plain `on_notification` Choice "change"
  event with no host access, so it could never reactively push an expand
  into the tree by itself. This new button is the explicit, honest way to
  ask for that connection instead of silently failing to wire it. The
  panel also now seeds `tree_expanded` with the selected hoofdgroep the
  FIRST time it's opened each session (matching the screenshot's starting
  look — one hoofdgroep expanded, everything else collapsed) without
  forcing it again on a later reopen, so it doesn't undo a user's own
  later collapse.
- **"Kies dit object" (`CMD_BOOM_KIES`) is unchanged in spirit**: still
  refuses a hoofdgroep row (never itself a drawable object), still picks a
  branch-that-is-also-an-object directly (e.g.
  `KANTOPSLUITING_OPSLUITBAND`) without requiring it to be a leaf. The old
  "disable Kies dit object at the hoofdgroep level" UX band-aid from
  v0.2.3 is gone — a persistent tree has no single "hoofdgroep level" to
  gate a button on; a hoofdgroep row can appear at depth 0 right next to
  object rows the user is also looking at, so the refusal has to work
  per-row (`is_hoofdgroep_id`), not per-level.

### Worked example, verified against the real data (not assumed)

The user's own example used Riolering (RI) → DRAINAGE → "a stapje lager".
The real chain, found in `5.02-Objectentabel-RI-riolering.csv`, goes one
level deeper than that:

```
RI (hoofdgroep)
 └─ DRAINAGE                            (id 1635, root)
     └─ DRAINAGE_PUT                    (id 1656, kind_van 1635)
         └─ DRAINAGE_PUT_DOORSPUITPUT   (id 1657, kind_van 1656)
             ├─ DRAINAGE_PUT_DOORSPUITPUT_BETON  (id 3596, leaf)
             └─ DRAINAGE_PUT_DOORSPUITPUT_PE      (id 3597, leaf)
```

This matches the InfraDesign screenshot's own RI → DRAINAGE → PUT →
DOORSPUITPUT → BETON/PE shape exactly, down to the BETON/PE leaf pair.
Picking `DRAINAGE_PUT_DOORSPUITPUT_PE`, status Nieuw, variant `-G` (its
only element) builds `N-RI-DRAINAGE_PUT_DOORSPUITPUT_PE-G` — four levels
below the hoofdgroep, confirming `flatten_tree` has no depth ceiling.
`TESTEN.md` now has this as the worked multi-level example.

### Regression tests

`tree_expands_at_least_three_levels_deep_without_collapsing_ancestors`
goes through the real `dispatch`/`on_notification` path against the real
RI/DRAINAGE data: expands RI, then DRAINAGE, then one of DRAINAGE's own
children, asserting at each step that every ancestor is STILL expanded
(not just that the new level appeared) — this is the test that would have
caught the exact reported depth bug, and does catch it if the "only
handle path length 0/1/2" mistake is reintroduced.
`tree_reaches_kantopsluiting_opsluitband_with_ancestors_still_expanded`
re-proves the v0.2.2-era worked example (VH ▸ KANTOPSLUITING ▸
KANTOPSLUITING_OPSLUITBAND) against `flatten_tree` directly, checking
depths explicitly. `toon_hoofdgroep_in_boom_expands_the_selected_hoofdgroep`
pins the new dropdown-to-tree connection, including the sanity check that
changing "hoofdgroep" alone does NOT expand anything (no host access from
`on_notification`) until the button is clicked.
`kies_dit_object_is_still_refused_for_a_hoofdgroep_row` pins that guard
surviving the move from a per-level check to a per-row one.
`flatten_tree_never_touches_the_embedded_snapshot_a_second_time` repeats
the performance discipline check from v0.2.1/v0.2.2 against the new
flattening function.

### What is honestly still unverified, this round

The live, sanctioned non-production OpenCADStudio session was still
running the v0.2.4 build while this rebuild was in progress — this
plugin's own code was never installed onto it this round (as always,
nothing is installed onto the user's running instance without them
re-running `scripts/test-install.sh` themselves). So unlike the previous
round's `ocs_read op: layers` ground-truth verification, THIS round's
verification is automated-test-only: real `dispatch`/`on_notification`
calls against the real RI/VH data, not a real rendered GUI. Everything
reported above as "confirmed" is confirmed at that level — the real
visual behavior (does a collapsed branch actually show `▸`, does clicking
"Open/dichtklappen" on the real screen feel responsive descending four
levels deep, does InfraDesign's own indentation rhythm feel matched
closely enough) still needs the user's own retest via
`scripts/test-install.sh`, same as every other round.

## Fase 2, v0.2.6 — selecting a row decides, one button still shows

v0.2.5's rebuild was confirmed working by the user: VH expands/collapses
correctly via "Open/dichtklappen", markers render correctly. The
remaining ask was a pure UX refinement: double-click the row itself (or
click its ▸/▾ glyph) instead of "select a row, then find and click a
separate button elsewhere in the panel" — the expected gesture from any
comparable tool.

### Investigated, in the requested order, and ruled out

1. **Does `ListBox` support a double-click event distinct from selection?**
   Yes — re-confirmed directly against the pinned host source
   (`src/app/update/plugins.rs`'s `ListSelect` handler and its
   `list_double_click` helper). But reacting to it with ANY visible
   change is impossible at this API version: `on_notification`'s own
   signature — `fn on_notification(&mut self, _command_id: Option<u64>,
   notification: HostNotification)` — has no `HostApi` parameter at all.
   This is a structural fact of the trait, not a missed trick or a
   version of the API that merely makes it awkward; there is no `&mut
   dyn HostApi` to call `update_panel` with, full stop. Nothing a row
   click (single or double) does alone can ever repaint anything.
2. **Can the rendered ▸/▾ glyph have its own click target, separate from
   the rest of the row?** No — `DialogControl::ListBox`'s `options` is a
   plain `Vec<String>`; each row is one opaque string with no sub-regions
   of any kind. The ▸/▾ characters are just text this plugin prepends to
   the label (`push_tree_node`), not a separate control.

Both of the preferred options are therefore hard technical walls, not
preferences — confirmed by reading the actual trait/struct definitions,
not inferred from behavior.

### What was built instead (the requested fallback, option 3)

**Selecting a row now decides immediately; one button still shows it.**
`handle_panel_change`'s `("boom", "change", ...)` arm now toggles the
selected row's membership in `tree_expanded` the instant it's chosen —
pure in-memory state, legal from `on_notification`, no host access
needed for that half. What a button press ("Boom verversen", renamed
from "Open/dichtklappen") still does is purely apply/show whatever has
already been decided — press it once after clicking through as many rows
as you want to open or close, not once per row, and it no longer needs to
re-derive what to do for the currently-selected row (that already
happened at selection time). This removes the "which button applies to
this row" decision entirely; it does not remove the one remaining button
press needed to see the result, because nothing can.

**A real bug caught before it could ship**: a genuine double-click
delivers TWO separate notifications to `on_notification` for its two
physical clicks — "change" for the first (not yet recognized as part of
a double-click), "double_click" for the second (recognized via the
host's own 400 ms `list_double_click` timing window). Toggling on *both*
would flip the same row twice per double-click gesture and net zero
change — a double-click would silently do nothing while a single click
worked fine, exactly the kind of inconsistency that would have read as
"flaky." Fixed by toggling only on `"change"`; `"double_click"` still
updates `tree_index` but does not re-toggle, so a double-click nets
exactly one toggle (via its first constituent click), matching a single
click's own effect.

Double-click does not get any behavior distinct from a single click in
this round: anything it could plausibly do (toggle a branch, pick a leaf)
is already covered — toggling, by the single-click fix above; picking, by
the explicit, unchanged "Kies dit object" button, which the brief
specifically asked to keep as the reliable path and not fold into an
implicit double-click gesture (picking also needs `host.update_panel`, so
a double-click "pick" could not be any more immediate than pressing "Kies
dit object" already is — there was nothing real to gain by inventing a
second trigger for the same outcome).

### Regression tests

`selecting_a_branch_row_toggles_expand_state_without_any_dispatch` proves
the core fix with no `dispatch`/`HostApi` involved at all — pure
`on_notification` state, selecting the same row twice toggles it open
then closed. `selecting_a_leaf_row_does_not_toggle_anything` guards the
no-op case. `a_double_click_toggles_exactly_once_not_zero_times` is the
regression test for the self-cancelling bug above, simulating the real
two-notification sequence a physical double-click produces.
`boom_verversen_does_not_toggle_again_itself` guards `CMD_BOOM_OPEN`'s
new, narrower job: pressing it twice in a row without reselecting must
not flip the row closed again.

### What is honestly still unverified, this round

Same limitation as v0.2.5: this plugin's code was not installed onto the
user's live instance while this round was in progress, so nothing here
was confirmed against a real rendered screen — only against the real
`dispatch`/`on_notification` path and real NLCS data. In particular,
whether selecting a row via mouse click in the real GUI reliably produces
exactly the `PanelAction` sequence assumed here (one "change" per click,
"double_click" only on a second click within 400 ms of the same row) is
confirmed by reading the host's own source at the exact pinned commit,
not by watching it happen. The user's own retest via
`scripts/test-install.sh` remains the only check that closes that gap.

## v0.3.0 — project renamed to Open NLCS Studio, BricsCAD/AutoLISP dropped

A deliberate project pivot, not a bugfix round. The user decided to drop
the BricsCAD/AutoLISP side of this project entirely and focus 100% on
Open CAD Studio — the GPL-3.0 licensing decision from v0.2.x stands
unchanged (see the "License split" note above: it was always about
linking `ocs_plugin_api`, independent of whether BricsCAD existed).

**What changed:**

- **Repository renamed**: `groetg/NLCS-Opentool` → `groetg/Open-NLCS-Studio`
  (done by the user on GitHub; the local clone's `origin` remote was
  updated to match rather than relying on GitHub's redirect).
- **Plugin identity renamed, everywhere it appears**: plugin id
  `nl.groet.nlcs_opentool` → `nl.groet.open_nlcs_studio`; `plugin.toml`'s
  `name` "NLCS-Opentool" → "Open NLCS Studio"; XDATA app name
  `NLCS_OPENTOOL` → `OPEN_NLCS_STUDIO`. The **command prefix stays
  `NLCS_`** (`NLCS_LAAG`, `NLCS_DIAG`, etc.) — unchanged, still accurate,
  and renaming live command names for a cosmetic identity change would
  only have added churn. The global override store's path also moved
  (`~/.config/nlcs-opentool/` → `~/.config/open-nlcs-studio/`,
  `%APPDATA%\NLCS-Opentool\` → `%APPDATA%\Open-NLCS-Studio\`, in both
  `nlcs_ocs_plugin` and `tools/nlcs_zoek`, which must stay in lock-step —
  see `override_store_path()` in both crates) — not migrated, since an
  override is a lightweight, re-settable preference, not data worth a
  migration step.
- **Rust crate/package names were deliberately NOT renamed**
  (`nlcs_core`, `nlcs_ocs_plugin`, `nlcs_zoek`, `nlcs_build_data` all keep
  their names) — not asked for, these names stay accurate (still NLCS
  data/tooling), and renaming them would have meant directory renames,
  `Cargo.lock`/import-path churn across the whole workspace for a request
  that was about product identity, not source-tree internals.
- **The entire BricsCAD/AutoLISP codebase was deleted**: `src/`
  (`nlcs_main.lsp`, `nlcs_layers.lsp`, the Python generator/installer
  scripts), `install/install.py`, and `brx/` (the planned BRX/C++
  modeless interface, never built past scaffolding). See the historical
  banner at the top of this document — everything that section describes
  no longer exists in the repository; it is kept as history, not as a
  description of the current project.
- **Install scripts updated** (`scripts/test-install.sh`/`.ps1`) to
  install under the new plugin-id directory, and to offer to remove the
  now-orphaned old directory
  (`~/.config/OpenCADStudio/plugins/nl.groet.nlcs_opentool/` /
  `%APPDATA%\OpenCADStudio\plugins\nl.groet.nlcs_opentool\`) if found —
  the same interactive-confirmation pattern the scripts already use for
  "Open CAD Studio is still running, close it?", so this didn't need a
  new UX pattern, just reuse of the existing one. **This only helps for
  future installs run through the script** — the user's own
  already-installed old-id directory on this machine was NOT touched by
  this round's work (nothing here runs `test-install.sh` itself); it
  stays orphaned until the next time the user runs the script themselves,
  which will now offer to clean it up.
- **README.md rewritten** around the new identity and an explicit
  positioning as a companion to [Open Infra
  Studio](https://github.com/OpenAEC-Foundation/Open-Infra-Studio) (the
  GIS/NLCS-basisdata plugin already installed alongside Open CAD Studio
  on this machine): Open Infra Studio for GIS/project-location/NLCS base
  data (BGT, kadaster, KLIC), Open NLCS Studio for the drafting/
  layer-naming side. Stated honestly as "designed to complement" — there
  is no technical integration between the two plugins today, and the
  README does not claim one. **The README's new personal motivation
  section is a draft pending the user's own review before it ships** —
  it speaks in the user's voice about why this project exists (frustration
  with expensive, barely-maintained commercial NLCS tooling and the lack
  of a Linux-native option), and since that is the user's own statement,
  not neutral technical documentation, it was not pushed without their
  sign-off first. See the coordinator report for this round for the
  current draft text and status.
- **Docs swept for now-stale "BricsCAD plugin stays unaffected"/"don't
  break the BricsCAD build" constraint language** (this document, mostly)
  — marked as historical/moot with an explanation, not silently deleted,
  since each one was a real decision at the time it was written.

**What did NOT change**: the NLCS data model, layer-naming rules, status
workflow, and everything else `nlcs_core`/`nlcs_ocs_plugin` actually do —
this round touched identity and documentation, not behavior. No new
automated tests were needed for a pure rename; the existing test suite
(70 tests across `nlcs_core`/`nlcs_ocs_plugin`) re-passing after the
rename is the verification that nothing was broken in the process.

## Dev experience — `test-install.*` now writes the trusted hash itself, so one restart is enough

**The problem**: OpenCADStudio tracks a trusted sha256 per installed
plugin in `~/.config/OpenCADStudio/plugins/plugin.lock.json`
(`%APPDATA%\...` on Windows). `test-install.sh`/`.ps1` overwrites the
plugin's `.so`/`.dll` in place, so the hash the host has on file goes
stale; on the next launch the host notices and shows an "approve this
change" dialog — but that approval only updates the lock file for the
*following* launch, so the rebuilt plugin didn't actually get loaded as a
`--ocs-plugin-runner` subprocess until a second restart. Every version
bump during this whole project cost two restarts because of this.

**The fix**: a new internal helper crate, `tools/nlcs_lock_update`
(binary `nlcs-lock-update`, not user-facing — it's only ever invoked by
the install scripts), using `serde_json` with the `preserve_order`
feature so it doesn't reshuffle the other plugins' key order on write.
Both `test-install.sh` and `.ps1` now, right after copying the freshly
built binary into place: compute its sha256, read the `id`/`version`/
`repository` back out of the just-templated `plugin.toml`, and call
`nlcs-lock-update <lockfile> <id> <sha256> <library> <version>
<repository>`. That writes/updates only our own plugin's entry.

Deliberately conservative, per explicit instruction: if an entry for our
plugin id already exists in the lock file, **only its `sha256` field is
touched** — `library`/`version`/`repository` are left exactly as found,
even though they'll drift from the real values on every version bump,
because we aren't fully certain the host doesn't use those fields for
something else and a full schema isn't documented anywhere we could
verify against. Only a *new* entry (first install under this plugin id)
gets the full shape populated, matching what's observed on the other
already-installed plugins (`cl.steerline`, `openaec.open-infra`,
`openaec.open-infra-civiel`, `opencad.landsurvey`). If the lock file
doesn't exist yet (fresh install, no prior Plugin Manager state), a
minimal valid `{"version": 1, "plugins": {}}` is created first. If the
file exists but doesn't have the expected `plugins`-object shape, the
helper refuses to touch it and exits non-zero rather than guess — the
install scripts treat that as a soft failure: the install itself still
succeeded, you just fall back to the old two-restart approval flow, and
the script prints that explicitly.

**What was verified**: `nlcs-lock-update` was exercised directly against
a copy of the real, live `plugin.lock.json` from this machine (not a
fabricated fixture) — confirmed it adds a correctly-shaped new entry,
confirmed updating an already-existing entry touches only `sha256` and
leaves bogus-on-purpose `library`/`version`/`repository` arguments
unused, confirmed a missing lock file is created from scratch correctly,
and confirmed a deliberately malformed lock file (`{"not": "the expected
shape"}`) is left byte-for-byte untouched with a non-zero exit. Then the
full `test-install.sh` was dry-run end to end (pointed at scratch paths,
not the real `~/.config/OpenCADStudio`) against a seeded fake "previous
install" lock-file entry: all 74 workspace tests passed, and the
resulting lock file's sha256 for our entry was confirmed byte-for-byte
equal to the real `sha256sum` of the binary the script had just built and
copied into place. What was **not** verified: an actual live
OpenCADStudio restart cycle confirming the approval dialog is really
skipped — same standing limitation as everywhere else in this document,
this agent doesn't drive the user's live GUI session.

## v0.4.0 — `on_notification_with_host`, "Boom verversen" removed

The host-aware notification capability this plugin needed since Fase 2
(every tree click needing a separate "Boom verversen" press to see the
result, see the v0.2.6 section above) turned out to already exist —
`HakanSeven12/OpenCADStudio#4906` (the issue this project filed, with
precise file/line citations, after confirming at v46 that no such
callback existed yet) got a maintainer reply: it was added at API v65,
the host here had already been upgraded to v2026.51, and the user had
already rebuilt `openaec.open-infra-civiel` against it successfully.

### Reconciling conflicting version numbers, the same way the original v46 pin was verified

The maintainer's reply itself contained two different numbers: "This is
available since plugin API v65 (current host: v67)" in one line, "2026.50
or later" in another — and neither of those was trusted at face value,
per the same discipline that caught the original Fase 0 "the host is on
v46, not whatever `main` resolves to today" mismatch. Verified instead by
shallow-cloning `HakanSeven12/OpenCADStudio` directly:

- `git ls-remote --tags` found no `v2026.50` tag at all (49 jumps straight
  to 51) — `tag v2026.51` resolves to commit `ea0f51e65c54...`.
- Checked out that exact commit:
  `crates/ocs_plugin_api/src/manifest.rs:412` reads
  `pub const API_VERSION: u32 = 66;` — not 65, not 67.
- Checked out the repo's unpinned `main` HEAD (`dcd4100d...`, dated
  2026-12-15 — the same day this was checked) for comparison: `API_VERSION
  = 68` there. So "v67" in the maintainer's reply was already stale by the
  time this was read, and `main` keeps moving; the only number that
  matters is whatever the actual installed host's matching tag declares.
- Cross-checked against live, already-working evidence on this machine:
  `~/.config/OpenCADStudio/plugins/openaec.open-infra-civiel/plugin.toml`
  (the user's own already-rebuilt-and-activated plugin, version
  `2026.51.0`) declares `api_version = 66` — matching the tagged source
  exactly, not 65 or 67.
- `crates/ocs_plugin_api/src/host.rs` at that same commit confirms the
  mechanism the maintainer described, read directly rather than taken on
  faith: `on_notification_with_host`'s doc comment says "The runner calls
  this for plugins that report API v65 or newer, and then does not call
  [`on_notification`]" — confirmed again in `runner.rs`'s
  `deliver_notification`: `if api_version >= 65 { ...on_notification_with_host... } else { ...on_notification... }`,
  an exclusive either/or, never both. `dispatch` is still `&self` (the
  other v46-era constraint this plugin works around with a `Mutex`) —
  unchanged at v66, re-checked rather than assumed to still hold.

### `acadrust_source` had to move too, for the same reason

`plugin.toml`'s `acadrust_source` pins the `opencaddocument` crate commit
the plugin was built against — separate from the `ocs_plugin_api` git rev
in `Cargo.toml`, and easy to forget since it's not where the compile
error would show up. Found the correct commit the same way: the host
repo's own `Cargo.toml` at the `v2026.51` tag depends on
`opencaddocument` at rev `def3ebf3ee8da55578233f18ef2c4e818d7124f6`
(cross-checked against its `Cargo.lock`, which resolves to the identical
commit) — so that's what `acadrust_source` was updated to, replacing the
v46-era `2b9c8db1...` pin. Incidental but reassuring cross-check: building
locally against this pin pulled in `acadrust` (an `opencaddocument`
transitive dependency) at commit `5dc5c6c0...` — the exact same commit
`openaec.open-infra-civiel` independently pins as its own direct
`acadrust_source`. Two unrelated plugins, rebuilt independently against
the same host version, landed on the identical dependency commit — strong
confirmation this pin is right, not a coincidence worth distrusting.

### What changed in `crates/nlcs_ocs_plugin/src/lib.rs`

- `on_notification` is deleted, not kept empty alongside the new method:
  since this plugin now reports API v66 (`ApiVersion::CURRENT`, derived
  from the pinned `ocs_plugin_api` crate), the runner's exclusive
  either/or dispatch means `on_notification` would never be called again
  — keeping it around as a no-op would just be dead code.
- `on_notification_with_host` does what `on_notification` did
  (`handle_panel_change`, unchanged pure-state logic) and then, only for
  `("boom", "change")`, calls `render_tree` with the newly-available
  `host` — redrawing the tree in the same handler that just decided the
  toggle. Still only on `"change"`, never `"double_click"`: the existing
  toggle-once invariant (a real double-click delivers both notifications;
  toggling/redrawing on both would net zero or flicker twice) carries over
  unchanged, now also covering the redraw, not just the toggle.
- `CMD_BOOM_OPEN`/`do_tree_open`/the "Boom verversen" button are deleted
  outright, including the leaf-row "gebruik Kies dit object"
  info-message that button used to show — there is no other button this
  logic can hang off now, and the breadcrumb/marker redraw that happens
  automatically on every "boom" selection already communicates "nothing
  to expand here" implicitly (no ▸/▾ marker, breadcrumb still updates).
  Not reintroduced as a reactive push, since it wasn't asked for and the
  old button was the only place it lived.
- `CMD_BOOM_HOOFDGROEP_TONEN` ("Toon hoofdgroep in boom") and
  `CMD_VARIANT_VERVERSEN` ("Vernieuw variant") are **unchanged** —
  technically their underlying "on_notification has no host access"
  justification is gone too (the same `on_notification_with_host` could
  auto-wire them), but doing so wasn't part of what this round was asked
  to fix, so only their doc comments were corrected (no longer claiming a
  hard API limitation that no longer exists) without touching their
  actual behavior. Flagged here as a candidate for a future round, not
  done speculatively.

### Tests

Two tests tied specifically to the now-deleted "Boom verversen" button
were replaced rather than patched:

- `boom_verversen_does_not_toggle_again_itself` → removed (its entire
  premise — pressing a button twice without reselecting — no longer
  applies).
- `selecting_a_branch_row_redraws_the_tree_immediately_via_on_notification_with_host`
  (new) asserts directly on what `RecordingHost` received via
  `update_panel`, not just on internal state: that selecting RI already
  shows the ▾ marker and RI's children, from the one notification
  `select_tree_row` sends — no second dispatch call anywhere nearby.
- `a_double_click_still_redraws_exactly_once_not_twice` (new) sends both
  of a real double-click's notifications through the actual
  `on_notification_with_host` method (not just `handle_panel_change` in
  isolation, which the pre-existing `a_double_click_toggles_exactly_once_not_zero_times`
  already covered) and asserts `host.panel_updates` grew by exactly one
  entry, not two — the specific regression risk this upgrade introduced
  that didn't exist before (there was nothing to redraw twice when
  nothing could redraw at all).
- `select_tree_row` (test helper) now goes through the real
  `on_notification_with_host` method with a real `RecordingHost`, instead
  of calling `handle_panel_change` directly — it has to, now: `render_tree`
  refreshes `tree_node_ids` (what the next `select_tree_row` call needs to
  find a row's current position), and that refresh used to only happen
  via an explicit `CMD_BOOM_OPEN` dispatch the tests issued manually
  between selections. Removing the button meant the tests needed to
  exercise the same production path a real click does, not a shortcut
  that happened to work only because the button's render was a separate,
  explicit step.

75 tests now pass (74 before this round + 2 new, - 1 removed). `cargo
fmt`/`clippy --workspace --all-targets -- -D warnings` clean. Verified via
a scratch-path dry-run of the full `test-install.sh` (not the real
`~/.config/OpenCADStudio`): release build succeeds, all 75 tests pass,
the installed `plugin.toml` correctly shows `api_version = 66`/`version =
"0.4.0"`, and `plugin.lock.json`'s hash matches the real `sha256sum` of
the built binary byte-for-byte.

**What was not verified**: an actual live OpenCADStudio session —
confirmed no session was running on this machine (`ocs_sessions` returned
none), and testing the real redraw behavior live would require installing
this build into the user's actual
`~/.config/OpenCADStudio/plugins/nl.groet.open_nlcs_studio/`, which this
agent does not do (same boundary as every previous round: the
user/coordinator runs `test-install.sh` themselves). This is the first
round where MCP tools for driving a live OpenCADStudio session
(`ocs_sessions`/`ocs_panels`/`ocs_panel_action`) were available at all;
noted here as a capability a future round could use for real live
verification, if the user/coordinator installs the build first and asks
for it.

### Postscript — the "double-click still does nothing" report was a stale-process false alarm

A later live-session investigation (`ocs_execute`/`ocs_capture` against
the user's real running OpenCADStudio, with explicit authorization) found
that the double-click report above was tested against the **old v0.3.0
binary**, not v0.4.0: a screenshot of the live panel still showed the
"Boom verversen" button, which v0.4.0's `panel_def()` no longer declares
at all. The v0.4.0 binary was correctly installed on disk (`sha256sum`
matched the build exactly) — OpenCADStudio itself had simply never been
restarted since. Using `op: plugin_reload` (hot-reload, no app restart)
loaded the real v0.4.0 binary into the live session; the panel immediately
lost "Boom verversen", and a single row click (via `panel_action`
"change") toggled and redrew the tree in one step, confirming v0.4.0's
code is correct. A genuine double-click (two clicks under 400ms) could
not be synthesized through any available tool — `ocs_panels`/
`ocs_panel_action` report "no surface" for this plugin's old-style
dialog-based panel (they target a newer, unrelated "api v29 surface"
system), `ocs_execute`'s generic `panel_action` only exposes `click`/
`change` and cannot be batched, and `op_pointer`/`op_click` address the 3D
viewport, not dock-panel widgets — so this remains unconfirmed by direct
reproduction, only by reading the host's own dispatch logic
(`list_double_click` in the host's `src/app/update/plugins.rs`: exactly
one `change`-then-`double_click` pair per real double-click, matching
what this plugin's code already assumes). No code change resulted from
this investigation.

## v0.5.0 — discipline is a real layer-name segment: a correction, not just a feature

**This reverses two earlier wrong conclusions in this very document and in
`layer_name.rs`/`eigen.rs`.** The project previously concluded (Fase 1/Fase
0 era) that NLCS layer names have no discipline segment, and consequently
that `RVV_borden.dwg`'s layers (e.g. `N-WE-IE-VERKEERSTEKEN_BORD_S`) were
non-conformant legacy strings. Both were wrong.

### How this was actually resolved — exact citations, not just "the user said so"

The user gave a real example from an actual drawing while discussing why
the "Hoofdgroep" panel field felt redundant with the tree: *"Omdat ik veel
wegenbouw projecten doe, staat bij mij de discipline eigenlijk altijd in
WE - Wegenbouw, als ik een riooltekening maak pas ik de discipline aan.
Een concreet voorbeeld van een laagnaam uit een willekeurige tekening:
`N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G`. Het is dus Status -
Discipline - Hoofdgroep."* That prompted fetching the actual two source
documents side by side rather than trusting either in isolation:

- **`functionalspecification`**
  (`https://nl-digigo.github.io/NLCS/functionalspecification/reviewversies/CR-NLCS_functionalspecification-20241017.html`),
  §3 "Werking NLCS" → §3.2 "Technische Uitgangspunten" → **§3.2.1
  "Objectgerichte laagnamen"** — the section the original (wrong)
  conclusion was based on. It only states the general BIM principle ("voor
  in principe ieder te onderscheiden object een afzonderlijke laag...")
  and **never mentions discipline at all**, anywhere in the document, in
  relation to layer names. The earlier conclusion treated this silence as
  "no discipline segment exists" — silence is not the same as an explicit
  negative, and that was the actual error, not a data problem.
- **`requirementscadmodels`**
  (`https://nl-digigo.github.io/NLCS/requirementscadmodels/reviewversies/CR-NLCS_requirementscadmodels-20241017.html`),
  a different, more technical document this project had not consulted for
  this question before. §5 "Coderingssystematiek / lagenstructuur" → **§5.1
  "Structuur"** states explicitly: *"Laagnamen worden opgebouwd uit
  deelcodes, afkomstig uit verschillende, gestandaardiseerde tabellen in
  een vaste volgorde. Er zijn tabellen voor (in de voorgestelde volgorde):
  STATUS- DISCIPLINE– HOOFDGROEP– (objecten) OBJECT..."* — discipline is a
  literal, non-optional segment, positioned right after status. **§5.1.2
  "DISCIPLINE"** gives the `XX`+`AL` pairing rule's first half (*"De
  DISCIPLINE 'XX' mag alleen worden toegepast in combinatie met de
  hoofdgroep 'AL'"*); **§5.1.3 "HOOFDGROEP"** reinforces it (*"De
  HOOFDGROEP 'AL' mag alleen worden toegepast in combinatie met de STATUS
  'X' en DISCIPLINE 'XX'"*) — the exact text `conformance.rs`'s
  `check_al_scope_rule` now cites directly, replacing a reference to
  `docs/requirementssoftware/5-2/h/1.md`, a path that doesn't even exist on
  the pinned submodule commit.

Under this grammar, `N-WE-IE-VERKEERSTEKEN_BORD_S` decomposes as
`N`=status, `WE`=discipline ("wegen", a real code in
`5.02_disciplines.csv`), `IE`=hoofdgroep, `VERKEERSTEKEN_BORD_S`=object
(the trailing `_S` is joined with an underscore, not a hyphen, so it is
not a separate variant here) — fully conformant, not a mis-decomposed
3-segment string. Confirmed against the real catalog data, not assumed:
all 602 `data/eigen/rvv_borden/catalog.csv` entries use discipline `WE`,
with hoofdgroep `IE` (585) or `VW` (17).

### What changed, file by file

- **`crates/nlcs_core/src/layer_name.rs`**: `LayerName` gained a required
  `discipline: String` field between `status` and `hoofdgroep`.
  `build()`'s signature grew a `discipline: &str` parameter;
  `to_layer_string()`/`parse()` now cover the full
  `{STATUS}-{DISCIPLINE}-{HOOFDGROEP}-{OBJECT}[-{VARIANT}]` grammar.
  `parse()` stays lenient about discipline the same way it already was
  about hoofdgroep (any uppercase token accepted positionally, not
  validated against the real list) — no `DISCIPLINE_CODES` const was
  added, deliberately mirroring the existing hoofdgroep precedent instead
  of inventing a new validation style. `parse_validated()` gained a
  `disciplines: &DisciplineTable` parameter and now rejects an unknown
  discipline the same way it already rejected an unknown hoofdgroep — but
  deliberately does **not** enforce the `X-XX-AL` pairing rule itself
  (that stays `check_al_scope_rule`'s job for object-table rows, and the
  OCS plugin's `create_layer`'s job at layer-creation time — different
  kinds of checks, kept separate on purpose).
- **`crates/nlcs_core/src/eigen.rs`**: `EigenSymbolTable::parse` gained a
  `disciplines: &DisciplineTable` parameter. The module doc comment and
  the renamed test (`rvv_layers_do_not_validate_...` →
  `rvv_layers_validate_as_nlcs_layer_names`) now assert `Some`, not `None`,
  for every real catalog entry.
- **`crates/nlcs_core/src/database.rs`**: `EigenSymbolTable::parse`'s call
  site updated to pass `&disciplines` through (the field already existed
  on `NlcsDatabase`, already loaded — just not threaded through to this
  one call site before).
- **`crates/nlcs_core/src/snapshot.rs`**: `NlcsSnapshot` gained a
  `disciplines: Vec<Discipline>` field (the embedded plugin snapshot
  previously carried statuses/hoofdgroepen/objects only) — needed so the
  OCS plugin can build the "Vakdiscipline" dropdown without a runtime CSV
  dependency, same reasoning as the existing hoofdgroepen field.
  `Discipline` needed `#[derive(serde::Deserialize)]` added (it only had
  `Serialize` before — nothing needed to deserialize it until now).
- **`crates/nlcs_core/src/conformance.rs`**: `check_al_scope_rule`'s doc
  comment now cites `requirementscadmodels` §5.1.2/§5.1.3 directly (see
  above) instead of a non-existent `docs/requirementssoftware/5-2/h/1.md`
  path — the rule's actual logic (checking `object.rs`'s
  `status_scope`/`discipline_scope` columns against `hoofdgroep`, nothing
  about layer-name string shape) was already correct and is unchanged.
- **`tools/nlcs_zoek/src/main.rs`**: new optional `--discipline <code>` CLI
  flag (default `WE`) for `<zoekterm>` and `--export-lagenlijst`, since
  there is no official per-object discipline to derive it from (see
  below) — purely a display/export choice, not a claim about correctness.
  `--laag <naam>` needs no such flag; it reads discipline straight out of
  whatever layer-name string is given. `cmd_laag` prints a new
  `discipline:` line, using `Discipline::verklaring` (the short name, e.g.
  "wegen") for the human label — not `omschrijving` (the long descriptive
  sentence), a mistake caught by actually running the command and reading
  the real output rather than assuming which field was which.
  `--export-lagenlijst`'s CSV gained a `discipline` column.
- **`crates/nlcs_ocs_plugin/src/lib.rs`**: the "Hoofdgroep" panel dropdown
  is replaced by "Vakdiscipline" (`discipline_codes`/`discipline_label_for`/
  `discipline_labels`, mirroring the existing hoofdgroep helpers, reading
  `snapshot().disciplines` — same `verklaring`-not-`omschrijving` field
  choice as `nlcs_zoek`). `WizardState::hoofdgroep_index` is replaced by
  `discipline_index`, with a new `discipline_initialized: bool` sentinel:
  `CMD_LAAG`'s dispatch seeds `discipline_index` to `"WE"`'s position only
  once, ever (not on every reopen) — a plain `index == 0`/emptiness check
  wouldn't distinguish "never touched" from "user deliberately picked the
  first discipline alphabetically", unlike `tree_expanded.is_empty()`,
  which gets away with that ambiguity harmlessly. The "Toon hoofdgroep in
  boom" button/command (`CMD_BOOM_HOOFDGROEP_TONEN`/
  `do_tree_show_hoofdgroep`) is deleted outright — it existed solely to
  connect the Hoofdgroep dropdown to the tree, and that dropdown is gone.
  The tree's first-open auto-expand-to-selected-hoofdgroep seeding is also
  gone (it had nothing left to seed *from*) — the tree now always opens
  fully collapsed; a deliberate simplification, not an oversight.

### The real bug this also fixes: `create_layer` no longer trusts a dropdown over the object itself

`create_layer` used to read hoofdgroep from `state.wizard.hoofdgroep_index`
(whatever the dropdown displayed) rather than from the actually-selected
object's own `hoofdgroep` field. Since "Zoek object" deliberately searches
across every hoofdgroep (a v0.2.3 fix — see above), picking a search
result whose hoofdgroep differed from whatever the dropdown still showed
would silently bake the **wrong hoofdgroep** into the created layer name.
This was a real, reachable correctness bug, not just the UX redundancy the
user pointed at — removing the manual dropdown and deriving hoofdgroep
from `obj.hoofdgroep` directly fixes both at once.

`create_layer` also now enforces the `X-XX-AL` pairing rule at
layer-creation time (not just checked after the fact by
`check_al_scope_rule` against table data): discipline `XX` is refused
unless hoofdgroep is `AL` and status is `X`, and vice versa — matching
`requirementscadmodels` §5.1.2/§5.1.3 exactly, phrased as the user-facing
error the panel shows.

### Tests

New: `builds_and_parses_the_users_own_real_example` (the user's own
`N-WE-VH-KANTOPSLUITING_TROTTOIRBAND_130X150_250-G`, round-tripped),
`parses_the_real_rvv_layer_correctly_now_that_discipline_is_a_real_segment`,
`parse_validated_accepts_the_real_rvv_layers_as_conformant` (replacing the
old `_rejects_..._as_non_conformant`), `parse_validated_rejects_an_unknown_discipline_code`.
Every existing `layer_name.rs`/`eigen.rs` test literal was rewritten to
the 5-segment grammar (not just patched to pass — each was re-derived by
actually running the real parser/CLI against real data, which is how the
`_S`-is-not-a-hyphenated-variant and `verklaring`-vs-`omschrijving`
mistakes above were caught before they reached the docs). All 75 tests
pass (`cargo test --workspace`), `cargo fmt`/`clippy --workspace
--all-targets -- -D warnings` clean. Verified via a scratch-path dry-run
install (not `~/.config/OpenCADStudio`): release build succeeds, installed
`plugin.toml` shows `version = "0.5.0"`, `plugin.lock.json`'s hash matches
the real binary.

**What was not verified**: the actual "Vakdiscipline" dropdown rendering
correctly in a live Open CAD Studio panel — same standing limitation as
every round, confirmed again this round that no live session was running
to test against. The XX/AL enforcement error message and the
discipline-persists-across-reopen behavior are covered by the `nlcs_core`/
plugin unit test suite, not by a real GUI click.

### One thing to flag, not a design decision: an override-store file was deleted during verification

While re-verifying `nlcs-zoek --override-*`'s documented examples for
`TESTEN.md` (checking real output, not assuming), this agent ran `rm -f
~/.config/open-nlcs-studio/overrides.json` to get a clean state, without
first checking whether it held real saved overrides. It's a
lightweight, easily-recreated preference store by design (see the v0.3.0
section above), but deleting it without checking first was still
careless and should not have happened without asking.

## v0.5.1 — tree rows show only their own name segment, not the full ancestry

Also surfaced while the user was finally able to test v0.5.0 properly
(after discovering their earlier feedback was against a stale
hot-reloaded v0.4.0 shadow copy, confirmed via `sha256sum` not matching
the real v0.5.0 binary on disk — a restart fixed that, unrelated to this
fix). Browsing VH → KANTOPSLUITING, each child's tree label was the full,
underscore-joined object name (`KANTOPSLUITING_GELEIDEBAND`, then
`KANTOPSLUITING_GELEIDEBAND_50X200`), repeating every ancestor's name at
each level — not what InfraDesign's own NLCS tree does, per a screenshot
the user attached: there, each row shows only its own trailing segment
(`GELEIDEBAND`, then `50X200`).

`tree_node_label` (`crates/nlcs_ocs_plugin/src/lib.rs`) gained a
`parent_id: Option<&str>` parameter: given a parent, it strips
`"{parent's full name}_"` or `"{parent's full name}-"` as a prefix from
the child's own full name when present, showing only the remainder;
`None` (or no match) falls back to the full name unchanged.
`push_tree_node`/`flatten_tree` now thread the actual parent id through
the recursion instead of computing each label in isolation. Root-level
objects (hoofdgroep is the "parent") are unaffected by construction — a
hoofdgroep code was never a prefix of any real object name anyway.

**Checked against the real data before trusting the pattern, not
assumed**: a throwaway `cargo run --example` (written, run, and deleted —
never committed) walked every one of the ~3700 real objects' `kind_van`
relationships. Result: 3182 parent/child pairs use `_` as the joining
character, 107 use `-` (every single one of them a "...-OPNIEUW STELLEN"
child — the same hyphen-vs-underscore exception `layer_name.rs` already
documented for a different reason), and **zero** needed the full-name
fallback. The fallback code path stays in for robustness against a future
NLCS data update that might break the pattern, not because it's currently
reachable — confirmed by a dedicated test
(`no_real_object_gets_an_empty_or_unchanged_tree_label_when_shortening_fails`)
that asserts the measured fallback count is exactly 0 today, so a future
regression in the real data shows up as a failing assertion, not a silent
assumption.

Deliberately **not** changed: `tree_node_breadcrumb` (the "VH — VerHardingen
▸ KANTOPSLUITING ▸ ..." trail shown above the tree) still shows each
ancestor's full name — the user's ask was specifically about tree row
labels, and the breadcrumb's whole purpose is showing full lineage, where
repeating each ancestor's name isn't the same redundancy problem.

Two new tests: `kantopsluiting_tree_labels_shorten_relative_to_their_parent`
(the user's own reported branch, including both separator styles) and
`no_real_object_gets_an_empty_or_unchanged_tree_label_when_shortening_fails`
(the whole-hierarchy check above). 77 tests total (75 + 2 new), `cargo
fmt`/`clippy --workspace --all-targets -- -D warnings` clean. Bumped
0.5.0 → 0.5.1 (patch — a focused label-rendering fix, not a grammar or
architecture change). **Not verified**: how the shortened labels actually
render in a live panel — the user's own next test (after restarting
OpenCADStudio properly, per the stale-shadow-copy note above) covers
that.

## v0.5.2 — fixed the real cause of "approved but still running stale code"

After installing v0.5.0 and a confirmed-fresh restart (new PID, new nix
store path), the shadow-copied plugin binary OpenCADStudio actually ran
still had the pre-0.5.0 sha256 — and no approval dialog ever appeared.
The working hypothesis coming in was that pre-writing the approved hash
into `plugin.lock.json` (the v0.4.0-era `test-install.sh` change that
lets one restart suffice instead of two) might itself be *skipping*
whatever step re-stages the binary into the runtime shadow-copy cache.

That hypothesis does not hold up once you read the real host source
(re-cloned at the exact pinned tag, `HakanSeven12/OpenCADStudio@v2026.51`,
commit `ea0f51e...`, not guessed from memory):

- `shadow_copy_cdylib` (`crates/ocs_plugin_api/src/process.rs`) copies the
  on-disk binary into a fresh `/tmp/ocs-plugin-shadow/{pid}-{seq}-{...}`
  path on *every* `PluginProcess::spawn` call, unconditionally. There is
  no hash check or caching at this layer that a pre-written hash could
  possibly short-circuit.
- `load_at_startup` (`src/app/plugin/external.rs`) runs
  `evaluate_plugin_trust` fresh on every cold boot, comparing the real
  on-disk sha256 against `plugin.lock.json` right then — no cross-restart
  cache either.

So the pre-approve write is not the bug. The real cause is one level up,
in `discover_root()` (same file): it scans every *immediate* child
directory of `~/.config/OpenCADStudio/plugins/` for a `plugin.toml`, and
keys each discovered plugin into a `BTreeMap<String, ExternalPlugin>` by
the `id` *declared inside that file* — not by the directory's name — via
a plain `found.insert(p.id.clone(), p)` with no collision check.

`test-install.sh`'s own backup step, `cp -r "$PLUGIN_DIR"
"${PLUGIN_DIR}.backup"`, created exactly such a collision: a full copy of
the plugin directory — `plugin.toml` included, declaring the *same*
`id = "nl.groet.open_nlcs_studio"` — sitting as a direct sibling inside
the exact folder `discover_root()` scans. Since `read_dir` order isn't
guaranteed, which of the two `found.insert()` calls "wins" is
non-deterministic across runs: sometimes the real, just-updated
directory, sometimes the stale `.backup` copy from the *previous*
install. That fully explains the symptom — a correctly-approved,
correctly-hashed new binary sitting unused on disk while the host loads
an old one from a directory the user never asked it to load — without
needing any bug in the shadow-copy or trust-evaluation code at all.

Fix, applied to all four install/restore scripts
(`test-install.sh`/`.ps1`, `terugzetten.sh`/`.ps1`):

- The backup now lives outside the scanned plugins root entirely —
  `~/.config/open-nlcs-studio/backups/nl.groet.open_nlcs_studio` on
  Linux, `%APPDATA%\Open-NLCS-Studio\backups\nl.groet.open_nlcs_studio`
  on Windows (reusing the same base directory `overrides.json` already
  lives under) — so a backup can never again be mistaken for a second
  installed plugin.
- Each install script now looks for a stale backup at the *old*,
  bug-prone location (`${PLUGIN_DIR}.backup`) and offers to remove it,
  same interactive-prompt pattern as the existing `OLD_PLUGIN_DIR`
  (pre-rename) cleanup.
- Each install script ends with a guard that re-scans every immediate
  child of the plugins directory (mirroring the host's own non-recursive
  `discover_root()` scan exactly) and loudly warns on stderr if it finds
  *any other* directory whose `plugin.toml` declares our plugin id — this
  is the closest thing to an automated regression test for a bug class
  that is otherwise invisible (`plugin.lock.json` looks correct, no
  dialog, no error — it just quietly runs the wrong code). Verified by
  reproducing the exact collision in a scratch fixture (a real plugin
  directory plus an `id`-colliding `.backup` sibling) and confirming the
  guard's detection logic flags it.
- `terugzetten.sh`/`.ps1` also now re-run the same `plugin.lock.json`
  update step after restoring a backup, for the same reason
  `test-install.sh` does it on install: without it, restoring an older
  binary leaves the lock file pointing at the newer hash, so the
  *restored* version would itself need the full two-restart
  approval-dialog flow to load.

Bumped 0.5.1 → 0.5.2 (patch — install tooling, no plugin behavior or
grammar change). `cargo build/test/fmt/clippy --workspace` clean (77
tests, unchanged — this fix lives entirely in shell/PowerShell scripts,
outside the Rust test suite). **Not verified**: the actual end-to-end
install flow on the user's real machine with the new backup location and
guard in place — only the guard's detection logic itself was exercised,
in a scratch fixture, not a full `test-install.sh` run against a real
OpenCADStudio installation.

## The panel title now shows the running version

Directly requested as a follow-on to the v0.5.2 incident above: the user
had no way to tell which version was actually running without typing
`NLCS_DIAG`, which is exactly the blind spot that made the stale-plugin
symptom confusing in the first place. `panel_def()`
(`crates/nlcs_ocs_plugin/src/lib.rs`) now builds its title as
`format!("NLCS laag kiezen — v{}", MANIFEST.version)` instead of the
static string — `MANIFEST.version` is the same `env!("CARGO_PKG_VERSION")`
`NLCS_DIAG` already reads, so the two can never disagree. A new test,
`panel_title_shows_the_running_version`, pins the exact format and that it
tracks `MANIFEST.version` rather than a hardcoded string that could drift.

## v0.6.0 — Substatus, Elementcode and Schaal, read from the spec properly

Asked for by name: "investigate and implement Substatus (next to Status)
and Elementcode/Schaal, reading `requirementscadmodels` §5.1.5-§5.1.7
properly first." Doing that reading turned up more than the two named
features — a real naming correction and a real, previously-silent parsing
bug, in the same spirit as the v0.5.0 discipline correction.

**What §5.1.1/§5.1.5-§5.1.7 actually say** (quoted from
`requirementscadmodels`, fetched fresh rather than assumed):

- §5.1.1 STATUS: *"De STATUS kan, indien nodig, worden voorzien van een
  SUBSTATUS in de vorm van een getal van 01-99"* (example: `N03`) — glued
  directly onto the status letter, no separator.
- §5.1.4 OBJECT en SUBOBJECT: joined by `_`, up to five levels
  ("harmonicamodel").
- §5.1.5 BEWERKING: *"Aan ieder OBJECT of SUBOBJECT kan optioneel een
  BEWERKING worden toegevoegd"* — the spec's own full example is
  `N-WE-VH-KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN-G`.
- §5.1.6 ELEMENT: *"Aan elke laagnaam met een OBJECT of SUBOBJECT MOET een
  ELEMENT worden toegevoegd"* — codes `G`/`A`/`S`/`O`/`V`
  (bovenaanzicht), `GD`/`AD`/`SD` (doorsnede), `GN`/`SN` (constructief,
  niet zichtbaar), `GV`/`SV`/`T**V` (GIS-CAD), and a running `M**`/`T**`/
  `L**` family for annotation elements.
- §5.1.7 SCHAAL: *"Aan het ELEMENT kan bij arcering (A), symbool (S),
  tekst (T), maatvoering (M) en bepaalde lijntypen optioneel een SCHAAL
  worden toegevoegd"* — a second, purely-numeric segment after ELEMENT
  (spec's own example: `N-WE-AM-AS-T25-1000`).

**The BEWERKING finding: it's already handled, nothing to build.** The
spec's own worked example for BEWERKING —
`KANTOPSLUITING_OPSLUITBAND-OPNIEUW STELLEN` — is not hypothetical: it is
a *real row* in `5.02-Objectentabel-VH-verhardingen.csv`, already selectable
as its own object in the NLCS object catalog. `layer_name.rs` already
absorbed this correctly (confirmed by its existing
`parses_object_name_that_itself_contains_a_hyphen` test, now re-documented
rather than rewritten) because the plugin's object picker always treats
whatever the catalog calls the object as the whole `object` field verbatim
— BEWERKING was never missing functionality, just an un-named mechanism.
No `bewerking` field or UI control was added; the module doc comment in
`layer_name.rs` now says so explicitly, so a future reader doesn't go
looking for one.

**The naming correction: `variant` was always `ELEMENT`.**
`object.rs::NlcsObject::elementen` already used the correct NLCS term for
this concept (`["G", "S", "A"]`, ...). `layer_name.rs`'s `variant` field,
`VARIANT_SUFFIXES` const, and the plugin's "Variant"
dropdown/"Vernieuw variant" button were a pre-correction name for the exact
same thing, predating the point where this project read §5.1.6 carefully.
Renamed throughout: `LayerName::variant` → `element`, `VARIANT_SUFFIXES` →
`ELEMENT_SUFFIXES`, the panel's "Variant" choice → "Elementcode", "Vernieuw
variant" → "Vernieuw elementcode", `nlcs-zoek`'s printed `variant:` line and
`lagenlijst.csv`'s `variant` column → `elementcode`. No deprecated alias
kept — this is pre-1.0 internal tooling (`publish = false`, no external
consumers), so a clean rename beats a compatibility shim nobody needs.

**The real bug SCHAAL surfaced: two real RVV layers were already being
misparsed, silently.** Before this correction, `LayerName::parse` had no
concept of SCHAAL at all — it only ever tried stripping a single trailing
`-{element}` suffix. Two real layer strings in
`data/eigen/rvv_borden/catalog.csv` —
`N-WE-VW-VERKEERSTEKEN_BORD_A-S-200` and
`B-WE-VW-VERKEERSTEKEN_BORD_ONDERBORD-S-500` — have a trailing `-S-200`/
`-S-500`. Checked against the *whole* catalog, not assumed: `cut`-ing the
unique `layer` column of all 602 rows turns up exactly these two distinct
strings with a trailing `-[0-9]+`. Before this fix, both were accepted as
"conformant" by `parse_validated`, but with the entire `-S-200`/`-S-500`
tail swallowed into `object` and `variant` left `None` — wrong, but
silently so, because nothing checked the *decomposition*, only whether it
parsed at all. The existing test
(`parse_validated_accepts_the_real_rvv_layers_as_conformant`) encoded this
wrong decomposition as the expected one; it's corrected now; see the
updated assertions and the module doc comment in `layer_name.rs`.

Parsing tries the more specific two-segment shape
(`-{element}-{digits}`) before falling back to the single-segment shape,
so a real trailing SCHAAL is never left stuck inside `object`.

**Plugin UI**: two new optional text fields — "Substatus (01-99,
optioneel)" next to Status, and "Schaal (optioneel, bijv. 200 voor
1:200)" after the renamed "Elementcode" field. `create_layer` validates
both at creation time rather than relying on `LayerName::build` to reject
anything (it doesn't — `build` stays as permissive as it always was):
substatus must parse as 1-99 if non-empty, and schaal is refused outright
if typed without an elementcode also chosen (matching the spec: SCHAAL is
never shown standing alone). Four new plugin tests exercise all four
outcomes (substatus applied, substatus rejected out-of-range, schaal
applied, schaal-without-elementcode rejected) through the real
`CMD_AANMAKEN` dispatch path, not just the core `LayerName` logic.

85 tests total (58 in `nlcs_core` + 27 in the plugin), including 5 new
`layer_name.rs` tests (substatus round-trip, substatus range rejection,
schaal round-trip, plus the two corrected RVV-decomposition assertions)
and 5 new plugin tests (`panel_title_shows_the_running_version` from the
version-label change above, plus the four `create_layer` substatus/schaal
outcomes), landing in the same commit. `cargo build/test/fmt/clippy
--workspace -- -D warnings` clean. Bumped 0.5.2 → 0.6.0 (minor — a real
grammar extension and a renamed public field, not just a patch-level
fix). **Not verified**: how the two new text fields and the renamed
"Elementcode" label actually render and behave in a live panel — the
user's own next test covers that, same as every UI change before it.

## v0.7.0 — real-world feedback from the first live v0.6.0 test: Variant/Elementcode un-conflated, panel layout, Schaal dropdown, and Fase 3 drawing buttons

Four distinct items from one round of live testing, done in priority order.

### Priority 1 — "Elementcode G is niet goed": Variant and Elementcode are two different things

The v0.6.0 rename (`LayerName::variant` → `element`, panel label "Variant"
→ "Elementcode") was wrong — not in its reading of the spec text, but in
assuming the G/A/S/M/T** concept and what the user calls "Elementcode"
were the same thing. They aren't. **Reverted**: `LayerName` has a
`variant` field again (`VARIANT_SUFFIXES` again, not `ELEMENT_SUFFIXES`),
the panel's field is "Variant" again, and `nlcs-zoek`/`lagenlijst.csv` print
`variant`/`variant` again — see `layer_name.rs`'s module doc comment for
the full account of why this reverts the direction of a rename the spec
text itself still technically supports (ELEMENT *is* the real term for
G/A/S/M/T** — just not the term that matches how this is actually used).

The REAL, separate "Elementcode" the user meant is a *view type*:
Bovenaanzicht (plan view, the ordinary case) / Doorsnede (cross-section) /
Niet zichtbaar (hidden). Before writing a line of code, the user's own
verification question was answered directly against the raw spec HTML
(fetched fresh, not the AI-summarized version, which can paraphrase a
load-bearing detail wrong) — **"als het goed is zie je dat ook in de
formele beschrijving?"**:

> Aan elke laagnaam met een OBJECT of SUBOBJECT MOET een ELEMENT worden
> toegevoegd. [...] **Elementen voor bovenaanzichten** — G: Geometrie
> (zichtbaar = default), A: Arcering, S: Symbool, O: Oppervlak, V:
> Vlakvulling. **Elementen voor doorsnedes** — GD: Geometrie in Doorsnede,
> AD: Arcering in doorsnede, SD: Symbool in doorsnede. **Aanvullende
> elementen voor constructief tekenwerk** — GN: Geometrie Niet zichtbaar,
> SN: Symbool Niet zichtbaar.
> — `requirementscadmodels` §5.1.6, raw HTML, not paraphrased

**Two real discrepancies, flagged rather than silently resolved, per
explicit instruction:**

1. The spec's own term is **"Doorsnede"**, not "Dwarsaanzicht" — that
   word does not appear anywhere in the document. Used "Doorsnede" in the
   UI instead of the user's wording.
2. The spec never shows "D" as an independent segment appended after the
   *whole layer name regardless of variant* — it is three specific,
   named *combined* codes (`GD`/`AD`/`SD`), each formed by appending the
   letter directly onto the *base element letter itself*, and only for
   G/A/S. "Niet zichtbaar" is narrower still — only `GN`/`SN` exist, there
   is no `AN`, `MN` or `T**N`. So a drawn "Doorsnede" or "Niet zichtbaar"
   choice doesn't just glue a character onto whatever the layer name
   happens to end with; it only makes sense for specific base variants,
   and is a real error for the rest (e.g. Doorsnede + Maatvoering has no
   defined code at all).

Implementation reflects this exactly, not the simpler (but spec-inaccurate)
version: a new "Elementcode" `Choice` (`WEERGAVE_UI`:
Bovenaanzicht/Doorsnede/Niet zichtbaar) combines with the existing
"Variant" `Choice` inside `create_layer` — `G` + Doorsnede → `"GD"` — and
is refused with a clear, cited error for any combination the real tables
don't define. `LayerName` itself gained no new field for this: the
combined string is computed before `LayerName::build` is ever called, so
the module continues to see one flat variant string, matching the real
layer-name grammar, which has no separate segment for this either
(`VARIANT_SUFFIXES` grew the `GD`/`AD`/`SD`/`GN`/`SN` codes, plus `V`
Vlakvulling and `O` Oppervlak — the two remaining plain bovenaanzicht
codes, confirmed in the same table fetch, not yet exposed via a button but
real NLCS codes parsing should recognize).

### Priority 2 — panel layout: fits on one screen now

Two explicit moves, done with `DialogControl::Row` (a pure layout
wrapper — the host still addresses each child by its own id in every
notification, exactly like `Fields`' children already did):

- Status and Substatus now share one row (Substatus to the right of
  Status), instead of two stacked controls.
- The "NLCS-objecten" tree section now comes *before* "Zoeken" (search),
  swapped from the original order — no behavior change, purely which
  section a user sees first.

The new "Tekenen direct vanuit een object" button group (Priority 4) is
laid out two rows of three (`Row` again) rather than six stacked rows, for
the same one-screen-fit reason.

### Priority 3 — Schaal is a fixed dropdown now, not free text

Replaced the v0.6.0 free-text Schaal field with a `Choice` carrying the
user's own real list verbatim, exact order, Dutch thousand-separator dots
kept as given (`SCHAAL_UI`): Annotatief, 1:1, 1:2, 1:5, 1:10, 1:20, 1:50,
1:100, 1:200, 1:250, 1:500, 1:1.000, 1:2.000, 1:2.500, 1:5.000, 1:10.000,
1:20.000, 1:50.000, 1:100.000. Free text had let through values the real
NLCS scale list never has. Each option maps to the bare numeric string
embedded in the layer name (dots stripped: "1:2.000" → `"2000"`), matching
the real `-S-200`/`-S-500` RVV layers and the spec's own `-T25-1000`
example. "Annotatief" maps to `None` (no SCHAAL segment at all) — this
specific mapping is this project's own inference from §5.1.7's
"schaalonafhankelijke weergave" wording, not a literal spec table row for
"Annotatief" itself, and is flagged as such rather than asserted as fact.

### Priority 4 — "Direct tekenen" buttons: Fase 3 starts

Six new buttons (ribbon + panel), matching InfraDesign's own left-side
icon set the user referenced: Geometrie, Symbolen, Arcering, Vlakvulling,
Tekst, Maatvoering. Mechanism, exactly as the user described and exactly
`docs/opencad/FASE0.md` §5's already-researched flow (`LayerSetCurrent`,
then the user's own native command — never a plugin-driven
`execute_command("PLINE")`, which the user's own description didn't ask
for): pick an object (tree or search), click one of these, and the
matching variant's layer gets created/activated as CLAYER — `Self::draw_trigger`
forces "Variant" onto the right code first (G/S/A/V/M exactly, Tekst any
`T**`) if it isn't already there, erroring clearly if the object has no
such variant at all, then runs the exact same `create_layer` path "Laag
aanmaken" uses.

**Vlakvulling, checked rather than assumed**: it is its own real,
independent §5.1.6 code (`V`, "Vlakvulling (achtergrond van een arcering,
bedoeld als presentatielaag)"), not an alias or special case of Arcering
(`A`) — confirmed in the same table fetch as Priority 1's citation above.

95 tests total (60 `nlcs_core` + 35 plugin). Also fixed, found while
growing the plugin's test count past 27: `panel_def_never_touches_the_embedded_snapshot`
started failing — not from a real regression, but because it asserted the
`SNAPSHOT`/`OBJECT_TREE`/`HOOFDGROEP_CODES` `OnceLock`s were *globally*
uninitialized, which stopped being safe once enough *other* tests in the
same `cargo test` binary (no ordering guarantee between them) touched
`object_tree()`/`snapshot()` first. Fixed by comparing a before/after
snapshot of each lock instead of asserting `is_none()` outright — still
catches the real regression (`panel_def()` itself causing a
none→some transition), no longer order-dependent against sibling tests.

`cargo build/test/fmt/clippy --workspace -- -D warnings` clean. Bumped
0.6.0 → 0.7.0 (minor — a real UI/behavior correction plus new drawing
functionality, not a patch). **Not verified**: the actual panel layout,
the Elementcode/Schaal dropdowns, and — most importantly, since it's new,
real drawing functionality — whether the six "Tekenen" buttons correctly
leave PLINE/CIRCLE/etc. landing on the right layer in a live drawing. All
of this needs the user's own next test.

## v0.7.1 — real-world feedback from the first live v0.7.0 test

Four items, addressed in the order given.

### 1 — "Variant... doet niets": investigated, not assumed

User, directly: *"Ik weet niet wat Variant is, maar die kan weg wat mij
betreft, staat nu alleen -G. Doet niets volgens mij."* Told explicitly not
to just delete it, and not to dismiss it as confusion either — figure out
which is actually true: (a) Variant became genuinely redundant once the
v0.7.0 "direct tekenen" buttons existed, or (b) something is actually
broken (the known "Vernieuw variant" staleness class regressing, or the
v0.7.0 layout move breaking the wiring).

**(b) ruled out first, by re-reading the real code, not assuming it's
fine:** `do_search`/`pick_object_from_tree` still call the refresh
function after every object pick, `handle_panel_change`'s dispatch is a
flat id-keyed match unaffected by `DialogControl::Row` nesting (confirmed
last round too, for `Fields`). Nothing in the v0.7.0 layout move touches
this wiring. Not a regression.

**(a) confirmed, empirically, before touching any code.** A throwaway
`cargo run --example` (written, run, then deleted — never committed)
walked `NlcsObject::elementen` across the whole embedded snapshot:

```
counts by number of elementen: {0: 103, 1: 2814, 2: 736, 3: 54}
objects with exactly elementen=["G"]: 2801
total objects: 3707
```

**75.6% of all 3707 real objects have exactly one variant, and 2801 of
those 2814 are literally just `["G"]`.** For three out of four real
objects, the "Variant" dropdown had nothing to pick between — selecting
it and changing it was never going to do anything differently, because
there was never a second option. The user's report was accurate, not
confusion. And now that the v0.7.0 drawing buttons handle `G`/`S`/`A`/`M`
(and any `T**`) directly and unambiguously, the dropdown's only remaining
real job — letting someone override the default for the ~24% of objects
that actually have a choice — duplicates what those buttons already do
better (they match request to code directly, instead of routing through
an extra manual pick).

**Fix, following the user's own suggested shape exactly, with one
correction:** removed the "Variant" `Choice` and "Vernieuw variant"
`Button` from `panel_def` — the underlying `nlcs_core`/`WizardState`
concept stays, since it's real NLCS grammar, just no longer a visible
control. "Laag aanmaken" was NOT made to disappear (the user offered that
as an option but didn't mandate it): it's still the only path for the
~24% multi-variant case and for status/substatus/Elementcode/Schaal
combinations outside the six buttons' own fixed variant mapping. The
correction: **the user suggested defaulting to a literal `-G`; that would
have been wrong.** `(M)` (hoofdgroep ZZ)'s only variant is `M`, not `G` —
hardcoding `G` would have silently changed what gets created for every
object whose one-and-only variant isn't `G`. The actual default is "the
selected object's own first-listed variant", which `variant_index`
already defaulted to for anyone who never touched the dropdown anyway —
removing the control changes nothing about what gets created for that
(overwhelmingly common) case.

**A second, necessary fix the removal forced, not optional scope-creep:**
`refresh_variants` (renamed `recompute_variant_codes`, now pure state, no
`host` — nothing to push to a control that no longer exists) was only
ever kept in sync with the selected object via an explicit "Vernieuw
variant" click, a known, previously-accepted gap (picking a *different*
"object" dropdown entry after a search didn't itself refresh it).
Removing the user's only manual fix for that gap without closing it would
have made a real correctness bug unrecoverable instead of just
occasionally annoying — so `("object", "change", ...)` in
`handle_panel_change` now recomputes `variant_codes` itself.

### 2 — layout: Substatus narrower+closer, Elementcode/Schaal moved up

No explicit per-control width exists anywhere in the dialog API (checked
`DialogControl`'s definition — `Text`/`Choice`/`Number` all lack a width
field; `PanelDef::column_widths` is table-only). "Narrower" is
approximated by switching Substatus from `Text` to `Number` (`min: 0.0,
max: 99.0, step: 1.0`) — a numeric spinner is both a more precise model
of "a whole number 01-99" and plausibly narrower by nature, though
whether it visually renders narrower in the real host is **not
verified**, same honesty standard as every other live-rendering claim.
`0` (the control's own default) is reused as the "no substatus" sentinel
— `create_layer` already rejected the equivalent "00" as out of range, so
this costs nothing new.

New top-of-panel layout (`DialogControl::Row`, twice):
- Row 1: Status, Substatus, Elementcode.
- Row 2: Vakdiscipline, Schaal.

This is one reasonable reading of "Elementcode en Schaal mogen dan ook
naar boven rechts van Status en Vakdiscipline" among a couple of possible
literal layouts (e.g. all four on one row) — flagged here rather than
silently picked as the only correct interpretation, since the dialog
API's layout primitives (`Row`/`Column`/`Fields` nesting, no true grid)
don't make every reading equally natural to build.

### 3 — tree defaults to expanded

`groep_boom`'s `Fields { collapsed: ... }` flipped from `true` to `false`.
One-line change; *"de boomstructuur moet altijd open staan"* taken
literally.

### 4 — double-click on a leaf creates the layer directly

*"als ik op een laag dubbelklik moet de laag aangemaakt worden."* A
branch row's double-click still only toggles expand/collapse (via its
"change" half — unchanged, see the v0.4.0/v0.4.0-era doc comments on
`handle_panel_change`/`on_notification_with_host`). A LEAF row (no
children — `tree_children_ids` empty, so there was never a toggle for it
to begin with) now does something new on `double_click`: picks the object
(`pick_object_from_tree`) and immediately runs `create_layer` for it, in
one call, using whatever variant the removed-dropdown default logic above
now resolves to. A hoofdgroep row always has children, so it can never
reach this path — consistent with it never being treated as a drawable
object anywhere else in this file.

98 tests total (60 `nlcs_core` + 38 plugin): 4 new/rewritten for the
Variant removal and the object-change auto-refresh, 3 for the layout
(two-row structure, `Number` control, tree-expanded-by-default), 2 for
the leaf-double-click behavior (creates the layer; a branch's
double-click still creates nothing). `cargo build/test/fmt/clippy
--workspace -- -D warnings` clean. Bumped 0.7.0 → 0.7.1 (patch — UI/UX
correction and refinement, not new NLCS grammar or a new feature
surface). **Not verified**: the actual panel rendering (row layout,
whether `Number` really looks narrower, whether the tree genuinely opens
expanded) and the leaf-double-click gesture in a live session — all need
the user's own next test, as always.

## v0.8.0 — layer creation fully automatic on starting a native command; "Kies dit object"/"Laag aanmaken" removed

Real-world feedback after the first live v0.7.1 test confirmed things were
"going the right direction," plus one new, deliberately-investigated-first
ask.

### The investigation: does a "native command started" hook exist?

User's described ideal: select an object in the tree, then just type
`PLINE` (or any other drawing command) — no button at all — and the
layer gets created and made current automatically. Read the pinned host
source exhaustively before concluding either way, the same way every
other API question this project has answered (the v46→v66 API pin, the
v29 "surface" panel incompatibility, the `BuiltinPlugin` trait's full
method list):

- The complete `BuiltinPlugin` trait (`crates/ocs_plugin_api/src/host.rs`)
  has no "command about to start"/"command started" callback of its own.
- The complete `HostNotification` enum (same file, all 19 named variants
  plus `Unknown`) DOES have one that fits:
  `CommandStateChanged { tab_id, command: Option<String> }` (API v7 —
  `crates/ocs_plugin_api/src/runner.rs:381` gates it at major 7, far
  below our pinned 66). Traced where it's actually broadcast:
  `src/app/update/mod.rs` diffs `tab.active_cmd.name()` before/after every
  message `update_inner` processes and calls
  `crate::plugin::v4_support::publish_command_state_changed` whenever it
  changed. `tab.active_cmd` is the SAME generic field the whole app uses
  for every interactive command — native built-ins (PLINE, CIRCLE, LINE,
  AREA, ...) and plugin-driven ones alike (confirmed by grepping every
  real assignment site: `measurement.rs`, `quick_calc.rs`,
  `block_action_bars.rs`, `surfacing.rs`, `find_replace.rs`, ...) — not a
  plugin-only mechanism.
- One real, honestly-reported limitation: the notification fires AFTER
  `active_cmd` already changed internally (the before/after diff happens
  once `update_inner` has already run), and there is no
  `cancel`/`abort`-style method anywhere on `HostApi` for a plugin to stop
  an already-started command. In practice this is not a problem for this
  feature — the notification still arrives in the very same synchronous
  message-processing tick, well before the user can supply a first point
  — but it does mean a variant-mismatch (see below) can only be reported
  as a clear error, never used to block the native command itself from
  proceeding (on whatever layer was already current).

Outcome: **1 — a real hook exists**, so the fully-automatic flow is
implemented as described, not approximated.

### What got built

`Self::variant_family_for_native_command(cmd: &str) -> Option<VariantFamily>`
maps a native command name to the exact same (label, matches) pair
`draw_trigger` already takes for the six "direct tekenen" buttons — so
`on_notification_with_host`'s new `CommandStateChanged` arm just calls
`draw_trigger` directly, reusing its existing variant-matching,
error-reporting and layer-creation logic unchanged. The mapping itself is
grounded in the host's own real command groupings, not guessed:

- Geometrie (`G`): `LINE`/`PLINE`/`ARC`/`CIRCLE`/`ELLIPSE`/`POINT`/
  `SPLINE`/`RECT`/`RECTANG`/`POLYGON`/`RAY`/`XLINE`/`3DPOLY`/`MLINE` — the
  plain-linework subset of `src/app/control/mod.rs`'s own `"create"`
  command category.
- Maatvoering (`M`): `DIM`/`DIMLINEAR`/`DIMALIGNED`/`DIMANGULAR`/`DIMARC`/
  `DIMRADIUS`/`DIMDIAMETER`/`DIMJOGGED`/`DIMORDINATE`/`DIMBASELINE`/
  `DIMCONTINUE`/`QDIM` — the exact list `src/app/commands/anno_scale_prompt.rs`
  itself groups together as "the dimension commands."
- Tekst (`T`, any size): `TEXT`/`MTEXT` — same file's "the text commands."
- Arcering (`A`): `HATCH` (aliased `-HATCH`/`BH` in `src/app/alias.rs`).
- Symbolen (`S`): `INSERT`.
- **Vlakvulling (`V`)**: since v0.25.0 its own explicit mode and start
  command (`CMD_VLAKVULLING_START`) create a `...-V` layer and start `HATCH`
  with `HPNAME=SOLID`; a typed `HATCH` still maps to Arcering, not
  Vlakvulling. `O` (Oppervlak) still has no native command of its own.
  Historically (v0.7.0) both were "not mapped"; this paragraph is kept as
  history, the current Vlakvulling design is in the v0.25.0 section at the
  bottom of this file.

Only acts when an object is actually selected (`Self::selected_object`)
— starting an unrelated native command with nothing selected does
nothing, no error, no interference. When an object IS selected but
doesn't have the implied variant, `draw_trigger`'s existing error fires
("dit object heeft geen Arcering-variant beschikbaar"), and — per the
limitation above — the native command still proceeds on whatever layer
was already current, since there is no way to stop it.

### "Kies dit object" and "Laag aanmaken" removed

Investigated rather than assumed, per instruction: before this round, a
single click on a tree row only toggled expand/collapse (for a branch)
or did nothing further (for a leaf) — it did NOT already pick the object,
contrary to the assumption that double-click-to-create (v0.7.1) already
built on top of that. Fixed first, then removed the button: selecting
ANY row that names a real object (not a hoofdgroep, which is never
itself drawable — same guard `do_tree_pick` used) now calls
`pick_object_from_tree` immediately, in `on_notification_with_host`'s
"boom"/"change" handling, right alongside the existing expand toggle.
With that in place, "Kies dit object" (`CMD_BOOM_KIES`, `do_tree_pick`)
did nothing a single click didn't already do, so both are gone — this
one was panel-only, with no ribbon equivalent to remove alongside it.

"Laag aanmaken" (`CMD_AANMAKEN`) is gone too, panel button and ribbon
tool both. Judgment call, as asked: the six "direct tekenen" buttons
already each do exactly what the generic button did, for one specific
variant, and the new automatic flow above now does it with no button at
all for five of six variant families. The one case "Laag aanmaken" could
still have uniquely served — activating a layer without being handed
into a drawing command — is already covered by the Geometrie button
(`-G`, confirmed last round as the variant ~76% of real objects use
anyway); nothing in the real NLCS data needs more than that. `create_layer`
itself is unchanged and untouched — every one of these paths still calls
it, it just lost its own, now-redundant generic trigger.

### A real, independent bug found and fixed: reopening the panel reset the tree's scroll position

User: switching to the native Layers panel and back to "NLCS laag
kiezen" loses the previously-selected row, landing back at the top of
the tree. Investigated the panel-lifecycle question first: the complete
`HostNotification` enum has no "this dock panel became visible again"
variant at all (checked exhaustively, same pass as the command-start
hook above) — switching dock panels directly, without re-invoking the
plugin's own command, is genuinely invisible to the plugin, a real,
unfixable-from-here limitation.

But CMD_LAAG's own dispatch handler had a real, independently-fixable bug
that produces the identical symptom through a different, very plausible
path (re-clicking "NLCS laag kiezen" in the ribbon, or whatever reopens
the panel through that command): it called `render_tree(&mut state, host, None)`
unconditionally — passing `None` as the focus id snaps `render_tree`'s
`selected_index` back to 0 every time, discarding whatever row
`tree_index` actually pointed at. This is the exact same "stale dropdown"
principle this file's own CMD_LAAG comment already documents for
`discipline_index` a few lines above it — just never applied to the
tree. Fixed: compute the current focus id from `tree_index` and pass
that instead.

104 tests total (60 `nlcs_core` + 44 plugin): 9 new/rewritten covering
the command-mapping function, the automatic flow (success, no-object
no-op, variant-mismatch error), the CMD_LAAG-reopen fix, and single-click
now picking an object. `cargo build/test/fmt/clippy --workspace -- -D
warnings` clean. Bumped 0.7.1 → 0.8.0 (minor — a genuinely new feature
surface, not a fix). **Not verified**: whether the automatic flow
actually feels instantaneous in a live session (the notification timing
argument above is reasoned from source, not measured), and whether
switching dock panels directly (rather than via CMD_LAAG) still loses
the scroll position — that specific case remains outside what the plugin
can observe or fix, and needs the user's own confirmation either way.

## v0.9.0 — één klik tekent, waarschuwing bij mislukte laag, tabbladen en pictogrammen

Gebouwd op verzoek ("alle drie?") naar aanleiding van de drie voorstellen in
`docs/opencad/VOORSTEL-VOLGENDE-RONDE.md`. Bron voor alle API-feiten:
`ocs_plugin_api` op rev `ea0f51e65c546198bba333c95afff016d5f1866f`
(API-versie 66, host v2026.51).

**1. Eén klik op een teken-knop start het tekencommando.**
- `DRAW_CMD_GEOMETRIE` = `PLINE`, `DRAW_CMD_SYMBOLEN` = `INSERT`,
  `DRAW_CMD_ARCERING` = `HATCH`, `DRAW_CMD_VLAKVULLING` = `HATCH`,
  `DRAW_CMD_TEKST` = `TEXT`, `DRAW_CMD_MAATVOERING` = `DIMLINEAR`
  (`lib.rs`, vlak na `CMD_TEKEN_MAATVOERING`). InfraCAD onthoudt het laatst
  gebruikte commando; deze plugin kiest één vast commando per familie.
- `start_draw_command`: eerst `draw_trigger` (laag aanmaken/activeren), en
  pas als dat lukt `host.execute_command(cmd)` (`host.rs:2525-2538`). Als de
  laag lukt maar `execute_command` false teruggeeft, volgt een duidelijke
  melding dat de gebruiker het commando zelf moet starten.
- `WizardState::self_started_command` onthoudt welk commando de plugin zelf
  startte; de opvolgende `CommandStateChanged` voor datzelfde commando doet
  dan geen tweede automatische laagstap. Elke `CommandStateChanged` met een
  commando wist het veld weer, zodat een uitblijvende melding later niets
  blokkeert. Risico: als de host het commando anders terugmeldt dan ingestuurd
  (andere naam), valt de rem niet en loopt `draw_trigger` nog een keer —
  onschadelijk (laag bestond al) maar niet in een echte sessie gemeten.

**2. Duidelijke waarschuwing, laag vooraf tonen, rustiger meldingen, schakelaar.**
- `compose_layer` is de pure kern van `create_layer` (status, object,
  discipline+hoofdgroep-regel X/XX/AL, substatus, elementcode, schaal,
  `LayerName::build`); `create_layer` gebruikt die uitkomst. De
  check-teksten en volgorde zijn gelijk gebleven.
- `update_panel_preview` toont in het paneelveld `resultaat` de laagnaam die
  de huidige keuzes zouden maken (of de reden waarom het nog niet kan), en
  zet de zes teken-knoppen aan/uit (`DialogValue::Enabled`). Aanroepen: bij
  openen (`CMD_LAAG`), na een zoekactie, na kiezen in de boom, en na een
  wijziging van status/substatus/weergave/discipline/schaal/object/auto_layer.
- `current_layer_name` leest `CLAYER` met `host.system_variable`
  (`host.rs:2435-2451`). Mislukt de automatische laagstap bij een
  `CommandStateChanged`, dan volgt een tweede foutmelding met de actieve laag:
  "NLCS waarschuwing: de NLCS-laag kon niet actief worden gemaakt; u tekent
  nu op laag '…'."
- `create_layer` meldt alleen nog in het meldingenvenster als er echt iets
  veranderde: nieuwe laag, of een bestaande laag die daadwerkelijk actief
  werd (oude `CLAYER` afwijkend). Bestond de laag al én was hij al actief,
  dan zegt alleen het paneelveld het; meldingenvenster en `NLCS_DIAG` blijven
  stil.
- Schakelaar `auto_layer` ("Laag automatisch meesturen", `Checkbox`,
  standaard aan) in het paneel; de automatische laagstap bij
  `CommandStateChanged` slaat over als hij uit staat.

**3. Paneel: echte tabbladen, pictogrammen, uitgrijzen, zoekbare objectlijst.**
- `DialogControl::Tabs` (API 57, `dialog.rs:516-525`) vervangt de twee
  `Fields`-secties: tab "NLCS-objecten" (boom) en tab "Zoeken". De oude
  opmerking "deze dialog-API heeft geen tabwidget" klopte niet meer.
- Zes teken-knoppen openen uitgegrijsd via `PanelDef.disabled` (API 56,
  `dialog.rs:1193-1203`); `update_panel_preview` zet ze aan zodra een object
  gekozen is. Tooltips (API 59) op de knoppen en op de objectlijst; de
  objectlijst is doorzoekbaar (`with_searchable`, API 60).
- Ribbon-pictogrammen: negen nieuwe SVG's in
  `crates/nlcs_ocs_plugin/assets/icons/` (`laag`, `zoeken`, `diagnose`,
  `geometrie`, `symbolen`, `arcering`, `vlakvulling`, `tekst`,
  `maatvoering`), ingelezen met `IconKind::Svg(include_bytes!(...))` in
  plaats van tekenglyphs.

**Tests.** Bestaande paneeltests aangepast aan de tabbladen
(`find_control` zoekt nu ook in `Tabs`). Nieuw:
`teken_button_starts_the_native_command_and_ignores_its_own_notification`,
`auto_layer_off_does_not_create_layers_automatically`,
`failed_automatic_layer_step_warns_which_layer_is_active`,
`panel_preview_shows_the_layer_name_and_enables_the_teken_buttons`,
`teken_buttons_open_disabled_and_object_choice_is_searchable`.
`RecordingHost` kreeg `executed_commands` en `current_layer` plus
`execute_command`/`system_variable`.

**Niet in een echte sessie getest / niet geverifieerd.**
- Of `execute_command("PLINE")` na een knop de focus echt terug naar de
  tekening geeft en het commando zonder extra klik start; de plugin stopt
  ook een lopend commando niet (geen cancel in `host.rs`).
- Of de host `CLAYER` in de verwachte vorm (`HostSettingValue::Text`) en
  actueel genoeg teruggeeft; `system_variable` is alleen in de bron gezien.
- Of de host het zelf gestarte commando exact onder dezelfde naam
  terugmeldt (zie hierboven).
- Of `DialogControl::Tabs` in de praktijk de verwachte `labels`/`pages`-tabs
  toont en of een `Checkbox` in een `PanelDef` zonder verdere opmaak goed
  uitlijnt.
- De compileercontrole van de plugin-crate: zie de sessieverslag-notitie;
  `acadrust` blokkeerde eerder een volledige bouw op deze VPS. `nlcs_core`
  was groen (54/54) bij de vorige controle.

## v0.9.1 — 2026-12-16 (feedback na eerste praktijktest v0.9.0)

**Wat de gebruiker vroeg** (na het testen van v0.9.0 in Open CAD Studio):
1. Terug van tab "Zoeken" naar "NLCS-objecten" moet de boom weer bij het
   gekozen object staan, niet bovenaan.
2. De zes teken-knoppen moeten per stuk oplichten als het gekozen object die
   variant heeft, en uitgegrijsd (niet klikbaar) zijn als de variant
   ontbreekt — nu gaf een klik een foutmelding.
3. "Sub" leeg in plaats van een 0; Status standaard "Nieuw" in plaats van
   "Bestaand"; Schaal standaard "1:200" in plaats van "Annotatief".

**Wat er is aangepast (lib.rs).**
- `variant_available` + `update_panel_preview`: elke teken-knop krijgt
  `DialogValue::Enabled` op basis van de variant van het gekozen object
  (G/S/A/V/T…/M), niet meer "aan zodra er een object is".
- `render_tree_zoomed` + `tree_zoomed`: bij een `("tabs", "change")`-melding
  naar index 0 met een gekozen object toont de "boom" ListBox alleen het pad
  hoofdgroep → object met het object geselecteerd. De host heeft geen
  scroll-API (plugin surface kent alleen panel updates; de host-ListBox
  begint na een tabwissel weer bovenaan), vandaar deze korte weergave. Elke
  klik op een rij roept `render_tree` aan, zet `tree_zoomed` weer uit en
  toont de hele boom.
- `DialogControl::Text` voor "substatus" (leeg, placeholder "01-99") en
  `handle_panel_change` leest `DialogValue::Text`: leeg → 0.0, cijfer → dat
  getal, onzin → `f64::NAN` (wordt in `compose_layer` afgewezen).
- `default_index` Status 0 ("Nieuw"), Schaal `DEFAULT_SCHAAL_INDEX` = 8
  ("1:200"); `WizardState::default` gebruikt dezelfde schaalindex.
  Gevolg: laagnamen krijgen standaard `-200` achter de variant.
- Versie 0.9.1 in `Cargo.toml`/`plugin.toml`.

**Tests.** `substatus_control_is_an_empty_text_field_with_a_placeholder`,
`panel_defaults_are_nieuw_and_schaal_1_200`,
`substatus_text_field_parses_and_refuses`,
`switching_back_to_the_tree_tab_zooms_to_the_selected_object`; de
preview-test controleert nu per knop aan/uit.

**Niet in een echte sessie getest / niet geverifieerd.**
- Hoe de zoomweergave van de boom er in de praktijk uitziet (de host
  tekent de ListBox-opties zoals wij ze sturen; alleen de eenheidstest
  controleert de optielijst).
- Of de host na het tonen van `ChoiceOptions` de lijst ook echt op de
  gekozen rij laat zien; de gekozen index wordt meegestuurd.
- Of de host bij een `Text`-veld elke toetsaanslag of pas bij verlaten een
  `change`-melding stuurt; bij elke aanslag kan de preview kort "substatus
  moet een geheel getal …" tonen terwijl je typt.


## v0.9.2 — 2026-12-16 (tweede feedbackronde na v0.9.1)

**Wat de gebruiker vroeg.**
1. Uitgegrijsde knoppen mogen niet oplichten bij hover; tekst minder wit,
   of de knoppen met WEL een variant de kleur van het geselecteerde tabblad
   geven.
2. Sub-veld 3x smaller; vrijgekomen ruimte gebruiken om Schaal rechtsboven
   te zetten; Vakdiscipline helemaal onderaan; NLCS-objecten zo lang
   mogelijk zonder in het paneel te scrollen.
3. "Tekenen direct vanuit een object" en "NLCS-objecten" altijd zichtbaar
   zonder inklap-pijltje.

**Wat er is aangepast (lib.rs).**
- Elke teken-knop is nu een `Column` met twee knoppen: een `StyledButton`
  met `ButtonStyle::Primary` (`teken_*`, krijgt de accentkleur) en een
  gewone `Button` met dezelfde label (`teken_*_uit`, disabled). De host
  heeft geen kleur-update per control en tekent een disabled Primary-knop
  nog steeds in de accentkleur; daarom verwisselt `update_panel_preview` ze
  met `DialogValue::Visible` (`teken_*:visible` / `teken_*_uit:visible`)
  naast `Enabled` op `teken_*`. `teken_button()` bouwt zo'n paar.
- `Fields`-groepen `groep_boom`, `groep_zoeken` en `groep_tekenen` zijn weg:
  de tabbladen bevatten hun controls direct (geen `category_bar` met
  inklap-pijltje meer); de teken-knoppen staan onder een `StyledText`
  heading `TextStyle::Heading`.
- Layout: rij 1 Status/Sub/Schaal (Schaal rechts), daarna Elementcode,
  auto_layer, Tabs, object, heading + 2 knoprijen, resultaat, en als laatste
  `discipline`. ListBox `boom` hoogte 260 -> 340.
- Sub kon niet smaller: `DialogControl::Text` heeft geen `width`-veld in de
  plugin-API (alleen Button/StyledButton hebben `width`); in een `Row`
  verdelen Fill-kinderen de ruimte gelijk.

**Tests.** `layout_v092_puts_schaal_top_right_and_discipline_at_the_bottom`,
`teken_buttons_are_primary_and_uit_pairs_and_object_choice_is_searchable`,
`tree_is_always_visible_without_a_collapsible_section`; de
preview-test controleert nu ook de `:visible`-waarden van knoppen en
stand-ins. `find_control` matcht nu elk control-type op id.

**Niet in een echte sessie getest / niet geverifieerd.**
- Of de host de accentkleur van een `StyledButton` in het paneel echt als
  de blauwe geselecteerde kleur toont en of de `_uit`-knoppen er niet
  alsnog dubbel/verschoven uitzien (twee knoppen in een `Column`, waarvan
  er één verborgen hoort te zijn).
- Of het paneel met ListBox-hoogte 340 zonder eigen scrollbalk past; zo
  niet, dan is 340 terug te zetten naar een kleinere waarde.
- Of de `:visible`-updates in hetzelfde `update_panel`-bericht aankomen
  vóór het paneel voor de eerste keer opent (CMD_LAAG stuurt ze vóór
  `toggle_panel(true)`).


## v0.9.3 — 2026-12-16 (derde feedbackronde)

**Wat de gebruiker vroeg.**
1. Vakdiscipline bovenaan op de plek van Elementcode; Elementcode naar
   rechts (in de bovenste rij); boom daardoor iets langer.
2. Naar beneden scrollen en "Metselwerk - Isolatie" selecteren, dan naar het
   Blocks-palet en terug: object blijft geselecteerd maar de boom staat weer
   bovenaan, dus het geselecteerde object is niet zichtbaar.

**Wat er is aangepast (lib.rs).**
- `panel_def`: bovenste rij `status`, `substatus`, `weergave`, `schaal`;
  `discipline` direct daaronder; overige volgorde ongewijzigd (resultaat
  laatst). `boom` ListBox-hoogte 340 -> 380.
- `CMD_LAAG`: bij heropenen van het paneel met een gekozen object roept het
  nu `render_tree_zoomed` aan (zelfde korte-padweergave als bij tabwissel),
  omdat de host de ListBox na verbergen weer bovenaan start; zonder gekozen
  object blijft `render_tree` met de bestaande focus.
- Versie 0.9.3.

**Tests.** `layout_v093_puts_discipline_under_the_top_row_and_elementcode_in_it`;
`reopening_the_panel_keeps_the_previously_selected_tree_row_in_view` controleert
nu ook `tree_zoomed` en de korte padlijst.

**Niet in een echte sessie getest / niet geverifieerd.**
- Of het terugkomen uit het Blocks-palet inderdaad via een nieuwe CMD_LAAG
  loopt (zo niet, dan vuurt de host geen event dat de plugin ziet en kan de
  plugin de zoom niet herstellen — dit is de enige haak die de plugin-API
  daarvoor heeft).
- Of de vier velden in de bovenste rij bij 360 px breedte leesbaar blijven.


## v0.9.4 — 2026-12-16 (vierde feedbackronde)

**Wat de gebruiker vroeg.**
1. Vakdiscipline → hoofdgroepen filter inbouwen (InfraCAD/InfraDesign doen
   dat ook om de boom kleiner te maken). Akkoord: bouwen.
2. Terugkomen uit een ander OpenCAD-palet Reset de ListBox-scroll nog steeds
   naar boven; het gekozen object is dan niet zichtbaar. De v0.9.3-zoom op
   CMD_LAAG helpt niet, dus de host stuurt bij zo'n paletwissel geen CMD_LAAG.
3. Vraag: kunnen lijntypes en blocks er nu bij, of is dat een latere fase?

**Wat er is aangepast (lib.rs).**
- `HOOFDGROEPEN_PER_DISCIPLINE`: eigen standaardtabel Discipline →
  hoofdgroepen (WE/WA/SB/GV/MI/PV/OI/CO/ME/XX). NLCS zelf bevat zo'n
  koppeling niet (zie `docs/opencad/VAKDISCIPLINE-FILTER-ONDERZOEK.md`);
  InfraCAD gebruikt `NLCSDisciplines.xml` + `NLCSDisciplinesGebruiker.xml`.
  Onbekende discipline → geen filter (alles zichtbaar); `ZZ` valt weg zodra
  er een expliciete lijst actief is; `XX` → alleen `AL`.
- `flatten_tree_for(expanded, allowed)`; `flatten_tree` delegeert met `None`
  (bestaande tests ongewijzigd). `render_tree` gebruikt de discipline van
  `discipline_index`; `do_search` filtert de treffers op dezelfde hoofdgroepen;
  een wijziging van `discipline` in het paneel tekent de boom direct opnieuw
  (kort pad als het gekozen object nog mag, anders de gefilterde boom).
- Scrollprobleem: de host geeft geen melding bij verbergen/tonen van een
  dockpaneel en de ListBox-scroll verdwijnt daar. Daarom zoomt een klik op
  een **blad** diep in de boom (index ≥ 12 in de platte lijst, alleen als de
  rij geen kinderen heeft) direct naar het korte pad. Die korte lijst past
  altijd en blijft dus zichtbaar bij terugkomst. Takken klikken blijft de
  volledige boom tonen (geen onbedoeld dichtklappen tijdens het bladeren);
  een klik op een rij in het korte pad toont weer de hele boom.
- `render_tree_zoomed` valt terug op de volledige boom als het gekozen object
  niet in de hoofdgroepen van de huidige discipline valt.
- Versie 0.9.4; test `discipline_filter_limits_tree_and_search`.

**Niet in een echte sessie getest / niet geverifieerd.**
- De standaardtabel is onze eigen inschatting (WE bevat o.a. VH, VW, KL, RI,
  GW, GR, IE, OV, IW, BV, FV, KW, GK, AM; CO de constructie-hoofdgroepen).
  Dit is niet InfraCAD's of InfraDesign's echte indeling; die is niet
  openbaar. Graag aanpassen aan wat de gebruiker in InfraCAD ziet.
- Of een gekozen blad in de praktijk altijd via deze route (diep in de boom)
  gekozen wordt; objecten met kinderen diep in de boom zoomen nog niet.
- Of `discipline`-wijziging in het echte paneel direct een nieuwe boom
  oplevert (host stuurt PanelAction change; in tests via dezelfde notificatie
  nagebootst).


## v0.9.6 — 2026-12-17

**Wat.** Drie correcties na de eerste echte test met v0.9.5:

1. **Schaal alleen waar NLCS het toestaat.** Een gemaakte laag
   `N-WE-VH-KANTOPSLUITING_GAZONBAND_100X200-G-200` kreeg `-200` terwijl
   InfraDesign dat niet doet. NLCS §5.1.7 staat een SCHAAL alleen toe na
   arcering (A), symbool (S), tekst (T), maatvoering (M) en bepaalde
   lijntypen. `compose_layer_name` laat de schaal nu weg als het eerste
   teken van de variant niet A/S/T/M is; de gekozen schaal blijft wel
   staan voor die varianten. Test: `create_layer_does_not_chain_a_schaal_after_geometry`
   en de bestaande schaal-test gebruikt nu variant S.
2. **Niet alle lijntypes in één keer laden.** `ensure_linetype_loaded` stuurt
   nu alleen het blok van de gevraagde lijntype (`linetype_block_for`) naar
   `TableOperation::LinetypeLoad`, niet de volledige resterende
   `NLCS-5.0.lin`. `missing_linetype_source` is verwijderd. Test controleert
   `linetypes_loaded == ["VH-GAZONBAND-SO"]`.
3. **Drawing units-keuze.** Nieuwe `DialogControl::Choice` id `drawing_units`
   met `UNITS_UI = [("Meters", 6), ("Millimeters", 4)]`, standaard Meters
   (`DEFAULT_UNITS_INDEX = 0`). `set_system_variable` op de host accepteert
   alleen CLAYER en SNAPANG (`crates/ocs_plugin_api/src/host.rs:2447-2454`),
   dus `apply_drawing_units` gebruikt `host.execute_command("INSUNITS 6" /
   "INSUNITS 4")`. `CMD_LAAG` leest `system_variable("INSUNITS")`: 4 → toont
   Millimeters zonder iets te zetten; 6 → Meters; anders → standaard Meters
   en zet `INSUNITS 6`. Bij wijzigen van de keuze in het paneel zet
   `on_notification` de tekening om en meldt een fout als de opdracht niet
   uitgevoerd kan worden (bijv. SCRIPTCOMMANDS uit). `RecordingHost` heeft
   nu `insunits: f64` (standaard 6.0) en verwerkt `INSUNITS n`.

**Tests.** 59/59 groen op FW13 (`nix develop -c cargo test -p nlcs_ocs_plugin`).

**Niet in een echte sessie getest.**
- Of `execute_command("INSUNITS 4/6")` in Open CAD Studio het drawing units
  echt omzet en het paneel daarna de juiste waarde blijft tonen.
- Of een laag met variant S (of A/T/M) en schaal 1:200 in de praktijk
  `-S-200` krijgt (alleen in de nagebootste host getest).
- Of het laden van één lijntype in de echte host goed gaat (de mock
  controleert alleen dat er precies één blok wordt aangeboden).

## v0.9.5 — 2026-12-17

**Wat.** Lijntypes inbouwen: de laagaanmaak weigerde eerder een linetype die
nog niet in de tekening stond (`LayerPlan::MissingLinetype`). Nu laadt de
plugin de ontbrekende NLCS-definities uit de ingebedde
`data/nlcs/lijntypes/autocad/NLCS-5.0.lin` (50 KB, 542 definities) met
`TableOperation::LinetypeLoad { definition }` (API v40) voordat `add_layer`
wordt aangeroepen.

**Hoe.**
- `nlcs_linetype_source()` (`include_str!`), `split_linetype_blocks()`,
  `missing_linetype_source()`, `nlcs_linetype_known()` en
  `ensure_linetype_loaded()` in `lib.rs`.
- De host weigert een `LinetypeLoad` zodra één naam al in de tekening bestaat
  (`src/app/plugin_host/tables.rs:360-381`). Daarom filtert
  `missing_linetype_source` de blokken waarvan `doc.line_types.contains(name)`
  waar is eruit; de rest gaat in één keer mee.
- Een bestaande laag wordt niet aangeraakt en laadt geen lijntypes.
- Ontbrekende linetype die niet in `NLCS-5.0.lin` staat of waarvan
  `table_operation` faalt: foutmelding, laag niet aangemaakt.
- `RecordingHost` in de tests kent nu `linetypes_loaded` en een
  `LinetypeLoad`-tak; twee nieuwe tests: de bron/filter-test en
  `create_layer_loads_a_missing_nlcs_linetype_then_creates_the_layer`.

**Niet in een echte sessie getest.**
- `LinetypeLoad` met de echte 542 definities in Open CAD Studio (test op de
  FW13 was met de nagebootste host, niet de echte).
- Of de complexe shapes van `NLCS.SHX` goed renderen; de host zoekt het
  `.shx`-bestand in de fontmap/naast de tekening, en de plugin levert het
  bestand niet mee.
- Of een tweede object met een andere ontbrekende linetype zonder fout werkt
  (de eerste lading voegt de hele resterende set toe, dus daarna is alles
  aanwezig).


## v0.10.0 — 2026-12-18 (symbolen / blocks)

**Wat.** Symbolen uit de officiële NLCS-symboolbibliotheek en eigen DWG's
invoegen via een nieuw tabblad **Symbolen** in het paneel. De gebruiker koos
eerder voor Blocks; maatvoering en teksten blijven liggen.

**Hoe.**
- `SymbolEntry { name, path, eigen }` in `lib.rs`; `config_dir()` (Linux
  `~/.config/open-nlcs-studio`, Windows `%APPDATA%\Open-NLCS-Studio`),
  `nlcs_symbols_dir()` = `.../symbolen/nlcs`, `eigen_symbols_dir()` =
  `.../symbolen/eigen`; `override_store_path()` gebruikt nu `config_dir()`.
- `collect_symbol_entries()` scant beide mappen recursief op `.dwg`
  (hoofdletterongevoelig), eigen eerst en daarna alfabetisch;
  `filter_symbol_entries()` filtert hoofdletterongevoelig en alle
  spatiegescheiden woorden moeten in de naam voorkomen.
- `refresh_symbols()` vult `symbool_lijst` (maximaal `MAX_SYMBOL_RESULTS = 200`
  treffers), `symbool_info` (aantallen) en schakelt `symbool_invoegen` in of
  uit. Wordt aangeroepen bij openen van het paneel (`CMD_LAAG`, ook bij
  heropenen) en bij `CMD_SYMBOOL_ZOEKEN`.
- `CMD_SYMBOOL_INVOEGEN` stuurt `host.execute_command("_-INSERTFILE \"<pad>\"")`
  (forward slashes op Windows) voor het geselecteerde bestand. Bestand weg:
  foutmelding. `execute_command` geeft false (bijv. SCRIPTCOMMANDS uit):
  foutmelding met hint. De host leest `_-INSERTFILE ` in
  `src/app/commands/blocks.rs:1878-1911` (`start_insertfile_args` →
  `import_file_as_block` → `InsertBlockCommand::classic_for_block`).
- Installatie: `scripts/test-install.sh` en `.ps1` kopiëren
  `data/nlcs/symbolen/autocad/**` naar `symbolen/nlcs` (3570 DWG's, 193 MB),
  maken `symbolen/eigen` aan en schrijven daar alleen bij ontbreken een
  `LEESMIJ.txt`. De map `eigen` wordt nooit geleegd of overschreven.
- Dode-codewaarschuwingen opgelost: `nlcs_linetype_known` en `flatten_tree`
  zijn `#[cfg(test)]` (alleen nog door tests gebruikt).

**Tests.** 63/63 groen op FW13 (`nix develop -c cargo test -p nlcs_ocs_plugin`);
`./scripts/test-install.sh` exit 0, `nlcs_core` 60/60, plugin 63/63, 3570
NLCS-symbolen geïnstalleerd. Nieuwe tests: `panel_has_a_symbols_tab_with_search_list_and_insert_button`,
`collect_and_filter_symbol_entries_reads_nlcs_and_eigen_dwgs`,
`inserting_a_symbol_runs_insertfile_for_the_selected_dwg`,
`inserting_without_a_selected_symbol_errors_and_runs_nothing`; tabbladtest
aangepast (drie tabbladen).

**Niet in een echte sessie getest.**
- Of `_-INSERTFILE "<pad>"` in Open CAD Studio 2026.51 echt een blok maakt
  en om het invoegpunt vraagt (promptreeks, pad met spaties in symbolnamen
  zoals `SVH-KANTOPSLUITING_TROTTOIRBAND_130 150X160-D`, tweede keer hetzelfde
  symbool). Alleen met de nagebootste host getest (`executed_commands`).
- Of SCRIPTCOMMANDS standaard aanstaat in de echte sessie; anders volgt de
  foutmelding met hint.
- Of de Symbolen-lijst met 3570 bestanden vlot opent en of het invoegen op de
  actieve NLCS-laag (kleur/lijntype/dikte van de laag) het gewenste resultaat
  geeft. De plugin start alleen het blok; de symbooldefinitie heeft eigen
  laaginstellingen in de DWG.
- De Windows-installatie (`test-install.ps1`) en Windows-paden zijn niet op
  Windows gedraaid; `\`-scheiding in het PowerShell-script is niet getest.

## v0.11.1 — 2026-12-18 (schaalfactor + bredere naamkoppeling)

**Wat.** Gebruiker meldde twee dingen: hij leek veel blocks te missen en wilde
bij het invoegen de ingestelde schaal als scale factor. 

**Hoe.**
- `symbol_insert_scale()` leest `SCHAAL_UI[schaal_index]`: `1:200` →
  `Some(("200", "1:200"))`; `1:1` en `Annotatief` → `None` (factor 1). Na een
  geslaagde `_-INSERTFILE` sturen beide invoegacties (`CMD_SYMBOOL_INVOEGEN`
  en `CMD_SYMBOOL_OBJECT_INVOEGEN`) `host.execute_command("S <factor>")`.
  Het hostcommando `InsertBlockCommand` staat dan in `Step::Point` en de
  optie `S` zet `Preset::Scale` (bron `insert_block.rs` in Open CAD Studio).
- `symbol_candidates_for_object()` accepteert naast "alle objecttokens in de
  symbolenaam" nu ook de omgekeerde richting als de symbolenaam niet langer
  is dan de objectnaam: alle symboltokens moeten in de objectnaam passen
  (min. 0.5, gem. 0.7). Dit vangt o.a. `OVERIG_PUTNUMMER` → `SRI-PUTNUMMER-SO`
  en `DWA_AFSCHEIDER` → `SRI-AFSCHEIDER-SO`. Rangorde: eigen bibliotheek,
  exacte objectmatch, extra symboltokens, kortste naam.
- Gemeten op de echte data via `symbol_candidates_for_object()`: 684
  S-objecten, 455 met kandidaten (was 211), 1799 verschillende kandidaten,
  251 verschillende top-1-symbolen, 241 met meer dan 3 kandidaten. Resterend
  zonder match: 229 (RI 154, KL 25, IE 18, MO 13, VH 10, VW 5, OG 2, AL 1,
  GR 1). In SRI komen geen DWA-symbolen voor (DWA-substring 0), dus een deel
  van RI kan niet via de bestandsnaam koppelen.
- `Cargo.toml`/`plugin.toml` → 0.11.1.

**Tests.** FW13: plugin 69/69, core 60/60. Nieuw:
`inserting_uses_the_panel_scale_factor_and_skips_it_for_annotative`;
bestaande invoegtests verwachten nu ook `S 200`; kandidatentest uitgebreid met
`SRI-PUTNUMMER-SO` en `SRI-AFSCHEIDER-SO`.

**Niet in een echte sessie getest.**
- Of de host `S 200` daadwerkelijk als antwoord op de INSERT-prompts
  verwerkt en het blok daarna op schaal 200 invoegt; alleen de bron van
  `InsertBlockCommand` is gelezen en de mockhost controleert de commando's.
- Of schaal 200 voor elk symbool de bedoelde maat is: de symbool-DWG's hebben
  verschillende `INSUNITS` (0 unitless, 6 meters) en echte afmetingen
  (bijv. 4,75 m auto); een vaste factor 200 maakt grote objecten 200× groot.
  De gebruiker vroeg expliciet om de schaal als scale factor; dit is 1-op-1
  met de schaalnoemer geïmplementeerd.

## v0.11.0 — 2026-12-18 (symboolbrowser, voorstel A)

**Wat.** De gebruiker wilde de InfraDesign/InfraCAD-ervaring: in de
objectenboom alleen objecten met blocks, en bij aanklikken een preview. Gekozen
is voorstel A: gefilterde boom op NLCS `S`-variant, preview uit DWG-geometrie,
kandidaatlijst en invoegen op de S-laag; de vrije symbolenlijst verhuist naar
tab **Bibliotheek**.

**Hoe.**
- `object_has_symbol()` leest `NlcsObject::elementen` (`S`); de Symbolen-boom
  gebruikt `symbol_subtree_has()`, `symbol_tree_children_ids()`,
  `flatten_symbol_tree_for()` en eigen `symbol_tree_*`-state. Objecten zonder
  symbool zijn verborgen (ListBox kan per rij niet uitgrijzen).
- Naamkandidaten: `symbol_name_tokens()` + `symbol_token_score()` +
  `symbol_candidates_for_object()` (eigen bibliotheek `S<hoofdgroep>` eerst,
  exacte naam vóór extra kwalificaties, maximaal 50 kandidaten). Dit blijft
  een heuristiek; NLCS bevat geen object→DWG-tabel.
- Preview: `acadrust` 0.6.9 met `render`-feature; `render_symbol_preview()`
  leest de DWG (`DwgReader`) en compileert model space (`compile`) naar
  `SketchItem::Polyline`/`Text` via `scene_to_symbol_sketch()`, begrensd op
  `MAX_SYMBOL_PREVIEW_ITEMS` (3800) en `MAX_SYMBOL_PREVIEW_POINTS` (24000)
  binnen 320×150 logische pixels. Eén-item cache `symbol_preview_*`.
- `choose_symbol_object()` zet het object ook als huidig object;
  `CMD_SYMBOOL_VOLGENDE` bladert door kandidaten;
  `CMD_SYMBOOL_OBJECT_INVOEGEN` roept `draw_trigger(..., "S")` (maakt de
  S-laag) en daarna `_-INSERTFILE "<pad>"`. `enter_symbol_tab()` vult boom,
  kandidaten en preview bij openen en bij wisselen naar tab 2.
- Vierde tab **Bibliotheek** bevat de bestaande zoeklijst en eigen symbolen.
- `Cargo.toml`/`plugin.toml` naar 0.11.0; `Cargo.lock` aangevuld met de
  render-afhankelijkheden van acadrust (o.a. wgpu/image) op FW13.

**Tests.** 68/68 groen op FW13, `./scripts/test-install.sh` exit 0 (core
60/60, plugin 68/68, 3570 symbolen geïnstalleerd). Nieuw:
`object_has_symbol_reads_the_nlcs_element_list`,
`symbol_tree_only_shows_branches_with_symbol_objects`,
`symbol_candidates_rank_the_best_name_match_first`,
`render_symbol_preview_reads_a_real_nlcs_symbol`,
`inserting_from_the_symbol_tab_creates_the_s_layer_and_runs_insertfile`;
paneltest en tab-labeltest bijgewerkt (vier tabbladen).

**Niet in een echte sessie getest.**
- Of de host `DialogValue::Sketch` direct na een ListBox-klik hertekent; de
  plugin stuurt het bij elke objectkeuze/Volgende-klik, maar de echte UI is
  niet met de hand bekeken.
- Of de preview in de echte host op de juiste schaal/kleur leesbaar is en of
  complexe DWG's binnen de 4096 Sketch-marks blijven (de test controleert één
  symbool, `SOG-BEBOUWING_ENTREE-SO`).
- Of alle 684 S-objecten nuttige kandidaten vinden: de naamkoppeling is een
  hulpmiddel; KL-objecten vinden vaak niets en vallen terug op Bibliotheek.
- Of `_-INSERTFILE` met een pad met spaties in de echte sessie werkt en of
  het blok op de zojuist gemaakte S-laag terechtkomt in plaats van de actieve
  laag (de plugin maakt de laag actief vóór het commando, zoals bij de
  tekenknoppen).


## v0.11.2 — 2026-12-18 (schaalfactor 1000 / noemer)

**Wat.** De v0.11.1 stuurde de schaalnoemer als INSERT-scale factor
(1:200 → `S 200`). De gebruiker corrigeerde het principe: de symbolen zijn
getekend op 1:1000, dus scale factor = `1000 / schaalnoemer`.

**Hoe.** `symbol_insert_scale()` rekent nu `1000.0 / denominator` en
formatteert heel getal zonder `.0` (`1:200` → `"5"`, `1:100` → `"10"`,
`1:500` → `"2"`, `1:1000` → `"1"`, `1:50` → `"20"`; 1:2000 → `"0.5"`,
1:10000 → `"0.1"`). `Annotatief` (`SCHAAL_UI` waarde `None`) geeft `None` en
houdt factor 1. `Cargo.toml`/`plugin.toml`/`Cargo.lock` → 0.11.2.

**Tests.** FW13: plugin 69/69 groen. De schaaltest controleert nu 1:50 →
`S 20`, 1:100 → `S 10`, 1:500 → `S 2`; beide invoegtests verwachten `S 5`
(bij default 1:200).

**Nog niet live getest.** Of de host `S 5` daadwerkelijk toepast en het blok
op de bedoelde maat invoegt; alleen de bron van `InsertBlockCommand` en de
mockhost zijn gecontroleerd.


## v0.12.0 — 2026-12-18 (symbolen direct als blok invoegen)

**Wat.** Symbolen worden niet meer via `_-INSERTFILE` + `S <factor>` ingevoegd,
maar met `TableOperation::BlockCreate` en een gewone `Insert`-entiteit. Het
blok heet `NLCS_SYM_<bestandsnaam>`; de beschrijving onthoudt het bronpad.
Een bestaand eigen blok wordt hergebruikt, een botsend vreemd blok krijgt een
teller (` (2)` en verder). De `Insert` krijgt de gekozen laag en de
schaalfactor `1000 / schaalnoemer` direct mee.

**Hoe.** `prepare_direct_symbol()` leest het DWG met `acadrust`, neemt de
model-space-entiteiten over dezelfde route als de host-DWG-import, zet de
common-velden op laag `0` en `ByBlock`, en maakt van elke
`AttributeDefinition` een `AttributeEntity` met `EntityCommon::default()` en
relatieve positie ten opzichte van het base point. De tijdelijke entiteiten
gaan via `HostApi::add_entities` in de tekening, waarna
`TableOperation::BlockCreate` (`erase_originals: true`) ze in het blok zet.
Daarna start `SymbolPlaceCommand` als `InteractiveCommand`: cursorpreview uit
dezelfde scene-strokes als het paneel, en bij een klik een `Insert` met laag,
schaal en attributen. Blokcreatie en opruimen zitten in één undo-groep
(`begin_undo_group`/`end_undo_group`). Onleesbare bestanden, geneste INSERTs
en entiteittypen die de host in een blok weigert, vallen terug op de oude
`_-INSERTFILE`-route. `Cargo.toml`/`plugin.toml`/`Cargo.lock` → 0.12.0.

**Tests.** FW13: 75/75 groen. Nieuwe tests dekken: `BlockCreate` + `Insert`
met een echt NLCS-symbool, de schaalfactor voor 1:50/1:100/1:200/1:500 en
Annotatief, het overnemen van ATTRIBs uit een echte `AttributeDefinition`,
de attribuuttransformatie in `SymbolPlaceCommand`, de S-laag bij invoegen
vanuit de objectenboom, en het ontwijken van een vreemd blok met dezelfde naam.
De bestaande tests voor de terugval met een onleesbaar bestand blijven groen.

**Aanvullend onderzoek voorbeeldtekening.** De ZIP van NLCS-voorbeeldtekeningen
(`N522-350842-41-11-01_1_Situatie-Standard.zip`) is uitgepakt en de DWG is
met `acadrust` geanalyseerd: 10 model-space-INSERTs, 366 gebruikersblokken,
geen attributen op die 10 INSERTs. De tekening gebruikt NLCS-symbolen als
blokken met hun eigen symbolenaam (bijv. `SAL-ORIENTATIE_NOORDPIJL-SO`,
`SAL-TEKENBLAD_TITELBLOK_VOLKERINFRA-SO`) en schaal 1,0. De meeste blokken
zijn xref-/importblokken; de symbolen binnen xrefs zijn niet als losse
model-space-INSERT geteld. Dit is nog geen koppellijst en er is nog geen
plugincode op gebaseerd.

**Nog niet live getest.** Of de host de `Insert` met ingebedde attributen en
de cursorpreview in een echte CAD-sessie correct toont; alle controles zijn
tegen de bron en de mockhost gedaan.


## v0.13.0 — 2026-12-18 (attributen vragen en stromingsrichting-symbolen)

**Wat.** Na het invoegpunt vraagt de directe invoegroute nu per attribuut om
een waarde. Leeg laten + Enter houdt de standaardwaarde. Constante en preset
attributen worden niet gevraagd (zelfde regel als de host-INSERT).

**Hoe.** `InteractiveCommand` heeft sinds API v27 `input_kind()` en
`on_text_input()`. `SymbolPlaceCommand` houdt na de klik `placed` bij en
schakelt naar `InteractiveInputKind::FreeText` voor elk attribuut dat
`!flags.constant && !flags.preset` is. `prompt()` toont de prompt/tag en de
standaardwaarde; `on_text_input()` zet de waarde met `AttributeEntity::set_value`;
`on_enter()` accepteert de standaard. Pas na de laatste waarde volgt
`CommitAndEnd(Insert)`. De cursorpreview stopt zolang er om waarden wordt
gevraagd.

**Waarom miste `DWA_STROMINGSRICHTING` de drie symbolen?** De objecttabel
schrijft `STROMINGSRICHTING`, de symbolen heten `STROOMRICHTING`. De naam-
matcher vergeleek tokens letterlijk, dus `STROMINGSRICHTING` matchte niet met
`STROOMRICHTING`; daarnaast werden `_LINKS` en `_RECHTS` als gewone
naamtokens behandeld, waardoor die varianten ook afvielen. In
`symbol_name_tokens()` wordt `STROMINGSRICHTING` nu genormaliseerd naar
`STROOMRICHTING` en worden `LINKS`/`RECHTS` als variantmarkering behandeld
(net als `SO`, `B` en `V`). Daardoor vindt `RI DWA STROMINGSRICHTING` alle
drie de `SRI-STROOMRICHTING*`-kandidaten. Het blijft naammatching, geen
officiële InfraCAD-koppeling. `Cargo.toml`/`plugin.toml`/`Cargo.lock` →
0.13.0.

**Tests.** FW13: 77/77 groen. Nieuwe tests: vrije tekst als attribuutwaarde
en Enter voor standaard, en de drie stromingsrichting-symbolen bij
`DWA_STROMINGSRICHTING`.

**Nog niet live getest.** Of de host in een echte CAD-sessie de vrije-tekst-
prompt toont en het getypte attribuut bewaart; de API-route is tegen bron en
mock getest.


## v0.14.0 — 2026-12-18 (officiële object-symboolkoppeling uit linked data)

**Wat.** De Symbolen-tab gebruikt nu eerst de officiële object→symboolrelatie
uit de NLCS 5.0.2 linked-data-publicatie. De relatie dekt 697 objecten, 5.588
object/symboolparen en 3.465 lokale symbool-DWG's; 676 van de 684
`S`-objecten hebben een officiële relatie. De overige 8 vallen terug op de
bestaande naamkoppeling. De officiële kandidaten komen vooraan en worden niet
door `MAX_SYMBOL_CANDIDATES` (50) afgekapt; de naamkoppeling blijft als
aanvulling/terugval bestaan.

**Hoe.** `crates/nlcs_ocs_plugin/data/object_symbolen.tsv` bevat per rij
`hoofdgroep`, `object`, `symbool` (5.588 rijen). `symbol_candidates_for_object`
leest die via `OnceLock<HashMap<...>>` uit `include_str!`, zoekt de lokale
`SymbolEntry` op naam en zet die vóór de naamkandidaten; dubbele namen worden
overgeslagen. Er is geen netwerkverzoek tijdens gebruik.

**Bron.** SPARQL-endpoint
`https://hub.laces.tech/digitalbuildingdata/nlcs/live/nlcs/versions/5_0_2/sparql`,
query `query objects` (zie `docs/opencad/OFFICIELE-SYMBOOLKOPPELING.md`), 2.907
relatierijen; symboolconcepten (3.786) uitgeklapt over 3.785
`rdfs:subClassOf`-edges en gefilterd op de lokale 3.570 DWG-stammen. Het
genereerscript staat in `tools/nlcs_object_symbolen.py`; opnieuw draaien gaf
een byte-identiek TSV-bestand.

**Tests.** FW13: 78/78 groen. Nieuwe test
`official_linked_data_maps_symbols_the_name_matcher_cannot_find` controleert
`DWA_RIOOLPUT` → `SRI-PUT_INSPECTIE-SO` + `V-SRI-PUT_INSPECTIE-SO`,
`DWA_STROMINGSRICHTING` → de drie stromingsrichting-symbolen, en de tellingen
(697 objecten, 5.588 paren, 676/684 `S`-objecten). `Cargo.toml`, `plugin.toml`
en `Cargo.lock` → 0.14.0.

**Nog niet live getest.** Of de Symbolen-tab in een echte Open CAD
Studio-sessie de nieuwe officiële kandidaten toont en de Volgende-knop bij
grote groepen (tot 310 symbolen) soepel blijft; de tests gebruiken de mockhost
en de ingebedde snapshot.


## v0.16.0 — 2026-12-18 (Vakdisciplines-tab: hoofdgroepen zelf aanvinken)

- `HOOFDGROEP_CHECKBOXES` (`lib.rs`, vast) bevat de 31 echte hoofdgroepen met
  exact dezelfde labels als de ingebedde NLCS-snapshot; `panel_def()` gebruikt
  alleen deze vaste tabel zodat de init-handshake geen snapshot parseert.
- Nieuw tabblad `Vakdisciplines` (vijfde tab, paneelbreedte 460 px) met
  `vakdiscipline_keuze`, 31 `DialogControl::Checkbox`-controls (`hg_<code>`),
  knoppen `vakdiscipline_alles` (`NLCS_VAKDISCIPLINE_ALLES`) en
  `vakdiscipline_standaard` (`NLCS_VAKDISCIPLINE_STANDAARD`), plus statusregel.
- Effectieve zichtbaarheid: `effective_discipline_list(overrides, code)` en
  `discipline_allows_with(overrides, code, hoofdgroep)`; gebruikt in
  `do_search`, `render_tree`, `render_tree_zoomed` en `render_symbol_tree`.
  `flatten_tree_for`/`flatten_symbol_tree_for` nemen nu `Option<&[String]>`.
- `PluginState.vakdiscipline_overrides: HashMap<String, Vec<String>>` en
  `WizardState.visibility_discipline_index` (los van de actieve
  `discipline_index`). Alleen afwijkingen van de standaardtabel worden bewaard;
  `Standaard` verwijdert de override.
- Opslag: `vakdisciplines.txt` naast `overrides.json` in `config_dir()`
  (`~/.config/open-nlcs-studio` of `%APPDATA%\Open-NLCS-Studio`), formaat
  `CODE<TAB>HG,HG,...` met commentaarregels; onbekende codes/hoofdgroepen en
  kapotte regels worden bij het laden genegeerd. Geladen in `CMD_LAAG`,
  bewaard na elke wijziging op het tabblad.
- `on_notification_with_host` verwerkt `vakdiscipline_keuze`,
  `hg_<code>` en de tabwissel naar tab 4, en ververst daarna de waarden en
  (als de bewerkte discipline de actieve is) de bomen. Presetknoppen lopen via
  `dispatch`.
- Tests: 83/83 groen op de FW13 (was 78), waaronder
  `vakdiscipline_checkboxes_match_every_real_hoofdgroep`,
  `vakdiscipline_override_toggle_and_default_removal`,
  `vakdiscipline_store_roundtrip`, `vakdiscipline_handlers_edit_the_selected_discipline`
  en `vakdiscipline_presets_apply_to_the_edited_discipline`.
- **Niet in een echte CAD-sessie getest**: de 31 vinkjes in het host-paneel,
  de vijf tabbladen naast elkaar bij 460 px, het direct verversen van de boom
  na een klik en het bewaren/herladen over een herstart heen.

## v0.15.0 — 2026-12-18 (AL bij elke Vakdiscipline, XX toont alles)

**Wat.** In `HOOFDGROEPEN_PER_DISCIPLINE` staat hoofdgroep `AL` nu bij alle
Vakdisciplines (`WE`, `WA`, `SB`, `GV`, `MI`, `PV`, `OI`, `CO`, `ME` en `XX`).
De lijst voor `XX` bevat nu alle 31 echte hoofdgroepen; de metarij `ZZ` blijft
verborgen zolang een expliciete lijst actief is. Daardoor is `AL-Algemeen`
niet meer alleen bij `XX` zichtbaar.

**Waarom.** De maker zag `AL` niet bij `WE` en vroeg of de zichtbare hoofdgroepen
per Vakdiscipline ergens aan te vinken zijn. De plugin heeft nog geen apart
instellingenvenster; de tabel is een vaste `const`. Daarom is de gevraagde
standaardstand nu direct aangepast.

**Blijft gelden.** `compose_layer` handhaaft nog de NLCS-regel dat discipline
`XX` alleen met hoofdgroep `AL` mag en `AL` alleen met status `X`; het filter
bepaalt alleen wat in de boom en bij zoeken verschijnt. Een AL-object onder
`WE` of een niet-AL-object onder `XX` levert bij laag maken dus nog de bestaande
foutmelding op.

**Tests.** FW13: 78/78 groen. `discipline_filter_limits_tree_and_search`
controleert nu dat `XX` alle `hoofdgroep_codes()` behalve `ZZ` toont en dat
elke discipline in de tabel `AL` bevat. `README.md` heeft een sectie
**Bijdragen** met de maker en Hermes Agent. `Cargo.toml`, `plugin.toml` en
`Cargo.lock` → 0.15.0.

**Nog niet live getest.** De bijgewerkte boom in een echte Open CAD
Studio-sessie; de tests gebruiken de ingebedde snapshot en de mockhost.

## v0.25.0 — 2026-12-20 (Vlakvulling met eigen vulkleur en `-V`-laag)

**Waarom.** De NLCS kent element `V` (Vlakvulling) en de objecttabellen
leveren per status een vulkleur (`kl_b_v`, `kl_n_v`, `kl_t_v`, `kl_v_v`).
Geen enkele NLCS 5.2-objectrij heeft elementcode `V` en de officiële
laagnaamgeving is nog open (`nl-digigo/NLCS#977`); daarom is dit een gekozen
implementatie: per object een `STATUS-DISC-HG-OBJECT-V`-laag met de
tabelvulkleur, en een keuze tussen NLCS-kleur of eigen kleur.

**Gebouwd.** `nlcs_core::properties::Vulkleur` (`Aci(u8)` of `Rgb(u8,u8,u8)`,
geparsed uit een bare ACI-index of een komma-RGB) en de vier `kl_*_v`-kolommen
per status in `NlcsObject`. De plugin heeft `CMD_VLAKVULLING_START`,
`VLAKVULLING_KLEUR_OPTIES = ["NLCS-kleur", "Eigen kleur"]`, een keuzelijst
`vlakvulling_kleur` en een `CadColorPicker` `vlakvulling_kleur_kiezer` die
alleen zichtbaar is bij Eigen kleur (API v61; waarde via een aparte
`update_panel`-aanroep). `compose_layer` forceert variant `V`; `create_layer`
zet de RGB- of ACI-kleur van de tabel (of de eigen keuze) op de `-V`-laag.
Start HATCH zet `HPNAME=SOLID` via de API of `SETVAR HPNAME SOLID` en start de
native `HATCH`. De hatch staat ByLayer; Arcering (`A`) blijft volledig apart.
Alle 4602 NLCS 5.2-objecten hebben een vulkleur en ondersteunen de modus.

**Tests.** FW13: 62 `nlcs_core` + 110 plugin-tests groen (was 61 + 106). Nieuwe
tests: WEG-vulkleuren zijn `254,254,254` (Bestaand) en `253` (Nieuw e.v.),
parser ACI/RGB, RGB `-V`-laag plus `SETVAR`+`HATCH`, ACI 253 via de API-route,
eigen kleur met palet en ByLayer-negering, en alle objecten ondersteunen V.
`cargo fmt --all` is toegepast. Versie `Cargo.toml`, `plugin.toml` en
`Cargo.lock` → 0.25.0. `api_version` blijft 66.

**Nog niet live getest.** De kleurenkiezer in een echte Open CAD Studio-sessie
(met name het tonen van het palet en de `CadColor`-waarde) en het tekenen van
de SOLID-hatch in een echte tekening.

**Open.** `nl-digigo/NLCS#977` is nog open (0 reacties); de voorgestelde
vullinglaag/relatie arcering-vulling is nog niet door DigiGo bevestigd.

## v0.28.0 — 2026-12-21 (RVV-verkeersbordenbibliotheek verwijderd: auteursrecht)

**Waarom.** `data/eigen/rvv_borden/` (zie "Eigen data-bronnen naast de
NLCS-submodule" hierboven) werd in v0.5.0 gedocumenteerd als "de eigen
AutoCAD-bibliotheek" — gekopieerd vanuit een persoonlijke instellingenmap,
dus aangenomen eigen werk. Bij nader inzien is de inhoud van
`RVV_borden.dwg` (de blokgeometrie zelf) niet eigen tekenwerk maar een
bibliotheek van een derde partij, met mogelijk auteursrecht erop. Dat
bestand stond sinds commit `0701f43` (2026-12-13) getrackt en dus al
enige tijd publiek op GitHub.

**Wat verwijderd is.** `data/eigen/rvv_borden/` in zijn geheel
(`RVV_borden.dwg`, `catalog.csv`, `README.md`), `NlcsDatabase::eigen_rvv`
en de laadlogica in `database.rs`, de RVV-specifieke moduledoc en tests in
`eigen.rs` (vervangen door generieke tests met een synthetische catalogus,
zodat het generieke `EigenSymbolTable`-mechanisme getest blijft zonder een
echt bestand nodig te hebben), en de `--symbolen`-eigen-bibliotheek-tak in
`nlcs_zoek`. **Geen gevolgen voor de echte plugin**: `eigen_rvv` was nog
niet aangesloten op `nlcs_ocs_plugin` (zie `snapshot.rs`: "Fase 3+ scope en
nog niet opgenomen") — dit was zuiver Fase-1 `nlcs_core`/`nlcs-zoek`-werk.

**Git-geschiedenis.** Een gewone verwijder-commit had het bestand uit de
huidige HEAD gehaald, maar niet uit de geschiedenis (oude commits en de
automatisch gegenereerde "Source code"-archieven van elke oude tag
`v0.2.0-fase2`/`v0.26.0`/`v0.27.0` bevatten het nog). Op expliciet verzoek
is de geschiedenis herschreven met `git filter-repo` (pad
`data/eigen/rvv_borden/RVV_borden.dwg` uit alle commits verwijderd), en zijn
de drie genoemde tags opnieuw aangemaakt op hun herschreven equivalent,
gevolgd door een force-push van `main` en de tags. Een volledige bundle van
de ongewijzigde geschiedenis is vooraf lokaal bewaard als voorzorg. Dit kan
niet garanderen dat reeds bestaande clones/forks van anderen, of
archiveringsdiensten die de publieke repository al gecrawld hadden, het
bestand ook kwijt zijn — alleen dat het canonieke `groetg/Open-NLCS-Studio`
op GitHub het na deze ronde niet meer bevat, in HEAD noch in geschiedenis.

**Vervolg.** Het `data/eigen/`-patroon zelf blijft het aangewezen mechanisme
voor een toekomstige, schone vervanging (bijv. een per-bord opgesplitste,
correct NLCS-genoemde bibliotheek) — zie de losse verkenning in deze ronde
naar het per-blok exporteren van tekens uit de oorspronkelijke bibliotheek
met `acadrust` (lezen + schrijven van losse DWG's werkt), nog niet
afgerond/gecommit.

## NLCS.SHX ontbreekt bij openen — 2026-12-22 (onderzoek, geen codewijziging)

Testgebruiker Sem meldde (`groetg/Open-NLCS-Studio#1`) dat Open CAD Studio
bij het openen van een tekening klaagt dat `NLCS.SHX` ontbreekt. Uitgezocht
en bevestigd: dit is een **upstream data-gat bij `nl-digigo/NLCS`**, geen
bug in deze plugin — `fn nlcs_linetype_source` (regel ~3186) documenteerde
het ontbreken van dit bestand al, maar nu met het volledige bewijs erbij.

De `.lin`-bron die we meesturen (`NLCS-concept-5-2_linetypes.lin`, van de
`acceptance`-branch die `data/nlcs` volgt) gebruikt complexe lijntypes die
kleine vormpjes bij naam ophalen uit `NLCS.SHX`. Die branch publiceert zelf
nog geen gecompileerde `NLCS.SHX` die bij de 5.2-vormen past. Op
`nl-digigo/NLCS`'s `main`-branch bestaat wél een `NLCS.SHX`
(`lijntypes/autocad/`), maar die hoort bij de oudere, inmiddels vervangen
NLCS 5.0-standaard (`NLCS-5.0.lin` aldaar). Vergelijking van de 64
vormnamen die onze 5.2-lijntypes gebruiken tegen de leesbare 5.0-bron
(`NLCS.SHP`) laat zien dat **21 vormen** — waaronder de veelgebruikte `ZZ`,
`SLOOP`, en de hele `GELEIDERAIL-`/`VLP-`-families — in die oudere
`NLCS.shx` niet bestaan. Dat bestand alsnog meesturen zou dus geen echte
fix zijn: het zou voor zo'n derde van de complexe 5.2-lijntypes stilletjes
verkeerde of ontbrekende vormen tekenen in plaats van de huidige eerlijke
"bestand ontbreekt"-melding.

**Besluit**: geen codewijziging — het risico van stilletjes verkeerde
geometrie weegt zwaarder dan de cosmetische melding (de lijntypestreep zelf,
kleur en laag tekenen gewoon goed; alleen de kleine ingebouwde vormpjes
ontbreken). Antwoord teruggekoppeld aan Sem op de issue; het structurele
vervolg (nl-digigo zelf vragen een bijpassende 5.2-`NLCS.SHX` te
publiceren) staat nog open.

## Objectenboom per modus als popup — 2026-12-22 (issue #5262, API v79)

**Waarom.** De permanente boom (één `ListBox` id `"boom"`, hoogte 220,
altijd zichtbaar op de "NLCS-objecten"-pagina) kostte veel verticale ruimte
terwijl de panel-breedte ernaast leeg bleef. Issue
`HakanSeven12/OpenCADStudio#5262` (aangevraagd 2026-12-19, zelf gesloten
door de maintainer op 2026-12-19 in commit `2ab1bc9`) voegde precies de
benodigde API toe: `DialogControl::Popup` (plugin-API v79, wire-tag 30),
geciteerd tegen de gepinde bron (`crates/ocs_plugin_api/src/dialog.rs`
r.585-605, in onze pin `a9f1cba`/API 81): `Popup { id, controls, width }`
waarvan `controls[0]` de trigger is ("Clicking it opens or closes the
popup; its own action does not reach the plugin" — letterlijk uit de
maintainer's oplossingscommentaar bij #5262) en de rest in de popup toont;
de popup-waarde is `DialogValue::Bool` (open/dicht), openen/dichten
rapporteert `"change"`, en een `Bool`-update op de popup-id opent/sluit
hem programmatisch. De InfraCAD-flow uit het issue: "clicking an element
opens a popup containing its own tree".

**Gebouwd** (alles in `crates/nlcs_ocs_plugin/src/lib.rs`). Id-schema,
afgeleid van `DrawMode::button_id()`: popup `popup_teken_<mode>`, boom
`boom_teken_<mode>`, checkbox `toon_niet_passend_teken_<mode>` (ids moeten
paneel-breed uniek zijn; `DrawMode::tree_id()/toon_id()/popup_id()` en de
terugmappers `from_tree_id/from_toon_id/from_popup_id` centraliseren dat).
`mode_column()` bouwt per modus één Popup met als trigger de oude knopvorm
(glyph+label, `MODE_BUTTON_WIDTH`, links, `action: None`, altijd Normal) en
als inhoud de boom-ListBox (zelfde vorm als de oude `"boom"`, hoogte 220)
plus de (n.v.t.)-checkbox; popupbreedte `BOOM_POPUP_WIDTH = 320` (API-default
240, maar lange Nederlandse objectlabels). Modus-activatie verhuisde van de
knop-actie naar het popup-open-event: `on_notification_with_host` roept bij
`Bool(true)` op een `popup_*`-id `activate_draw_mode` aan (de oude
`CMD_TEKEN_*`-dispatch-arms bestaan nog, want de lintgroep "Tekenen"
registreert die commando's nog — de ribbon is bewust geen onderdeel van
deze herstructurering). Na een echte keuze (leaf of compleet object, niet
een hoofdgroep-rij) stuurt de boom-afhandeling `Bool(false)` naar de
popup-id zodat hij dichtklapt. `render_tree`/`render_tree_zoomed` kregen een
`mode`-parameter voor het juiste `boom_<mode>`-doel; call-sites zonder
eigen modus-context (CMD_LAAG-heropen, tabwissel, discipline/weergave-wissel)
renderen alleen nog bij een actieve modus en slaan anders over — een popup
herrendert bij het openen toch altijd vers, dus een render zonder zichtbaar
doel is verspilling. `update_panel_preview` verloor de `"boom"`/`"toon_
niet_passend"`-Visible-entries en de twaalf-knoppen-wissel; `boom_page()`
verloor de boom en checkbox zelf. `show_unsupported` en `tree_expanded`
bleven bewust één gedeelde state (filter per boom-open, uitklapstatus is een
eigenschap van de boom zelf).

**Afgestemde gevolgen.** De modusknop toont geen blijvend "actief"-uiterlijk
meer: een Popup-trigger kan zijn stijl niet via een waarde-update wisselen
(`DialogValue` kent geen Style-variant), dus het normaal/`_actief`-
knoppenpaar is vervallen; het `modus_compact`-label is de enige doorlopende
modus-aanwijzing gebleven.

**Tests.** 123/123 groen. `select_tree_row` kreeg een `mode`-parameter,
nieuwe helpers `open_mode_popup` (popup-open-event) en
`browse_tree_without_mode` (de enige overgebleven modus-loze browse-flow:
de Geometrie-popup na een gestarte one-shot, want dan is `active_mode`
alweer `None` en toont die popup de volledige ongefilterde boom). Alle
panel-flow-tests schakelden over van `dispatch(CMD_TEKEN_*)` naar het
popup-open-event (op één na: `teken_button_starts_the_native_command...`
dekt nu bewust het resterende lint/dispatch-pad). De zichtbaarheids-wissel-
asserts (normaal/`_actief`) zijn verwijderd: het mechanisme dat ze testte
bestaat niet meer. `mode_then_tree_pick...` assert nu ook de popup-sluit
(`Bool(false)` op de popup-id); de twee zoom-tests
(`switching_back_to_the_tree_tab...`/`reopening_the_panel...`) zijn
herwerkt naar een actieve modus, want zonder modus bestaat geen
render-doel meer.

**Edge-cases die bewust zo zijn gelaten.** (1) Een modus-popup openen
terwijl een ándere modus nog actief was: de laatst-geopende modus wint
(`activate_draw_mode` overschrijft `active_mode`), geen extra reset —
spiegel van hoe de oude knop-flow ook overschreef. (2) Popup dichtklikken
zonder keuze (Escape/buiten klik, `Bool(false)`): geen reset van
`active_mode`, precies zoals de oude flow niet resette bij wegnavigeren.
(3) De Geometrie-popup openen met een al-geschikt object start de
one-shot meteen en laat de popup open met de ongefilterde boom — gedrag
dat de knop vroeger ook al had, maar nu zichtbaar blijft staan tot de
gebruiker hem sluit; geen "blijvend open"-variant gewenst.

**Nog niet live getest.** Het popup-gedrag in een echte Open CAD Studio
v2026.52-sessie (ankerpositie onder/boven de trigger, thema-weergave,
Escape/buiten-klik sluiten, en of de host een geopende popup-ListBox
bovenaan of op de geselecteerde rij start).

## Zoeken per popup, tabbladen verwijderd, tandwiel-instellingenknop — 2026-12-22 (vijfde ronde)

**Waarom.** De gebruiker, na de pop-upronde: "Voordat ik de
uitklapmenu-boomstructuur echt vaarwel zeg wil ik nog 1 variant zien", met
per punt concrete wensen. De oude losse "Zoeken"-pagina voelde kapot ("ik
type kantopsluiting en hij kiest gewoon de hoofdcode": `do_search` zette
`selected_index: 0` op een ándere lijst dan de boom die open stond, en de
alfabetisch eerste match is vaak de generieke hoofdcode); de tabbladen
"NLCS-objecten"/"Zoeken"/"Bibliotheek" waren zonder die pagina's
structuurloos; "Instellingen ▸" was een brede tekstknop; "Maatvoering"
brak af op de modusknoppen.

**Gebouwd** (alles in `crates/nlcs_ocs_plugin/src/lib.rs`).

1. *Zoeken per popup.* Elke van de zes popups kreeg zijn eigen
   "Zoek object"-veld `zoek_teken_<mode>` (als vierde id-afleiding naast
   `tree_id`/`toon_id`/`popup_id`; mappers `DrawMode::zoek_id()`/
   `from_zoek_id`), boven de boom-ListBox. Het veld filtert LIVE (elke
   typslag is een `Text`-"change", hetzelfde event-patroon als
   "substatus"; bewust géén aparte Zoek/Wis-knoppen meer — de opdracht
   liet dat open en live filteren is de gebruikelijkere werking die ook
   meteen het "op een knop moeten klikken" oplost). `flatten_tree_for_mode`
   kreeg een `needle: Option<&str>`-parameter: zelfde matching als
   `NlcsObjectTree::search` (case-insensitive substring op `omschrijving`,
   gecheckt tegen `crates/nlcs_core/src/object.rs:212-218`), zichtbaar is
   een rij als hij zelf matcht óf naar een matchende afstammeling leidt
   (`tree_subtree_matches`, hetzelfde subtree-patroon als het bestaande
   discipline-filter), en een tak met match geldt als open
   (`needle_opens_children` in `push_tree_node`, zonder de permanente
   `tree_expanded`-set aan te raken). Het filter combineert per EN met het
   bestaande per-modus-filter. State: `tree_search_by_mode: Vec<String>`
   (6 slots, geïndexeerd met `DrawMode::index()`, naast
   `last_object_by_mode`) — per modus i.p.v. gedeeld, anders zou het
   zoekwoord van popup A de boom van popup B filteren terwijl diens veld
   leeg lijkt. `render_tree` leest het woord van de gerenderde modus;
   `render_tree_zoomed` past het bewust NIET toe (de zoom is de korte
   padweergave ná een keuze). Leeg-resultaattekst:
   `(geen objecten voor '<woord>')`.

2. *Tabbladen verwijderd.* `zoeken_page` (de "object"-Choice),
   `bibliotheek_page` (symbool_info/zoek/zoeken/lijst/invoegen),
   `tab_button_row`, `TABS`, `CMD_TAB_OBJECTEN/ZOEKEN/BIBLIOTHEEK`,
   `CMD_ZOEKEN`, `CMD_ZOEK_WIS`, `CMD_SYMBOOL_ZOEKEN`,
   `CMD_SYMBOOL_INVOEGEN`, `activate_tab`, `do_search`, `refresh_symbols`,
   `filter_symbol_entries`, `MAX_SYMBOL_RESULTS` en de state-velden
   `tab_keuze`/`search_text`/`symbol_search_text`/`symbol_shown`/
   `symbol_index` zijn weg. `update_panel_preview` gt de sub-UI's nu puur
   op `active_mode` (er is nog maar één inhoudspagina); de lint-"Zoek
   object"-tool (richtte zich op `CMD_ZOEKEN`) is mee verwijderd. De
   stale-variant-garantie die de `("object","change")`-arm droeg leeft
   voort in `pick_object_from_tree`/`select_object_for_restore` (die
   recomputen direct); `select_object_for_restore` verloor daarmee zijn
   `host`-parameter (de "object"-Choice-update was het enige dat ermee
   gepusht werd).

3. *Vrijwillig functieverlies, uitdrukkelijk geaccepteerd door de
   gebruiker:* de vrije, object-ONAFHANKELIJKE zoektocht over alle
   geïnstalleerde symboolbestanden (ook symbolen zonder NLCS-object-
   koppeling en de `eigen`-map) is met de Bibliotheek-pagina verdwenen.
   Het object-gebonden pad (boom → S-object → kandidaten →
   CMD_SYMBOOL_OBJECT_INVOEGEN) dekt de NLCS-gebonden invoeging volledig;
   wie een niet-NLCS DWG wil invoegen gebruikt de host's eigen
   block/insert-functionaliteit.

4. *Layout.* `auto_layer` ("Aut. meesturen") en `drawing_units`
   ("Drawing units") verhuisden van de onderkant van de linkerkolom naar
   de vaste-plek-groep in de middenkolom (zelfde ids/labels/defaults;
   alleen hun plek in de paneelboom). De linkerkolom houdt Status, Sub en
   de zes moduspopups over. "Instellingen ▸" (tekstknop) werd een
   `DialogControl::ImageButton` met zelfgetekende tandwiel-SVG
   (`instellingen_tandwiel_svg`: ring + 8 tandjes + middelgat, stijl en
   #03C001-kleur van de zes lint-iconen), `label: None`,
   `INSTELLINGEN_KNOP_HOOGTE = 28`, zelfde id `instellingen_open` en
   zelfde action `CMD_INSTELLINGEN`. Inbedding: als enige control in een
   eigen `Column` met `align_h: Some(Right)` bovenin de middenkolom — het
   advies uit de opdracht, NA controle tegen de echte host-rendercode:
   `ImageButton` heeft geen width-veld (dialog.rs:435-444) en de host
   tekent hem als `button` rond `svg_image`, dat de SVG `width(Fill)`
   geeft (ocs_ui/src/ui/window/plugin_dialog/form_view.rs:1588-1600 en
   plugin_panel.rs:1224-1242) — de knop kan dus breder uitvallen dan
   28px en geen enkele `DialogControl`-container biedt een vaste breedte
   (behalve `Popup`'s `width` en `Sketch`). Verzachting: de SVG zelf
   draagt `preserveAspectRatio="xMidYMid meet"`, dus het tandwiel blijft
   een 24x24-vierkantje binnen een eventueel bredere klik-regio. Of de
   host de knopkolom smal of vol-breed maakt moet in een echte sessie
   worden nagekeken (zelfde onzekerheid die de opdracht vooraf benoemde).
   `modus_compact` staat rechts uitgelijnd direct onder het tandwiel; de
   paneeltitel werd `NLCS laag kiezen — v<x> (NLCS 5.2)` en
   `modus_compact_text` verloor de `{NLCS_DATA_VERSIE} — `-prefix (de
   geen-modus-tak is leeg, de modus-takken zijn `Modus: <naam>`). Tussen
   de kolommen-Row en de Eigenschappen-balk staat sindsdien een
   expliciete marge-`Label` `eigenschappen_marge` (punt 3 van de
   opdracht: de balk kreeg met de kortere kolommen vanzelf minder lucht).
   `MODE_BUTTON_WIDTH` ging van 100 naar 135 (binnen het gevraagde
   130-140) zodat "↔ Maatvoering" op één regel past.

5. *`V-`-prefix-symboolconventie — onderzoek vóór bouwen, geciteerd.*
   De opdracht vermoedde al dat de kandidaatlogica dit dekt; gecheckt
   en bevestigd, met drie verrassingen: (a) de geïnstalleerde
   SKL-bibliotheek telt exact 114 `V-`-bestanden, elk met exacte
   naamgenoot zonder prefix, en geen enkele `N-`/`B-`/`T-`/`R-`/`X-`-
   variant (met de hand nageteld, `ls ~/.config/open-nlcs-studio/
   symbolen/nlcs/SKL/`: 228 DWG's) — maar over de HÉLE symbolenmap
   (5909 bestanden, 21 bibliotheken) zijn er 1896 `V-`-bestanden
   (1892 gepaard; 4 ongepaard: SMO/V-SMO-BODEM_PEILBUIS_*FILTER_DERDEN)
   én honderden `B-`/`T-`-varianten (SGR-bomen T-, SVH/SIW/SRI/SVW/SOV
   B-) — de "geen andere prefixes"-bewering gold alléén SKL. (b) De
   embedded linked-data-TSV (`data/object_symbolen.tsv`, 78.882 regels)
   koppelt beide helften expliciet per object (FC/PAAL_BETON →
   `SFC-PAAL_BETON_PREFAB_01-SO` ÉN `V-SFC-PAAL_BETON_PREFAB_01-SO`;
   21.638 `V-`-regels, 13.096 `B-`-regels), dus de officiële route vindt
   ze zonder op naam-matching te hoeven leunen. (c) Geen enkel object
   heeft alléén geprefixte namen (geen enkel object wordt door het
   statusfilter kandidaat-loos), dus het boom-zichtbaarheidscriterium
   hoefde NIET te veranderen. De regel zelf bestond al volledig:
   `symbol_status_prefix` (herkent `B-`/`V-`/`T-`/`R-`-prefixen),
   `prefix_for_status` en `filter_symbol_candidates_by_status`
   (V/B/T/R: kies de eigen helft indien aanwezig, anders val terug op
   ongeprefixte; N en X: alleen ongeprefixte, dus `V-` expliciet
   uitgesloten). `symbol_name_tokens(is_symbol=true)` dropt "B"/"V" als
   marker-token (lib.rs, de `is_marker`-lijst), zodat de naam-matching-
   fallback beide helften vindt en het statusfilter daarna de juiste
   kiest — geen valse voorkeur. `refresh_symbol_candidates_for_selected`
   loopt via `selected_status_code`, dus op Vervallen toont de
   symboolvoorbeeld/-keuze al de V-helft. Nieuwe tests tegen de échte
   data: `official_v_prefixed_pairs_follow_the_selected_status` (TSV-
   koppeling + N/V/B-keuze) en `vervallen_status_kiest_de_v_variant_in_
   de_candidatenketen` (status-index → `selected_status_code` →
   kandidatenketen).

**Tests.** 124/124 groen (`nix develop -c cargo test --workspace`),
clippy `-D warnings` schoon. Herschreven:
`search_finds_objects_regardless_of_their_hoofdgroep` werd
`popup_zoekveld_filtert_de_boom_live_op_omschrijving` (notification-flow,
matches in de boom zelf, leegmaken herstelt, geen lekkage tussen popups);
`discipline_filter_limits_tree_and_search` gebruikt het zoekveld i.p.v.
CMD_ZOEKEN; de layout-test pinnt de nieuwe middenkolom (tandwiel-kolom,
leeg modus_compact, vaste-plek-groep mét auto_layer/drawing_units,
geen tab-/zoek-/bibliotheek-controls, marge-label);
`switching_back_to_the_tree_tab_zooms...` werd
`zoomed_tree_returns_to_full_tree_after_a_row_click` (de zoom-trigger is
nu CMD_LAAG-heropen, de tab bestaat niet); de drie bibliotheek-invoeg-
tests en de zeven direct-insert-tests lopen via het object-pad
(`select_real_symbol` zet BEBOUWING_ENTREE + kandidaat;
`inserting_a_symbol_runs_insertfile...` verviel als duplicaat van
`inserting_from_the_symbol_tab...` — beide paden gaven identieke
asserts); `picking_a_different_object...` bewijst de stale-variant-garantie
via `pick_object_from_tree`. `direct_symbol_insert_creates_block...`
pinnt dat de blok-prototype-entiteiten op "0" blijven (bewust, ByBlock-
vriendelijk) terwijl de Insert de S-laag draagt.

**Nog niet live getest.** De werkelijke breedte van het tandwiel-`ImageButton`
in een echte host (Fill-gedrag van `svg_image` maakt een bredere
klik-regio waarschijnlijk; het tandwiel zelf blijft vierkant dankzij
`preserveAspectRatio`), de per-keystroke-`Text`-change-timing van de
host's invoervelden (de plugin reageert per "change" zoals die komt), en
of `MODE_BUTTON_WIDTH = 135` "↔ Maatvoering" in de echte host op één regel
houdt.

## Terug naar een permanente boom, grijze n.v.t.-rijen, icoonknoppen — 2026-12-24 (zevende ronde, v0.31.0)

**Waarom.** De gebruiker leverde een schets (wireframe) in van hoe het
paneel eruit moet zien, en die draaide de popup-architectuur van de
vijfde/zesde ronde grotendeels terug. Letterlijke citaten: "als het
goed is kun je nu in de objectenboom zaken grijs maken die geen objecten
bevatten, dan hoeven we niet meer n.v.t. toe te passen" (de
(n.v.t.)-checkbox + tekstsuffix moesten wijken voor per-rij grijs), en
"ik wil ook niet meer dat als je dubbelklikt de rest van de boom uit
gaat, als het goed is blijft de geselecteerde object altijd in beeld
ook als de tool in een anders schermpje komt" (de boom verdween omdat
hij in een Popup woonde die na een keuze sloot). Verder vroeg de schets:
één permanente boom met scrollbar, de modusknoppen als simpele
schakelaars erboven, een zoekveld bovenin, instellingen als venster MET
TABBLADEN (met daarin de eenheden), en in de Eigenschappen-balk een
ACTIEF-schakelaar (aan=groen/uit=rood) plus twee knoppen "pipet" en
"match properties". De afbakening voor die laatste twee is uitdrukkelijk
met de gebruiker afgestemd: deze ronde bouwt ALLEEN twee uitgeschakelde
placeholder-icoonknoppen; de echte functionaliteit (tekening lezen/
schrijven, interactieve pick via `HostApi::selection()`/`entities_batch()`
/`update_entity`/`start_interactive`) komt in een latere, aparte ronde.

**Over de zesde ronde.** Die is nooit gecommit en kreeg daardoor ook
geen eigen sectie hier; zijn wijzigingen reizen mee met deze commit.
Blijvend: "één klik navigeert, dubbelklik kiest" (per rij), de
symboolkandidaten als directe ListBox (`symbool_kandidaten`), en de
per-modus voorbeeld-Sketches die de Eigenschappen-balk op vaste hoogte
houden. Teruggedraaid met de popups zelf: de zes boom-ListBoxen
`boom_<mode>` met eigen zoekveld en (n.v.t.)-checkbox, en de popup-open-
gebeurtenis als modus-activatiepad.

**Drie expliciet benoemde API-grenzen** (alle drie nagekeken tegen de
gepine bron, `~/.cargo/git/checkouts/opencadstudio-ecea3a436bea2706/
a9f1cba/crates/ocs_plugin_api/src/dialog.rs` en `ocs_ui`):

1. **Geen enkel control kan zijn eigen SVG/stijl na aanmaak dynamisch
   wijzigen.** `DialogValue` heeft `Enabled`/`Visible`/`ChoiceOptions`/
   `Sketch`, maar géén Svg- of Style-variant. Gevolgen in deze ronde:
   de "actieve modus"-indicator is weer het oude trucje van vóór de
   popup-ronde — twéé overlappende ImageButtons per modus
   (`teken_<mode>` + `teken_<mode>_actief`, de actieve met een groen
   achtergrondvlak in zijn SVG), omgeruild met `DialogValue::Visible`;
   de host slaat verborgen controls over, dus het paar blijft in zijn
   eigen slot (interleaved binnen één Column, precies als de oude
   normaal/Primary-paren). En de "ACTIEF aan=groen/uit=rood"-schakelaar
   is de bestaande `auto_layer`-checkbox (zelfde id/semantiek) met een
   `Sketch`-stipje ernaast — een `Sketch` is het énige control dat zijn
   inhoud live kan vervangen (`DialogValue::Sketch`). Nog een
   subgrens, gevonden tegen `ocs_ui/src/ui/window/plugin_dialog/
   sketch.rs:139-148`: de host tekent elke niet-tekst-Sketch-mark als
   1px-CONTOUR (`frame.stroke ... with_width(1.0)`), nooit gevuld — dus
   het "gevulde" stipje is geëmuleerd met concentrische ringen
   (`actief_stip_items`). Beide bewuste benaderingen moeten op een
   echte screenshot gecontroleerd worden.
2. **Geen Enter-toets-event.** Een `Text`-control meldt alleen
   "change" per bewerking — een letterlijke "Enter loopt de treffers
   één voor één door" bestaat niet. Benadering (met codecommentaar bij
   `boom_page`): (a) bij elke zoekwoordwijziging krijgt de EERSTE
   treffer automatisch focus (`eerste_zoek_treffer`, hergebruikt via
   het bestaande `focus_id`-mechanisme van `render_tree`), en (b) de
   knop "Volgende" (`CMD_ZOEK_VOLGENDE`) springt naar de eerstvolgende
   treffer ná de huidige focus, cyclisch terug naar de eerste
   (`volgende_zoek_treffer`, leest de huidige weergave uit
   `tree_node_ids`).
3. **Geen gegarandeerd gelijke icoonbreedte.** `ImageButton` heeft geen
   width-veld en rekt uit over zijn container (al eerder vastgesteld
   tegen `ocs_ui`). Zes gelijke iconen naast elkaar is zonder echte
   host onzeker; zelfde workaround als het tandwiel: elke knop in zijn
   eigen kleine `Column`, de zes kolommen in één `Row`
   (`mode_column`). Op een echte host-screenshot controleren; de
   fallback is het oude label-plus-glyph-ontwerp.

**Grijze rijen i.p.v. (n.v.t.)** — het nieuwe kernmechanisme. API v78
(al in onze pin v81): een rij van een ListBox is uit te schakelen via
`list_row_id(&list, row)` (format `"{list}#{row}"`) als sleutel van een
`DialogValue::Enabled`-update, óf via het `disabled`-veld van de def.
Belangrijk detail uit de doc: "A row's id follows its index" — de
index-sleutels schuiven mee zodra de rijen van volgorde/antal
veranderen (in-/uitklappen, zoeken, mode-wissel), dus stuurt
`tree_row_enabled_values` bij ELKE her-render Enabled-entries voor
ALLE zichtbare rij-indices mee (never alleen de gewijzigde: een
vergeten Enabled(true) blijft als grijs-stand hangen). De grijs-criteria
zelf vallen precies samen met het bestaande `tree_subtree_supported`
(self-OF-afstammeling ondersteund): een blad zonder de variant is
uitgeschakeld, een ouder waar de HELE subtree niets ondersteunt ook,
en een ouder met minstens één ondersteunde afstammeling NOOIT
(doorklikbaar naar het bruikbare kind). Daarmee zijn vervallen:
`WizardState::show_unsupported`, de zes
`toon_niet_passend_<mode>`-checkboxen (+ zes tooltips), en
`tree_row_suffix` (" (n.v.t.)"); `tree_row_visible` filtert nu
alléén nog op het zoekwoord. De disabled-rij clicked niet en rapporteert
niets (API-doc), dus één-klik-navigatie en de dubbelklik-keuze hebben er
geen extra bewaking voor nodig.

**Permanente boom, één gedeeld zoekveld.** `BOOM_ID = "boom"` is het
enige boom-id weer (de per-modus-ids `boom_<mode>`/`zoek_<mode>`/
`popup_<mode>` en hun `from_*`-mappers zijn weg); `tree_search_by_mode`
(6 slots) werd één gedeeld `tree_search`-veld. De boom woont weer
BOVENAAN in `boom_page` (icoonknoppenrij → zoekrij → ListBox met
`BOOM_TREE_HEIGHT` = 360, de host-clamp-maximum; `BOOM_POPUP_WIDTH` is
met zijn reden — popup-breedte — verdwenen). De sub-UI's schoven één
plek op en zijn inhoudelijk ongewijzigd. De modusknoppen zijn verhuisd
van de linkerkolom naar direct boven de boom ("de modusknoppen als
simpele schakelaars erboven"); de linkerkolom houdt Status+Sub over.
De dubbelklik stuurt GEEN `Bool(false)` meer (er is geen popup) — de
boom blijft staan, en zijn scroll-/inklap-staat blijft bewaard omdat er
geen volledige her-registratie van het paneel plaatsvindt (CMD_LAAG
herrendert de bestaande ListBox met focus/herken, zoals hij altijd al
deed).

**Modusknoppen als iconen.** Zes zelfgetekende inline SVG's
(`DrawMode::icoon_markup`, 24x24, stroke-based, in de stijl van
`instellingen_tandwiel_svg`; let op `r##`-scheidingstekens want de
markup bevat `="#..."`-sequenties waarin een `r#"..."#` voortijdig
eindigt): pline-zigzag met knooppuntjes, blokje met invoegpuntkruis,
hatch-kader met diagonalen, hetzelfde kader met grijze SOLID-vulling,
maatlijn met pijlen en uitlijningslijnen, en een "A"-glyph. Elke knop
stuurt zijn bestaande `CMD_TEKEN_*` (`DrawMode::command_id()`,
teruggehaald zoals hij vóór de popup-ronde bestond) — de dispatch-arms
en de lintgroep "Tekenen" zijn ongewijzigd. Hover-tooltip per knop-id =
`mode.tooltip()`, die al met de knop-titel ("Geometrie", ...) BEGINT,
dus de gevraagde "titel bij hover" staat er letterlijk vooraan; de
`_actief`-varianten krijgen dezelfde tekst (het paar deelt één plek).

**Instellingen met tabbladen.** `instellingen_dialog_def` bevat nu een
echt `DialogControl::Tabs` (API v57, al in de pin): "Vakdisciplines"
(de ongewijzigde oude inhoud, nu `instellingen_vakdisciplines_tab`) en
"Eenheden" (`instellingen_eenheden_tab`) met daarin de `drawing_units`-
Choice, VERHUISD uit de vaste-plek-groep van de middenkolom — zelfde
id/opties/`apply_drawing_units`-logica, alleen een nieuwe plek. Per de
Tabs-doc blijven alle pagina-controls deel van het formulie
("whichever tab shows"), dus de `__event_value__`-routering in
`on_notification_with_host` blijft staan; de dialoog-tak routeert een
`drawing_units`-"change" nu naar `apply_drawing_units` plus de
Tekst/Maatvoering-preview-verversingen (spiegel van de oude PANEL_ID-
afhandeling). `vakdiscipline_full_values` spiegelt de eenheden-keuze
mee naar de open dialoog (zelfde "stale dropdown"-principe), en CMD_LAAG
zet alléén nog de interne state (hij duwde de ChoiceOptions voorheen
naar het hoofdpaneel). Een derde tab is bewust nog niet gebouwd; de
`labels`/`pages`-lijsten zijn de enige plek om er later één aan toe te
voegen.

**Eigenschappen-balk.** Rij 4: de ACTIEF-schakelaar (de bestaande
`auto_layer`-checkbox, label nu "ACTIEF", default aan) met het
`Sketch`-stipje in DEZELFDE `Row` — de eerdere kleurvlakjes-poging uit
de derde ronde ging dát mis (los van zijn label, zie
`left_column`'s geschiedenis). Daarnaast de twee placeholder-knoppen
"pipet" (`pipet_svg`) en "match properties" (`match_svg`), beide
zichtbaar maar uitgeschakeld via `.with_disabled` (zelfde patroon als
"resultaat" e.d.) en met een "Binnenkort: ..."-tooltip; `action: None`,
nul logica erachter.

**Tests.** 135 groen in `nlcs_ocs_plugin` (61 in de rest van de
workspace), clippy `-D warnings` schoon. Aangepast aan de nieuwe
structuur: de boom-test-helpers (`select_tree_row`/
`double_click_tree_row`) verloren hun `mode`-parameter en leveren af op
"boom"; `open_mode_popup` werd `klik_modusknop` (echte dispatch van het
CMD_TEKEN_*-commando, zoals de host een knop-klik aflevert);
`popup_zoekveld_filtert...` werd `zoekveld_filtert_de_bomen_live...`
(gedeeld veld, focus-op-eerste-treffer, woord blijft over moduswissels
staan i.p.v. de oude per-popup-lekkage-check);
`active_mode_hides_unsuitable_rows...` werd
`active_mode_grijst_ongeschikte_rijen...` (per-rij Enabled via
list_row_id, geen verbergen, geen (n.v.t.), alles weer klikbaar na de
one-shot); `mode_buttons_are_a_left_aligned...` en de layout-test
pinnen de icoonknoppenparen, de zoekrij, de permanente boom, de
ACTIEF-rij met de groene stip en de twee disabled placeholders;
`drawing_units_control_defaults_to_meters` leest de Tabs uit het
instellingenscherm; de dubbelklik-tests missen de popup-sluitings-
asserts en pinnen juist dat GEEN `Bool(false)` meer wordt gestuurd.
Nieuw: `zoek_volgende_knop_stapt_cyclisch_door_de_treffers`,
`drawing_units_uit_het_instellingenscherm_zet_insunits` en
`actief_schakelaar_wisselt_het_kleurstipje_van_groen_naar_rood`.

**Nog niet live getest.** (1) Of zes ImageButtons in zes smalle
Columns op de echte host inderdaad gelijke, niet-uitgerekte breedtes
krijgen (API-grens 3 hierboven). (2) Of het concentrische-ringenstipje
op 16px als "massaal" leest, en of de groene actieve-icoonvariant
voldoende afsteekt (API-grens 1). (3) De echte host-vorm van
`DialogControl::Tabs` in een modaal plugin-dialoogvenster (de API-doc
belooft dat alleen de geselecteerde pagina toont; de pin heeft de
decoder, maar het paneel is hier nooit mee gerenderd). (4) De per-keystroke
timing van het gedeelde zoekveld op de echte host, net als bij de
vijfde ronde. (5) Of een disabled boomrij op de echte host zich inderdaad
zo gedraagt als de API-doc belooft (grijs, geen selectie, geen
melding) — de RecordingHost kan dat gedrag niet nabootsen.

## Boomgebaren en tekenknoppen — 2026-12-24 (negende en tiende ronde, v0.31.0)

**Rechtermuisknop kan niet.** Gevraagd was "rechtermuis op een object
betekent selecteren". Gecheckt tegen de gepinde host
(`ocs_ui/src/ui/window/plugin_panel.rs`, de `ListBox`-arm): een rij is een
`button` met alleen `on_press`, en `dialog.rs` documenteert alleen
`"change"` en `"double_click"`. `on_context_menu` (API v53) geldt voor
entiteiten in de tekening, niet voor paneelrijen. Aangevraagd als
HakanSeven12/OpenCADStudio#5762.

**Tiende ronde.** Eerst koos één klik; dezelfde dag draaide de gebruiker dat
om: één klik klapt open/dicht, dubbelklik kiest. De eerste klik van een
dubbelklik kan een open tak dichtklappen, dus de dubbelklik zet hem weer
open. Los op het driehoekje klikken kan niet: de host meldt niet waar op de
rij geklikt is.

**Gevolgen.** Kiezen maakt geen laag; dat doen de tekenknoppen. Een
ouder-rij die de actieve modus zelf niet kan tekenen wordt niet gekozen en
geeft een melding. `render_tree_zoomed`/`tree_zoomed` (v0.9.1)
zijn verwijderd; prijs: verbergt de host het paneel, dan kan de lijst weer
bovenaan beginnen, want er is geen scroll-API.

**Tekenknoppen.** `GEOMETRIE_KNOPPEN`; iconen zijn ongewijzigde kopieën uit
de gepinde OCS-bron (`assets/icons/`, GPL-3.0-or-later) in
`assets/icons/ocs/`. Nog niet op een echte host bekeken.

**Tests raakten echte gebruikersdata.**
`vakdiscipline_preset_knoppen_verversen_de_open_dialoog` schreef
`WE = alles` naar het echte `vakdisciplines.txt`, en
`maatvoering_toont_objecten_...` slaagde alleen dankzij dat bestand.
`settings_dir()` wijst onder `cfg(test)` nu naar een tijdelijke map per
thread.

## Paneelhoogte — 2026-12-24 (elfde ronde, v0.31.0)

Screenshots van de gebruiker (schaal 1,25): 812 logische pixels zichtbaar,
156 te weinig in Geometrie. Het gat van 80 px boven Eigenschappen kwam van
zes `Row`s van andere modi plus een marge-label. Een `Row` heeft geen id, kan
dus niet verborgen worden en kost ook leeg 8 px tussenruimte (host-`spacing`).

- Die rijen zitten nu per modus in een `Fields`-groep zonder titel
  (`vlakvulling_groep`, `maatvoering_groep`, `tekst_groep`): die heeft wel een id.
- Boom 360 -> 292, label "Object" weg, modus-iconen 30 -> 24, pipet/match 30 -> 18.
- Voorbeelden gehalveerd; die van Tekst en Maatvoering zijn verwijderd.
- `geometrie_info`/`geometrie_preview` verwijderd: hun waarde overschreef
  `Visible(true)` in dezelfde update-map, dus ze bleven onzichtbaar na één
  keer verbergen. Zichtbaar zouden ze 232 px kosten.
- Dezelfde fout trof de Vlakvulling-controls; hun waarden gaan nu in een
  aparte `update_panel`.

De andere modi zijn hoger dan Geometrie en scrollen naar berekening nog iets.

**Tekst maskeren.** TEXT heeft in DWG geen achtergrondvulling, MTEXT wel. De
host-opdracht TEXTMASK legt een losse WIPEOUT achter TEXT; niet gebruikt, een
eigenschap van de tekst zelf is eenvoudiger. De plugin start MTEXT en zet
`background_fill_flags` 0x03 zodra `DocumentChangedDelta` (API v27) een nieuwe
MTEXT in de gekozen NLCS-stijl meldt. Per start één tekst; een ander commando
annuleert het wachten.

**Twaalfde ronde, zelfde dag.** Dubbelklikken om te kiezen bleek verwarrend:
één klik kiest nu én klapt open/dicht. Kan de modus het object niet tekenen,
dan klapt de rij alleen open; pas een dubbelklik geeft een melding. Voorbeeld
(150 breed) naast lijst en startknop in een `Fields`-groep per modus, boom 240,
en de infotekst alleen zichtbaar als die een melding bevat.

**HATCH zonder venster.** De startknoppen sturen `SETVAR HPDLGMODE 0` en
`-HATCH`. HPDLGMODE is een voorkeur van de host en gaat na afloop
(`CommandStateChanged` zonder commando, zelfde tekening) terug naar 2, de
standaard; de oude waarde is niet op te vragen via `system_variable`. Dat
gebeurt met `run_command(RunQuiet)`, want die weigert zolang er een commando
loopt, terwijl `execute_command` de woorden daaraan zou voeren. Enter herhaalt
daarna gewoon `-HATCH` (`finish_dispatch` onthoudt alleen commando's die blijven
lopen), maar dan met venster.

**Actief** (`auto_layer`) is een knoppenpaar naast het tandwiel in plaats van
een checkbox met stip in Eigenschappen, die je kon dichtklappen.

**Boom op resthoogte, Eigenschappen onderin: kan niet op deze host.** Een
Form-paneel is één `scroll_area` (plugin_panel.rs `view`), waarin niets de
resthoogte kan vullen of onderaan kan blijven staan; `ListBox.height` is vast en
maximaal 360 (form_view.rs), de plugin kent de paneelhoogte niet en krijgt geen
melding als Eigenschappen in- of uitklapt (`SectionToggle` geeft `Ok(None)`).
Opnieuw registreren met een andere hoogte wist alle ingevulde waarden.

Aangevraagd als HakanSeven12/OpenCADStudio#5767 (2026-12-24).

**Symboolschaal: `1000 / noemer` (v0.11.2) was omgekeerd.** Aanleiding:
SGR-BOLLEN-SO kwam 25x te groot binnen. De regel staat in de Formele
beschrijving NLCS 5.0 §5.2.3 (data/nlcs/docs): `SO` krijgt de plotschaal, "bij
1:200 in meters 0.2x, bij 1:20 in millimeters 20x"; al het andere gaat 1:1.
Nagemeten op alle 5910 DWG's: 3935 `-SO`, 1344 zonder achtervoegsel en 452 `-D`,
158 `-MM` en 18 `-DMM`. Die laatste twee hebben INSUNITS 4, maar 110
SIS-symbolen zonder achtervoegsel ook: die zijn óók in millimeters, dus de
eenheid van het bestand telt mee. INSERTFILE (terugval) rekent eenheden zelf om,
daar gaat die factor eraf.

**Arceringen: zelfde regel** (§5.2.2). HPSCALE was altijd de tabelkolom `schaal`,
en die is overal 1; de gebruiker zag tegels van 3 m. De patronen bevestigen de
regel: elke tegel staat er twee keer in, `AVH-TEGEL_300X300_BLOK-SO` met afstand
3.0 en `AVH-TEGEL_300X300_BLOK` met 0.3 (ware grootte in meters). HPSCALE is nu
`schaal` maal `nlcs_schaalfactor`.

Bevestigd voor InfraCAD: de schermafbeelding in nl-digigo/NLCS#96 (2023-09-20)
toont `AVH-TEGEL_300X300_HALFST` even groot op 1:100, 1:200 en 1:500, en de
`-SO`-versie op 1:100 gelijk daaraan, op 1:200 2x en op 1:500 5x zo groot. Dat is
factor 0,1 / 0,2 / 0,5. Infradesign wijkt af: de gebruiker ziet daar voor beide
versies tegels van 3 m met factor 1 (2026-12-24). Wij volgen InfraCAD en de NLCS.

**Paneel opent vanzelf** bij de eerste `TabActivated` (API v65), die de host na
het laden van de plugins altijd stuurt. Niet in `on_load`, zie "Fase 2 hang". Een
tekening zonder eenheid krijgt die nu pas bij het tekenen, niet bij het openen.

**Blauw = accentkleur van de host.** `StyledButton::Primary` blijft ook
uitgeschakeld blauw en `CadColorPicker` is altijd blauw (iced-standaardstijl,
`color_selector_with_indicator`). Daarom wisselen er steeds twee controls.

34 symbolen zonder `-SO` lijken toch een vaste papiermaat te hebben (30
`SAL-SCHAALBALK_*`, 4 `SIE-…HEKWERK_DOORGANG_*`): gevraagd in nl-digigo/NLCS#981.
Tot er antwoord is geen uitzondering in de plugin. De betekenis van `-SO` zelf
staat ter discussie in nl-digigo/NLCS#445; `-SO` blijft voorlopig bestaan.

**Zoeken op symboolnaam** (alleen Symbool-modus): `tree_row_matches_self` kijkt
ook in de officieel gekoppelde symboolnamen (`object_symbolen.tsv`, dekt alle
5909 symbolen uit de 5.2-tabel). In andere modi niet: daar zou het ruis geven.
Eigen symbolen in `symbolen/eigen` vallen er buiten, die hebben geen koppeling.

**Huisstijliconen** (2026-12-24, voorstel eerst door de gebruiker goedgekeurd).
Paneel en lint delen `tegel_svg`; de losse `assets/icons/*.svg` zijn weg. Een
tegel heeft een eigen achtergrond en is dus leesbaar op elk thema; gele lijnen
zonder tegel vallen weg op een licht thema. In het lint vervangt de host onder
meer `#ffffff` door de tekstkleur (ocs_ui icons.rs, `semantic_color`), vandaar
`HUISSTIJL_WIT` = `#fefefe`. Startknoppen, boomselectie en keuzelijsten houden de
accentkleur van de host. `assets/kop.svg` is `assets/logo.svg` op een groene balk.

**Gekleurde laagnaam**: een `Sketch` (`render_laagnaam`), want tekstvelden en
labels hebben geen kleur per deel. De host meet geen tekst voor ons en gebruikt
het systeemlettertype; `teken_breedte` benadert dat met gemeten maten van Adwaita
Sans en DejaVu Sans. Een Sketch heeft een vaste breedte (410 px): in een smaller
gesleept paneel valt het einde van een lange naam weg.

## v0.32.0 — ZZ-objecten en X-XX-AL (2026-12-26)

Aanleiding: InfraDesign toonde onder AL objecten die bij ons ontbraken. Die staan
in de tabel onder ZZ, en ZZ viel bij ons altijd buiten het disciplinefilter.
Formele Beschrijving 5.0 §5.1.3f: ZZ-objecten "worden op de gewenste HOOFDGROEP
geplaatst". `algemene_objecten` maakt daarom per hoofdgroep een kopie met id
`<id>@<hoofdgroep>`, onder de tak `ZZ@<hoofdgroep>`; de rest van de code ziet
gewone objecten. `(M)`/`(T..)` doen niet mee (zie nl-digigo/NLCS#979). Heeft de
hoofdgroep zelf een object met die naam (GRENS in KG en OG), dan gaat dat voor.

§5.1.3e: AL mag alleen met status X en discipline XX. `compose_layer` vult die nu
in (zonder substatus) in plaats van te weigeren. `X-XX-AL-HULPLIJN-G` is volgens
een reactie in NLCS#421 toegestaan. Onze lezing ligt ter bevestiging bij
nl-digigo/NLCS#982; het antwoord was er nog niet toen dit gebouwd werd.

**Lijndikte en lijntype aanpassen.** `nlcs_core::overrides` kende beide velden
al; nu is er een keuzelijst voor. De Functionele Specificatie 5.2 geeft "vrijheid
om objecten een andere visuele presentatie (kleuren/lijntypes/lijndiktes) te
geven". Voor lijndikte geldt een grens, Formele Beschrijving 5.0 §3.5.2c: een stap
dunner of dikker (0,35 mag 0,25 of 0,50 worden). Dat zijn precies de buren in
`LIJNDIKTEN`; voor standaardwaarden buiten die tabel (0,13/0,25/0,50) gebruiken we
dezelfde regel. Een controletool mag een ander lijntype wel melden (eisen aan
software 5.2), een stap lijndikte niet. `werk_bestaande_laag_bij` past met
`LayerModify` alleen de gewijzigde eigenschap aan op een laag die al bestaat.

**Beginobject en afdwingen.** Wens gebruiker: na het starten meteen op de
AANKLEDING-laag kunnen tekenen, en de knoppen van OCS moeten de gekozen laag
volgen. `toon_paneel` kiest AL > AANKLEDING als er nog niets gekozen is. De
koppeling met OCS-commando's bestond al (v0.8.0), maar miste de lintknoppen: OCS
meldt daar de `name()` van de tekenwijze (`CIRCLE_2P`, `ARC_SCE`, `RECT_ROT`,
`POLY`), gecheckt in `crates/ocs_commands/src/modules/draw/draw/` op a9f1cba.
Wij vergelijken nu het deel voor de `_`. `laag_voor_commando` zet ook de modus om,
omdat `compose_layer` daarmee het element bepaalt. Wisselen na de start is op
tijd: de host leest `active_layer` pas bij het vastleggen
(`command_driver/entity_commit.rs`). Lukt de laag niet, dan
`CommandRequest::Cancel`. Niet gekoppeld: bewerken (OFFSET, COPY; die houden de
laag van het bronobject), LEADER/MLEADER, TABLE, WIPEOUT en 3D-solids.

**Niet-plotbare geometrie.** De NLCS noemt geen Defpoints en geen algemene
niet-plotbare laag, en de objecttabel heeft geen plotkolom. Wel staat in de
"Eisen aan tekeningen en modellen 5.1" (nl-digigo.github.io/NLCS/
requirementscadmodels/5-1/) bij element `O`: "extra hulpvlak dat niet geplot
hoeft te worden", en bij Hulplijnen dat een toevoeging mag, zoals
`X-XX-AL-HULPLIJN_RIJWEG-G`. Voor hulpgeometrie is `X-XX-AL-HULPLIJN-G`
de plek, in plaats van Defpoints.

De printerknop (`plot_knop`) zet `is_plottable` op de laag. HULPLIJN staat standaard
op niet plotten: keuze van de gebruiker, geen NLCS-regel. De keuze staat in
`GlobalOverrideStore.niet_plotten`, bewust buiten `PropertyOverride`: anders zou
AANGEPAST verschijnen en de resetknop de plotkeuze wissen. De knop toont
de laag in de open tekening als die bestaat. Hij staat in de rij van `lw`/`co`,
omdat het paneeldeel niet hoger mocht worden en de host een ImageButton uitrekt
(naast `lt` zou hij de helft innemen; `plugin_dialog/form_view.rs`, `svg_image`).

**Status X en de getoonde laagnaam.** Op een schermafbeelding stond
`X-WE-GR-BEPLANTING-GD` in de modus Symbool. Twee fouten: `compose_layer`
controleerde §5.1.3e wel voor XX en AL, maar niet voor status X; en het paneel
toonde het laatst gebruikte element, terwijl de startknop S gebruikte.
`variant_volgt_modus` zet het element nu bij elke verversing gelijk aan de modus.

**De laag in de tekening gaat voor.** `laag_beeld` vergelijkt de bestaande laag
met de NLCS-standaard en levert het verschil als afwijking, alleen voor de
weergave; `overrides.json` blijft gelijk. Verversen gebeurt bij modus, objectkeuze
en commandostart, niet bij `DrawingChanged`: `document()` haalt via IPC de hele
tekening op (`ipc/v4/client.rs`, `fetch_document`) en dat zou bij elke bewerking
gebeuren.

**Lijndikte buiten §3.5.2c.** `lijndikte_waarschuwing` gebruikt dezelfde lijst als
de keuzelijst. De melding is een rode Sketch op de plek van AANGEPAST (een `Label`
tekent de host altijd grijs, `plugin_dialog/form_view.rs`), dus zonder pop-up,
blokkade of extra hoogte. Ook tussenmaten uit het lagenvenster, zoals 0,30 mm,
geven een melding.

**Pipet.** `lees_object` ontleedt de laagnaam en zet de keuzes in de state;
`compose_layer` moet daarna dezelfde laagnaam geven, anders gaat alles terug. De
instellingen komen uit de stijlnaam (`tekst_uit_naam`, `maatvoering_uit_naam`),
de bloknaam of het patroon. `on_object_pick` krijgt geen host, dus de keuze gaat
via `aangewezen` naar de eerstvolgende `CommandStateChanged`. Niet overgenomen:
eigen kleur, lijndikte of lijntype van het object, en de draaiing van een symbool
of arcering.

Een plugin kan een `ListBox` niet laten scrollen (API v81: de `scrollable` in
`plugin_panel.rs` heeft geen id en `ChoiceOptions` zet alleen de markering). Na de
pipet toont de boom daarom alleen het pad naar het object (`tree_focus`). Gevraagd in
OCS #5933; komt die er, dan kan dit pad weg.

**Match.** De omgekeerde richting (`zet_over_op`), alleen voor soorten objecten
die bij de modus passen. Een blok houdt zijn eigen object en symbool en krijgt de
status van de tool; anders zou een selectie met verschillende symbolen in een en
hetzelfde symbool veranderen. Alle 1896 V-symbolen heten `V-` plus de gewone naam,
op vier zonder gewone versie na. De host weigert een andere bloknaam op een
bestaand blok (`validate_entity_mutation`), dus er komt een nieuw blok en het oude
gaat weg. Schaal en draaiing van het blok blijven gelijk.

**Eigen subobjecten.** De tabel stopt bij `KANTOPSLUITING_TROTTOIRBAND_130X150`;
InfraDesign gaat door tot `_250` (de hoogte). Functionele specificatie §3.4.1 staat
eigen objecten toe en de eisen aan software vragen erom. Opslag op naam in
`eigen_objecten.json` naast `overrides.json`, want ids horen bij een NLCS-versie;
komt een naam later in de officiële tabel, dan gaat die voor (`met_eigen`).

**Undo en Enter.** De host onthoudt een knop met een `action` als laatste commando
en herhaalt dat bij een lege Enter; `U` wordt niet onthouden (v2026.52,
`remember_command` in `src/app/commands/mod.rs`). Uit het logboek van de gebruiker
afgeleid, niet nagespeeld. Zonder `action` stuurt de host een `click`, zie
`INSTELKNOPPEN`.

## Eigen symbolen en bedrijfsafspraken — 2026-12-27

**Eigen symbool.** De koppeling met een object is de map:
`symbolen/eigen/<hoofdgroep>/<object>/naam.dwg` (`symboolmap`, `koppeling_uit_pad`).
Een gekoppeld symbool staat alleen bij dat object en de eigen subobjecten eronder,
en alleen bij de status en weergave waarin het is toegevoegd (`eigen_symbool_geldt`,
op verzoek van de gebruiker). Die staan in de naam zoals de NLCS dat doet: `V-`
ervoor, `-D` of `-SOD` erachter. Anders dan bij de NLCS-symbolen valt Vervallen
niet terug op het gewone symbool. AL-lagen zijn altijd X-XX, dus daar telt de
status niet. Losse DWG's in `eigen` werken nog
op naam. Dat ging vaak mis: geteld met een symbool `<object>_MIJN` bij alle 1424
objecten met symbolen was het zichtbaar bij 1218 (Nieuw), 1091 (Bestaand) en 398
(Vervallen).

**Bedrijfsmap.** Zie `src/bedrijf.rs`. Een gewone map met een bestand per object en
per symbool, zodat twee beheerders geen conflictkopieën maken. De rechten regelt de
netwerkschijf, SharePoint, OneDrive of Nextcloud; de plugin kijkt alleen of hij het
kenmerkbestand mag openen om te schrijven, en verandert daarbij niets. Hij leest
altijd uit `bedrijf-kopie` op de computer. Zonder kenmerkbestand wordt er niets
bijgewerkt: een niet-gekoppelde netwerkmap is vaak leeg, en dan zou de kopie leeg
raken. Bij het starten gebeurt het bijwerken in een eigen thread, want een
netwerkmap kan traag zijn; de uitkomst wordt verwerkt bij de volgende melding van
de host. In een dock-paneel heet de actie van een FolderPicker `file_picked`, niet
`pick` zoals in een dialoog (OCS v2026.52, `plugin_panel.rs`).

**Laagafspraken.** Eén bestand per laagnaam in `lagen/`, met kleur, lijndikte,
lijntype en `vast`. `laag_standaard` geeft de afspraak, of anders de NLCS; alles wat
een standaard nodig heeft, gaat daarlangs. Volgorde: eigen keuze > bedrijf > NLCS, en
bij `vast` telt de eigen keuze niet (`eigen_keuzes`; hij blijft in `overrides.json`
staan). De lijndikten in de lijst en de waarschuwing blijven van de NLCS-waarde
uitgaan (§3.5.2c), anders kan een afwijking op de afspraak twee stappen worden.
Bestaande lagen in een tekening veranderen niet vanzelf: een tekening van een ander
mag er niet anders uit gaan zien door erin te tekenen. `nlcs_zoek` kent de
bedrijfsmap niet.

**Tab Instellingen.** Altijd rechts, op verzoek van de gebruiker. Het tandwiel is weg.
De statusrij heeft daardoor drie paren: Status zo breed als twee modusknoppen, dan
Sub en pipet, dan match en Actief. Zo blijft alles recht boven de modusknoppen.

## Tools: taludroutine — 2026-12-27

**Rekenkern** (`nlcs_core/src/talud.rs`). Een loodlijn vanaf de kruin raakt in een
U-vorm het verkeerde been. Daarom worden kruin en teen als geheel gekoppeld, met een
reeks die langs de teen nooit terugloopt, en alleen met lijnen die kruin en teen
nergens kruisen. De laatste stap controleert dat nog eens en laat een foute lijn weg:
liever een gat dan een lijn dwars door de tekening. De test `willekeurige_taluds_
kruisen_nooit` doet met `--release` 3000 willekeurige taluds. Met
`TALUD_SVG=<map> cargo test -p nlcs_core talud` komen er plaatjes uit.

**In de tekening** (`nlcs_ocs_plugin/src/talud.rs`). Eén blok per talud, met de
handles van kruin en teen, de afstand en de eigen handle in XDATA. Klopt de eigen
handle niet, dan is het een kopie; die wordt overgeslagen, want hij hoort niet bij
de lijnen van het origineel. Status en vakdiscipline komen bij het bijwerken van de
laag van het blok, niet uit het paneel.

**Bijwerken vervangt het blok.** `validate_entity_mutation` in de host (v2026.52)
weigert een andere bloknaam in `update_entity`. Dus: nieuw blok, oud blok weg.

**`BlockCreate` krijgt basispunt 0.** De host verschuift de objecten met het
basispunt en zet het daarna ook in `record.base_point` (`tables.rs`, v2026.52). Bij
RD-coördinaten zou een dubbele verschuiving het talud kilometers verplaatsen. De
plugin rekent zelf om naar blokcoördinaten. Uit de bron gelezen, niet nagespeeld.

## Voor de volgende OCS-versie: eigen icoon in de zijbalk — 2026-12-27

In v2026.52 (API v81) heeft elk pluginpaneel hetzelfde icoon (`PanelId::Plugin` in
`ocs_ui/src/ui/dock.rs`). Vanaf API v94 kan een paneel er zelf een geven:
`PanelDef::with_icon(IconKind::Svg(..))`, getekend in één kleur (gelezen op `main` van
OCS). Bij de overstap: `assets/icons/paneel.svg`, het N-logo zonder tegel, door de
gebruiker gekozen.

## Status wijzigen en de overstap naar OCS v2026.53 — 2026-12-28

**Status wijzigen** (`nlcs_ocs_plugin/src/status.rs`). Alleen de statusletter van de
laagnaam verandert; Sub en schaal blijven. Nooit terug naar Nieuw. Van Nieuw naar
Bestaand mag nooit een vervallen symbool opleveren: ontbreekt de versie voor de nieuwe
status, dan komt het gewone symbool er en wordt dat gemeld.

**De host kent één undo-groep tegelijk.** Een binnenste `end_undo_group` sluit ook de
buitenste. Hulpfuncties die binnen een grotere stap draaien openen er dus zelf geen
(`zorg_voor_blok_in_groep`).

**Pin.** Tag v2026.53 == `ee68090f`, API 108, `acadrust` `48799489`, `opencaddocument`
`1f567f0d` (uit `Cargo.lock` van de tag). De host publiceert zijn `wire_schema` in
`OpenCADStudio-v2026.53-plugin-compat.json`: `da732df122af90b6`.

**Eigenschappen blijven onder de boom.** Een eigen tab gaf de boom meer hoogte, maar de
gebruiker vond lijndikte, kleur en lijntype daar niet terug en keurde de tab af. Het is
nu weer een kopje onder de boom. Dichtgeklapt geeft het dezelfde ruimte.

**Status wijzigen vraagt altijd om objecten.** Eerst gold het zonder selectie voor de
hele tekening; de gebruiker wilde dat niet. Sinds 2026-12-28 komt eerst de dialoog (van en
naar) en dan de selectie (`SelectieKiezer`, gedeeld met match), ook op zijn verzoek. Was er
al een selectie, dan is de dialoog genoeg. `ALL` typen selecteert alles.

**Het kleurvakje is de kleurknop.** Een klik opent een palet (`kleur_popup`). Een
`ImageButton` kan zijn plaatje niet wisselen en een `Sketch` meldt geen klik, dus staan
er 255 knoppen klaar, een per ACI-kleur, waarvan er een zichtbaar is. De kleurlijst van
de host klapt niet open binnen een `Popup` (gezien in v2026.53); "Andere kleur..." opent
daarom een venster (`KleurDialoog`). Sinds 2027-01-01 is dat een kleurenvlak zoals in
BricsCAD, op verzoek van de gebruiker: losse knoppen zagen er onnatuurlijk uit. Het vlak
is een `Map` met twee eigen tegels, het enige plaatje van de host dat zegt waar er geklikt
is. Zodra #6476 in een release zit, kan de kleurkiezer van de host het overnemen; een
RGB-kleur moet dan nog naar de dichtstbijzijnde ACI-kleur.

**Een venster opent u met een knopcommando, niet vanuit een paneelmelding.** Een
`PanelAction` noemt geen tekening. De host (`DrainPluginRequests` in
`src/app/update/shell.rs`) bedient dan eerst de voorste tab en meteen daarna de andere;
komt een verzoek meer dan 3 ms (`REQUEST_LINGER`) na het vorige, dan kan het bij de
starttab uitkomen. De gebruiker kreeg zo "could not start its command: no drawing is
open" bij "Andere kleur...". Een knop met `action` loopt via `dispatch` op de voorste
tekening. Andere paneelmeldingen vragen nu eerst `host.tab_id()`, dat legt de volgende
verzoeken vast op die tab. De fout zelf is hier niet nagebootst (6 van 6 keer goed); de
oorzaak volgt uit de broncode van v2026.53.

**Lijntypen in tekens.** Een `Choice` toont alleen tekst, dus het voorbeeld is tekst
(`lijntype_voorbeeld`), gemaakt uit het patroon in de `.lin` van de NLCS.

**Het paneel openen kan bij de start geweigerd worden.** Gezien op de laptop
(2026-12-28, twee starts op v2026.53): `TogglePanel` en `UpdatePanel` kregen "cannot be
served inline while the host waits on a call with no drawing behind it; send it again
after that call returns". De host wacht dan op de plugin, die nog in de melding zit;
wachten in de melding helpt dus niet. `open_paneel_later` vraagt het vanuit een andere
thread opnieuw, en de melding "shown" (API v98) vult het paneel. Nagebootst in de echte
host door de eerste poging over te slaan: met de aanpassing opent het paneel, zonder niet.

## Lijntype kiezen uit getekende lijnen — 2026-12-28

`lijntype.rs`. Een `Choice` van de host is even breed als haar veld en heeft een vaste
lettergrootte. Daarom een `Popup` van 520 px met een `ImageButton` per lijntype. Die kan
zijn plaatje niet wisselen: er zijn twee reeksen van 611 knoppen (veld en lijst), en
`Visible` bepaalt wat er te zien is, 12 per pagina. Een `Popup` kan niet schuiven.

De vormen zijn nagetekend van `NLCS.SHX` (alle 73 gebruikte vormen, gedecodeerd op de
laptop). Daaruit bleek dat `VERWIJDEREN2` `//` is en `KRUISJE` een plus; v0.34.0 en
v0.34.1 tonen beide als kruisje. Namen in een SVG hebben een vet, gangbaar lettertype
nodig: "sans-serif" viel in de host bijna weg.

## BGT downloaden en ondergrond opmaken — 2026-12-28

`nlcs_core/src/bgt.rs` vertaalt BGT naar NLCS en rekent RD om; `bgt.rs` haalt op en
tekent; `ondergrond.rs` past kleuren, teksten en schaal toe, en `stijl.rs` is het venster. Alles gaat met `curl` naar de OGC API
van PDOK. De kaart van de host haalt zelf niets op, dus achtergrondtaken sturen de
kaartbeelden met `PluginRequest::UpdatePanel` naar de titel van het venster.

- **Geen tussenvenster**: de knop en het venster Opmaken zijn op verzoek van Guido vervallen.
  "Alles in één kleur" is bij Stijl een kleur voor alle onderdelen; straatnamen en
  huisnummers staan daar ook (`Namen`). Een achtergrondtaak kan geen commando van een plugin
  starten en mag niet tekenen. Daarom houdt `BgtWacht` de tekening vast; is de download
  klaar, dan zet `Taak` de uitkomst klaar en stuurt `ExecuteCommand("ESC")`. Dat geeft een
  `CommandStateChanged`, en daarin tekent de plugin (gezien in v2026.53).
- **Vlakken** staan standaard uit en worden dan ook niet gemaakt. De laatste keuze staat
  in `bgt-vlakken.txt`. Een vlaklaag die de gebruiker zelf uitzet, blijft uit.
- **Kleuren met vlakken**: kleur 7 wordt donkergrijs en huisnummers worden wit, omdat wit
  op wit en rood op rood wegvallen. Zonder vlakken gelden de NLCS-kleuren.
- **Schaal**: symbolen gaan door dezelfde regel als elk ander symbool
  (`schaalfactor_bij`): `-SO` volgt de plotschaal, de rest heeft ware grootte. Stijl past
  symbolen, straatnamen en huisnummers aan een andere schaal aan. Een eigen boomsymbool
  (`SGR-BOOM_14`) en een factor voor bomen zijn op verzoek van Guido weer vervallen.
- **Stijl** (`stijl.rs`, gekozen door Guido uit vijf voorstellen, 2026-12-28): een boom met
  groepen (`bgt::GROEPEN`), onderdelen en symbolen. Per veld wint het onderdeel van de groep en
  de groep van "alle onderdelen"; `Waarde::Nlcs` zet een veld onder een groep terug. Symbolen
  staan apart, want op één laag (`IE-MEUBILAIR`) staan er tientallen. Bestanden: eigen
  `bgt-stijl.json` gaat voor `ondergrond/stijl.json` in de bedrijfsmap. `zet_stijl` past alleen
  aan wat in de stijl staat; wat de vorige stijl had veranderd gaat terug. Een door het bedrijf
  vastgelegde laag blijft zoals hij is. Een `Popup` in een venster meldt openen als `toggle`, in een paneel als `change`.
- **Vlakken tonen** bij Stijl bevriest de `-V`-lagen van deze tekening en hoort niet bij de
  bewaarde stijl. De host weigert de actieve laag te bevriezen; die gaat dan uit.
- **Gebied uit de tekening**: `BgtDialoog` sluit, `SelectieKiezer` of `VensterKiezer` pakt het
  gebied en `open_bgt` toont het op de kaart voor het downloaden. Van een gesloten polylijn
  die geen rechthoek is, telt de omhullende.
- **Kantopsluitingen** (regel van Guido, 2026-12-28): trottoir naast rijbaan, drempel,
  parkeervak, fietspad, groen of erf, en fietspad naast parkeervak, geeft `VH-KANTOPSLUITING_VOORKANTBAND`, niet plotten. `nlcs_core::kantopsluiting`
  zoekt de gedeelde randen; op drie plekken bij PDOK lagen die op de millimeter gelijk.
  Een BGT-lijn ligt op de laag van zijn materiaal, dus de functie staat als XDATA op de
  lijn (`kantopsluiting::herkomst`). Een inrit geeft bewust geen band; over
  voetgangersgebied en andere verharding is niets afgesproken.
- **Wijs aan** (voorstel 3): een venster kan niet openblijven terwijl er een object gekozen
  wordt. Het venster sluit daarom, `Concept` bewaart wat er is ingesteld, en na de klik of Esc
  gaat het weer open op de juiste rij. Het aanwijzen is een selectie van één klik: met
  `needs_object_pick` raakt een klik in een gevuld vlak niets (v2026.53, een plugin kan
  `entity_pick_includes_fills` niet aanzetten). Schuiven naar die rij gaat met `ScrollToRow` via
  `UpdatePanel`, want een nieuw venster begint bovenaan.
- **Vlak op functie, lijn op materiaal** (voorstel van Guido, 2026-12-28): PDOK kleurt naar
  functie en de NLCS-mapping legt een laag op materiaal, dus één laag kreeg meerdere kleuren.
  `bgt::vlakplek` geeft het vlak een eigen `OG`-object; `vlakkleur` één kleur per laag. Wat de
  NLCS niet bij de wegen heeft (inrit, woonerf, drempel, berm, verkeerseiland,
  voetgangersgebied en de drie soorten hoofdwegen) is op verzoek van Guido een eigen subobject
  (`bgt::EIGEN`), met de eigenschappen van het object erboven.

Bekeken in de echte host (Brink, Deventer; 1498 objecten): zoeken, slepen, met en zonder
vlakken, grijs, bewaren, de keuze na een herstart, en ongedaan maken in één stap. Niet
bekeken: een tekening in millimeters, een gebied van 1 km² en opslaan voor het bedrijf.

**Lagen volgens de mapping van de NLCS** (`nlcs_core/src/bgt_mapping.rs`). De eerste
versie zette alles op hoofdgroep OG. Daar zijn 228 van de 258 regels bestaand 0,18 mm en
kleur 7, dus de tekening was bijna helemaal wit. digiGO publiceert een (niet normatieve)
tabel van BGT 2.2 naar NLCS 5.2; die staat in de tak `development`, nog niet in de release
van de submodule. Bij wegen bepaalt de verharding de laag en niet de functie. Afwijkend van
de tabel: een symbool voor een bank. De vulkleuren blijven van PDOK.

**Aanvullen van adressen** met `suggest` van de locatieserver, 200 ms na de laatste toets.
Ook Enter gebruikt de beste aanvulling: `free` kent geen halve woorden en gaf voor
"Brink Dev" de Brink in Almelo. De lijst is een `Popup` onder de regel met uitleg; een
tekstveld kan zelf geen popup openen.

## Kadaster, GWSW en AHN downloaden — 2026-12-28

Eén kaartvenster (`bgt.rs`) voor vier bronnen: `bron::Bron` bepaalt titel, keuzes en download.
`BgtMislukt` is `DownloadMislukt` geworden en opent een venster (`bron::Melding`): een lege
tekening leek een fout van de plugin, en lang niet elke gemeente levert GWSW aan.

- **Hoeken**: het Kadaster draait rechtsom, de BGT linksom (nagegaan met 204 percelen en met
  straatnamen die in beide staan).
- **GWSW** (`nlcs_core/src/riool.rs`, `bron.rs`): WFS, hooguit 1000 per keer. De lijn loopt van
  begin- naar eindpunt. Een BOB of maaiveld van precies 0 geldt als onbekend. Het stelsel van
  een put komt van de aangesloten leidingen, want `stelseltype` is vaak "Rioolstelsel". De
  stroomrichting volgt uit het verschil in BOB; zonder verschil en bij persleidingen geen pijl.
  "Putdekselhoogte" is het veld `maaiveldhoogte`; een ander veld is er niet.
- **Teksten** op verzoek van Guido: putnummer 3,5 mm (T35), de rest 2,5 mm (T25), getallen
  zonder voorvoegsel. Nummer en hoogte zijn één MULTILEADER op `{stelsel}_PUTNUMMER-T35`, om ze
  samen te kunnen verslepen; `PUTDEKSELNIVEAU` wordt alleen gebruikt zonder nummer. Waarde 6
  van `TextAttachmentType` is in OCS "underline top line", anders dan de naam in acadrust zegt.
- **Plaatsing** (`bron::Bezet`): elke tekst probeert een reeks plekken; over een tekst telt 4,
  over een leiding 2, een leader over een leiding 1.
- **3D**: `Mesh` op dezelfde laag als de lijn, naast de volledige 2D-weergave, die op hoogte
  ligt. Geen SOLID3D: dat kan de host maar één voor één maken. De stroompijl is in 3D wit,
  want op een buis in dezelfde kleur is hij onzichtbaar. Ontbreekt een maat of hoogte, dan
  verzint de plugin niets en telt de melding hoeveel er plat blijven.
- **AHN** (`ahn.rs`): AHN4 van PDOK, de rest van Ellipsis Drive (CC BY 4.0, zelfde raster).
  AHN1 staat in centimeters. "Meest recente" is de nieuwste versie met minstens 90% van de
  punten van de volledigste.
- **Kolken** (`nlcs_core/src/kolk.rs`): richting van de dichtstbijzijnde rand van de rijbaan
  (binnen 3 m), anders van een ander wegdeel. Naden tussen stukken rijbaan tellen niet.
  In de BGT is een kolk `RI-HWA_KOLK` met `SRI-KOLK-SO` (`bgt::KOLK`), op verzoek van Guido;
  de mapping van digiGO geeft een letter K in een rondje op `IE-MEUBILAIR`.

Bekeken in de echte host: GWSW in Heerhugowaard (2D en 3D, opslaan als DXF, leader verslepen),
Breda (kolken), Deventer (venster zonder gegevens), Kadaster en AHN6 in Deventer (raster en
klikken), BGT in Deventer. Niet bekeken: tekening in millimeters, oudere AHN-versies in de host,
een gebied van 1 km², en de leaders in een ander CAD-programma.

## Dynamische strengen — 2026-12-28

`strengen.rs`. Putsymbool en rioollijn dragen hun gegevens als XDATA (`RIOOLPUT`,
`RIOOLSTRENG`), met de eigen handle (herkent kopieën, zoals bij het talud), de handles van de
putten aan beide einden en die van de bijbehorende teksten, pijl, buis en leader. Bij een put
staat ook de plek waar de strengen op aansluiten; wijkt het symbool daarvan af, dan is de put
verschoven. Onderdelen worden op hun plek gewijzigd, zodat eigen kleuren en een versleepte
leader blijven.

- **Wanneer**: `DocumentChangedDelta`, met `begin_undo_group_joining` voor één stap ongedaan
  maken. Bij slepen met een greep meldt v2026.53 al wijzigingen vóór de eigen stap `GRIP`
  bestaat; een reactie daarop kwam bij de vórige stap terecht, en ongedaan maken zette dan
  alleen de put terug. `drawing.edits@1` (API v104) noemt MOVE en ongedaan maken, maar geen
  grepen. Gemeten: een symbool geeft precies twee meldingen (begin en loslaten), een lijn
  of mesh doorlopend. Dus: bekende opdracht of niet geselecteerd = meteen, symbool = bij de
  tweede melding, de rest = als de selectie verandert, ongedaan maken = nooit.
- **Records**: na het openen van een bestand wint bij opslaan de oude ruwe EED, behalve na
  `write_record`. `update_entities` met nieuwe XDATA mag dus alleen voor net geplaatste
  objecten.
- **Losse einden**: twee buizen sluiten soms zonder put op elkaar aan (34 van de 134 einden in
  Heerhugowaard hebben geen put, deels door de rand van de download). Blijft de andere buis
  liggen, dan blijft het eind liggen.
- Een buis die in meer stukken uit het GWSW komt, blijft los.

Bekeken in de echte host in Heerhugowaard, 2D en 3D: greep, MOVE met een kruisend venster,
ongedaan maken en opnieuw, kopie van een put, eind van een buis slepen, en opslaan als DWG,
openen en weer slepen. Niet bekeken: het 3D-lichaam van een put slepen (wel getest zonder
host) en een tekening in millimeters.

## Melding bij een te groot gebied, volledige perceelnummers — 2026-12-29

- De regel onder de kaart (`Uitleg` in `bgt.rs`) is een `Sketch`: een `Label` is altijd grijs
  en `StyledText` heeft geen id, dus die is niet bij te werken. Een fout krijgt rood met een
  kader. Bij het AHN hangt het bezwaar af van de keuzes onder de kaart (`te_veel_punten`).
- `MAX_OPPERVLAK` ging van 1 naar 4 km², met een oranje kader vanaf 1 km² (`Uitleg::LetOp`).
  Het is een eigen grens; PDOK heeft er geen en levert in bladzijden van 1000 objecten.
  Gemeten op 2026-12-29 in Heerhugowaard, in v2026.53 met softwarerendering:

  | Bron | Gebied | Duur | Extra geheugen |
  |---|---|---|---|
  | BGT zonder vlakken | 1 km² | 40 s | 0,6 GB |
  | BGT zonder vlakken | 4 km² | 2 min | 1,8 GB |
  | BGT met vlakken | 4 km² | ruim 2 min | 2,3 GB |
  | Kadaster met bebouwing | 4 km² | bijna 3 min, vooral wachten op PDOK | 0,4 GB |
  | GWSW in 3D | 4 km² | minder dan 20 s | 0,6 GB |

- Volledig perceelnummer: `akr_kadastrale_gemeente_code_waarde` + sectie + perceelnummer.

## Luchtfoto downloaden — 2026-12-29

`luchtfoto.rs`, met hetzelfde kaartvenster als de BGT (`Bron::Foto`).

- **Bron**: WMS `luchtfotorgb` van PDOK, CC BY 4.0. Uit de GetCapabilities: `orthoHR` (8 cm)
  van 2021 tot en met 2026, `ortho25` vanaf 2016, hooguit 2500 x 2500 pixels per beeld.
  Buiten de foto's komt een effen wit beeld van 0,006 byte per pixel (gemeten); daaraan
  herkent `is_leeg` het.
- **Eén bestand**: de eerste versie plaatste elk beeld los. De host tekent om elke foto een
  kader, dus liepen er witte strepen door de foto. IMAGEFRAME uitzetten geldt voor de hele
  tekening, ook voor foto's van de gebruiker. Daarom voegt de plugin de beelden samen (JPG,
  kwaliteit 90). De crate `image` zat al in de plugin via acadrust.
- **Grens** `MAX_PIXELS` = 64 miljoen: net onder de 8192 x 8192 waarboven de host verkleint
  (`MAX_DISPLAY_PIXELS` in `ocs_model/src/media/image_source.rs`), en precies 4 km² van 25 cm.
- **Plek van het bestand**: map `luchtfoto` naast de tekening; zonder opgeslagen tekening in
  de map van de plugin, en dan staat er een oranje advies in het venster. Verhuist de map
  mee met de tekening, dan vindt de host de foto terug (`moved_with_drawing`).
- **Laag**: de NLCS heeft geen object voor een luchtfoto. Gekozen: `OG-TOPOKAART`.
- **Volgorde**: BGT-vlakken gaan naar achteren; `naar_achter` legt de foto daar weer onder.
- Gemeten in Heerhugowaard, v2026.53 met softwarerendering: 4 km² van 25 cm kost 34 s, een
  bestand van 21 MB en ongeveer 1 GB extra geheugen.

Niet bekeken: een tekening in millimeters en een ander CAD-programma.
- **Jaar van "Meest recente"**: PDOK vermeldt het niet, maar `Actueel_orthoHR` geeft byte voor
  byte hetzelfde beeld als de laag van dat jaar (2026-12-29: gelijk aan `2026_orthoHR` op vier
  plekken). `jaar_van_actueel` vergelijkt een klein stukje; het jaar komt in de bestandsnaam.

## AHN-hoogtepunt als één blok — 2026-12-29

Het NLCS-symbool `SOG-HOOGTEPUNT-SO` heeft geen attribuut. De plugin maakt er een eigen blok van,
`NLCS_SYM_SOG-HOOGTEPUNT-SO_HOOGTE`, met het attribuut `HOOGTE`. Het gewone blok blijft zoals de
NLCS het levert. Het blok staat op laag `-S`, het attribuut op `-T18`, op de hoogte van het punt.
Status wijzigen past sindsdien ook de laag aan van attributen die op een NLCS-laag staan.

## Vliegdatum en wisselen van jaar bij de luchtfoto — 2026-12-29

PDOK geeft per laag alleen het jaar. De dag komt uit de overzichten van alle opnames van
Beeldmateriaal Nederland (CC BY 4.0), door `scripts/vliegdata.py` samengevat tot
`assets/vliegdata.bin` (162 kB, vakken van 500 meter, 2016 tot en met 2026).

- **Waarom meegeleverd**: Rijkswaterstaat heeft een WFS (`beeldmiddenoverzicht_luchtfoto`, CC0),
  maar die stopt bij 2023, mist bij enkele jaren de datum en deed eenmaal 12 s over een antwoord.
  De lagen van Esri Nederland zijn volledig, maar mogen alleen met Esri-software gebruikt worden.
- **Nauwkeurigheid**: de dag van de dichtstbijzijnde opname. Is een opname van een andere dag
  bijna even dichtbij, dan noemt de plugin beide. Waar de naad in de samengestelde foto loopt,
  staat nergens. De test vergelijkt acht datums met de WFS van Rijkswaterstaat.
- **2026**: er is nog geen overzicht van opnames; de voortgangskaart geeft per blok de laatste
  vliegdag, vandaar "uiterlijk". Komt het overzicht, draai dan het script opnieuw, en elk jaar
  een jaar erbij (ook in `JAREN`).
- **Wisselen**: gebied en jaar staan in de bestandsnaam (`Foto::uit_naam`). De maat van een foto
  is een veelvoud van 2 meter: dat past bij pixels van 8 en van 25 cm, dus alle jaren liggen
  precies gelijk en een bekeken jaar komt uit het bestand. Foto's van daarvoor hebben soms een
  andere maat en worden bij het wisselen eenmaal iets groter.
- **Datum in de tekening**: op de laag van de foto, want `OG-TOPOKAART` heeft geen tekstlaag.

## Tools op het tabblad en in het lint — 2026-12-29

Keuze van de gebruiker uit vijf voorstellen: op het tabblad een lijst met uitleg, in het lint losse
knoppen zonder menu's, met dezelfde groepen. `GROEPEN` in `tools.rs` is de enige lijst; het
tabblad en het lint worden er beide uit gemaakt. Een nieuwe tool sluit achteraan in een groep aan.
Een regel is een `ListRow` (API v92); die meldt alleen "click" met zijn id, en `commando_van` zoekt
het commando erbij. De datum en de jaarpijlen staan onder de naam Luchtfoto: als losse regel met
knoppen leken ze bij een andere tool te horen.

## Doorsneden, maatvoering en pipet — 2026-12-29

Kleine punten uit het tekenen van een echt dwarsprofiel (v2026.53.3).

- **Doorgetrokken lijn**: de NLCS geeft A, AD, S, SD en GD lijntype continuous;
  `Eigenschappen::voor_element` zet dat boven de waarde uit de objectentabel.
- **Korte hulplijnen**: `dimfxlon`/`dimfxl` in de maatstijl. Een bestaande maat heeft zijn beeld in
  een eigen blok. Gezien in OCS v2026.53: stijl wijzigen, DIMREGEN, REGEN en opnieuw openen
  veranderen dat niet; DIMUPDATE wel, maar pas zichtbaar na opslaan en heropenen.
- **Associatief**: DIMASSOC via SETVAR, want `set_system_variable` kent hem niet. De host zet hem in
  een nieuwe tekening op 2; de plugin standaard op 1, naar wens van de gebruiker.
- **Pipet**: met `needs_object_pick` raakt een klik in een vulling niets
  (`entity_pick_includes_fills` staat voor plugins uit). `SelectieKiezer` met `direct` wel.
- **Oude maatwaarden**: `StyleSetCurrent` laat de maatvariabelen in de kop staan; na heropenen
  leest de host het verschil als afwijkingen van de stijl. Zie `wis_maatafwijkingen`.

## Legenda en dwarsprofiel — 2026-12-30

- **Eerst rekenen, dan tekenen**: beide tools vullen een `Tekening` (`tekening.rs`). Die gaat in één
  undo-stap naar de host, en de lagen die nog ontbreken komen uit de NLCS-tabellen.
- **Legenda** (`legenda.rs`): de maten komen uit een legenda van de gebruiker op 1:200: regels om
  de 7,5 mm, voorbeeld 26,5 mm breed, tekst op 32,25 mm. Algemene lijnen eerst, dan per
  hoofdgroep (`VOLGORDE`). Kleuren en tegeldikte staan niet in de lagen; ze komen uit een legenda
  die er al is, anders `###`. De maat van een symbool komt uit de inhoud van zijn blok en, voor een
  bob-maat, uit zijn attributen.
- **Dwarsprofiel** (`dwarsprofiel.rs`): regels in `docs/dwarsdoorsnede.md`. Wat nog niet kan, geeft een
  melding in plaats van een half profiel; daarom rekent de tool het profiel eerst helemaal uit
  voordat hij stijlen of blokken in de tekening zet.
- **Commando's zonder NLCS_**: `LEGENDA` en `DWARSPROFIEL` staan los in `command_prefixes`.

## Stijl van de legenda — 2026-12-30

- Een legenda is per bedrijf anders. `legendastijl.rs` bevat wat instelbaar is; de lagen niet, die
  zijn van de NLCS. Dit is stap 1; het dwarsprofiel volgt (eerst diktes en materialen, dan uiterlijk).
- **Volgorde**: de keuze van de gebruiker (`legendastijl.txt`), anders de standaard van het bedrijf,
  anders Standaard. Staat `vast` aan, dan bestaan er alleen bedrijfsstijlen.
- **Eigen woorden heen en terug**: `schrijf` vervangt hele woorden, `herken` draait het om. Zo kan
  het dwarsprofiel een legenda met "betontegel" nog lezen als `btt`.
- **Voorbeeld in het venster**: `voorbeeldtekening` loopt door hetzelfde tekenwerk als de legenda.

## Actualiteit van de BGT — 2026-12-30

`tijdstip_registratie` per object, gezien in de OGC API van PDOK. `creation_date` is het begin van het
object zelf en zegt niets over latere wijzigingen; `lv_publicatiedatum` begint pas in 2016.

## Eigen object onder een hoofdgroep, en de legenda — 2026-12-30

- Een klik op een kop in de boom kiest geen object, dus "+ Eigen" gebruikte het vorige. `eigen_plek`
  kijkt nu eerst naar de aangeklikte rij (`tree_klik`).
- Zonder object erboven heeft een eigen object eigen eigenschappen (`EigenObject::eigenschappen`).
  Bestaand is hoogstens 0.18 mm en vervallen krijgt het `V-`-lijntype als dat bestaat; geteld in
  `all-objects-5-2.csv`. Een oudere versie van de plugin slaat zo'n object over.
- Legenda: "bestaande situatie" staat altijd bovenaan, van de laag `TOPOGRAFIE_BGT` als de tekening
  die heeft. Symbolen staan recht (`recht`): tekst horizontaal, stroomrichting naar rechts.

## Kantopsluitingen uit de BGT staan uit — 2026-12-30

Op verzoek van Guido: het werkte nog niet zoals gehoopt, later weer oppakken. Alleen de knop is weg
(`stijl::KANTEN_AAN`). De regels, de tests en de herkomst (XDATA) op BGT-lijnen blijven, zodat een BGT
van nu later niet opnieuw gedownload hoeft te worden. Eerst vragen wat er misging.

## KLIC importeren (2026-12-30, v2026.53.4)

- `nlcs_core/src/klic.rs` leest de GML (IMKL) met een eigen kleine XML-lezer, zonder extra
  afhankelijkheid; de plugin leest de zip met `zip`, alleen met `deflate-flate2`.
- Discipline altijd `OI`, niet die uit het paneel: `disciplines-5-2.csv` noemt OI "kabels en
  leidingen, bestaande situatie inclusief te verwijderen".
- Niet status `V` voor buiten gebruik: `V` is "vervalt tijdens het project". Het object
  `LOZE LEIDING` zegt wat het is.
- Draaihoeken in de melding lopen met de klok mee; in de tekening is de hoek dus negatief.
- Nagemeten op een echte melding (62 MB XML, ruim 40.000 objecten): ongeveer 15 seconden, en alle lagen
  in de opgeslagen DWG vergeleken met de objectentabellen. Echte meldingen horen niet in de repo.

## NLCS-controle (2026-12-30, v2026.53.4)

- Basis: requirementssoftware 5.2 §2.4 (checklist controle tooling). Die zegt dat een andere
  lijndikte niet gemeld hoeft te worden; op verzoek van Guido telt de grens van één stap uit de
  Formele Beschrijving §3.5.2c wel. In doorsnede (GD) en niet zichtbaar (GN) schuift het midden een
  stap (§3.5.2f en g).
- Alleen lagen met objecten in de tekening of op een layout tellen mee ("actief gebruikte
  objecten"). Lagen in blokken, xref-lagen en Defpoints niet.
- Een eigen paneel en geen venster: het blijft open terwijl u de tekening herstelt. De host houdt een
  paneel open als het opnieuw wordt geregistreerd, dus zo komt er een nieuwe lijst in.
- Hoofdgroep ZZ is een fout (§5.1.3f). Zo kwam ook de fout in de KLIC-import aan het licht.
- Doel van Guido: wat de plugin zelf tekent, moet foutloos door de eigen controle. `voor_element` in
  nlcs_core volgt daarom de hele tabel van §3.5.9; de controle en het maken van lagen gebruiken die
  samen. Dat bracht aan het licht: ZZ en eigen kleuren in het dwarsprofiel, vlakvulling op `-A(D)` in
  dwarsprofiel en KLIC (nu `-V`), `_ITALIC` in plaats van `_CURSIEF`, groene straatnamen en een witte
  pijl in het riool in 3D.
- Bij tegenspraak gaat de tabel van 5.2 voor de Formele Beschrijving 5.0. T35 is in de tabel kleur 40
  (5.0: 50), en T30 staat alleen in de tabel (`(T3.0)`, kleur 160). Waar T30 voor is, staat nergens;
  gevraagd in nl-digigo/NLCS#978.
- Twee groepen (verzoek van Guido): `Fout` mag niet, `Afwijking` mag wel. De Formele Beschrijving
  beslist, want de checklist noemt ook een toegestane afwijking een foutmelding. Andere laagkleur mag
  (§3.5.4b en d), dus ook BGT in PDOK-kleuren en KLIC in KLIC-kleuren. Lijndikte mag een stap (§3.5.2c),
  bij GD ook een pen dunner dan G (§3.5.2f). Ander lijntype en een eigen kleur per object mogen niet
  (§3.5.3, §3.1e). Een maat mag nooit uit elkaar zijn gehaald (§3.1f), behalve wat een netbeheerder zo
  levert (discipline OI). De regel staat per onderdeel in `Punt::regel`.
- Rapport: digiGO eist alleen de NLCS-versie (requirementssoftware §2.2) en de eigen laagnamen (Formele
  Beschrijving §5.1h). De PDF wordt zonder extra afhankelijkheid gemaakt (`controle_rapport.rs`),
  met Helvetica die elke lezer zelf heeft.
- Een echte tekening controleren: `NLCS_DWG=pad cargo test -p nlcs_ocs_plugin -- --ignored
  controleer_bestand --nocapture`, met `NLCS_PDF=pad` ook het rapport.
- Getest in de host: riool in 3D met BGT samen 61 lagen zonder fouten; dwarsprofiel voegt geen nieuwe
  soorten fouten toe. Nog niet zo getest: legenda, taluds, AHN en luchtfoto.
- Nog te doen: herstellen vanuit de lijst.

### Correcties na toetsing (2026-12-31)

- `N-` voor een symbool of arcering: de regel in §5.2.2 en §5.2.3 noemt alleen B, T, V en R, de voorbeelden
  daar zijn `N-AVH-ASFALT-D` en `N-SVW-MARKERING_PIJL_VERDRIJF_LI_5.0`. Alleen de controle herkent `N-`
  (`zonder_nieuw`); `symbol_status_prefix` stuurt ook de symboolkeuze en het wisselen van status. Op een
  andere status is `N-` alleen fout als de bibliotheek daar een eigen versie voor heeft.
- Tekststijl zonder schaal is goed (§4.6.7, tussen rechte haken). Van zo'n stijl vergelijken we alleen de
  code met de laag; de hoogte zelf nog niet.
- Maatstijl: het patroon in §4.5.12 heeft streepjes, de voorbeelden underscores, en
  `NLCS-M500_T25-OPENBOL_X_L2_H1` mengt ze. Daarom is alles goed.
- Vlakvulling op -A is een afwijking: element V bestaat (§5.1.5), een verbod op -A niet (§3.5.5g). Zie
  nl-digigo/NLCS#977. Op -G en -S blijft het een fout.

## Gegevens bij KLIC-onderdelen (2026-12-31)

- Elk onderdeel krijgt een XDATA-record `OPEN_NLCS_KLIC` met teksten `sleutel=waarde`. De host toont die
  via `xdata_properties` in `declarations` (API v69, `crates/ocs_plugin_api/src/host.rs`). Een eigen
  app-naam, want de host verbergt de rest van een record waarvoor rijen zijn opgegeven. De naam moet ook
  in `xdata_apps` staan, in `MANIFEST` en in `plugin.toml`.
- Door `xdata_apps` stuurt de host een dubbelklik op zo'n object naar de plugin. `on_double_click` geeft
  daarom alleen nog `true` bij een talud.
- `toelichting` nemen we niet over: daar staan soms naam en e-mailadres van een medewerker in.
- Rondjes op `KL-OVERIG` en `RI-OVERIG`: punten met `appurtenanceType` "onbekend". In een onderzochte
  melding lagen alle 9 op `KL-OVERIG` en 39 van de 99 bij riool vrij verval op het eind van een
  rioolleiding; de rest lag los. Welke putten zijn, zegt de melding niet.
- Getest: importeren in de host, rijen in Eigenschappen, en 2174 records terug in de opgeslagen DWG.

## KLIC: punten zonder type en vergelijking met andere imports (2026-12-31)

- Vraag: zijn punten met `appurtenanceType` "onbekend" op het eind van een rioolstreng putten? Gemeten op
  46 meldingen (14.394 rioolpunten, van 138.505 punten in totaal), bij gemeenten die het type wel geven. Komen er twee of meer leidingen van
  het vrijvervalriool samen, dan is het in 1346 van 1358 gevallen (99,1%) een put. Bij een leiding is dat
  368 van 779 (47%); de rest is vooral kolk. Daarom alleen bij twee of meer een put.
- Regel in `Riolen::is_put` (`nlcs_core/src/klic.rs`), alleen als de gemeente zelf nergens putten benoemt.
  De soort wordt "put (afgeleid: …)", zodat het geen gegeven van de netbeheerder lijkt.
- Andere onbekende punten staan op `…_ONBEKEND`. NLCS-controle: toegestane afwijking, geen fout.
- 346 putten stonden twee keer in een melding (zelfde netbeheerder, zelfde plek); de tweede vervalt.
- `maatvoeringspijl` is de hele maatlijn, zonder losse `maatvoeringspijlpunt`. Wij tekenden die zonder
  punten. Nu aan beide einden een, nooit langer dan de halve lijn.
- Vergeleken met bestaande DWG's van 37 meldingen uit andere software: elke leiding in de DWG staat ook in
  onze import, op tekeningen na waarin later is geschoven of een andere melding is geplakt. Punten
  (moffen, afsluiters, kranen) ontbreken daar vrijwel allemaal.
- Leidingen waarvan alleen de verwijzing in de melding staat (`link` naar een `UtilityLink` die niet is
  meegeleverd) kunnen we niet tekenen.

## Legenda: netbeheerder en "(bestaand)" (2026-12-31)

- `met_status` zette "(bestaand)" achter alles op status B, dus achter de hele KLIC. Nu alleen als dezelfde
  soort ook nieuw voorkomt, anders zijn de twee regels niet uit elkaar te houden (`samengevoegd`).
- De netbeheerder komt uit de XDATA (`klic::beheerder_van`), kort geschreven met `klic::korte_naam`. Een KLIC
  van voor deze versie heeft die gegevens niet; opnieuw importeren.
- Netbeheerders op dezelfde laag staan op een regel, want de lijn ziet er hetzelfde uit.
- Laagelement `M` en `T..` slaat de legenda over: maat- en aanhaallijnen hebben dezelfde objectnaam als het net.

## Arcering: Associatief en Los per vlak (2026-12-31)

- `arcering.rs`. HPSEPARATE bestaat niet in OCS v2026.53; `separate` zit alleen in het Hatch-venster en
  `HATCHEDIT` (optie H). Die laatste legt de delen boven op de lijnen, dus splitst de plugin zelf en zet
  de nieuwe delen met `set_draw_order` onder het origineel.
- De host meldt eerst het einde van HATCH en dan pas `DocumentChangedDelta`. Die delta is leeg met
  `full_refresh_required`, gezien in de host. Daarom onthouden we `handle_seed` bij de start en lezen we
  de handles daarna met `entities_batch`.
- Associatief uit gaat niet met HPASSOC 0: zonder contour werkt "achter de contour" niet en bedekt een
  vlakvulling de lijnen. We starten altijd met HPASSOC 1 en maken de koppeling daarna los.
- `update_entity` weigert een contour met minder dan drie punten, en een cirkel heeft er twee
  (`halveer_bogen`). `add_entities` weigert dat niet.
- `begin_undo_group_joining`: een keer ongedaan maken haalt alles weg. Getest in de host: alle standen
  van de vinkjes, met een gat, ongedaan maken en opnieuw.
- Alleen voor HATCH op een NLCS-laag. Met de tool uit doet de plugin niets.

## NLCS-controle: gaten gedicht (2026-12-31)

- Tekst zonder schaal in de stijl: de schaal komt uit de andere stijlen in de tekening. Past de hoogte bij een
  daarvan, dan goed; bij precies een schaal en een andere hoogte een fout; anders telt de tekst als niet
  gecontroleerd. Op een layout is 1:1 in mm of m goed, en iets anders niet te zeggen.
- Maatstijl: `dimtxt * dimscale / schaal`. Niet bij annotatief, `dimscale` 0 of een tekststijl met een vaste hoogte.
- Eigen laag zonder tabelregel: alleen wat `voor_element` altijd invult (§3.5.9). Kleur kan niet.
- Vaste kleur of lijntype gelijk aan de laag: afwijking (§3.1e). Lijndikte niet, want die mag per object een stap
  afwijken (§3.5.2d). Verkeersborden houden hun vaste kleuren (§3.5.6f).
- Symbool bij een ander object (§5.2.3g): alleen als `object_symbolen.tsv` het symbool in die hoofdgroep bij een
  object noemt. Een algemenere of fijnere laag van hetzelfde object is goed, en ook wat onze eigen boom aanbiedt.
- `uitgave` in `versie::VERSIES` hoort bij de tag waar de submodule op staat; een test vergelijkt ze.
- `controle::geen_fouten` staat in de tests van talud, riool, AHN, BGT, strengen en kantopsluiting. Dat vond het
  blok `NLCS_TALUD_1` zonder NLCS-naam; het heet nu `SGW-TALUD_1`.

## Meer versies van de NLCS, stap 1 (2026-12-31)

- Waarom: 5.0.2 is de geldende versie, 5.2 nog acceptatie, en er komen er meer. Plan en stap 2:
  `docs/nlcs-versie-kiezen.md`.
- Een actieve versie per thread (`versie::met_versie`) in plaats van een database als parameter: 165 plekken vragen
  de boom of de snapshot op, en die hoeven zo niet te veranderen.
- De plugin raadt de versie niet. In de tekening staat die niet betrouwbaar.
- Na `create_xrecord` in een melding van het paneel geeft `document()` een lege tekening. En `execute_command` met
  ons eigen commando sluit daar het paneel. Beide gezien in de host v2026.53. Daarom eerst controleren, dan bewaren.
- De WH-tabel van 5.0.2 heeft puntkomma's, met komma's in de velden (`255,0`). `parse_row` telt nu welke er meer zijn.
- HC (houtconstructies) heeft in 5.0.2 geen objecttabel.
- Versienummer op 2026.53.6 gezet voor de release, op verzoek van Guido: rapporten van voor en na deze
  wijzigingen zijn zo uit elkaar te houden. De website volgt pas bij de release.

### Tekenen volgens de gekozen versie (stap 2, 2026-12-31)

- `versie::actief()` is nu de versie van de tekening die voor staat. `volg_versie` leest die bij elke
  `dispatch` en bij paneel-, tab- en commandomeldingen, en ververst het paneel als hij verandert.
- Zonder versie in de tekening: een lege krijgt bij het eerste tekencommando de versie voor nieuwe tekeningen
  (`nlcs-versie.txt`, standaard 5.0.2). Staan er al NLCS-lagen in, dan vraagt `VersieDialoog` het een keer.
  `execute_command` doet niets vlak nadat dat venster sluit (host v2026.53), dus het wachtende commando gaat
  direct naar `dispatch`.
- Object-id's zijn stabiel: van de 3588 gedeelde id's zijn er 3564 hetzelfde object en 24 hernoemd. Zo vindt
  `objectnaam` een object uit onze eigen tools terug. Vakdisciplines staan als index in de lijst en 5.2 heeft
  er een meer (BH); bij wisselen gaat de keuze dus op code.
- 103 objecten hebben in 5.0.2 een leeg element, in 5.2 geen een. Leeg lezen we als G.
- 5.0.2 kent geen `aobject`. `aobject_van` neemt die van hetzelfde object in 5.2; 155 van de 166 objecten met
  een -A-laag krijgen zo een arcering.
- FUNDERING_STELSPECIE bestaat niet in 5.0.2; het dwarsprofiel gebruikt dan FUNDERING_ZANDCEMENTSTABILISATIE.
- Symbolen: 829 van de 3570 zijn anders dan in 5.2 of bestaan daar niet; alleen die staan in `data/nlcs-5.0.2`
  en in een eigen release-bestand (`open-nlcs-studio-library-5.0.2.tar.gz`, 17 MB).
- Welk symbool bij welk object hoort, verschilt per versie. `data/object_symbolen_5.0.2.tsv` is de tabel uit
  commit e136e15 (v0.14.0), gemaakt uit de linked data van 5.0.2: elke naam erin staat in de symbolentabel van
  5.0.2. Met de tabel van 5.2 bleven 81 van de 684 objecten met -S zonder symbool (waaronder DWA_RIOOLPUT), nu 8.
- Onze tools noemen symbolen en objecten bij hun naam in 5.2. `SYMBOLEN_502` en `objectnaam` vertalen wat in
  5.0.2 anders heet: BGT-bomen (`SGR-BOOM_01`, kroon van 5 m op ware grootte), kolken, hekken en muren
  (TERREINAFSCHEIDING). `ondergrondlaag` vertaalt terug voor Stijl BGT. Zonder dit vielen ze stil weg. De test
  `symbolen_van_de_tools_kloppen_in_elke_versie` loopt alle combinaties na. Alleen voor een geleideconstructie
  als punt heeft 5.0.2 geen symbool.
- Alle tests met een andere versie: `NLCS_VERSIE=5.0.2 cargo test -p nlcs_ocs_plugin`. Tests die een waarde uit
  5.2 noemen, vallen dan af; de rest wijst op echte verschillen.

### Schaal in de laagnaam als keuze (2027-01-02)

- Sinds v0.20.0 lieten we het schaalsegment altijd weg. Nu is het een vinkje op de tab Instellingen
  (`schaal-in-laagnaam.txt`), standaard uit. §5.1.7 staat de schaal toe na A, S, T en M; G en V krijgen hem nooit en
  Annotatief heeft geen vaste schaal.
- Eigen afwijkingen (`GlobalOverrideStore`) en laagafspraken van het bedrijf gebruiken de naam zonder schaal als
  sleutel. Anders zou een eigen kleur wegvallen zodra iemand het vinkje aanzet. `laag_standaard` las "200" als element.
- De ondergronden (BGT, KLIC enzovoort) en de legenda volgen het vinkje niet.
- Match vergelijkt zonder schaal en tekent daarna op de naam die bij het vinkje hoort.

### Tests bij elke push en release (2027-01-02)

- Tot nu toe draaide er op GitHub geen enkele test, en zette elk platform zijn bestand zelf bij de release. Mislukte er
  een, dan stond er een halve release. Nu: testen, bouwen, en pas publiceren als alle zes bestanden er zijn.
- 21 tests lezen symbolen en arceringen uit de map met instellingen. Op een lege computer vallen ze af; internet hebben
  ze niet nodig.
- Eerste keer op Windows: een test viel af, omdat hij zijn threadnaam (`tests::...`) als mapnaam gebruikte. Dat lag aan
  de test; de plugin maakt zulke namen niet. macOS slaagde meteen.
- Met `--release`, want `panel_def_is_fast` meet tijd en wordt in een debugbouw op een drukke computer te traag.
- Clippy draait er niet: een nieuwe versie met nieuwe regels zou een release tegenhouden.

### Herkomst op elk gedownload object (2027-01-02)

`herkomst.rs`: XDATA onder `OPEN_NLCS_HERKOMST`, als `sleutel=waarde`, op alles uit BGT, Kadaster, GWSW en AHN. Nodig om
later dubbele downloads te herkennen. Het kenmerk voor kantopsluitingen (`OPEN_NLCS_STUDIO`, precies zes waarden) blijft
zoals het was. `laag=` is de laag waarop de plugin het tekende: wijkt de laag nu af, dan heeft de gebruiker het verplaatst.

Waaraan een object te herkennen is, nagekeken in antwoorden van PDOK voor Amsterdam, Breda en Utrecht:

| Bron | Herkennen aan |
|---|---|
| BGT | `lokaal_id`. Eén pand kan meer huisnummers hebben, dus bij teksten ook de plek |
| Kadaster | `identificatie_lokaal_id`; huisnummers hebben alleen een plek |
| GWSW | `uri` en de plek. Aansluitleidingen en -punten hebben geen `uri`, en bij putten ontbreekt hij soms |
| AHN | de plek op het raster; `soort` zegt of de gebruiker het punt zelf aanklikte |

Het `id` van PDOK zelf staat er bewust niet bij: bij GWSW en huisnummers is dat een UUID versie 4, dus willekeurig.

`vervangend_blok` gooide alle XDATA weg. Nu gaan herkomst en KLIC-gegevens mee; de rest niet, want `strengen.rs` en
`talud.rs` bewaren daar handles van het oude object in.

### Antwoorden van de NLCS-beheerder (2027-01-02)

- #977: elk object heeft een kleur voor vlakvulling en mag die altijd krijgen; `V` staat daarom niet in `element`.
- #978: bij maten mogen alle teksthoogtes; de laag eindigt altijd op `M`.
- #979: `M` en `T**` mogen achter de hoofdgroep, het object en het subobject.
- #981: `-SO` is 0,2 bij 1:200 en 0,5 bij 1:500, zonder `-SO` is factor 1. De vier poorten in hekwerken horen `-SO` te zijn;
  over de symbolen in AL beslist 6.0.
- #982: onze tabel klopt, dus `N-WE-AL-HULPLIJN-G` is fout.
- #976, #980, #983: koppeling van symbolen in RI komt in 6.0; NLCS.SHX wordt nog beschikbaar gesteld; over `GBKN` is niets
  besloten, de beheerder zou het object laten vervallen.

### Dubbel importeren (2027-01-02)

`dubbel.rs` zit tussen "de gegevens zijn binnen" en `teken_*`. Staat de bron al in het gebied (of dezelfde KLIC-melding in
de tekening), dan komt er een venster, met **Niets veranderen** als standaard. Vervangen: eerst het nieuwe tekenen, dan het
oude weg, in dezelfde stap voor Ctrl+Z (`sluit_import`).

- Weg gaat wat opnieuw is opgehaald, en wat helemaal in het nieuwe gebied ligt en niet meer in de bron staat. De bronnen
  geven hele objecten, ook als die over de rand van het gebied liggen; er wordt dus niets afgeknipt.
- Bebouwing en namen uit het Kadaster zijn een keuze. Zijn ze niet opgehaald, dan blijven de oude staan.
- Een object is van de gebruiker als de laag (zonder element en schaal, want die verandert **Stijl BGT**) of de ligging
  anders is dan bij het tekenen. Daarvoor staat er `kader=` bij in `OPEN_NLCS_HERKOMST` en `OPEN_NLCS_KLIC`. Zo is ook een
  kopie te herkennen, want die draagt hetzelfde kenmerk. Het nieuwe exemplaar komt er dan niet naast, behalve als het
  origineel er ook nog staat.
- Een blok waarvoor de gebruiker een ander symbool koos, telt niet als eigen werk. Het venster waarschuwt daarvoor.
- Lukt het tekenen niet helemaal, of staat er een laag op slot, dan blijft het oude staan.
- Zonder kenmerk (downloads tot en met v2026.53.7) wordt er nooit iets gewist. BGT, GWSW en AHN zijn dan nog wel te
  herkennen en worden gemeld; het Kadaster niet. KLIC heeft het meldnummer altijd al, maar zonder `kader` is niet te zien
  wat de gebruiker verplaatste. Ook dat staat in het venster.
- Objecten in een onderlegger (xref) en de luchtfoto vallen hierbuiten.

### Percelen gesloten, en geen schaal bij Annotatief (2027-01-02)

- Kadaster: standaard per perceel een gesloten polylijn uit de geometrie van `perceel`. Nagekeken voor het centrum van
  Amsterdam: elk stuk van `kadastralegrens` zit ook in een perceelomtrek. Alleen `GRENS_SECTIE` blijft een losse lijn, want
  die heeft een eigen laag. De standaard is keuze 0: wie het Kadaster al gebruikte, heeft daar ook een 0 bewaard.
  Wisselt iemand bij **Vervangen** van vorm, dan zegt `niet_getekend` welke losse grenzen daarbij horen.
- Schaal in de laagnaam: bij Annotatief kwam die er al niet in. Nu is het vinkje dan ook grijs en uit; de bewaarde keuze
  blijft. Guido bevestigde dat het om annotatief gaat, niet om het vinkje Associatief.
- Een annotatief object op een laag met een schaal is in de controle een fout (besluit Guido). `annotatief.rs` volgt de
  regels van de host (`ocs_model/src/entities/annotative.rs`), want de plugin-API geeft dit niet.

### Arceringen losmaken (2027-01-02)

- `NLCS_ARCERINGEN_LOSMAKEN` splitst met dezelfde `gesplitst` als het vinkje Los per vlak, maar alleen wat de gebruiker
  selecteert (wens Guido: veiliger dan de hele tekening). Een selectie vooraf telt ook.
- Annotatief blijft ongemoeid: de schalen hangen aan het origineel, de andere delen zouden
  ze kwijtraken. Een laag op slot weigert de host; die arceringen worden geteld en gemeld.
- Nagekeken op een kopie van een echte tekening: 20 arceringen werden 67, zonder verschil in beeld, en één keer Ctrl+Z
  draait alles terug.

### Annotatieve teksten en maten (2027-01-02)

- De host vermenigvuldigt de hoogte in een annotatieve stijl met de schaal zoals de tekening die bewaart. Dat verschilt: in een
  tekening in meters maakt de host zelf 1:200 als 1 = 0,2 (`default_scale_unit_factor`), oudere tekeningen hebben 1 = 200.
  De plugin rekende altijd met het tweede, dus nieuwe tekeningen kregen tekst van 0,0005 m. `annotatieschaal::papier_per_mm`
  leidt het nu af uit de naam (1:N) en de verhouding van de huidige schaal.
- Nagekeken in v2026.53, in een lege tekening: 2,5 mm op papier, 0,5 m in het model bij 1:200, en een maat van dezelfde grootte.
- De plugin neemt de laatste vaste schaal alleen over als de tekening nog op 1:1 staat. Een andere schaal heeft iemand zelf
  gekozen, en wisselen verandert wat er van bestaande annotatieve objecten te zien is.
- De keuzelijst toont elke schaal één keer. In sjablonen staan `M_1:200`, `NLCS_M_1:200` en `1:1000` door elkaar; de huidige
  blijft, en anders de naamreeks die het meest voorkomt. De tekening zelf verandert niet.
- `ANNOSCALE` werkt op de ruimte waarin iemand staat; in een layout neemt de plugin niets vanzelf over.

### AHN per versie en het wachtvenster (2027-01-02)

- Elke AHN-versie heeft een eigen subobject, `HOOGTEPUNT_AHN6` (§3.4.1 staat dat toe; de controle noemt het een aanvulling).
  Ook het blok is per versie, want de laag van de attribuutdefinitie zit erin. De dubbelcontrole vergelijkt alleen
  dezelfde versie: een andere is een andere meting.
- `BgtWacht` heeft nu een venster. In v2026.53 sluit de host het als het commando met ESC eindigt (nagekeken in de host).
  De host toont de titel van een venster niet altijd en de eerste knop altijd; daarom staat de bron in de tekst en is
  Stoppen de eerste knop. Enter drukt die niet in.
