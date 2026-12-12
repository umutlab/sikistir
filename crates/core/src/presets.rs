use std::ffi::OsString;
use std::path::Path;

use crate::bitrate::AUDIO_KBPS;
use crate::types::{CoreError, Format, HwEncoder, JobOptions, MediaKind, Mode, Quality};

const VIDEO_INPUTS: [&str; 5] = ["mp4", "mov", "mkv", "avi", "webm"];
const IMAGE_INPUTS: [&str; 7] = ["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff"];
/// Above 100 megapixel cameras; a 16-bit picture of this size already needs gigabytes.
const MAX_PIXELS: &str = "120000000";
const EVEN_SIZE: &str = "scale=trunc(iw/2)*2:trunc(ih/2)*2";
/// Paints transparent areas white for formats written without alpha.
const FLATTEN: &str = "format=rgba,split[bg][fg];[bg]drawbox=c=white:t=fill:replace=1[white];\
                       [white][fg]overlay=format=auto";

fn extension(path: &Path) -> Option<String> {
    Some(path.extension()?.to_str()?.to_ascii_lowercase())
}

pub fn kind_of(path: &Path) -> Option<MediaKind> {
    let ext = extension(path)?;
    if VIDEO_INPUTS.contains(&ext.as_str()) {
        Some(MediaKind::Video)
    } else if IMAGE_INPUTS.contains(&ext.as_str()) {
        Some(MediaKind::Image)
    } else {
        None
    }
}

pub fn output_format(input: &Path, opts: &JobOptions) -> Result<Format, CoreError> {
    let kind = kind_of(input).ok_or(CoreError::Unsupported)?;
    if opts.mode == Mode::Convert {
        return opts
            .format
            .filter(|f| f.kind() == kind)
            .ok_or(CoreError::Unsupported);
    }
    if kind == MediaKind::Video && opts.target_bytes.is_some() {
        return Ok(Format::Mp4);
    }
    Ok(match extension(input).as_deref() {
        Some("webm") => Format::Webm,
        Some("mkv") => Format::Mkv,
        Some("png") => Format::Png,
        Some("webp") => Format::Webp,
        _ if kind == MediaKind::Video => Format::Mp4,
        _ => Format::Jpg,
    })
}

/// Arguments that come before the output-specific part of every run.
pub(crate) fn input_args(input: &Path) -> Vec<OsString> {
    let mut args = strings(&[
        "-hide_banner",
        "-nostdin",
        "-y",
        "-progress",
        "pipe:1",
        "-nostats",
    ]);
    args.extend(demuxer_args(input));
    // A damaged photo would otherwise be saved with part of it missing.
    if kind_of(input) == Some(MediaKind::Image) {
        args.extend(strings(&["-xerror", "-err_detect", "explode"]));
    }
    args.push("-i".into());
    args.push(input.into());
    args
}

/// Containers the accepted extensions can really hold. Anything else, playlists and
/// concat scripts above all, would let one file pull others into the output.
const DEMUXERS: &str = "mov,matroska,avi,mpegts,image2,png_pipe,jpeg_pipe,webp_pipe,\
                        bmp_pipe,tiff_pipe,apng,webp_anim";

/// What ffmpeg and ffprobe must both be told before they open a user's file.
pub(crate) fn demuxer_args(input: &Path) -> Vec<OsString> {
    let mut args = strings(&[
        "-protocol_whitelist",
        "file,pipe",
        "-format_whitelist",
        DEMUXERS,
        // A tiny file can declare a picture that would need many gigabytes to decode.
        "-max_pixels",
        MAX_PIXELS,
    ]);
    // ffmpeg reads an image called `IMG%03d.jpg` as the sequence IMG000, IMG001 and so on.
    if kind_of(input) == Some(MediaKind::Image) && is_pattern(input) {
        args.extend(strings(&["-f", "image2", "-pattern_type", "none"]));
    }
    args
}

