# Packs a release build into a zip that runs without installing.
# Run through build-release.ps1, or after `npm run tauri build`.
$ErrorActionPreference = 'Stop'

$root = Split-Path $PSScriptRoot -Parent
$release = Join-Path $root 'target\release'
$out = Join-Path $release 'bundle\portable'
$folder = Join-Path $out 'Sikistir-portable'
$version = (Get-Content (Join-Path $root 'src-tauri\tauri.conf.json') -Raw -Encoding UTF8 | ConvertFrom-Json).version
$zip = Join-Path $out "Sikistir_${version}_x64-portable.zip"

$files = @('sikistir.exe', 'ffmpeg.exe', 'ffprobe.exe' | ForEach-Object { Join-Path $release $_ })
$files += @('LICENSE', 'THIRD_PARTY_LICENSES.md' | ForEach-Object { Join-Path $root $_ })
foreach ($file in $files) {
    if (-not (Test-Path -LiteralPath $file)) { throw "Missing $file. Build the release first." }
}

New-Item -ItemType Directory -Force $folder | Out-Null
Copy-Item -LiteralPath $files -Destination $folder -Force
# Zip a new folder, so nothing left behind in the one above can be shipped.
$clean = Join-Path ([IO.Path]::GetTempPath()) "sikistir-zip-$([Guid]::NewGuid())\Sikistir-portable"
New-Item -ItemType Directory -Force $clean | Out-Null
Copy-Item -LiteralPath $files -Destination $clean
Compress-Archive -LiteralPath $clean -DestinationPath $zip -Force
Write-Host "Portable package: $zip"
