mod common;

use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use common::*;
use sikistir_core::queue::{JobEvent, JobId, Queue};
use sikistir_core::types::{Format, JobOptions, Mode};
use tempfile::tempdir;

fn queue() -> (Queue, Receiver<(JobId, JobEvent)>) {
    let (send, receive) = channel();
    let queue = Queue::new(
        tools(),
        Arc::new(move |id, event| {
            // The receiver is gone once a test has finished.
            let _ = send.send((id, event));
        }),
    );
    (queue, receive)
}

fn next(events: &Receiver<(JobId, JobEvent)>) -> (JobId, JobEvent) {
    events
        .recv_timeout(Duration::from_secs(30))
        .expect("no event")
}

/// Collects events until `jobs` of them have finished one way or another.
fn finish(events: &Receiver<(JobId, JobEvent)>, jobs: usize) -> Vec<(JobId, JobEvent)> {
    let mut all = Vec::new();
    let mut left = jobs;
    while left > 0 {
        let event = next(events);
        if !matches!(event.1, JobEvent::Progress(_)) {
            left -= 1;
        }
        all.push(event);
    }
    all
}

#[test]
fn failure_does_not_stop_queue() {
    let dir = tempdir().unwrap();
    let broken = dir.path().join("broken.mp4");
    std::fs::write(&broken, b"nope").unwrap();
    let good = dir.path().join("good.mp4");
    video(&good, "160x90", 1, false);
    let (queue, events) = queue();
    let (bad_id, good_id) = (1, 2);
    queue.add(bad_id, broken, options(Mode::Compress));
    queue.add(good_id, good, options(Mode::Compress));
    let all = finish(&events, 2);
    assert!(
        all.iter()
            .any(|(id, e)| *id == bad_id && matches!(e, JobEvent::Failed(_)))
    );
    assert!(
        all.iter()
            .any(|(id, e)| *id == good_id && matches!(e, JobEvent::Done(_)))
    );
}

#[test]
fn videos_run_one_at_a_time() {
    let dir = tempdir().unwrap();
    let (queue, events) = queue();
    let ids: [JobId; 2] = [1, 2];
    let paths = ["a.mp4", "b.mp4"].map(|name| {
        let path = dir.path().join(name);
        video(&path, "320x180", 3, false);
        path
    });
    for (id, path) in ids.into_iter().zip(paths) {
        queue.add(id, path, options(Mode::Compress));
    }
    let order: Vec<JobId> = finish(&events, 2).into_iter().map(|(id, _)| id).collect();
    let second_starts = order.iter().position(|id| *id == ids[1]).unwrap();
    assert!(
        order[second_starts..].iter().all(|id| *id == ids[1]),
        "{order:?}"
    );
}

#[test]
fn cancel_queued_job_never_starts() {
    let dir = tempdir().unwrap();
    let long = dir.path().join("long.mp4");
    video(&long, "640x360", 60, false);
    let waiting = dir.path().join("waiting.mp4");
    video(&waiting, "160x90", 1, false);
    let (queue, events) = queue();
    let (first, second) = (1, 2);
    queue.add(first, long, options(Mode::Compress));
    queue.add(second, waiting, options(Mode::Compress));
    queue.cancel(second);
    // Reported at once, not when the running job ends.
    let (id, event) = loop {
        let got = next(&events);
        if !matches!(got.1, JobEvent::Progress(_)) {
            break got;
        }
    };
    assert_eq!(id, second);
    assert!(matches!(event, JobEvent::Cancelled));
    queue.cancel(first);
    let rest = finish(&events, 1);
    assert!(rest.iter().all(|(id, _)| *id == first));
    assert_eq!(files_in(dir.path()), ["long.mp4", "waiting.mp4"]);
}

#[test]
fn same_stem_images_both_saved() {
    let dir = tempdir().unwrap();
    let jpg = dir.path().join("a.jpg");
    let png = dir.path().join("a.png");
    image(&jpg, "testsrc=size=640x480");
    image(&png, "testsrc=size=640x480");
    let (queue, events) = queue();
    let opts = JobOptions {
        format: Some(Format::Webp),
        ..options(Mode::Convert)
    };
    queue.add(1, jpg, opts.clone());
    queue.add(2, png, opts);
    finish(&events, 2);
    assert_eq!(
        files_in(dir.path()),
        ["a (2).webp", "a.jpg", "a.png", "a.webp"]
    );
}

#[test]
fn shutdown_cleans_temp_files() {
    let dir = tempdir().unwrap();
    let long = dir.path().join("long.mp4");
    video(&long, "640x360", 60, false);
    let (queue, events) = queue();
    queue.add(1, long, options(Mode::Compress));
    assert!(matches!(next(&events).1, JobEvent::Progress(_)));
    queue.shutdown();
    assert_eq!(files_in(dir.path()), ["long.mp4"]);
}
