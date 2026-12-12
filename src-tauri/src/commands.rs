use std::path::{Path, PathBuf};

use serde::Serialize;
use sikistir_core::hardware::detect;
use sikistir_core::presets::kind_of;
use sikistir_core::probe::Tools;
use sikistir_core::queue::{JobId, Queue};
use sikistir_core::types::{HwEncoder, JobOptions, MediaKind};
use tauri::State;

#[derive(Debug, Serialize)]
pub struct FileInfo {
    pub path: PathBuf,
    pub name: String,
    pub kind: Option<MediaKind>,
    pub bytes: u64,
    pub error: Option<&'static str>,
}

fn file_info(path: PathBuf) -> FileInfo {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    let metadata = std::fs::metadata(&path).ok().filter(|m| m.is_file());
    let kind = metadata.as_ref().and_then(|_| kind_of(&path));
    let error = match (&metadata, kind) {
        (None, _) => Some("unreadable"),
        (Some(_), None) => Some("unsupported"),
        _ => None,
    };
    FileInfo {
        bytes: metadata.map_or(0, |m| m.len()),
        path,
        name,
        kind,
        error,
    }
}

#[tauri::command]
pub fn inspect(paths: Vec<PathBuf>) -> Vec<FileInfo> {
    paths.into_iter().map(file_info).collect()
}

/// Paths come from the webview, so they are checked before ffmpeg sees them.
fn check(path: &Path, options: &JobOptions) -> Result<(), &'static str> {
    if !path.is_absolute() || !path.is_file() {
        return Err("unreadable");
    }
    match &options.output_dir {
        Some(dir) if !(dir.is_absolute() && dir.is_dir()) => Err("io"),
        _ => Ok(()),
    }
}

#[tauri::command]
pub fn start(
    queue: State<'_, Queue>,
    id: JobId,
    path: PathBuf,
    options: JobOptions,
) -> Result<(), &'static str> {
    check(&path, &options)?;
    queue.add(id, path, options);
    Ok(())
}

/// Trial encodes take a moment, so they run off the interface thread.
#[tauri::command]
pub async fn hardware_encoder(tools: State<'_, Tools>) -> Result<Option<HwEncoder>, &'static str> {
    let tools = tools.inner().clone();
    tauri::async_runtime::spawn_blocking(move || detect(&tools))
        .await
        .map_err(|_| "io")
}

#[tauri::command]
pub fn cancel(queue: State<'_, Queue>, id: JobId) {
    queue.cancel(id);
}

#[cfg(test)]
mod tests {
    use sikistir_core::types::{Mode, Quality};

    use super::*;

    fn options(output_dir: Option<PathBuf>) -> JobOptions {
        JobOptions {
            mode: Mode::Compress,
            quality: Quality::Balanced,
            format: None,
            target_bytes: None,
            max_edge: None,
            output_dir,
            hardware: None,
        }
    }

    #[test]
    fn inspect_flags_folders_and_unknown_types() {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let found = inspect(vec![
            manifest.join("icons/32x32.png"),
            manifest.join("Cargo.toml"),
            manifest.join("src"),
        ]);
        let summary: Vec<_> = found.iter().map(|f| (f.kind, f.error)).collect();
        assert_eq!(
            summary,
            [
                (Some(MediaKind::Image), None),
                (None, Some("unsupported")),
                (None, Some("unreadable")),
            ]
        );
    }

    #[test]
    fn start_rejects_relative_paths_and_missing_folders() {
        let icon = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("icons/32x32.png");
        assert_eq!(check(Path::new("a.png"), &options(None)), Err("unreadable"));
        assert_eq!(
            check(&icon, &options(Some("Z:/no/such/folder".into()))),
            Err("io")
        );
        assert_eq!(check(&icon, &options(None)), Ok(()));
    }
}
