# Sıkıştır

An offline video and photo converter and compressor for Windows. Your files never leave your computer. [Türkçe](README.md)

## What it does

- Queues dropped files and shows progress and the space saved.
- **Compress:** three quality presets, an optional target size for videos (for example 25 MB), and resizing by longest side.
- **Convert:** video to MP4, WebM, MKV; photos to JPG, PNG, WebP, AVIF.
- Input: MP4, MOV, MKV, AVI, WebM, JPG, PNG, WebP, BMP, TIFF.
- Never touches the original. When compressing does not make a file smaller, nothing is written.

## Known limits

- HEIC (iPhone) photos are not supported yet.
- Capture date and location of photos may not be kept.
- Transparent areas become white in AVIF and JPG output.
- Animated WebP/PNG and GIF are not supported.
- Graphics card acceleration (MP4/MKV) has been tried on NVIDIA only; AMD and Intel are untested. If it fails, the video is finished on the processor.
- HDR videos (for example iPhone) are reduced to 8-bit and may look washed out on some screens.
- If the app is force-closed (Task Manager, crash), a partial `.part` file stays behind; it is safe to delete.
- The installer is unsigned, so Windows may warn on first launch.

## Building from source

You need Windows 10/11, [Rust](https://rustup.rs) (MSVC), Visual Studio C++ Build Tools and Node.js.

```powershell
npm install
```

```powershell
powershell -ExecutionPolicy Bypass -File scripts/fetch-ffmpeg.ps1
```

```powershell
npm run tauri build
```

The installer is written to `target/release/bundle/nsis/`.

To build the installer and the no-install (portable) zip for distribution:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-release.ps1
```

## License

GPL-3.0-or-later. Bundled components: [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
