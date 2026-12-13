# Fase 1: er is nog geen geïnstalleerde Open CAD Studio-plugin om te
# verwijderen. Dit script bestaat nu als placeholder; vanaf Fase 2 verwijdert
# het de pluginmap (%APPDATA%\OpenCADStudio\plugins\nl.groet.nlcs_opentool\).
$PluginDir = Join-Path $env:APPDATA "OpenCADStudio\plugins\nl.groet.nlcs_opentool"
if (Test-Path $PluginDir) {
    Write-Host "Gevonden: $PluginDir"
    Write-Host "Dit zou in een latere fase verwijderd worden. In Fase 1 is deze map"
    Write-Host "nog nooit door dit project aangemaakt — als hij toch bestaat, is hij"
    Write-Host "niet door deze scripts neergezet en raak ik hem niet aan."
} else {
    Write-Host "Er is in Fase 1 nog geen geïnstalleerde Open CAD Studio-plugin om te verwijderen."
}
