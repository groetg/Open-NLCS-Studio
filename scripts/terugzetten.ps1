# Zet de vorige versie van de Open CAD Studio-plugin terug vanuit de backup
# die test-install.ps1 maakte vóór de laatste installatie.
$ErrorActionPreference = "Stop"
$PluginDir = Join-Path $env:APPDATA "OpenCADStudio\plugins\nl.groet.open_nlcs_studio"
$BackupDir = "$PluginDir.backup"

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
Write-Host "Vorige versie teruggezet. Start Open CAD Studio opnieuw."
