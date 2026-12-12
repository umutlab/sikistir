use std::process::Stdio;
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::job;
use crate::probe::{Tools, command};
use crate::types::HwEncoder;

const TRIAL_LIMIT: Duration = Duration::from_secs(15);

/// Encodes a few blank frames. Listing an encoder does not mean the card or driver has it.
fn works(tools: &Tools, codec: &str) -> bool {
    let child = command(&tools.ffmpeg)
        .args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=size=256x256:duration=0.2",
        ])
        .args(["-pix_fmt", "yuv420p", "-c:v", codec, "-f", "null", "NUL"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else { return false };
    job::adopt(&child);
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if start.elapsed() < TRIAL_LIMIT => sleep(Duration::from_millis(50)),
            // A hung driver counts as not working.
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}

/// The first graphics card encoder that works on this machine.
pub fn detect(tools: &Tools) -> Option<HwEncoder> {
    [
        (HwEncoder::Nvenc, "h264_nvenc"),
        (HwEncoder::Qsv, "h264_qsv"),
        (HwEncoder::Amf, "h264_amf"),
    ]
    .into_iter()
    .find(|(_, codec)| works(tools, codec))
    .map(|(encoder, _)| encoder)
}
