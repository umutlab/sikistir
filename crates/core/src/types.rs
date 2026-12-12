use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaKind {
    Video,
    Image,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Compress,
    Convert,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    High,
    Balanced,
    Small,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Mp4,
    Webm,
    Mkv,
    Jpg,
    Png,
    Webp,
    Avif,
}

impl Format {
    pub fn ext(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Webm => "webm",
            Self::Mkv => "mkv",
            Self::Jpg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Avif => "avif",
        }
    }

    pub fn kind(self) -> MediaKind {
        match self {
            Self::Mp4 | Self::Webm | Self::Mkv => MediaKind::Video,
            Self::Jpg | Self::Png | Self::Webp | Self::Avif => MediaKind::Image,
        }
    }
}

/// H.264 encoders built into graphics hardware.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HwEncoder {
    Nvenc,
    Amf,
    Qsv,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobOptions {
    pub mode: Mode,
    pub quality: Quality,
    #[serde(default)]
    pub format: Option<Format>,
    #[serde(default)]
    pub target_bytes: Option<u64>,
    #[serde(default)]
    pub max_edge: Option<u32>,
    #[serde(default)]
    pub output_dir: Option<PathBuf>,
    /// Set only when the user asked for graphics card encoding.
    #[serde(default)]
    pub hardware: Option<HwEncoder>,
}

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("unsupported file or format")]
    Unsupported,
    #[error("animated images are not supported")]
    Animated,
    #[error("file could not be read")]
    Unreadable,
    #[error("duration is unknown")]
    NoDuration,
    #[error("target size is too small for this video")]
    TargetTooSmall,
    #[error("ffmpeg failed")]
    FfmpegFailed { log: String },
    #[error("cancelled")]
    Cancelled,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
