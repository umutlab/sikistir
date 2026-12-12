use std::path::PathBuf;

use serde::Serialize;
use sikistir_core::queue::{JobEvent, JobId};
use sikistir_core::runner::Outcome;
use sikistir_core::types::CoreError;

pub const EVENT: &str = "job";

#[derive(Debug, Clone, Serialize)]
pub struct JobMessage {
    pub id: JobId,
    #[serde(flatten)]
    pub payload: Payload,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Payload {
    Progress {
        percent: f32,
    },
    Done {
        path: PathBuf,
        before: u64,
        after: u64,
    },
    NotSmaller,
    Failed {
        code: &'static str,
        log: String,
    },
    Cancelled,
}

impl JobMessage {
    pub fn new(id: JobId, event: JobEvent) -> Self {
        let payload = match event {
            JobEvent::Progress(percent) => Payload::Progress { percent },
            JobEvent::Done(Outcome::Saved {
                path,
                before,
                after,
            }) => Payload::Done {
                path,
                before,
                after,
            },
            JobEvent::Done(Outcome::NotSmaller) => Payload::NotSmaller,
            JobEvent::Failed(error) => failure(error),
            JobEvent::Cancelled => Payload::Cancelled,
        };
        Self { id, payload }
    }
}

fn failure(error: CoreError) -> Payload {
    let code = match &error {
        CoreError::Unsupported => "unsupported",
        CoreError::Animated => "animated",
        CoreError::Unreadable => "unreadable",
        CoreError::NoDuration => "noDuration",
        CoreError::TargetTooSmall => "targetTooSmall",
        CoreError::FfmpegFailed { .. } => "ffmpeg",
        CoreError::Cancelled => return Payload::Cancelled,
        CoreError::Io(_) => "io",
    };
    let log = match error {
        CoreError::FfmpegFailed { log } => log,
        CoreError::Io(cause) => cause.to_string(),
        _ => String::new(),
    };
    Payload::Failed { code, log }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn wire(event: JobEvent) -> Value {
        serde_json::to_value(JobMessage::new(7, event)).unwrap()
    }

    #[test]
    fn event_serializes_with_type_tag() {
        assert_eq!(
            wire(JobEvent::Progress(5.0)),
            json!({"id":7,"type":"progress","percent":5.0})
        );
        let done = Outcome::Saved {
            path: "a.mp4".into(),
            before: 9,
            after: 3,
        };
        assert_eq!(
            wire(JobEvent::Done(done)),
            json!({"id":7,"type":"done","path":"a.mp4","before":9,"after":3})
        );
        assert_eq!(
            wire(JobEvent::Done(Outcome::NotSmaller)),
            json!({"id":7,"type":"notSmaller"})
        );
        assert_eq!(
            wire(JobEvent::Cancelled),
            json!({"id":7,"type":"cancelled"})
        );
    }

    #[test]
    fn every_error_has_a_code() {
        let cases = [
            (CoreError::Unsupported, "unsupported"),
            (CoreError::Animated, "animated"),
            (CoreError::Unreadable, "unreadable"),
            (CoreError::NoDuration, "noDuration"),
            (CoreError::TargetTooSmall, "targetTooSmall"),
            (CoreError::FfmpegFailed { log: "boom".into() }, "ffmpeg"),
            (CoreError::Io(std::io::Error::other("disk")), "io"),
        ];
        for (error, code) in cases {
            assert_eq!(wire(JobEvent::Failed(error))["code"], code);
        }
        // Internal wording is not shown under "Details"; the code already has a message.
        assert_eq!(wire(JobEvent::Failed(CoreError::Unreadable))["log"], "");
        let failed = wire(JobEvent::Failed(CoreError::FfmpegFailed {
            log: "boom".into(),
        }));
        assert_eq!(
            failed,
            json!({"id":7,"type":"failed","code":"ffmpeg","log":"boom"})
        );
    }
}
