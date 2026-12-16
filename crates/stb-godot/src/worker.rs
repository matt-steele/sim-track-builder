//! A background worker that runs only the newest job (T-051). The editor asks for
//! an export after every edit; a slow export must never freeze the UI, and a drag
//! that fires many edits should export once at the end, not once per edit.
//!
//! - One thread runs one job at a time, so two exports never write the same folder
//!   at once.
//! - A job asked for while another runs waits in a single slot; a newer request
//!   replaces it (latest wins), so a burst of edits runs at most one more job.
//! - Every request gets a ticket (a rising number). [`LatestWorker::poll`] hands
//!   back a result only if it belongs to the newest ticket; older results are
//!   dropped, because a newer job is already on its way.
//! - The thread starts on the first request, so a worker that never runs a job
//!   costs nothing, and dropping the worker stops and joins it, so it never leaks.
//!
//! Plain Rust with no Godot types, so it is fully unit tested.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

use crate::session::describe_error;

/// Name of the worker thread made by [`LatestWorker::new`], as debuggers and crash
/// reports show it; [`LatestWorker::named`] names another.
pub const THREAD_NAME: &str = "stb-background-export";
/// What a job that panicked reports instead of its result; the panic's own text follows it.
pub const PANIC_MESSAGE: &str = "the job stopped with an internal error";
/// Text for a panic that carried no readable message.
const PANIC_NO_DETAIL: &str = "no details were given";

/// The report for a job that panicked: [`PANIC_MESSAGE`] and the panic's text, so the
/// user (and a bug report) can see what stopped it instead of a bare failure.
fn panic_report(payload: &(dyn std::any::Any + Send)) -> String {
    // A panic carries a `&str` (literal) or a `String` (formatted); anything else is opaque.
    let detail = payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| PANIC_NO_DETAIL.to_owned());
    format!("{PANIC_MESSAGE}: {detail}")
}

/// What a finished job hands back: its result, or [`PANIC_MESSAGE`] if it panicked.
pub type JobResult<R> = Result<R, String>;

/// Where the worker is, for the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerState {
    /// Nothing asked for, or the newest result has been collected.
    Idle,
    /// A job is waiting or running.
    Busy,
    /// The newest job has finished and its result is waiting for [`LatestWorker::poll`].
    Done,
}

/// The state the caller and the thread share, behind one mutex.
struct Slots<J, R> {
    /// The newest ticket handed out; 0 before the first request.
    latest: u64,
    /// The job waiting to run, with its ticket. A newer request replaces it.
    pending: Option<(u64, J)>,
    /// The ticket of the job running now, if any.
    running: Option<u64>,
    /// The last finished job's ticket and result, until collected or replaced.
    finished: Option<(u64, JobResult<R>)>,
    /// Set when the worker is dropped: the thread finishes its job and stops.
    stop: bool,
}

/// The mutex and the signal that wakes the thread.
struct Shared<J, R> {
    /// The slots.
    slots: Mutex<Slots<J, R>>,
    /// Signalled when a job arrives or the worker stops.
    wake: Condvar,
}

impl<J, R> Shared<J, R> {
    /// Locks the slots. A panic is caught inside the thread before it could poison
    /// the lock, but if it ever is poisoned the data is still consistent (every
    /// update is a single assignment), so carry on with it.
    fn lock(&self) -> MutexGuard<'_, Slots<J, R>> {
        self.slots.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Runs jobs of type `J` on one background thread with the function given at
/// creation, keeping only the newest. See the module docs.
pub struct LatestWorker<J: Send + 'static, R: Send + 'static> {
    /// The state shared with the thread.
    shared: Arc<Shared<J, R>>,
    /// What runs each job.
    run: fn(J) -> R,
    /// The thread's name.
    name: &'static str,
    /// The thread, once started.
    thread: Option<JoinHandle<()>>,
}

impl<J: Send + 'static, R: Send + 'static> LatestWorker<J, R> {
    /// A worker that will run each job with `run`, on a thread named [`THREAD_NAME`].
    /// No thread starts until the first request.
    #[must_use]
    pub fn new(run: fn(J) -> R) -> Self {
        Self::named(run, THREAD_NAME)
    }

