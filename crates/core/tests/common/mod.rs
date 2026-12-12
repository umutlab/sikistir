#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use sikistir_core::probe::Tools;
use sikistir_core::types::{JobOptions, Mode, Quality};

/// Uses the binaries in `SIKISTIR_FFMPEG_DIR` when set, otherwise the ones on PATH.
pub fn tools() -> Tools {
    let find = |name: &str| match std::env::var_os("SIKISTIR_FFMPEG_DIR") {
        Some(dir) => PathBuf::from(dir).join(format!("{name}.exe")),
        None => PathBuf::from(name),
    };
    Tools {
        ffmpeg: find("ffmpeg"),
        ffprobe: find("ffprobe"),
    }
}

pub fn options(mode: Mode) -> JobOptions {
    JobOptions {
        mode,
        quality: Quality::Balanced,
        format: None,
        target_bytes: None,
        max_edge: None,
        output_dir: None,
        hardware: None,
    }
}

pub fn ffmpeg(args: &[&str], output: &Path) {
    let status = Command::new(tools().ffmpeg)
        .args(["-v", "error", "-y"])
        .args(args)
        .arg(output)
        .status()
        .expect("ffmpeg must be available for integration tests");
    assert!(status.success(), "could not generate {}", output.display());
}

pub fn video(path: &Path, size: &str, seconds: u32, audio: bool) {
    let picture = format!("testsrc=size={size}:rate=25:duration={seconds}");
    let tone = format!("sine=frequency=440:duration={seconds}");
    let mut args = vec!["-f", "lavfi", "-i", picture.as_str()];
    if audio {
        args.extend(["-f", "lavfi", "-i", tone.as_str()]);
    }
    args.extend([
        "-c:v",
        "libx264",
        "-preset",
        "ultrafast",
        "-crf",
        "10",
        "-pix_fmt",
        "yuv444p",
    ]);
    ffmpeg(&args, path);
}

pub fn image(path: &Path, source: &str) {
    // `-update 1` keeps names containing `%` from being read as a sequence pattern.
    ffmpeg(
        &[
            "-f",
            "lavfi",
            "-i",
            source,
            "-frames:v",
            "1",
            "-update",
            "1",
        ],
        path,
    );
}

/// Adds an EXIF block saying the picture must be turned 90 degrees clockwise.
pub fn mark_rotated(jpeg: &Path) {
    let bytes = std::fs::read(jpeg).unwrap();
    let mut exif = vec![0xFF, 0xE1, 0x00, 0x22];
    exif.extend(b"Exif\0\0MM\0*\0\0\0\x08\0\x01");
    exif.extend([
        0x01, 0x12, 0x00, 0x03, 0, 0, 0, 1, 0x00, 0x06, 0, 0, 0, 0, 0, 0,
    ]);
    let mut out = bytes[..2].to_vec();
    out.extend(exif);
    out.extend(&bytes[2..]);
    std::fs::write(jpeg, out).unwrap();
}

pub fn files_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}
