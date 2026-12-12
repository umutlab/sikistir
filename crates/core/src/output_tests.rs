use std::fs;

use tempfile::tempdir;

use super::*;

fn file(dir: &Path, name: &str, len: usize) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, vec![7u8; len]).unwrap();
    path
}

fn name(path: &Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

#[test]
fn compress_suffix() {
    let dir = tempdir().unwrap();
    let input = file(dir.path(), "foto.jpg", 10);
    let slot = Reservations::default()
        .reserve(&input, Format::Jpg, Mode::Compress, None)
        .unwrap();
    assert_eq!(name(&slot.final_path), "foto-kucuk.jpg");
    assert_eq!(name(&slot.temp_path), "foto-kucuk.part.jpg");
}

#[test]
fn convert_never_targets_input() {
    let dir = tempdir().unwrap();
    let input = file(dir.path(), "a.jpg", 10);
    let slot = Reservations::default()
        .reserve(&input, Format::Jpg, Mode::Convert, None)
        .unwrap();
    assert_eq!(name(&slot.final_path), "a (2).jpg");
}

#[test]
fn existing_file_gets_number_in_chosen_folder() {
    let dir = tempdir().unwrap();
    let out = tempdir().unwrap();
    let input = file(dir.path(), "a.png", 10);
    file(out.path(), "a.webp", 1);
    let slot = Reservations::default()
        .reserve(&input, Format::Webp, Mode::Convert, Some(out.path()))
        .unwrap();
    assert_eq!(slot.final_path, out.path().join("a (2).webp"));
}

#[test]
fn concurrent_reservations_differ_and_are_released() {
    let dir = tempdir().unwrap();
    let jpg = file(dir.path(), "a.jpg", 10);
    let png = file(dir.path(), "a.png", 10);
    let all = Reservations::default();
    let first = all
        .reserve(&jpg, Format::Webp, Mode::Convert, None)
        .unwrap();
    let second = all
        .reserve(&png, Format::Webp, Mode::Convert, None)
        .unwrap();
    assert_eq!(name(&first.final_path), "a.webp");
    assert_eq!(name(&second.final_path), "a (2).webp");
    drop(first);
    let third = all
        .reserve(&jpg, Format::Webp, Mode::Convert, None)
        .unwrap();
    assert_eq!(name(&third.final_path), "a.webp");
}

fn written(dir: &Path, mode: Mode, output_len: usize) -> (OutputSlot, PathBuf) {
    let input = file(dir, "v.mp4", 100);
    let slot = Reservations::default()
        .reserve(&input, Format::Mp4, mode, None)
        .unwrap();
    fs::write(&slot.temp_path, vec![1u8; output_len]).unwrap();
    let temp = slot.temp_path.clone();
    (slot, temp)
}

#[test]
fn compress_bigger_result_discarded() {
    let dir = tempdir().unwrap();
    let (slot, temp) = written(dir.path(), Mode::Compress, 200);
    let final_path = slot.final_path.clone();
    assert_eq!(
        commit(slot, 100, Mode::Compress).unwrap(),
        Committed::NotSmaller
    );
    assert!(!temp.exists() && !final_path.exists());
}

#[test]
fn convert_bigger_result_kept() {
    let dir = tempdir().unwrap();
    let (slot, temp) = written(dir.path(), Mode::Convert, 200);
    let path = slot.final_path.clone();
    let got = commit(slot, 100, Mode::Convert).unwrap();
    assert_eq!(
        got,
        Committed::Saved {
            path: path.clone(),
            bytes: 200
        }
    );
    assert!(path.exists() && !temp.exists());
}

#[test]
fn drop_removes_temp() {
    let dir = tempdir().unwrap();
    let (slot, temp) = written(dir.path(), Mode::Convert, 5);
    drop(slot);
    assert!(!temp.exists());
}

#[test]
fn commit_never_overwrites() {
    let dir = tempdir().unwrap();
    let (slot, _) = written(dir.path(), Mode::Compress, 5);
    let planned = slot.final_path.clone();
    fs::write(&planned, b"someone else's").unwrap();
    let Committed::Saved { path, .. } = commit(slot, 100, Mode::Compress).unwrap() else {
        panic!("expected a saved file");
    };
    assert_ne!(path, planned);
    assert_eq!(fs::read(&planned).unwrap(), b"someone else's");
    assert_eq!(fs::read(&path).unwrap().len(), 5);
}

#[test]
fn two_copies_of_the_application_never_share_a_temp_file() {
    let dir = tempdir().unwrap();
    let input = file(dir.path(), "a.mp4", 10);
    let (here, there) = (Reservations::default(), Reservations::default());
    let first = here
        .reserve(&input, Format::Mp4, Mode::Compress, None)
        .unwrap();
    let second = there
        .reserve(&input, Format::Mp4, Mode::Compress, None)
        .unwrap();
    assert_ne!(first.temp_path, second.temp_path);
    let kept = second.temp_path.clone();
    drop(first);
    assert!(kept.exists(), "one job removed the other job's file");
}

#[test]
fn an_empty_result_is_never_published() {
    let dir = tempdir().unwrap();
    let input = file(dir.path(), "a.jpg", 10);
    let slot = Reservations::default()
        .reserve(&input, Format::Webp, Mode::Convert, None)
        .unwrap();
    let final_path = slot.final_path.clone();
    assert!(commit(slot, 10, Mode::Convert).is_err());
    assert!(!final_path.exists());
}

#[test]
fn renaming_never_replaces_a_file() {
    let dir = tempdir().unwrap();
    let from = file(dir.path(), "new", 3);
    let taken = file(dir.path(), "taken", 5);
    let error = rename_new(&from, &taken).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    assert_eq!(fs::metadata(&taken).unwrap().len(), 5);
    rename_new(&from, &dir.path().join("free")).unwrap();
    assert!(!from.exists() && dir.path().join("free").exists());
}
