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

# De back-up van de vorige versie staat NIET meer naast de echte pluginmap
# (zie $BackupDir hieronder) - die stond tot v0.5.2 op "$PluginDir.backup",
# binnen dezelfde map die Open CAD Studio zelf aftast op elke submap met een
# eigen plugin.toml. Omdat die back-up een volledige kopie was - dus óók met
# plugin.toml, met hetzelfde plugin-id erin - werd hij soms zelf als een
# tweede, losse installatie van dezelfde plugin gezien. Welke van de twee de
# host dan echt laadt hangt af van de (niet-gegarandeerde) volgorde waarin
# het besturingssysteem mappen teruggeeft - soms de juiste, soms de oude
# back-up, zonder enige foutmelding. Dat verklaart een eerder gemeld
# raadsel: de plugin leek succesvol bijgewerkt (plugin.lock.json klopte,
# geen goedkeuringsdialoog), maar gedroeg zich toch als een oudere versie.
# Zie DEVELOPMENT_CONTEXT.md.
$OldStyleBackupDir = "$PluginDir.backup"
if (Test-Path $OldStyleBackupDir) {
    Write-Host "Gevonden: een back-up op de oude (foutgevoelige) plek: $OldStyleBackupDir."
    $antwoord = Read-Host "Verwijderen? [j/N]"
    if ($antwoord -match '^[jJ]') {
        Remove-Item -Recurse -Force $OldStyleBackupDir
    } else {
        Write-Host "Overgeslagen: let op, deze map kan de plugin-installatie blijven verstoren."
    }
}

if (Test-Path $PluginDir) {
    $BackupDir = Join-Path $env:APPDATA "Open-NLCS-Studio\backups\nl.groet.open_nlcs_studio"
    Write-Host "Vorige versie back-uppen naar $BackupDir ..."
    New-Item -ItemType Directory -Force -Path (Split-Path $BackupDir -Parent) | Out-Null
    Remove-Item -Recurse -Force $BackupDir -ErrorAction SilentlyContinue
    Copy-Item -Recurse $PluginDir $BackupDir
}

New-Item -ItemType Directory -Force -Path $PluginDir | Out-Null
$LibraryName = "nlcs_ocs_plugin.dll"
Copy-Item $PluginSrc (Join-Path $PluginDir $LibraryName)
$RustcVersion = (rustc --version).Trim()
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

# Guard against the exact bug class above recurring from any other cause:
# Open CAD Studio discovers a plugin by scanning every *immediate* child
# folder of plugins/ for its own plugin.toml and keying purely on the id
# declared inside it - never on the folder's name. A second folder
# declaring our id (stray copy, manual experiment, ...) would silently and
# non-deterministically race this one. This only checks direct children,
# matching the host's own non-recursive scan exactly.
$PluginsRoot = Join-Path $env:APPDATA "OpenCADStudio\plugins"
$StrayDirs = @()
Get-ChildItem -Path $PluginsRoot -Directory -ErrorAction SilentlyContinue | ForEach-Object {
    $candidateToml = Join-Path $_.FullName "plugin.toml"
    if ((Test-Path $candidateToml) -and ($_.FullName -ne $PluginDir)) {
        $candidateId = [regex]::Match((Get-Content $candidateToml -Raw), '(?m)^id = "(.*)"').Groups[1].Value
        if ($candidateId -eq $PluginId) {
            $StrayDirs += $_.FullName
        }
    }
}
if ($StrayDirs.Count -gt 0) {
    Write-Warning "nog meer map(pen) met plugin-id '$PluginId' gevonden:"
    $StrayDirs | ForEach-Object { Write-Warning "  $_" }
    Write-Warning "Open CAD Studio kan per ongeluk een van deze in plaats van de zojuist geïnstalleerde versie laden. Verwijder ze handmatig."
}

