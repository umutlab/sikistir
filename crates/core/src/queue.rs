use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};

use crate::output::Reservations;
use crate::presets::kind_of;
use crate::probe::Tools;
use crate::runner::{CancelToken, Outcome, run_job};
use crate::types::{CoreError, JobOptions, MediaKind};

pub type JobId = u64;
pub const IMAGE_WORKERS: usize = 3;
pub const VIDEO_WORKERS: usize = 1;

#[derive(Debug)]
pub enum JobEvent {
    Progress(f32),
    Done(Outcome),
    Failed(CoreError),
    Cancelled,
}

pub type Emit = Arc<dyn Fn(JobId, JobEvent) + Send + Sync>;

struct Job {
    id: JobId,
    input: PathBuf,
    opts: JobOptions,
    cancel: CancelToken,
}

#[derive(Default)]
struct Pending {
    token: CancelToken,
    started: bool,
}

struct Shared {
    tools: Tools,
    emit: Emit,
    reservations: Reservations,
    jobs: Mutex<HashMap<JobId, Pending>>,
}

/// The maps and senders stay usable even if a worker panicked while holding a lock.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

struct Lanes {
    video: Sender<Job>,
    image: Sender<Job>,
}

pub struct Queue {
    shared: Arc<Shared>,
    lanes: Mutex<Option<Lanes>>,
    workers: Mutex<Vec<JoinHandle<()>>>,
}

/// Starts `count` threads that take jobs from one channel.
fn lane(shared: &Arc<Shared>, count: usize, workers: &mut Vec<JoinHandle<()>>) -> Sender<Job> {
    let (send, receive) = mpsc::channel::<Job>();
    let receive = Arc::new(Mutex::new(receive));
    for _ in 0..count {
        let (shared, receive) = (shared.clone(), receive.clone());
        workers.push(thread::spawn(move || {
            loop {
                let job = lock(&receive).recv();
                let Ok(job) = job else { break };
                work(&shared, job);
            }
        }));
    }
    send
}

fn work(shared: &Shared, job: Job) {
    match lock(&shared.jobs).get_mut(&job.id) {
        Some(pending) => pending.started = true,
        // Cancelled while waiting; that has already been reported.
        None => return,
    }
    let mut report = |percent| (shared.emit)(job.id, JobEvent::Progress(percent));
    let result = run_job(
        &shared.tools,
        &shared.reservations,
        &job.input,
        &job.opts,
        &job.cancel,
        &mut report,
    );
    lock(&shared.jobs).remove(&job.id);
    let event = match result {
        Ok(outcome) => JobEvent::Done(outcome),
        Err(CoreError::Cancelled) => JobEvent::Cancelled,
        Err(error) => JobEvent::Failed(error),
    };
    (shared.emit)(job.id, event);
}

impl Queue {
    pub fn new(tools: Tools, emit: Emit) -> Self {
        let shared = Arc::new(Shared {
            tools,
            emit,
            reservations: Reservations::default(),
            jobs: Mutex::default(),
        });
        let mut workers = Vec::new();
        let lanes = Lanes {
            video: lane(&shared, VIDEO_WORKERS, &mut workers),
            image: lane(&shared, IMAGE_WORKERS, &mut workers),
        };
        Self {
            shared,
            lanes: Mutex::new(Some(lanes)),
            workers: Mutex::new(workers),
        }
    }

    /// The caller picks the id, so it can match events that arrive before `add` returns.
    pub fn add(&self, id: JobId, input: PathBuf, opts: JobOptions) {
        let pending = Pending::default();
        let cancel = pending.token.clone();
        lock(&self.shared.jobs).insert(id, pending);
        let video = kind_of(&input) == Some(MediaKind::Video);
        let job = Job {
            id,
            input,
            opts,
            cancel,
        };
        let sent = lock(&self.lanes).as_ref().is_some_and(|lanes| {
            let lane = if video { &lanes.video } else { &lanes.image };
            lane.send(job).is_ok()
        });
        if !sent {
            lock(&self.shared.jobs).remove(&id);
            (self.shared.emit)(id, JobEvent::Cancelled);
        }
    }

    pub fn cancel(&self, id: JobId) {
        let waiting = {
            let mut jobs = lock(&self.shared.jobs);
            match jobs.get(&id) {
                Some(pending) => {
                    pending.token.cancel();
                    let waiting = !pending.started;
                    if waiting {
                        jobs.remove(&id);
                    }
                    waiting
                }
                None => false,
            }
        };
        // Emitted outside the lock so the callback may call back into the queue.
        if waiting {
            (self.shared.emit)(id, JobEvent::Cancelled);
        }
    }

    /// Cancels everything and waits until no ffmpeg process or temporary file is left.
    pub fn shutdown(&self) {
        lock(&self.lanes).take();
        let ids: Vec<JobId> = lock(&self.shared.jobs).keys().copied().collect();
        for id in ids {
            self.cancel(id);
        }
        for worker in lock(&self.workers).drain(..) {
            // A panicked worker has nothing left to clean up.
            let _ = worker.join();
        }
    }
}
