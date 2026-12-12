use std::path::Path;

use super::*;
use crate::types::{Format, JobOptions, MediaKind, Mode, Quality};

fn opts(mode: Mode, quality: Quality, format: Option<Format>) -> JobOptions {
    JobOptions {
        mode,
        quality,
        format,
        target_bytes: None,
        max_edge: None,
        output_dir: None,
    }
}

fn args(format: Format, o: &JobOptions) -> Vec<String> {
    build_args(Path::new("in file.x"), Path::new("out.x"), format, o)
        .into_iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect()
}

fn value_of<'a>(a: &'a [String], flag: &str) -> &'a str {
    let i = a
        .iter()
        .position(|x| x == flag)
        .unwrap_or_else(|| panic!("{flag} missing in {a:?}"));
    &a[i + 1]
}

#[test]
fn kind_of_is_case_insensitive() {
    assert_eq!(kind_of(Path::new("a.MOV")), Some(MediaKind::Video));
    assert_eq!(kind_of(Path::new("a.JPEG")), Some(MediaKind::Image));
    assert_eq!(kind_of(Path::new("a.pdf")), None);
    assert_eq!(kind_of(Path::new("a.heic")), None);
}

#[test]
fn compress_keeps_supported_format() {
    let o = opts(Mode::Compress, Quality::Balanced, None);
    assert_eq!(
        output_format(Path::new("x.webm"), &o).unwrap(),
        Format::Webm
    );
    assert_eq!(output_format(Path::new("x.mov"), &o).unwrap(), Format::Mp4);
    assert_eq!(output_format(Path::new("x.bmp"), &o).unwrap(), Format::Jpg);
    assert_eq!(output_format(Path::new("x.jpeg"), &o).unwrap(), Format::Jpg);
}

#[test]
fn target_size_forces_mp4() {
    let mut o = opts(Mode::Compress, Quality::Balanced, None);
    o.target_bytes = Some(1_000_000);
    assert_eq!(output_format(Path::new("x.webm"), &o).unwrap(), Format::Mp4);
}

#[test]
fn convert_rejects_cross_kind() {
    let o = opts(Mode::Convert, Quality::Balanced, Some(Format::Mp4));
    assert!(matches!(
        output_format(Path::new("x.png"), &o),
        Err(CoreError::Unsupported)
    ));
    let none = opts(Mode::Convert, Quality::Balanced, None);
    assert!(matches!(
        output_format(Path::new("x.png"), &none),
        Err(CoreError::Unsupported)
    ));
}

#[test]
fn args_whitelist_precedes_input() {
    let a = args(Format::Mp4, &opts(Mode::Compress, Quality::Balanced, None));
    let i = a.iter().position(|x| x == "-protocol_whitelist").unwrap();
    let input = a.iter().position(|x| x == "-i").unwrap();
    assert_eq!(a[i + 1], "file,pipe");
    assert!(i < input);
    assert_eq!(a[input + 1], "in file.x");
    assert_eq!(a.last().unwrap(), "out.x");
}

#[test]
fn mp4_balanced_args() {
    let a = args(Format::Mp4, &opts(Mode::Compress, Quality::Balanced, None));
    assert_eq!(value_of(&a, "-c:v"), "libx264");
    assert_eq!(value_of(&a, "-crf"), "26");
    assert_eq!(value_of(&a, "-pix_fmt"), "yuv420p");
    assert_eq!(value_of(&a, "-vf"), "scale=trunc(iw/2)*2:trunc(ih/2)*2");
    assert_eq!(value_of(&a, "-c:a"), "aac");
    assert_eq!(value_of(&a, "-b:a"), "128k");
    assert_eq!(value_of(&a, "-movflags"), "+faststart");
    assert!(a.windows(2).any(|w| w == ["-map", "0:a?"]));
}

#[test]
fn quality_table() {
    let table = [
        (Format::Mp4, "-crf", ["20", "26", "32"]),
        (Format::Webm, "-crf", ["28", "34", "40"]),
        (Format::Jpg, "-q:v", ["3", "5", "10"]),
        (Format::Webp, "-quality", ["90", "80", "60"]),
        (Format::Avif, "-crf", ["22", "30", "40"]),
    ];
    for (format, flag, values) in table {
        for (q, v) in [Quality::High, Quality::Balanced, Quality::Small]
            .into_iter()
            .zip(values)
        {
            let a = args(format, &opts(Mode::Compress, q, None));
            assert_eq!(value_of(&a, flag), v, "{format:?} {q:?}");
        }
    }
}

#[test]
fn jpg_flattens_on_white() {
    let a = args(
        Format::Jpg,
        &opts(Mode::Convert, Quality::Balanced, Some(Format::Jpg)),
    );
    let vf = value_of(&a, "-vf");
    assert!(vf.contains("c=white") && vf.contains("overlay"), "{vf}");
}

#[test]
fn max_edge_never_upscales() {
    let mut o = opts(Mode::Compress, Quality::Balanced, None);
    o.max_edge = Some(1920);
    let a = args(Format::Webp, &o);
    let vf = value_of(&a, "-vf");
    assert!(
        vf.contains("min(1920,iw)") && vf.contains("force_original_aspect_ratio=decrease"),
        "{vf}"
    );
}

#[test]
fn two_pass_args_share_a_log() {
    let [first, second] = two_pass_args(
        Path::new("in.mp4"),
        Path::new("out.mp4"),
        900,
        Path::new("log"),
        true,
        None,
    )
    .map(|p| {
        p.into_iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
    });
    assert_eq!(value_of(&first, "-pass"), "1");
    assert_eq!(value_of(&second, "-pass"), "2");
    assert_eq!(
        value_of(&first, "-passlogfile"),
        value_of(&second, "-passlogfile")
    );
    assert_eq!(value_of(&second, "-b:v"), "900k");
    assert!(first.contains(&"-an".into()));
    assert!(first.ends_with(&["null".into(), "NUL".into()]));
    assert_eq!(value_of(&second, "-b:a"), "96k");
    assert_eq!(second.last().unwrap(), "out.mp4");
}