/// Whether the file name contains `%d`, `%03d` or the like.
fn is_pattern(path: &Path) -> bool {
    // ffmpeg expands patterns in folder names too.
    let name = path.to_string_lossy();
    name.split('%').skip(1).any(|rest| {
        rest.trim_start_matches(|c: char| c.is_ascii_digit())
            .starts_with('d')
    })
}

pub(crate) fn strings(items: &[&str]) -> Vec<OsString> {
    items.iter().map(OsString::from).collect()
}

fn pick<T>(quality: Quality, table: [T; 3]) -> T {
    let [high, balanced, small] = table;
    match quality {
        Quality::High => high,
        Quality::Balanced => balanced,
        Quality::Small => small,
    }
}

fn shrink(max_edge: u32) -> String {
    format!(
        "scale=w='min({max_edge},iw)':h='min({max_edge},ih)':force_original_aspect_ratio=decrease"
    )
}

pub(crate) fn video_filter(max_edge: Option<u32>) -> String {
    match max_edge {
        Some(edge) => format!("{},{EVEN_SIZE}", shrink(edge)),
        None => EVEN_SIZE.to_string(),
    }
}

fn image_filter(format: Format, max_edge: Option<u32>) -> Option<String> {
    let flatten = matches!(format, Format::Jpg | Format::Avif).then(|| FLATTEN.to_string());
    let parts: Vec<String> = [max_edge.map(shrink), flatten]
        .into_iter()
        .flatten()
        .collect();
    (!parts.is_empty()).then(|| parts.join(","))
}

fn video_codec(format: Format, quality: Quality, hardware: Option<HwEncoder>) -> Vec<OsString> {
    if format == Format::Webm {
        let crf = pick(quality, ["28", "34", "40"]);
        return strings(&[
            "-c:v",
            "libvpx-vp9",
            "-crf",
            crf,
            "-b:v",
            "0",
            "-row-mt",
            "1",
            "-pix_fmt",
            "yuv420p",
            // libopus refuses layouts such as 5.1(side), the usual one for AC3 and DTS.
            "-af",
            "aformat=channel_layouts=7.1|5.1|stereo|mono",
            "-c:a",
            "libopus",
            "-b:a",
            pick(quality, ["160k", "112k", "80k"]),
        ]);
    }
    let mut args = h264(quality, hardware);
    args.extend(strings(&[
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "aac",
        "-b:a",
        pick(quality, ["192k", "128k", "96k"]),
    ]));
    if format == Format::Mp4 {
        args.extend(strings(&["-movflags", "+faststart"]));
    }
    args
}

/// The card encoder to use for this output, if any.
pub(crate) fn hardware_for(format: Format, opts: &JobOptions) -> Option<HwEncoder> {
    opts.hardware
        .filter(|_| matches!(format, Format::Mp4 | Format::Mkv))
}

/// Hardware quality values are chosen to give files of roughly the size x264 does.
fn h264(quality: Quality, hardware: Option<HwEncoder>) -> Vec<OsString> {
    match hardware {
        None => strings(&[
            "-c:v",
            "libx264",
            "-preset",
            "medium",
            "-crf",
            pick(quality, ["20", "26", "32"]),
        ]),
        Some(HwEncoder::Nvenc) => {
            let cq = pick(quality, ["23", "29", "35"]);
            strings(&[
                "-c:v",
                "h264_nvenc",
                "-preset",
                "p5",
                "-rc",
                "vbr",
                "-cq",
                cq,
                "-b:v",
                "0",
            ])
        }
        Some(HwEncoder::Qsv) => {
            let level = pick(quality, ["22", "27", "32"]);
            strings(&[
                "-c:v",
                "h264_qsv",
                "-preset",
                "medium",
                "-global_quality",
                level,
            ])
        }
        Some(HwEncoder::Amf) => {
            let qp = pick(quality, ["20", "26", "32"]);
            strings(&[
                "-c:v", "h264_amf", "-quality", "quality", "-rc", "cqp", "-qp_i", qp, "-qp_p", qp,
            ])
        }
    }
}

