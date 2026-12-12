mod common;

use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::*;
use sikistir_core::output::Reservations;
use sikistir_core::probe::probe;
use sikistir_core::runner::{CancelToken, Outcome, run_job};
use sikistir_core::types::{CoreError, Format, JobOptions, Mode};
use tempfile::tempdir;

fn run(input: &Path, opts: &JobOptions) -> Result<Outcome, CoreError> {
    run_job(
        &tools(),
        &Reservations::default(),
        input,
        opts,
        &CancelToken::default(),
        &mut |_| {},
    )
}

fn saved(result: Result<Outcome, CoreError>) -> (PathBuf, u64, u64) {
    match result {
        Ok(Outcome::Saved {
            path,
            before,
            after,
        }) => (path, before, after),
        other => panic!("expected a saved file, got {other:?}"),
    }
}

fn convert_to(format: Format) -> JobOptions {
    JobOptions {
        format: Some(format),
        ..options(Mode::Convert)
    }
}

#[test]
fn video_compress_shrinks_and_reports_progress() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("v.mp4");
    video(&input, "640x360", 2, true);
    let mut seen = Vec::new();
    let result = run_job(
        &tools(),
        &Reservations::default(),
        &input,
        &options(Mode::Compress),
        &CancelToken::default(),
        &mut |percent| seen.push(percent),
    );
    let (path, before, after) = saved(result);
    assert!(after < before, "{after} >= {before}");
    assert_eq!(path, dir.path().join("v-kucuk.mp4"));
    assert_eq!(seen.last(), Some(&100.0));
    assert!(seen.is_sorted(), "{seen:?}");
}

#[test]
fn silent_odd_sized_video_converts() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("v.mkv");
    video(&input, "641x359", 1, false);
    let (path, ..) = saved(run(&input, &convert_to(Format::Mp4)));
    let info = probe(&tools(), &path).unwrap();
    assert_eq!((info.width, info.height, info.has_audio), (640, 358, false));
}

#[test]
fn turkish_dash_and_percent_names_work() {
    let dir = tempdir().unwrap();
    let folder = dir.path().join("Şahsi Dosyalar");
    fs::create_dir(&folder).unwrap();
    let clip = folder.join("-ığüş ö.mp4");
    video(&clip, "160x90", 1, true);
    saved(run(&clip, &convert_to(Format::Webm)));
    let picture = folder.join("100% a%03d.jpg");
    image(&picture, "testsrc=size=64x48");
    let (path, ..) = saved(run(&picture, &convert_to(Format::Png)));
    assert_eq!(path, folder.join("100% a%03d.png"));
}

#[test]
fn every_image_output_format_works() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("p.bmp");
    image(&input, "testsrc=size=65x47");
    for format in [Format::Jpg, Format::Png, Format::Webp, Format::Avif] {
        let (path, ..) = saved(run(&input, &convert_to(format)));
        let info = probe(&tools(), &path).unwrap();
        assert_eq!((info.width, info.height), (65, 47), "{format:?}");
    }
}

#[test]
fn target_size_is_respected() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("v.mp4");
    video(&input, "640x360", 4, true);
    let opts = JobOptions {
        target_bytes: Some(300_000),
        ..options(Mode::Compress)
    };
    let (_, _, after) = saved(run(&input, &opts));
    assert!(after <= 300_000, "{after}");
    assert_eq!(files_in(dir.path()), ["v-kucuk.mp4", "v.mp4"]);
}

#[test]
fn transparent_png_to_jpg_is_white() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("t.png");
    image(&input, "color=c=black@0.0:s=16x16,format=rgba");
    let (path, ..) = saved(run(&input, &convert_to(Format::Jpg)));
    let raw = Command::new(tools().ffmpeg)
        .args(["-v", "error", "-i"])
        .arg(&path)
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "pipe:1"])
        .output()
        .unwrap()
        .stdout;
    assert!(
        raw.len() >= 3 && raw.iter().all(|&c| c > 240),
        "{:?}",
        &raw[..3]
    );
}

#[test]
fn exif_orientation_applied() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("r.jpg");
    image(&input, "testsrc=size=40x20");
    mark_rotated(&input);
    let (path, ..) = saved(run(&input, &convert_to(Format::Png)));
    let info = probe(&tools(), &path).unwrap();
    assert_eq!((info.width, info.height), (20, 40));
}

#[test]
fn corrupt_file_is_unreadable() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("broken.mp4");
    fs::write(&input, b"not a video").unwrap();
    assert!(matches!(
        run(&input, &options(Mode::Compress)),
        Err(CoreError::Unreadable)
    ));
    assert_eq!(files_in(dir.path()), ["broken.mp4"]);
}

