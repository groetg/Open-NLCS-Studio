# Verwijdert de Open CAD Studio-plugin volledig (ook de back-up).
$ErrorActionPreference = "Stop"
$PluginDir = Join-Path $env:APPDATA "OpenCADStudio\plugins\nl.groet.open_nlcs_studio"
$BackupDir = "$PluginDir.backup"

if (-not (Test-Path $PluginDir) -and -not (Test-Path $BackupDir)) {
    Write-Host "Er is geen Open NLCS Studio-plugin geïnstalleerd."
    exit 0
}

if (Get-Process -Name "OpenCADStudio" -ErrorAction SilentlyContinue) {
    $antwoord = Read-Host "Open CAD Studio draait nog. Afsluiten om te verwijderen? [j/N]"
    if ($antwoord -match '^[jJ]') {
        Stop-Process -Name "OpenCADStudio" -Force
        Start-Sleep -Seconds 1
    } else {
        Write-Host "Gestopt: sluit Open CAD Studio zelf af en probeer het opnieuw."
        exit 1
    }
}

Remove-Item -Recurse -Force $PluginDir -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force $BackupDir -ErrorAction SilentlyContinue
Write-Host "Open NLCS Studio-plugin verwijderd."
