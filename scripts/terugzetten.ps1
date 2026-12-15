# Zet de vorige versie van de Open CAD Studio-plugin terug vanuit de backup
# die test-install.ps1 maakte vóór de laatste installatie.
$ErrorActionPreference = "Stop"
$PluginDir = Join-Path $env:APPDATA "OpenCADStudio\plugins\nl.groet.open_nlcs_studio"
$BackupDir = Join-Path $env:APPDATA "Open-NLCS-Studio\backups\nl.groet.open_nlcs_studio"

if (-not (Test-Path $BackupDir)) {
    Write-Error "Geen back-up gevonden ($BackupDir). Er is niets om terug te zetten."
    exit 1
}

if (Get-Process -Name "OpenCADStudio" -ErrorAction SilentlyContinue) {
    $antwoord = Read-Host "Open CAD Studio draait nog. Afsluiten om terug te zetten? [j/N]"
    if ($antwoord -match '^[jJ]') {
        Stop-Process -Name "OpenCADStudio" -Force
        Start-Sleep -Seconds 1
    } else {
        Write-Host "Gestopt: sluit Open CAD Studio zelf af en probeer het opnieuw."
        exit 1
    }
}

Remove-Item -Recurse -Force $PluginDir
Move-Item $BackupDir $PluginDir

# Zonder dit zou plugin.lock.json nog de hash van de nieuwere (net
# teruggedraaide) versie bevatten, zodat Open CAD Studio de teruggezette
# (oudere) binary als "gewijzigd" ziet en een goedkeuringsdialoog + dubbele
# herstart vereist - zie test-install.ps1 voor dezelfde logica.
$LibraryName = "nlcs_ocs_plugin.dll"
$PluginTomlPath = Join-Path $PluginDir "plugin.toml"
$LibraryPath = Join-Path $PluginDir $LibraryName
if ((Get-Command cargo -ErrorAction SilentlyContinue) -and (Test-Path $PluginTomlPath) -and (Test-Path $LibraryPath)) {
    Write-Host ""
    Write-Host "plugin.lock.json bijwerken naar de teruggezette versie ..."
    $PluginToml = Get-Content $PluginTomlPath -Raw
    $PluginId = [regex]::Match($PluginToml, '(?m)^id = "(.*)"').Groups[1].Value
    $PluginVersion = [regex]::Match($PluginToml, '(?m)^version = "(.*)"').Groups[1].Value
    $PluginRepository = [regex]::Match($PluginToml, '(?m)^repository = "(.*)"').Groups[1].Value
    $PluginSha256 = (Get-FileHash $LibraryPath -Algorithm SHA256).Hash.ToLower()
    $LockFile = Join-Path $env:APPDATA "OpenCADStudio\plugins\plugin.lock.json"
    Push-Location (Join-Path $PSScriptRoot "..")
    cargo run -q -p nlcs_lock_update -- $LockFile $PluginId $PluginSha256 $LibraryName $PluginVersion $PluginRepository
    $LockUpdateExitCode = $LASTEXITCODE
    Pop-Location
    if ($LockUpdateExitCode -eq 0) {
        Write-Host "Gelukt: $LockFile is bijgewerkt, één herstart zou genoeg moeten zijn."
    } else {
        Write-Warning "Niet gelukt (zie hierboven): terugzetten is wel geslaagd, maar reken erop dat je de wijziging in Open CAD Studio moet goedkeuren en daarna nog een keer moet herstarten voordat de teruggezette versie echt laadt."
    }
}

Write-Host "Vorige versie teruggezet. Start Open CAD Studio opnieuw."
