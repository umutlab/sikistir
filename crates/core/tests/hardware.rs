mod common;

use common::*;
use sikistir_core::hardware::detect;
use sikistir_core::output::Reservations;
use sikistir_core::probe::Tools;
use sikistir_core::runner::{CancelToken, Outcome, run_job};
use sikistir_core::types::{HwEncoder, JobOptions, Mode};
use tempfile::tempdir;

fn convert(opts: &JobOptions) -> Outcome {
    let dir = tempdir().unwrap();
    let input = dir.path().join("v.mp4");
    video(&input, "640x360", 2, true);
    run_job(
        &tools(),
        &Reservations::default(),
        &input,
        opts,
        &CancelToken::default(),
        &mut |_| {},
    )
    .unwrap()
}

#[test]
fn nothing_is_detected_without_ffmpeg() {
    let missing = Tools {
        ffmpeg: "no-such-ffmpeg".into(),
        ffprobe: "no-such-ffprobe".into(),
    };
    assert_eq!(detect(&missing), None);
}

/// Only proves something on a machine with a supported card.
#[test]
fn detected_encoder_really_encodes() {
    let Some(encoder) = detect(&tools()) else {
        eprintln!("no graphics card encoder here");
        return;
    };
    let opts = JobOptions {
        hardware: Some(encoder),
        ..options(Mode::Compress)
    };
    assert!(matches!(convert(&opts), Outcome::Saved { .. }));
}

/// Whatever card this machine has, at least one of these cannot work on it.
#[test]
fn unusable_hardware_falls_back_to_the_processor() {
    for encoder in [HwEncoder::Nvenc, HwEncoder::Amf, HwEncoder::Qsv] {
        let opts = JobOptions {
            hardware: Some(encoder),
            ..options(Mode::Compress)
        };
        assert!(
            matches!(convert(&opts), Outcome::Saved { .. }),
            "{encoder:?}"
        );
    }
}

/// Needs a card whose result is larger than this input while x264's is smaller.
#[test]
fn a_card_result_that_did_not_shrink_is_redone_on_the_processor() {
    if detect(&tools()) != Some(HwEncoder::Nvenc) {
        eprintln!("needs NVENC");
        return;
    }
    let dir = tempdir().unwrap();
    let input = dir.path().join("v.mp4");
    let picture = "testsrc2=size=1280x720:rate=30:duration=3";
    let encode = [
        "-c:v", "libx264", "-preset", "veryslow", "-crf", "24", "-pix_fmt", "yuv420p",
    ];
    ffmpeg(
        &[&["-f", "lavfi", "-i", picture][..], &encode].concat(),
        &input,
    );
    let opts = JobOptions {
        hardware: Some(HwEncoder::Nvenc),
        ..options(Mode::Compress)
    };
    let result = run_job(
        &tools(),
        &Reservations::default(),
        &input,
        &opts,
        &CancelToken::default(),
        &mut |_| {},
    );
    assert!(matches!(result, Ok(Outcome::Saved { .. })), "{result:?}");
}
