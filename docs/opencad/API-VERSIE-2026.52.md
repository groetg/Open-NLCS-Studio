# Open CAD Studio v2026.52 en API-versie 81 — onderzoek

Datum: 2026-12-21.
Status: **alleen onderzoek/documentatie; er is niets opnieuw gepind of gebouwd.**
Onderzocht: Open CAD Studio tag `v2026.52` (annotated tag-object
`d81ed0d17ef749d568bf1faa482067e2d1007e0e`, gepelde commit
`a9f1cba740f1cf0665d356f4d4ab710a8258600b`) tegen de huidige pin
`v2026.51` (tag-object `53a24dd4...`, gepelde commit
`ea0f51e65c546198bba333c95afff016d5f1866f`).

## Kernconclusie

1. De opgegeven sprong klopt: `API_VERSION` is in `v2026.52` **81**
   (`crates/ocs_plugin_api/src/manifest.rs:479`), in `v2026.51` **66**
   (`crates/ocs_plugin_api/src/manifest.rs:412`). `API_VERSION_MIN_SUPPORTED`
   blijft **3** (`v2026.52` `manifest.rs:486`) en
   `host_accepts_plugin_version(66)` is dus `true` (`manifest.rs:524-525`).
   Het is **geen hernummering**: elke major 67..81 heeft in de bron een eigen,
   aaneengesloten additieve wijziging (`manifest.rs:412-478`).
2. **Toch is "op 66 blijven" niet veilig op een v2026.52-host.** Sinds API
   v14 (self-hosted plugins) controleert de host ook de
   `wire_schema`-vingerafdruk van de codec-vormen, los van de API-major.
   De huidige plugin (gebouwd tegen v2026.51) heeft
   `wire_schema = "a7aaeb1c3d6954d0"`; de v2026.52-bron met zijn eigen
   Cargo.lock levert `wire_schema = "5a27ddbe4ef52f3a"`. Die controle staat
   in `crates/ocs_plugin_api/src/runner.rs:73-81` (v2026.52) en weigert de
   plugin voordat hij echt draait. De host zet zijn schema in
   `OCS_WIRE_SCHEMA` (`crates/ocs_plugin_api/src/process.rs:816-818`).
   Conclusie: **herpinnen en herbouwen is nodig om op v2026.52 te laden**,
   ondanks dat de API-major 66 binnen `3..81` valt.
3. De `acadrust_source`-pin in `plugin.toml` moet bij die herpin **ook**
   mee: host v2026.52 gebruikt `opencaddocument` op
   `d3f38625c2c33f0af751a4c9bf0a58aee2540676` in plaats van
   `def3ebf3ee8da55578233f18ef2c4e818d7124f6`
   (`v2026.52` `Cargo.toml:81` / `Cargo.lock:5357-5359`). De directe
   `acadrust`-dependency in `crates/nlcs_ocs_plugin/Cargo.toml:32` moet van
   `5dc5c6c0...` naar `c5af96adb99b52a05f39b1aed813fc1a46a2b38a`
   (`v2026.52` `Cargo.lock:137-139`).
4. Inhoudelijk lost deze release **één** eerder gedocumenteerde beperking
   direct op: **API v78** maakt per rij uitgrijzen in een `ListBox` mogelijk.
   De andere 14 majors (v67-v77, v79-v81) raken Open NLCS Studio nu niet of
   slechts zijdelings; zie de tabel hieronder.

## 1. Broncontrole v2026.52

### Versie en backwards-compatibility

- `crates/ocs_plugin_api/src/manifest.rs:479` op tag `v2026.52`:
  `pub const API_VERSION: u32 = 81;`
- `crates/ocs_plugin_api/src/manifest.rs:486`:
  `pub const API_VERSION_MIN_SUPPORTED: u32 = 3;`
- `crates/ocs_plugin_api/src/manifest.rs:524-525`:
  `host_accepts_plugin_version(plugin_major)` accepteert
  `plugin_major >= API_VERSION_MIN_SUPPORTED && plugin_major <= effective_max_api_version()`.
  Met de standaardwaarde van `effective_max_api_version()` = 81
  (`manifest.rs:512-518`) is 66 dus toegestaan op de API-major-poort.
