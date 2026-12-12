use std::collections::HashSet;
use std::fs;
#[cfg(not(windows))]
use std::io;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::types::{CoreError, Format, Mode};

/// Names handed out to jobs that have not finished writing yet.
#[derive(Debug, Clone, Default)]
pub struct Reservations(Arc<Mutex<HashSet<String>>>);

/// A reserved output name. Dropping it removes the temporary file and frees the name.
#[derive(Debug)]
pub struct OutputSlot {
    pub final_path: PathBuf,
    pub temp_path: PathBuf,
    base: PathBuf,
    stem: String,
    ext: &'static str,
    reservations: Reservations,
}

impl Drop for OutputSlot {
    fn drop(&mut self) {
        // Nothing to report: the file is absent unless a job was interrupted.
        let _ = fs::remove_file(&self.temp_path);
        self.reservations.names().remove(&key(&self.final_path));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Committed {
    Saved { path: PathBuf, bytes: u64 },
    NotSmaller,
}

/// Windows file names compare case-insensitively.
fn key(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

fn numbered(stem: &str, n: u32) -> String {
    if n == 1 {
        stem.to_string()
    } else {
        format!("{stem} ({n})")
    }
}

impl Reservations {
    fn names(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        // The set stays valid even if a holder panicked.
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn reserve(
        &self,
        input: &Path,
        format: Format,
        mode: Mode,
        dir: Option<&Path>,
    ) -> Result<OutputSlot, CoreError> {
        let mut stem = input
            .file_stem()
            .ok_or(CoreError::Unsupported)?
            .to_string_lossy()
            .into_owned();
        if mode == Mode::Compress {
            stem.push_str("-kucuk");
        }
        let base = match dir {
            Some(dir) => dir.to_path_buf(),
            None => input.parent().map(Path::to_path_buf).unwrap_or_default(),
        };
        let ext = format.ext();
        let mut names = self.names();
        let mut n = 1;
        loop {
            let name = numbered(&stem, n);
            let final_path = base.join(format!("{name}.{ext}"));
            let temp_path = base.join(format!("{name}.part.{ext}"));
            let taken = final_path.exists()
                || key(&final_path) == key(input)
                || names.contains(&key(&final_path));
            // Creating the temporary file claims the name against other running copies.
            if !taken && claim(&temp_path)? {
                names.insert(key(&final_path));
                return Ok(OutputSlot {
                    final_path,
                    temp_path,
                    base,
                    stem,
                    ext,
                    reservations: self.clone(),
                });
            }
            n += 1;
        }
    }
}

/// Creates `path` if nothing is there; false when something is.
fn claim(path: &Path) -> std::io::Result<bool> {
    match fs::File::create_new(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}

/// Moves `from` to `to` only if `to` does not exist.
fn publish(from: &Path, to: &Path) -> std::io::Result<()> {
    match fs::hard_link(from, to) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Err(e),
        // FAT32, exFAT and some network drives have no hard links.
        Err(_) => rename_new(from, to),
    }
}

/// Renames without replacing anything, so the new name never holds half a file.
#[cfg(windows)]
fn rename_new(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    use windows_sys::Win32::Storage::FileSystem::MoveFileExW;

    let wide = |path: &Path| -> Vec<u16> { path.as_os_str().encode_wide().chain([0]).collect() };
    let (from, to) = (wide(from), wide(to));
    // SAFETY: both strings end in a zero and live until the call returns.
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 0) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(not(windows))]
fn rename_new(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut target = fs::File::create_new(to)?;
    fs::File::open(from).and_then(|mut source| io::copy(&mut source, &mut target))?;
    fs::remove_file(from)
}

/// Gives a finished temporary file its real name, or discards it if compressing did not help.
pub fn commit(slot: OutputSlot, input_bytes: u64, mode: Mode) -> Result<Committed, CoreError> {
    let bytes = fs::metadata(&slot.temp_path)?.len();
    if bytes == 0 {
        return Err(CoreError::Io(std::io::Error::other("ffmpeg wrote nothing")));
    }
    if mode == Mode::Compress && bytes >= input_bytes {
        return Ok(Committed::NotSmaller);
    }
    let mut path = slot.final_path.clone();
    for n in 2.. {
        match publish(&slot.temp_path, &path) {
            Ok(()) => break,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                path = slot
                    .base
                    .join(format!("{}.{}", numbered(&slot.stem, n), slot.ext));
            }
            Err(e) => return Err(e.into()),
        }
    }
    Ok(Committed::Saved { path, bytes })
}

#[cfg(test)]
#[path = "output_tests.rs"]
mod tests;
