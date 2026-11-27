# Buduje "Generator tablic.exe" i kopiuje go do folderu nadrzędnego (_generator_tablic).
# Wymaga Rust (rustup, toolchain MSVC) - ten sam zestaw, którym budowany jest openOMSI Solver Edition.
#
#   powershell -ExecutionPolicy Bypass -File zbuduj.ps1
#
# Pliki pośrednie kompilacji trafiają do %TEMP%\generator-tablic-target (można je usunąć w każdej chwili).

$ErrorActionPreference = 'Stop'
$zrodla = $PSScriptRoot
$cel = Split-Path -Parent $zrodla
$env:CARGO_TARGET_DIR = Join-Path $env:TEMP 'generator-tablic-target'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $env:PATH += ";$env:USERPROFILE\.cargo\bin"
}

Push-Location $zrodla
try {
    cargo test --release
    if ($LASTEXITCODE -ne 0) { throw 'Testy nie przeszły.' }
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw 'Kompilacja nie powiodła się.' }
}
finally {
    Pop-Location
}

$exe = Join-Path $env:CARGO_TARGET_DIR 'release\generator-tablic.exe'
Copy-Item $exe (Join-Path $cel 'Generator tablic.exe') -Force
Write-Host "Gotowe: $(Join-Path $cel 'Generator tablic.exe')"