- Maar `crates/ocs_plugin_api/src/runner.rs:73-81` voegt voor API >= 14
  (`SELF_HOSTED_API_VERSION`, `version_info.rs:55`) de `wire_schema`-check
  toe; zie de kernconclusie hierboven.

### Waarom de sprong 66 -> 81 zo groot lijkt

De release notes noemen alleen "Plugin API v67" als kop
(`changelogs/v2026.52.md:3`, `:10`, `CHANGELOG.md:12`), maar de
manifest-commentaren op de tag zelf beschrijven v67 t/m v81 allemaal
(`manifest.rs:412-478`). De API-nummering is dus niet dubbel gebruikt of
opnieuw genummerd: er zijn in de week tussen v51 en v52 vijftien losse
additieve API-wijzigingen geland (de tag vergelijkt 1069 commits). De
release-notes zijn simpelweg onvolledig over de tussenliggende majors, zoals
ook v2026.51's `changelogs/v2026.51.md` op de tag nog "Nothing yet" bovenaan
had terwijl `manifest.rs` al op 66 stond.

### `wire_schema` concreet

Lokaal gegenereerd uit de tag-bron en de tag-Cargo.lock (via `build.rs`,
die `type_registry.json` hasht met FNV-1a, `crates/ocs_plugin_api/build.rs:1326-1334`):

| Bron | `acadrust`/`opencaddocument` | `wire_schema` |
| :--- | :--- | :--- |
| v2026.51 (huidige plugin) | `acadrust 5dc5c6c0...`, `opencaddocument def3ebf3...` | `a7aaeb1c3d6954d0` |
| v2026.52 | `acadrust c5af96ad...`, `opencaddocument d3f38625...` | `5a27ddbe4ef52f3a` |

De plugin bouwt nu met `wire_schema = "a7aaeb1c3d6954d0"` in zijn
`target/.../build/ocs_plugin_api-*/out/version_info.json`; v2026.52's
`runner.rs` vergelijkt dat met `OCS_WIRE_SCHEMA` en stopt bij verschil met:
"plugin reads codec types of wire schema ..., but the host writes ...".

Nuance: de officiële asset `OpenCADStudio-v2026.52-plugin-compat.json` die de
release-workflow vanaf v2026.52 uploadt
(`.github/workflows/release.yml` van v2026.52, regels 201-211) staat niet in
de release-assets en geeft 404. De waarde hierboven is dus berekend uit de
tag-bron, niet uit die asset. De officiële controle is een echte start van
v2026.52; zie "Niet geverifieerd" onderaan.

## 2. Nieuwe API-mogelijkheden v67..v81 en relevantie voor Open NLCS Studio

Bron: commentaren in `crates/ocs_plugin_api/src/manifest.rs:412-478` op
tag `v2026.52`; waar van toepassing aangevuld met `host.rs`/`dialog.rs`.

