//! Killing the application must not leave ffmpeg running.
mod common;

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use common::*;
use sikistir_core::output::Reservations;
use sikistir_core::runner::{CancelToken, run_job};
use sikistir_core::types::Mode;
use tempfile::tempdir;

const HELPER: &str = "SIKISTIR_ORPHAN_DIR";

/// Stands in for the application: does nothing unless the test below starts it.
#[test]
fn helper_process() {
    let Some(dir) = std::env::var_os(HELPER) else {
        return;
    };
    let input = std::path::Path::new(&dir).join("long.mp4");
    let _ = run_job(
        &tools(),
        &Reservations::default(),
        &input,
        &options(Mode::Compress),
        &CancelToken::default(),
        &mut |_| {},
    );
}

fn ffmpeg_count(marker: &str) -> usize {
    let script = format!(
        "@(Get-CimInstance Win32_Process -Filter \"Name='ffmpeg.exe'\" | Where-Object CommandLine -like '*{marker}*').Count"
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().parse().unwrap()
}

#[test]
fn killing_the_app_stops_ffmpeg() {
    let dir = tempdir().unwrap();
    video(&dir.path().join("long.mp4"), "1280x720", 120, false);
    let marker = dir
        .path()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let mut app = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "helper_process"])
        .env(HELPER, dir.path())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let start = Instant::now();
    while ffmpeg_count(&marker) == 0 {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "ffmpeg never started"
        );
        sleep(Duration::from_millis(100));
    }
    app.kill().unwrap();
    app.wait().unwrap();
    sleep(Duration::from_millis(500));
    assert_eq!(ffmpeg_count(&marker), 0, "ffmpeg outlived the application");
}
