# Sıkıştır

An offline video and photo converter and compressor for Windows. Your files never leave your computer. [Türkçe](README.md)

**Download:** [latest release](https://github.com/umutlab/sikistir/releases/latest), as an installer (`setup.exe`) or a no-install `portable.zip`. The packages are unsigned, so Windows may warn you.

## Screenshots

The Turkish interface is shown; English is built in.

| Start screen | Converting |
|---|---|
| ![Start screen](docs/screenshots/bos-acik.png) | ![Converting](docs/screenshots/donustur-acik.png) |

| Light theme | Dark theme |
|---|---|
| ![Light theme](docs/screenshots/bitti-acik.png) | ![Dark theme](docs/screenshots/bitti-koyu.png) |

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
- Subtitles are kept only from MKV to MKV. With a target size only the first sound track is kept.
- Incomplete or damaged files are not processed.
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

## Updates

At startup the app asks GitHub whether a newer version exists; nothing about your files or computer is sent (as with any web request, GitHub sees your IP address). The bell button in the header turns this off. The app does not update itself; it opens the download page.

To publish a version (the repository must be public):

1. Raise the version in `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`.
2. Build the packages with `scripts/build-release.ps1`.
3. Create a GitHub release tagged like `v0.2.0`, attach the packages and describe the changes. Users see that text.

## License

GPL-3.0-or-later. Bundled components: [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
