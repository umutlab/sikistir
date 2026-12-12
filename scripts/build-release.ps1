# Builds the installer and the portable zip without the builder's folder names in them.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)

# dev-ffmpeg.ps1 writes whatever is on PATH under these names; only the pinned build may ship.
$pinned = @{
    'ffmpeg'  = 'ED8F66CB877087A96F5BBB40A2944F0E764F2AD8870D5CB647360D912E62BC07'
    'ffprobe' = 'DF0199F606FAA88E9AD192732A7C3987ACFB647663534C297772E17730611A08'
}
foreach ($name in $pinned.Keys) {
    $exe = "src-tauri\binaries\$name-x86_64-pc-windows-msvc.exe"
    if (-not (Test-Path $exe) -or (Get-FileHash $exe -Algorithm SHA256).Hash -ne $pinned[$name]) {
        throw "$exe is not the pinned build. Run scripts/fetch-ffmpeg.ps1 first."
    }
}

# Rust records source paths in the program; under the profile folder they hold the user name.
# The "encoded" form keeps a profile path with spaces in one piece.
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~"
npm run tauri build
if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }
& (Join-Path $PSScriptRoot 'make-portable.ps1')