fn image_codec(format: Format, quality: Quality) -> Vec<OsString> {
    match format {
        Format::Jpg => strings(&[
            "-c:v",
            "mjpeg",
            "-q:v",
            pick(quality, ["3", "5", "10"]),
            "-pix_fmt",
            "yuvj420p",
            "-update",
            "1",
        ]),
        Format::Png => strings(&["-c:v", "png", "-compression_level", "9", "-update", "1"]),
        Format::Webp => strings(&[
            // Without this a `%d` in the name switches to writing a picture sequence.
            "-f",
            "webp",
            "-c:v",
            "libwebp",
            "-quality",
            pick(quality, ["90", "80", "60"]),
        ]),
        _ => strings(&[
            "-c:v",
            "libaom-av1",
            "-still-picture",
            "1",
            "-cpu-used",
            "6",
            "-crf",
            pick(quality, ["22", "30", "40"]),
            "-b:v",
            "0",
            "-pix_fmt",
            "yuv420p",
        ]),
    }
}

pub fn build_args(
    input: &Path,
    output: &Path,
    format: Format,
    opts: &JobOptions,
    audio_streams: &[u32],
) -> Vec<OsString> {
    let mut args = input_args(input);
    if format.kind() == MediaKind::Video {
        args.extend(strings(&["-map", "0:v:0"]));
        for stream in audio_streams {
            args.extend(strings(&["-map", &format!("0:{stream}")]));
        }
        // Only MKV to MKV can carry over every kind of subtitle as it is.
        if format == Format::Mkv && extension(input).as_deref() == Some("mkv") {
            args.extend(strings(&["-map", "0:s?", "-c:s", "copy"]));
        } else {
            args.push("-sn".into());
        }
        args.extend(strings(&["-dn", "-vf"]));
        args.push(video_filter(opts.max_edge).into());
        args.extend(video_codec(
            format,
            opts.quality,
            hardware_for(format, opts),
        ));
    } else {
        args.extend(strings(&["-map", "0:v:0", "-frames:v", "1"]));
        if let Some(filter) = image_filter(format, opts.max_edge) {
            args.push("-vf".into());
            args.push(filter.into());
        }
        args.extend(image_codec(format, opts.quality));
    }
    args.push(output.into());
    args
}

/// The two x264 passes used to hit a target size. The first one writes no file.
pub fn two_pass_args(
    input: &Path,
    output: &Path,
    kbps: u32,
    passlog: &Path,
    audio_stream: Option<u32>,
    max_edge: Option<u32>,
) -> [Vec<OsString>; 2] {
    let pass = |number: &str| {
        let mut args = input_args(input);
        args.extend(strings(&["-map", "0:v:0", "-sn", "-dn", "-vf"]));
        args.push(video_filter(max_edge).into());
        args.extend(strings(&[
            "-c:v", "libx264", "-preset", "medium", "-pix_fmt", "yuv420p",
        ]));
        let rate = format!("{kbps}k");
        // The buffer limit keeps hard material near the requested rate.
        let buffer = format!("{}k", u64::from(kbps) * 2);
        args.extend(strings(&[
            "-b:v", &rate, "-maxrate", &rate, "-bufsize", &buffer,
        ]));
        args.extend(strings(&["-pass", number, "-passlogfile"]));
        args.push(passlog.into());
        args
    };
    let mut first = pass("1");
    first.extend(strings(&["-an", "-f", "null", "NUL"]));
    let mut second = pass("2");
    if let Some(stream) = audio_stream {
        let (track, audio) = (format!("0:{stream}"), format!("{AUDIO_KBPS}k"));
        second.extend(strings(&["-map", &track, "-c:a", "aac", "-b:a", &audio]));
    }
    second.extend(strings(&["-movflags", "+faststart"]));
    second.push(output.into());
    [first, second]
}

#[cfg(test)]
#[path = "presets_tests.rs"]
mod tests;
