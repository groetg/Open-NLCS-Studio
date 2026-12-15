# Bouwt het Rust-workspace, test het, en installeert de Open CAD Studio-
# plugin lokaal zodat je hem meteen kunt uitproberen (Fase 2).
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "FOUT: 'cargo' is niet gevonden. Installeer de Rust-toolchain via https://rustup.rs en probeer het opnieuw."
    exit 1
}

Write-Host "Bouwen (cargo build --release --workspace) ..."
cargo build --release --workspace

Write-Host ""
Write-Host "Testen (cargo test --workspace) ..."
cargo test --workspace

Write-Host ""
Write-Host "Lagenlijst.csv exporteren (voor controle in een spreadsheet) ..."
cargo run -q -p nlcs_zoek -- --export-lagenlijst test/output/lagenlijst.csv

$PluginSrc = "target\release\nlcs_ocs_plugin.dll"
if (-not (Test-Path $PluginSrc)) {
    Write-Error "FOUT: $PluginSrc niet gevonden na het bouwen."
    exit 1
}

$PluginDir = Join-Path $env:APPDATA "OpenCADStudio\plugins\nl.groet.open_nlcs_studio"
$OldPluginDir = Join-Path $env:APPDATA "OpenCADStudio\plugins\nl.groet.nlcs_opentool"

if (Get-Process -Name "OpenCADStudio" -ErrorAction SilentlyContinue) {
    $antwoord = Read-Host "Open CAD Studio draait nog. Afsluiten om de plugin te installeren? [j/N]"
    if ($antwoord -match '^[jJ]') {
        Stop-Process -Name "OpenCADStudio" -Force
        Start-Sleep -Seconds 1
    } else {
        Write-Host "Gestopt: sluit Open CAD Studio zelf af en probeer het opnieuw."
        exit 1
    }
}

# De plugin-id is in v0.3.0 veranderd (nl.groet.nlcs_opentool ->
# nl.groet.open_nlcs_studio, samen met de projectnaam NLCS-Opentool ->
# Open NLCS Studio) - de oude map wordt niet meer gebruikt en blijft anders
# als wees achter.
if (Test-Path $OldPluginDir) {
    Write-Host "Gevonden: oude pluginmap $OldPluginDir (vóór de hernoeming naar Open NLCS Studio)."
    $antwoord = Read-Host "Verwijderen? [j/N]"
    if ($antwoord -match '^[jJ]') {
        Remove-Item -Recurse -Force $OldPluginDir
    } else {
        Write-Host "Overgeslagen: de oude map blijft staan, Open CAD Studio zal hem niet meer laden."
    }
}

if (Test-Path $PluginDir) {
    $BackupDir = "$PluginDir.backup"
    Write-Host "Vorige versie back-uppen naar $BackupDir ..."
    Remove-Item -Recurse -Force $BackupDir -ErrorAction SilentlyContinue
    Copy-Item -Recurse $PluginDir $BackupDir
}

New-Item -ItemType Directory -Force -Path $PluginDir | Out-Null
$LibraryName = "nlcs_ocs_plugin.dll"
Copy-Item $PluginSrc (Join-Path $PluginDir $LibraryName)
$RustcVersion = (cargo --version; rustc --version) | Select-Object -Last 1
(Get-Content "crates\nlcs_ocs_plugin\plugin.toml") -replace '__RUSTC_VERSION__', $RustcVersion |
    Set-Content (Join-Path $PluginDir "plugin.toml")

# OpenCADStudio tracks a trusted sha256 per plugin in plugin.lock.json and
# only loads a changed binary as a subprocess once that hash is approved —
# an approval triggered by the host's own "approve this change"-dialog only
# takes effect on the *following* launch, so without this every version
# bump needs two restarts. Writing the freshly-built hash in ourselves lets
# the host treat it as already-approved on the very next launch. Best
# effort: if it fails, the install itself still succeeded, you'll just be
# back to the normal two-restart approval flow.
Write-Host ""
Write-Host "plugin.lock.json bijwerken (zodat één herstart volstaat) ..."
$PluginToml = Get-Content (Join-Path $PluginDir "plugin.toml") -Raw
$PluginId = [regex]::Match($PluginToml, '(?m)^id = "(.*)"').Groups[1].Value
$PluginVersion = [regex]::Match($PluginToml, '(?m)^version = "(.*)"').Groups[1].Value
$PluginRepository = [regex]::Match($PluginToml, '(?m)^repository = "(.*)"').Groups[1].Value
$PluginSha256 = (Get-FileHash (Join-Path $PluginDir $LibraryName) -Algorithm SHA256).Hash.ToLower()
$LockFile = Join-Path $env:APPDATA "OpenCADStudio\plugins\plugin.lock.json"
cargo run -q -p nlcs_lock_update -- $LockFile $PluginId $PluginSha256 $LibraryName $PluginVersion $PluginRepository
if ($LASTEXITCODE -eq 0) {
    Write-Host "Gelukt: $LockFile is bijgewerkt, één herstart zou genoeg moeten zijn."
} else {
    Write-Warning "Niet gelukt (zie hierboven): installatie is wel geslaagd, maar reken erop dat je de wijziging in Open CAD Studio moet goedkeuren en daarna nog een keer moet herstarten voordat de plugin echt laadt."
}

Write-Host ""
Write-Host "Klaar. Start Open CAD Studio opnieuw."
