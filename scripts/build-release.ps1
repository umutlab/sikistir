# Builds the installer and the portable zip without the builder's folder names in them.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)

# Rust records source paths in the program; under the profile folder they hold the user name.
# The "encoded" form keeps a profile path with spaces in one piece.
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~"
npm run tauri build
if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }
& (Join-Path $PSScriptRoot 'make-portable.ps1')