#[test]
fn cancel_leaves_no_files() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("long.mp4");
    video(&input, "640x360", 60, false);
    let cancel = CancelToken::default();
    let result = run_job(
        &tools(),
        &Reservations::default(),
        &input,
        &options(Mode::Compress),
        &cancel,
        &mut |_| cancel.cancel(),
    );
    assert!(matches!(result, Err(CoreError::Cancelled)), "{result:?}");
    assert_eq!(files_in(dir.path()), ["long.mp4"]);
}

#[test]
fn playlist_cannot_reach_network() {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    server.set_nonblocking(true).unwrap();
    let port = server.local_addr().unwrap().port();
    let dir = tempdir().unwrap();
    let input = dir.path().join("evil.mp4");
    // A DASH manifest is recognised by its content, whatever the file is called.
    let playlist = format!(
        "<?xml version=\"1.0\"?><MPD xmlns=\"urn:mpeg:dash:schema:mpd:2011\" type=\"static\" \
         mediaPresentationDuration=\"PT10S\" profiles=\"urn:mpeg:dash:profile:isoff-on-demand:2011\">\
         <Period><AdaptationSet mimeType=\"video/mp4\"><Representation id=\"v\" bandwidth=\"1000\">\
         <BaseURL>http://127.0.0.1:{port}/a.mp4</BaseURL></Representation></AdaptationSet></Period></MPD>"
    );
    fs::write(&input, playlist).unwrap();
    assert!(run(&input, &options(Mode::Compress)).is_err());
    assert!(
        server.accept().is_err(),
        "ffmpeg opened a network connection"
    );
}

#[test]
fn animated_images_are_rejected_instead_of_flattened() {
    let dir = tempdir().unwrap();
    let webp = dir.path().join("a.webp");
    ffmpeg(
        &[
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=64x48:rate=5:duration=2",
            "-loop",
            "0",
        ],
        &webp,
    );
    let png = dir.path().join("b.png");
    ffmpeg(
        &[
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=64x48:rate=5:duration=2",
            "-plays",
            "0",
            "-f",
            "apng",
        ],
        &png,
    );
    for input in [webp, png] {
        let got = run(&input, &options(Mode::Compress));
        assert!(
            matches!(got, Err(CoreError::Animated)),
            "{input:?}: {got:?}"
        );
    }
    assert_eq!(files_in(dir.path()), ["a.webp", "b.png"]);
}

#[test]
fn hard_to_compress_video_still_fits_the_target() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("noise.mp4");
    let noise = "nullsrc=s=1280x720:d=5:r=30,geq=random(1)*255:128:128";
    ffmpeg(
        &[
            "-f",
            "lavfi",
            "-i",
            noise,
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-crf",
            "10",
            "-pix_fmt",
            "yuv420p",
        ],
        &input,
    );
    for target in [1_000_000, 1_500_000] {
        let opts = JobOptions {
            target_bytes: Some(target),
            ..options(Mode::Compress)
        };
        // Either it fits or the user is told; never an oversized "success".
        match run(&input, &opts) {
            Ok(Outcome::Saved { path, after, .. }) => {
                assert!(after <= target, "{after} > {target}");
                fs::remove_file(path).unwrap();
            }
            Err(CoreError::TargetTooSmall) => {}
            other => panic!("{other:?}"),
        }
        assert_eq!(files_in(dir.path()), ["noise.mp4"]);
    }
}

#[test]
fn surround_audio_converts_to_webm() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("film.mkv");
    ffmpeg(
        &[
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=160x90:duration=1",
            "-f",
            "lavfi",
            "-i",
            "anullsrc=channel_layout=5.1(side):sample_rate=48000",
            "-t",
            "1",
            "-c:v",
            "libx264",
            "-c:a",
            "ac3",
        ],
        &input,
    );
    saved(run(&input, &convert_to(Format::Webm)));
}

#[test]
fn a_playlist_disguised_as_a_video_cannot_pull_in_other_files() {
    let dir = tempdir().unwrap();
    video(&dir.path().join("private.mp4"), "320x240", 1, false);
    let input = dir.path().join("holiday.mp4");
    fs::write(&input, "ffconcat version 1.0\nfile private.mp4\n").unwrap();
    let result = run(&input, &convert_to(Format::Mkv));
    assert!(matches!(result, Err(CoreError::Unreadable)), "{result:?}");
    assert_eq!(files_in(dir.path()), ["holiday.mp4", "private.mp4"]);
}

#[test]
fn a_percent_name_is_a_file_name_not_a_sequence_pattern() {
    let dir = tempdir().unwrap();
    image(&dir.path().join("IMG001.jpg"), "testsrc=size=200x100");
    let input = dir.path().join("IMG%03d.jpg");
    image(&input, "testsrc=size=64x64");
    let (path, _, _) = saved(run(&input, &convert_to(Format::Png)));
    let out = probe(&tools(), &path).unwrap();
    assert_eq!((out.width, out.height), (64, 64));
}