    /// As [`LatestWorker::new`], with the thread named `name`.
    #[must_use]
    pub fn named(run: fn(J) -> R, name: &'static str) -> Self {
        let slots = Slots {
            latest: 0,
            pending: None,
            running: None,
            finished: None,
            stop: false,
        };
        Self {
            shared: Arc::new(Shared {
                slots: Mutex::new(slots),
                wake: Condvar::new(),
            }),
            run,
            name,
            thread: None,
        }
    }

    /// Queues `job` in place of any job still waiting and returns its ticket.
    ///
    /// # Errors
    /// The reason, if the system refused to start the worker thread.
    pub fn request(&mut self, job: J) -> Result<u64, String> {
        self.start()?;
        let ticket = {
            let mut slots = self.shared.lock();
            slots.latest += 1;
            let ticket = slots.latest;
            // Replacing the waiting job drops it: it is superseded by this one.
            slots.pending = Some((ticket, job));
            ticket
        };
        self.shared.wake.notify_one();
        Ok(ticket)
    }

    /// Where the worker is: busy while the newest job waits or runs, done once its
    /// result is ready, otherwise idle.
    #[must_use]
    pub fn state(&self) -> WorkerState {
        let slots = self.shared.lock();
        if slots.pending.is_some() || slots.running.is_some() {
            WorkerState::Busy
        } else if matches!(slots.finished, Some((t, _)) if t == slots.latest) {
            WorkerState::Done
        } else {
            WorkerState::Idle
        }
    }

    /// The newest job's result with its ticket, once, when it has finished. A result
    /// from an older ticket is dropped and `None` returned, since a newer job follows.
    pub fn poll(&mut self) -> Option<(u64, JobResult<R>)> {
        let mut slots = self.shared.lock();
        let latest = slots.latest;
        match slots.finished.take() {
            Some((ticket, result)) if ticket == latest => Some((ticket, result)),
            _ => None,
        }
    }

    /// Starts the thread if it is not running yet; `request` calls this first. A caller
    /// can call it before handing over a job, to keep the job if the thread cannot start.
    ///
    /// # Errors
    /// The reason, if the system refused to start the thread.
    pub fn start(&mut self) -> Result<(), String> {
        if self.thread.is_some() {
            return Ok(());
        }
        let shared = Arc::clone(&self.shared);
        let run = self.run;
        let handle = thread::Builder::new()
            .name(self.name.to_owned())
            .spawn(move || work(&shared, run))
            .map_err(describe_error)?;
        self.thread = Some(handle);
        Ok(())
    }
}

impl<J: Send + 'static, R: Send + 'static> Drop for LatestWorker<J, R> {
    /// Stops the thread and waits for it, so no thread or job outlives the worker.
    /// A job still waiting is dropped; one already running finishes first.
    fn drop(&mut self) {
        self.shared.lock().stop = true;
        self.shared.wake.notify_one();
        if let Some(handle) = self.thread.take() {
            // The thread catches job panics, so joining only fails if it was killed.
            let _ = handle.join();
        }
    }
}

/// The thread's loop: wait for a job, run it with the lock released, store the
/// result, repeat until told to stop.
fn work<J, R>(shared: &Shared<J, R>, run: fn(J) -> R) {
    loop {
        // Wait for a job or the stop flag, then take the job and mark it running.
        let (ticket, job) = {
            let mut slots = shared.lock();
            while slots.pending.is_none() && !slots.stop {
                slots = shared
                    .wake
                    .wait(slots)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            if slots.stop {
                return;
            }
            let Some((ticket, job)) = slots.pending.take() else {
                continue;
            };
            slots.running = Some(ticket);
            (ticket, job)
        };
        // Run without the lock, so requests and polls never wait for a job.
        let result =
            catch_unwind(AssertUnwindSafe(|| run(job))).map_err(|payload| panic_report(&*payload));
        let mut slots = shared.lock();
        slots.running = None;
        slots.finished = Some((ticket, result));
    }
}

#[cfg(test)]
mod tests;
