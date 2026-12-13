# Bouwt het Rust-workspace en test het. Op Windows is er in Fase 1 nog geen
# echte Open CAD Studio-plugin om te installeren (crates/nlcs_ocs_plugin is
# nog een leeg scaffold) — dat komt in Fase 2. Dit script doet daarom nu:
# gereedschap controleren, bouwen, testen, en de resultaten tonen die je met
# TESTEN.md kunt vergelijken.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "FOUT: 'cargo' is niet gevonden. Installeer de Rust-toolchain via https://rustup.rs en probeer het opnieuw. (Op NixOS is er een flake.nix met devShell; op Windows gebruik je rustup direct.)"
    exit 1
}

Write-Host "Bouwen (cargo build --workspace) ..."
cargo build --workspace

Write-Host ""
Write-Host "Testen (cargo test --workspace) ..."
cargo test --workspace

Write-Host ""
Write-Host "Lagenlijst.csv exporteren (voor controle in een spreadsheet) ..."
cargo run -q -p nlcs_zoek -- --export-lagenlijst test/output/lagenlijst.csv

Write-Host ""
Write-Host "Klaar. Er is in Fase 1 nog geen Open CAD Studio-plugin om te installeren"
Write-Host "— dat komt in Fase 2. Gebruik 'nlcs-zoek' om de data te controleren,"
Write-Host "zie TESTEN.md voor voorbeelden."