# NLCS-symbolen (blocks) en ruimte voor eigen symbolen (v0.10.0).
$SymbolRoot = Join-Path $env:APPDATA "Open-NLCS-Studio\symbolen"
$SymbolSource = "data\nlcs\symbolen\autocad"
if (Test-Path $SymbolSource) {
    Write-Host ""
    Write-Host "NLCS-symbolen installeren naar $SymbolRoot\nlcs ..."
    $NlcsTarget = Join-Path $SymbolRoot "nlcs"
    if (Test-Path $NlcsTarget) {
        Remove-Item -Recurse -Force $NlcsTarget
    }
    New-Item -ItemType Directory -Force -Path $NlcsTarget | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $SymbolRoot "eigen") | Out-Null
    Copy-Item -Recurse -Force (Join-Path $SymbolSource "*") $NlcsTarget
    # Wat in NLCS 5.0.2 anders is, zie data/nlcs-5.0.2/README.md.
    $OudTarget = Join-Path $SymbolRoot "nlcs-5.0.2"
    if (Test-Path $OudTarget) {
        Remove-Item -Recurse -Force $OudTarget
    }
    New-Item -ItemType Directory -Force -Path $OudTarget | Out-Null
    Copy-Item -Recurse -Force "data\nlcs-5.0.2\symbolen\*" $OudTarget
    $Leesmij = Join-Path $SymbolRoot "eigen\LEESMIJ.txt"
    if (-not (Test-Path $Leesmij)) {
        @"
Eigen symbolen voor Open NLCS Studio
====================================

Zet hier je eigen DWG-bestanden (.dwg). De plugin toont ze in het tabblad
"Symbolen" van het NLCS-paneel, met het label [eigen]. Submappen mogen ook.

De standaardsymbolen van NLCS staan in de map "nlcs" hiernaast. Die map
wordt bijwerken van de plugin opnieuw gevuld; zet daar niets eigens in.
"@ | Set-Content -Encoding UTF8 $Leesmij
    }
    $NlcsAantal = @(Get-ChildItem -Path (Join-Path $SymbolRoot "nlcs") -Recurse -Filter *.dwg -File).Count
    $EigenAantal = @(Get-ChildItem -Path (Join-Path $SymbolRoot "eigen") -Recurse -Filter *.dwg -File).Count
    Write-Host "Symbolen beschikbaar: $NlcsAantal NLCS, $EigenAantal eigen. Eigen symbolen toevoegen kan in $SymbolRoot\eigen."
} else {
    Write-Warning "data\nlcs\symbolen\autocad ontbreekt; NLCS-symbolen niet gekopieerd."
}

# NLCS-arceringen (v0.21.0): Open CAD Studio leest .pat-bestanden bij het
# opstarten uit zijn patterns-configmap (eenmalig). Kopieer de 393 NLCS-
# patronen daarheen; bestaande, niet-NLCS patronen blijven staan.
$PatternDir = Join-Path $env:APPDATA "OpenCADStudio\patterns"
$PatternSource = "data\nlcs\arceringen"
if (Test-Path $PatternSource) {
    Write-Host ""
    Write-Host "NLCS-arceringen installeren naar $PatternDir ..."
    New-Item -ItemType Directory -Force -Path $PatternDir | Out-Null
    Copy-Item -Recurse -Force (Join-Path $PatternSource "*") $PatternDir
    Copy-Item -Recurse -Force "data\nlcs-5.0.2\arceringen\*" $PatternDir
    $PatroonAantal = @(Get-ChildItem -Path $PatternDir -Filter *.pat -File).Count
    Write-Host "Arceringen beschikbaar: $PatroonAantal patronen in $PatternDir."
} else {
    Write-Warning "data\nlcs\arceringen ontbreekt; NLCS-arceringen niet gekopieerd."
}

# NLCS-lettertypen (v0.23.0): de maatvoeringsstijl NLCS-ISO gebruikt
# NLCS-ISO.ttf uit de fonts-configmap van Open CAD Studio.
$FontDir = Join-Path $env:APPDATA "OpenCADStudio\fonts"
$FontSource = "data\nlcs\font"
if (Test-Path $FontSource) {
    Write-Host ""
    Write-Host "NLCS-lettertypen installeren naar $FontDir ..."
    New-Item -ItemType Directory -Force -Path $FontDir | Out-Null
    Get-ChildItem -Path $FontSource -File | Where-Object { $_.Extension -in ".ttf", ".shx" } | Copy-Item -Destination $FontDir -Force
    $FontAantal = @(Get-ChildItem -Path $FontDir -File | Where-Object { $_.Extension -in ".ttf", ".shx" }).Count
    Write-Host "Lettertypen beschikbaar: $FontAantal in $FontDir."
} else {
    Write-Warning "data\nlcs\font ontbreekt; NLCS-lettertypen niet gekopieerd."
}

Write-Host ""
Write-Host "Klaar. Start Open CAD Studio opnieuw."
