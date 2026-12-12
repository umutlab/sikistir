# Contributing

## Layout

- `crates/core`: all media logic, independent of the UI. Start here.
- `src-tauri`: the thin bridge between core and the window.
- `src`: the Svelte interface.

## Working on it

`scripts/dev-ffmpeg.ps1` copies the FFmpeg already on your PATH for development, then `npm run tauri dev`.

Before opening a pull request:

```powershell
cargo test --workspace
```

```powershell
npm test
```

```powershell
npm run check
```

Write a failing test first. Core tests run real FFmpeg; set `SIKISTIR_FFMPEG_DIR` to test other binaries.

Two rules are not negotiable: an original file is never overwritten or deleted, and nothing is sent over the network.
