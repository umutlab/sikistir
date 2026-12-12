use std::collections::VecDeque;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use crate::bitrate::{MIN_VIDEO_KBPS, video_kbps};
use crate::job;
use crate::output::{Committed, Reservations, commit};
use crate::presets::{build_args, hardware_for, output_format, two_pass_args};
use crate::probe::{Tools, command, probe_cancellable};
use crate::progress::ProgressParser;
use crate::types::{CoreError, JobOptions, MediaKind, Mode};

#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Saved {
        path: PathBuf,
        before: u64,
        after: u64,
    },
    NotSmaller,
}

const LOG_LINES: usize = 30;
const LINE_CHARS: usize = 1000;
const TARGET_ATTEMPTS: u32 = 2;
const POLL: Duration = Duration::from_millis(100);

/// Runs one ffmpeg process to completion, reporting percent and honouring cancellation.
fn run_ffmpeg(
    tools: &Tools,
    args: Vec<OsString>,
    duration: Option<f64>,
    cancel: &CancelToken,
    on_progress: &mut dyn FnMut(f32),
) -> Result<(), CoreError> {
    let mut child = command(&tools.ffmpeg)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    job::adopt(&child);
    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
        return Err(CoreError::Io(std::io::Error::other(
            "ffmpeg pipes are missing",
        )));
    };
    let (send, lines) = mpsc::channel();
    let reader = thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    let log = thread::spawn(move || tail(stderr));

    let mut parser = ProgressParser::new(duration);
    loop {
        if cancel.is_cancelled() {
            // Killing a process that already exited is not a failure.
            let _ = child.kill();
            child.wait()?;
            return Err(CoreError::Cancelled);
        }
        match lines.recv_timeout(POLL) {
            Ok(line) => {
                if let Some(progress) = parser.push_line(&line) {
                    on_progress(progress.percent);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let status = child.wait()?;
    let _ = reader.join();
    if cancel.is_cancelled() {
        return Err(CoreError::Cancelled);
    }
    if !status.success() {
        return Err(CoreError::FfmpegFailed {
            log: log.join().unwrap_or_default(),
        });
    }
    Ok(())
}

/// The last lines of ffmpeg's error output.
fn tail(stream: impl Read) -> String {
    let mut kept = VecDeque::with_capacity(LOG_LINES);
    for line in BufReader::new(stream).split(b'\n').map_while(Result::ok) {
        if kept.len() == LOG_LINES {
            kept.pop_front();
        }
        let text = String::from_utf8_lossy(&line);
        kept.push_back(text.trim_end().chars().take(LINE_CHARS).collect::<String>());
    }
    Vec::from(kept).join("\n")
}

/// A private folder for x264's two-pass statistics, removed on drop.
struct PassLog(PathBuf);

impl PassLog {
    fn new() -> std::io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("sikistir-pass-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }
}

impl Drop for PassLog {
    fn drop(&mut self) {
        // Leftover statistics in the temp folder are harmless.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn run_job(
    tools: &Tools,
    reservations: &Reservations,
    input: &Path,
    opts: &JobOptions,
    cancel: &CancelToken,
    on_progress: &mut dyn FnMut(f32),
) -> Result<Outcome, CoreError> {
    let format = output_format(input, opts)?;
    let info = probe_cancellable(tools, input, cancel)?;
    let is_video = format.kind() == MediaKind::Video;
    let duration = info.duration_secs.filter(|_| is_video);
    let target = opts
        .target_bytes
        .filter(|_| is_video && opts.mode == Mode::Compress);
    // Check the target before reserving a name or starting ffmpeg.
    let kbps = target
        .map(|bytes| {
            video_kbps(
                bytes,
                duration.ok_or(CoreError::NoDuration)?,
                info.has_audio,
            )
        })
        .transpose()?;
    let slot = reservations.reserve(input, format, opts.mode, opts.output_dir.as_deref())?;

    match kbps {
        Some(mut kbps) => {
            let limit = target.unwrap_or(u64::MAX);
            let mut shown = 0.0_f32;
            // A retry must not move the progress bar backwards.
            let mut report = |p: f32| {
                shown = shown.max(p);
                on_progress(shown);
            };
            for attempt in 1.. {
                let passlog = PassLog::new()?;
                let [first, second] = two_pass_args(
                    input,
                    &slot.temp_path,
                    kbps,
                    &passlog.0.join("x264"),
                    info.audio_streams.first().copied(),
                    opts.max_edge,
                );
                run_ffmpeg(tools, first, duration, cancel, &mut |p| report(p / 2.0))?;
                run_ffmpeg(tools, second, duration, cancel, &mut |p| {
                    report(50.0 + p / 2.0)
                })?;
                let size = std::fs::metadata(&slot.temp_path)?.len();
                if size <= limit {
                    break;
                }
                // Aim lower by the amount it overshot, once. An oversized file is never kept.
                kbps = (f64::from(kbps) * limit as f64 / size as f64 * 0.95) as u32;
                if attempt == TARGET_ATTEMPTS || kbps < MIN_VIDEO_KBPS {
                    return Err(CoreError::TargetTooSmall);
                }
            }
        }
        None => {
            let mut shown = 0.0_f32;
            let mut report = |p: f32| {
                shown = shown.max(p);
                on_progress(shown);
            };
            let mut encode = |opts: &JobOptions| {
                let args = build_args(input, &slot.temp_path, format, opts, &info.audio_streams);
                run_ffmpeg(tools, args, duration, cancel, &mut report)
            };
            let first = encode(opts);
            if hardware_for(format, opts).is_none() {
                first?;
            } else {
                // The card can refuse a video, or write a file that did not get smaller.
                let redo = match first {
                    Err(CoreError::FfmpegFailed { .. }) => true,
                    Err(error) => return Err(error),
                    Ok(()) => {
                        opts.mode == Mode::Compress
                            && std::fs::metadata(&slot.temp_path)?.len() >= info.bytes
                    }
                };
                if redo {
                    encode(&JobOptions {
                        hardware: None,
                        ..opts.clone()
                    })?;
                }
            }
        }
    }

    // A half downloaded video converts "successfully" into a shorter one.
    if let Some(expected) = duration {
        let got = probe_cancellable(tools, &slot.temp_path, cancel)?.duration_secs;
        if got.is_some_and(|got| got < expected - (expected * 0.05).max(1.0)) {
            return Err(CoreError::Unreadable);
        }
    }

    Ok(match commit(slot, info.bytes, opts.mode)? {
        Committed::Saved { path, bytes } => Outcome::Saved {
            path,
            before: info.bytes,
            after: bytes,
        },
        Committed::NotSmaller => Outcome::NotSmaller,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_huge_log_line_is_cut() {
        let log = tail("x".repeat(100_000).as_bytes());
        assert!(log.len() <= 2000, "{}", log.len());
    }
}
