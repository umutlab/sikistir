# Third-party software

The installer ships the following. Sıkıştır itself is GPL-3.0-or-later (see `LICENSE`).

## FFmpeg and FFprobe

- Version: 9.1, "essentials" build by Gyan Doshi
- Binary: <https://github.com/GyanD/codexffmpeg/releases/tag/9.1>
- SHA-256 of the archive: `b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd`
- License: GPL-3.0 (built with `--enable-gpl --enable-version3`)
- Source: <https://github.com/FFmpeg/FFmpeg/tree/n9.1>; the list of bundled libraries and
  their versions is in the `README.txt` of the archive above.

Sıkıştır runs these programs as separate processes and does not modify them.
Anyone redistributing the installer must also make the corresponding source available.

## Libraries built into the application

| Component | License |
|---|---|
| Tauri and its dialog and opener plugins | MIT or Apache-2.0 |
| Svelte | MIT |
| Lucide icons | ISC |
| Inter typeface | SIL Open Font License 1.1 |
| serde, serde_json, thiserror | MIT or Apache-2.0 |
