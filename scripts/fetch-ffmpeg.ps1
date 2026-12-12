# Downloads the pinned GPL build of FFmpeg that the installer ships, verifies it
# and places ffmpeg/ffprobe in src-tauri/binaries. Run before `npm run tauri build`.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'   # makes Invoke-WebRequest much faster on PowerShell 5.1

$version = '9.1'
$name = "ffmpeg-$version-essentials_build"
$url = "https://github.com/GyanD/codexffmpeg/releases/download/$version/$name.zip"
$sha256 = 'b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd'
$encoders = 'libx264', 'libvpx-vp9', 'libopus', 'libwebp', 'libaom-av1'

$triple = (rustc --print host-tuple).Trim()
$dest = Join-Path $PSScriptRoot '..\src-tauri\binaries'
$work = Join-Path ([IO.Path]::GetTempPath()) "sikistir-ffmpeg-$PID"
New-Item -ItemType Directory -Force $dest, $work | Out-Null
try {
    $zip = Join-Path $work "$name.zip"
    Write-Host "Downloading $url"
    Invoke-WebRequest -Uri $url -OutFile $zip -UseBasicParsing
    $actual = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $sha256) { throw "SHA-256 mismatch: expected $sha256, got $actual" }
    Expand-Archive $zip -DestinationPath $work
    $bin = Join-Path $work "$name\bin"
    $available = & (Join-Path $bin 'ffmpeg.exe') -hide_banner -encoders | Out-String
    foreach ($encoder in $encoders) {
        if ($available -notmatch [regex]::Escape($encoder)) { throw "This build lacks the $encoder encoder" }
    }
    foreach ($tool in 'ffmpeg', 'ffprobe') {
        Copy-Item (Join-Path $bin "$tool.exe") (Join-Path $dest "$tool-$triple.exe") -Force
    }
    Write-Host "FFmpeg $version is ready in $dest"
} finally {
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
