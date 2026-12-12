//! Sıkıştır core: FFmpeg job logic, independent of Tauri.

pub mod bitrate;
pub mod hardware;
mod job;
pub mod output;
pub mod presets;
pub mod probe;
pub mod progress;
pub mod queue;
pub mod runner;
pub mod types;