| Major | Wat | Relevant voor Open NLCS Studio? |
| :--- | :--- | :--- |
| v67 | `HostApi::plot_media_names` (papierformaten van plotdevice) | Nee. De plugin plot niet. |
| v68 | `TableOperation::CivilProfileViewStyleSet` | Nee. Geen Civil-profilewerk. |
| v69 | `xdata_properties` in `BuiltinPlugin::declarations`: `key=value`-strings uit eigen XDATA als rijen in het Eigenschappenvenster | **Mogelijk later relevant.** In `DEVELOPMENT_CONTEXT.md:330-331` staat dat `PerDrawingOverrides` alleen in-memory is en dat "reading/writing this from a live drawing's XDATA is Fase 2+ plugin work". v69 is alleen de weergavekant in het Eigenschappenvenster (documentatie `host.rs:1664-1671`); de plugin moet die XDATA-records zelf schrijven en `declarations()` vullen. De plugin declareert nu alleen `xdata_apps` (`lib.rs:125`) en heeft geen `declarations()`/XDATA-schrijfacties. |
| v70 | `SetPluginGripsBased` / `PluginGripBased`: aangepaste grips met een eigen meetpunt voor ortho/polar | Nee. De plugin gebruikt geen custom grips. |
| v71 | `InteractiveCommand::drafting_base`: meetpunt voor ortho/polar bij interactieve commando's | Beperkt/nee. `SymbolPlaceCommand` (`lib.rs:2879`) plaatst één punt en vraagt daarna attributen; dat is geen keten van opeenvolgende segmenten zoals v71 beschrijft (`manifest.rs:430-435`). |
| v72 | `TableOperation::CivilTinSurfaceCreate` | Nee. Geen Civil-surfaces. |
| v73 | `TableOperation::CivilAlignmentCreate` | Nee. |
| v74 | `TableOperation::CivilProfileCreate` | Nee. |
| v75 | `entity.create@1` met `/civil/name` en `/common/layer` voor `cogo_point` | Nee. De plugin maakt geen COGO-points. |
| v76 | `TableOperation::GroupRename` | Nee. |
| v77 | `CivilSurfaceStyleSet`, `CivilSurfaceContourIntervalsSet`, `CivilSurfaceStyleComponentsSet` | Nee. |
| v78 | `ListBox`-rij uitschakelen via `dialog::list_row_id` in `disabled` of `DialogValue::Enabled` | **Ja, direct relevant.** Dit is precies de beperking die in `DEVELOPMENT_CONTEXT.md:2951` staat: objecten zonder symbool worden in de Symbolen-boom verborgen "omdat ListBox per rij niet kan uitgrijzen" (ook `lib.rs:2584-2586`). En `lib.rs:4573-4578` gebruikt noodgedwongen een ` (n.v.t.)`-tekstachtervoegsel omdat er geen per-rij-tekstkleur is; een disabled rij kleurt de host zelf grijs. Dit lost nog steeds niet het ontbreken van een echte boomwidget op (`DEVELOPMENT_CONTEXT.md:699-702`, `:1134-1136`). |
| v79 | `DialogControl::Popup`: triggerknop die een popup met controls opent | Nee/hooguit UI-gemak. Lost de ontbrekende boomwidget niet op; geen gedocumenteerde beperking die dit nu raakt. |
| v80 | `TableOperation::CivilStyleDuplicate` | Nee. |
| v81 | `HostApi::set_draw_order` / `DrawOrderPlacement`: entiteiten voor/achter/onder/boven andere zetten | **Mogelijk later relevant**, maar niet als bestaande gedocumenteerde beperking in `DEVELOPMENT_CONTEXT.md` (geen vermelding van tekenvolgorde). Zou nuttig kunnen zijn om ingevoegde symbolen/bestanden boven bestaande hatches/vlakvullingen te houden; nu geen bestaande klacht of open punt. |

Blijft staan: de `DialogControl`-lijst heeft ook na v79 nog steeds geen
tree/outline-widget; de eerdere vaststellingen daarover
(`DEVELOPMENT_CONTEXT.md:699-702`, `:1134-1136`) blijven geldig.

## 3. Moet de plugin opnieuw gepind worden?

**Advies: ja, bij ondersteuning van Open CAD Studio v2026.52 is herpinnen en
herbouwen nodig.** De API-major-poort laat 66 door, maar de `wire_schema`-gate
weigert de bestaande v2026.51-build. Voorlopig op 66 blijven kan alleen als
gebruikers nog op v2026.51-host blijven; op v2026.52 laadt de huidige build
naar verwachting niet.

Concreet vraagt een herpin (na jouw akkoord) dit:

1. **`crates/nlcs_ocs_plugin/Cargo.toml:25`**:
   `ocs_plugin_api`-rev `ea0f51e65c54...` ->
   **`a9f1cba740f1cf0665d356f4d4ab710a8258600b`** (de gepelde commit van
   tag `v2026.52`; `d81ed0d17ef7...` is het annotated-tag-object, niet de
   commit). Commentaar bijwerken.
2. **`crates/nlcs_ocs_plugin/Cargo.toml:32`**: directe `acadrust`-rev
   `5dc5c6c06044...` -> **`c5af96adb99b52a05f39b1aed813fc1a46a2b38a`**.
3. **`crates/nlcs_ocs_plugin/plugin.toml:21`**: `api_version = 66` ->
   **`api_version = 81`**. De binary rapporteert
   `ApiVersion::CURRENT` uit de gepinde `ocs_plugin_api`
   (`crates/nlcs_ocs_plugin/src/lib.rs:123`), dus 81 en `plugin.toml` moeten
   gelijk blijven.
