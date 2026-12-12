use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::job;
use crate::presets::demuxer_args;
use crate::runner::CancelToken;
use crate::types::CoreError;

/// A healthy file answers in well under a second; a dead network share never does.
const PROBE_LIMIT: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(20);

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
    /// Stream numbers of the sound tracks ffmpeg can decode.
    pub audio_streams: Vec<u32>,
    pub bytes: u64,
}

/// The child's standard output, unless it fails, takes longer than `limit` or is cancelled.
fn output_within(
    mut child: Child,
    limit: Duration,
    cancel: &CancelToken,
) -> Result<Vec<u8>, CoreError> {
    let mut stdout = child.stdout.take().ok_or(CoreError::Unreadable)?;
    // Read while waiting, or a long report would fill the pipe and stall the child.
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout.read_to_end(&mut bytes).map(|_| bytes)
    });
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if cancel.is_cancelled() || start.elapsed() >= limit {
            // Killing a process that already exited is not a failure.
            let _ = child.kill();
            child.wait()?;
            return Err(if cancel.is_cancelled() {
                CoreError::Cancelled
            } else {
                CoreError::Unreadable
            });
        }
        thread::sleep(POLL);
    };
    match reader.join() {
        Ok(Ok(bytes)) if status.success() => Ok(bytes),
        _ => Err(CoreError::Unreadable),
    }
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
    index: Option<u32>,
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
    probe_cancellable(tools, path, &CancelToken::default())
}

pub(crate) fn probe_cancellable(
    tools: &Tools,
    path: &Path,
    cancel: &CancelToken,
) -> Result<MediaInfo, CoreError> {
    let bytes = std::fs::metadata(path)
        .map_err(|_| CoreError::Unreadable)?
        .len();
    let child = command(&tools.ffprobe)
        .args(["-v", "error"])
        .args(demuxer_args(path))
        .args(["-print_format", "json", "-show_format", "-show_streams"])
        .arg(path)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    job::adopt(&child);
    let output = output_within(child, PROBE_LIMIT, cancel)?;
    let report: Report = serde_json::from_slice(&output).map_err(|_| CoreError::Unreadable)?;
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
    // iPhone spatial recordings add an APAC track that would fail the whole job.
    let audio_streams: Vec<u32> = report
        .streams
        .iter()
        .filter(|s| s.codec_type.as_deref() == Some("audio"))
        .filter(|s| {
            !matches!(
                s.codec_name.as_deref(),
                None | Some("apple_apac" | "none" | "unknown")
            )
        })
        .filter_map(|s| s.index)
        .collect();
    Ok(MediaInfo {
        duration_secs: report
            .format
            .and_then(|f| f.duration)
            .and_then(|d| d.parse().ok()),
        width,
        height,
        has_audio: !audio_streams.is_empty(),
        audio_streams,
        bytes,
    })
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    /// A program that stays busy for half a minute.
    fn stalled() -> Command {
        let mut slow = command(Path::new("ping"));
        slow.args(["-n", "30", "127.0.0.1"]).stdout(Stdio::piped());
        slow
    }

    #[test]
    fn a_stalled_probe_gives_up() {
        let start = Instant::now();
        let child = stalled().spawn().unwrap();
        let result = output_within(child, Duration::from_millis(300), &CancelToken::default());
        assert!(matches!(result, Err(CoreError::Unreadable)), "{result:?}");
        assert!(start.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn a_stalled_probe_can_be_cancelled() {
        let cancel = CancelToken::default();
        cancel.cancel();
        let child = stalled().spawn().unwrap();
        let result = output_within(child, Duration::from_secs(60), &cancel);
        assert!(matches!(result, Err(CoreError::Cancelled)), "{result:?}");
    }
}
