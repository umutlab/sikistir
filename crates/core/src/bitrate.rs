use crate::types::CoreError;

pub const AUDIO_KBPS: u32 = 96;
pub const MIN_VIDEO_KBPS: u32 = 150;

/// Video bit rate that fits `target_bytes`, keeping 3 % for the container.
pub fn video_kbps(
    target_bytes: u64,
    duration_secs: f64,
    has_audio: bool,
) -> Result<u32, CoreError> {
    if duration_secs.is_nan() || duration_secs <= 0.0 {
        return Err(CoreError::NoDuration);
    }
    let total = (target_bytes as f64 * 8.0 / 1000.0 / duration_secs * 0.97).floor();
    let video = total
        - if has_audio {
            f64::from(AUDIO_KBPS)
        } else {
            0.0
        };
    if video < f64::from(MIN_VIDEO_KBPS) {
        return Err(CoreError::TargetTooSmall);
    }
    Ok(video as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_leaves_room_for_audio_and_container() {
        assert_eq!(video_kbps(25_000_000, 60.0, true).unwrap(), 3137);
        assert_eq!(video_kbps(25_000_000, 60.0, false).unwrap(), 3233);
    }

    #[test]
    fn unrealistic_target_is_rejected() {
        assert!(matches!(
            video_kbps(1_000_000, 600.0, true),
            Err(CoreError::TargetTooSmall)
        ));
    }

    #[test]
    fn zero_duration_is_rejected() {
        assert!(matches!(
            video_kbps(1_000_000, 0.0, true),
            Err(CoreError::NoDuration)
        ));
    }
}
