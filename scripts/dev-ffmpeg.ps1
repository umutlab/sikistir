# Development only: copy the ffmpeg/ffprobe found on PATH into the sidecar folder.
$ErrorActionPreference = 'Stop'
$triple = (rustc --print host-tuple).Trim()
$dest = Join-Path $PSScriptRoot '..\src-tauri\binaries'
New-Item -ItemType Directory -Force $dest | Out-Null
foreach ($name in 'ffmpeg', 'ffprobe') {
    $item = Get-Item (Get-Command "$name.exe").Source
    $source = if ($item.Target) { @($item.Target)[0] } else { $item.FullName }
    Copy-Item $source (Join-Path $dest "$name-$triple.exe") -Force
}
