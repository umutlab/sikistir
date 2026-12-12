use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;

use crate::job;
use crate::types::CoreError;

#[derive(Debug, Clone)]
pub struct Tools {
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MediaInfo {
    pub duration_secs: Option<f64>,
    pub width: u32,
    pub height: u32,
    pub has_audio: bool,
    pub bytes: u64,
}

/// A child process that never opens a console window.
pub(crate) fn command(program: &Path) -> Command {
    let mut command = Command::new(program);
    command.stdin(Stdio::null());
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::os::windows::process::CommandExt::creation_flags(&mut command, CREATE_NO_WINDOW);
    }
    command
}

#[derive(Deserialize)]
struct Report {
    #[serde(default)]
    streams: Vec<Stream>,
    format: Option<Container>,
}

#[derive(Deserialize)]
struct Stream {
    codec_type: Option<String>,
    codec_name: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
}

#[derive(Deserialize)]
struct Container {
    duration: Option<String>,
}

pub fn probe(tools: &Tools, path: &Path) -> Result<MediaInfo, CoreError> {
    let bytes = std::fs::metadata(path)
        .map_err(|_| CoreError::Unreadable)?
        .len();
    let child = command(&tools.ffprobe)
        .args(["-v", "error", "-protocol_whitelist", "file,pipe"])
        .args(["-print_format", "json", "-show_format", "-show_streams"])
        .arg(path)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    job::adopt(&child);
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(CoreError::Unreadable);
    }
    let report: Report =
        serde_json::from_slice(&output.stdout).map_err(|_| CoreError::Unreadable)?;
    let picture = report
        .streams
        .iter()
        .find(|s| s.codec_type.as_deref() == Some("video"));
    let Some((width, height)) = picture.and_then(|s| s.width.zip(s.height)) else {
        return Err(CoreError::Unreadable);
    };
    // Writing one frame of an animation would pass off the loss as compression.
    if matches!(
        picture.and_then(|s| s.codec_name.as_deref()),
        Some("apng" | "webp_anim")
    ) {
        return Err(CoreError::Animated);
    }
    Ok(MediaInfo {
        duration_secs: report
            .format
            .and_then(|f| f.duration)
            .and_then(|d| d.parse().ok()),
        width,
        height,
        has_audio: report
            .streams
            .iter()
            .any(|s| s.codec_type.as_deref() == Some("audio")),
        bytes,
    })
}
