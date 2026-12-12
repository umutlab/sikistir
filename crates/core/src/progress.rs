/// Reads the `key=value` lines of `ffmpeg -progress pipe:1`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Progress {
    pub percent: f32,
    pub done: bool,
}

pub struct ProgressParser {
    duration_secs: Option<f64>,
    percent: f32,
}

impl ProgressParser {
    pub fn new(duration_secs: Option<f64>) -> Self {
        Self {
            duration_secs,
            percent: 0.0,
        }
    }

    /// Returns a value at the end of each block, which `progress=` closes.
    pub fn push_line(&mut self, line: &str) -> Option<Progress> {
        let (key, value) = line.trim().split_once('=')?;
        match key {
            "out_time_us" => {
                if let (Ok(micros), Some(total)) = (value.parse::<f64>(), self.duration_secs)
                    && total > 0.0
                {
                    self.percent = (micros / 1_000_000.0 / total * 100.0).clamp(0.0, 100.0) as f32;
                }
                None
            }
            "progress" => {
                let done = value == "end";
                if done {
                    self.percent = 100.0;
                }
                Some(Progress {
                    percent: self.percent,
                    done,
                })
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(p: &mut ProgressParser, lines: &[&str]) -> Option<Progress> {
        lines.iter().filter_map(|l| p.push_line(l)).last()
    }

    #[test]
    fn reports_share_of_duration() {
        let mut p = ProgressParser::new(Some(60.0));
        let got = feed(&mut p, &["out_time_us=30000000", "progress=continue"]).unwrap();
        assert_eq!(
            got,
            Progress {
                percent: 50.0,
                done: false
            }
        );
    }

    #[test]
    fn ignores_unknown_time_and_caps_at_hundred() {
        let mut p = ProgressParser::new(Some(1.0));
        let first = feed(&mut p, &["out_time_us=N/A", "progress=continue"]).unwrap();
        assert_eq!(first.percent, 0.0);
        let over = feed(&mut p, &["out_time_us=5000000", "progress=continue"]).unwrap();
        assert_eq!(over.percent, 100.0);
    }

    #[test]
    fn end_means_done() {
        let mut p = ProgressParser::new(None);
        let got = feed(&mut p, &["progress=end"]).unwrap();
        assert_eq!(
            got,
            Progress {
                percent: 100.0,
                done: true
            }
        );
    }
}