#[test]
fn a_percent_name_is_saved_under_its_own_name_as_webp() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("my%20dog.jpg");
    image(&input, "testsrc=size=64x64");
    let (path, _, after) = saved(run(&input, &convert_to(Format::Webp)));
    assert!(after > 0, "an empty file was reported as saved");
    assert_eq!(path, dir.path().join("my%20dog.webp"));
    assert_eq!(files_in(dir.path()), ["my%20dog.jpg", "my%20dog.webp"]);
}

#[test]
fn a_percent_folder_does_not_switch_to_another_file() {
    let dir = tempdir().unwrap();
    let (chosen, other) = (dir.path().join("x%d"), dir.path().join("x1"));
    fs::create_dir(&chosen).unwrap();
    fs::create_dir(&other).unwrap();
    image(&other.join("a.jpg"), "testsrc=size=200x100");
    // Written outside first: ffmpeg would read the folder name as a pattern too.
    image(&dir.path().join("a.jpg"), "testsrc=size=64x64");
    fs::rename(dir.path().join("a.jpg"), chosen.join("a.jpg")).unwrap();
    for format in [Format::Png, Format::Webp] {
        let (path, _, after) = saved(run(&chosen.join("a.jpg"), &convert_to(format)));
        assert!(after > 0);
        let out = probe(&tools(), &path).unwrap();
        assert_eq!((out.width, out.height), (64, 64), "{format:?}");
    }
}

/// Keeps the first `percent` of a file, like an interrupted download.
fn cut(path: &Path, percent: usize) {
    let bytes = fs::read(path).unwrap();
    fs::write(path, &bytes[..bytes.len() * percent / 100]).unwrap();
}

#[test]
fn a_half_downloaded_video_is_not_reported_as_compressed() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("v.mp4");
    let picture = "testsrc=size=320x240:rate=25:duration=20";
    let index_first = [
        "-c:v",
        "libx264",
        "-preset",
        "ultrafast",
        "-crf",
        "10",
        "-movflags",
        "+faststart",
    ];
    ffmpeg(
        &[&["-f", "lavfi", "-i", picture][..], &index_first].concat(),
        &input,
    );
    cut(&input, 25);
    let result = run(&input, &options(Mode::Compress));
    assert!(matches!(result, Err(CoreError::Unreadable)), "{result:?}");
    assert_eq!(files_in(dir.path()), ["v.mp4"]);
}

#[test]
fn a_half_downloaded_photo_is_not_reported_as_converted() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("p.jpg");
    image(&input, "testsrc2=size=1280x720");
    cut(&input, 33);
    let result = run(&input, &convert_to(Format::Png));
    assert!(result.is_err(), "{result:?}");
    assert_eq!(files_in(dir.path()), ["p.jpg"]);
}

#[test]
fn a_sound_track_nothing_can_decode_is_left_out() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("spatial.mov");
    let (picture, tone) = ("testsrc=size=320x240:rate=25:duration=1", "sine=duration=1");
    ffmpeg(
        &[
            "-f",
            "lavfi",
            "-i",
            picture,
            "-f",
            "lavfi",
            "-i",
            tone,
            "-map",
            "0",
            "-map",
            "1",
            "-map",
            "1",
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-c:a",
            "aac",
        ],
        &input,
    );
    // Like the APAC track of an iPhone spatial recording: a codec without a decoder.
    let mut bytes = fs::read(&input).unwrap();
    let find = |bytes: &[u8], from: usize, tag: &[u8; 4]| {
        from + bytes[from..].windows(4).position(|w| w == tag).unwrap()
    };
    let first = find(&bytes, find(&bytes, 0, b"stsd"), b"mp4a");
    let second = find(&bytes, find(&bytes, first, b"stsd"), b"mp4a");
    let config = find(&bytes, second, b"esds");
    bytes[second..second + 4].copy_from_slice(b"apac");
    bytes[config..config + 4].copy_from_slice(b"free");
    fs::write(&input, bytes).unwrap();
    let opts = convert_to(Format::Mp4);
    let (path, _, _) = saved(run(&input, &opts));
    assert!(probe(&tools(), &path).unwrap().has_audio);
}

#[test]
fn mkv_keeps_its_subtitles() {
    let dir = tempdir().unwrap();
    let text = dir.path().join("s.srt");
    fs::write(&text, "1\n00:00:00,000 --> 00:00:01,000\nmerhaba\n").unwrap();
    let input = dir.path().join("v.mkv");
    let picture = "testsrc=size=640x360:rate=25:duration=2";
    ffmpeg(
        &[
            "-f",
            "lavfi",
            "-i",
            picture,
            "-i",
            text.to_str().unwrap(),
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-crf",
            "10",
            "-c:s",
            "srt",
        ],
        &input,
    );
    let (path, _, _) = saved(run(&input, &options(Mode::Compress)));
    let streams = Command::new(tools().ffprobe)
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_type",
            "-of",
            "csv=p=0",
        ])
        .arg(&path)
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&streams.stdout).contains("subtitle"));
}