4. **`crates/nlcs_ocs_plugin/plugin.toml:23`**: `acadrust_source` ->
   `git+https://github.com/HakanSeven12/opencaddocument.git?rev=d3f38625c2c33f0af751a4c9bf0a58aee2540676#d3f38625c2c33f0af751a4c9bf0a58aee2540676`.
5. **`Cargo.lock`** opnieuw genereren; controleer daarna dat
   `ocs_plugin_api`, `opencaddocument`, `acadrust` en eventuele
   transitieve git-dependencies de v2026.52-commits hebben. De eigen
   `version_info.json` moet `wire_schema = "5a27ddbe4ef52f3a"` geven.
6. **Optioneel, wel netjes**: in `plugin.toml` `wire_schema` opnemen
   (v2026.52's eigen `docs/plugin-template/plugin.toml` heeft
   `wire_schema = "__WIRE_SCHEMA__"`), zodat de host de plugin al vóór het
   starten van de runner als incompatibel kan markeren in plaats van pas in
   de runner. Onze `.github/workflows/release.yml:57-58` vult nu alleen
   `__RUSTC_VERSION__`; als je een placeholder toevoegt, moet dat script
   (en `scripts/test-install.sh`/`.ps1`) die ook vullen, of zet de waarde
   direct vast. Nodig voor laden is het niet: zonder `wire_schema` in
   `plugin.toml` valt de host terug op de runner-check
   (`plugin_catalog.rs:156-173`).
7. **Verwacht geen inhoudelijke Rust-codewijziging**: de nieuwe
   `HostApi`-methoden hebben defaults, `TableOperation` is
   `#[non_exhaustive]` (`host.rs:77`, `:234`), de mock-host in
   `lib.rs:7965` heeft al een `_ =>`-arm, en de plugin gebruikt geen van de
   nieuwe v67-v81-types. Dat is een broninschatting; `cargo build`/`test`
   moet na akkoord bevestigen.
8. **Stale commentaren**: `plugin.toml:11-20`, `Cargo.toml:14-24` en
   `.github/workflows/release.yml:37-44` noemen nog v2026.49/v2026.51 en
   API 66/46; bij een herpin gelijk bijwerken.

## 4. `acadrust_source`-pin

Ja, die moet mee. De historische naam `acadrust_source` pinnt in dit project
de `opencaddocument`-commit (zie `DEVELOPMENT_CONTEXT.md:1540-1554`). De
host-resolutie op v2026.52 is:

- `Cargo.toml:81` (root van OpenCADStudio): `opencaddocument` op rev
  `d3f38625c2c33f0af751a4c9bf0a58aee2540676`;
- `Cargo.lock:5357-5359`: idem, bevestigd;
- `Cargo.lock:137-139`: `acadrust` resolvt naar
  `c5af96adb99b52a05f39b1aed813fc1a46a2b38a` (via
  `opencaddocument`'s eigen `Cargo.toml:21`).

De huidige `plugin.toml:23` en `Cargo.toml:32` gebruiken nog de
v2026.51-commits (`def3ebf3...` en `5dc5c6c0...`). Die moeten dus samen met
de API-pin bewegen, ook al is `acadrust_source` voor API >= 14 formeel niet
meer de ladingspoort (de host gebruikt dan `wire_schema`); het is de
documentatie/consistentie-pin en de directe `acadrust`-build van de plugin.

## Niet geverifieerd (geen echte Open CAD Studio v2026.52-sessie)

- Of de echte v2026.52-host de huidige v2026.51-build inderdaad weigert en
  de herbouwde v81-build wél laadt; dat kan alleen in een echte interactieve
  sessie (of met de officiële `-plugin-compat.json`, die nu ontbreekt).
- Of de plugin na herpinnen zonder broncodewijzigingen compileert en alle
  tests groen blijven (deze ronde is niets gebouwd of gepind).
- De GUI-effecten van v78 (uitgegrijsde `ListBox`-rijen), v79 (Popup) en
  v81 (draw order) in het echte paneel.
- Of `PerDrawingOverrides`-opslag via XDATA met v69 in de praktijk werkt;
  dat vergt eerst plugin-code die XDATA schrijft/leest en een echte
  tekening-sessie.
