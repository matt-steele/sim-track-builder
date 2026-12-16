//! Unit tests for the latest-wins background worker.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use super::*;

/// How long a test waits for the thread before it fails.
const PATIENCE: Duration = Duration::from_secs(10);
/// Value a job returns to say it should panic instead.
const PANIC_VALUE: u32 = u32::MAX;

/// A test job: the value to return, and an optional gate it waits on first, so a
/// test can hold a job "running" while it makes more requests.
type Job = (u32, Option<Receiver<()>>);

/// Runs a test job: waits for its gate, then returns its value doubled (or panics).
fn double(job: Job) -> u32 {
    let (value, gate) = job;
    if let Some(gate) = gate {
        // A closed gate (sender dropped) also lets the job go.
        let _ = gate.recv();
    }
    assert_ne!(value, PANIC_VALUE, "asked to panic");
    value * 2
}

/// A gate and the sender that opens it.
fn gate() -> (Sender<()>, Receiver<()>) {
    channel()
}

/// Polls until a result arrives, failing after [`PATIENCE`].
fn wait_result(worker: &mut LatestWorker<Job, u32>) -> (u64, JobResult<u32>) {
    let start = Instant::now();
    loop {
        if let Some(found) = worker.poll() {
            return found;
        }
        assert!(start.elapsed() < PATIENCE, "no result in time");
        thread::sleep(Duration::from_millis(1));
    }
}

/// Waits until the worker reaches `state`, failing after [`PATIENCE`].
fn wait_state(worker: &LatestWorker<Job, u32>, state: WorkerState) {
    let start = Instant::now();
    while worker.state() != state {
        assert!(start.elapsed() < PATIENCE, "never reached {state:?}");
        thread::sleep(Duration::from_millis(1));
    }
}

/// Waits until the thread has taken the waiting job, so it is running.
fn wait_running(worker: &LatestWorker<Job, u32>) {
    let start = Instant::now();
    while worker.shared.lock().running.is_none() {
        assert!(start.elapsed() < PATIENCE, "the job never started");
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_new_worker_is_idle_with_no_thread() {
    let mut worker: LatestWorker<Job, u32> = LatestWorker::new(double);
    assert_eq!(worker.state(), WorkerState::Idle);
    assert!(worker.poll().is_none());
    assert!(worker.thread.is_none());
}

#[test]
fn runs_a_job_and_hands_back_its_result_once() {
    let mut worker = LatestWorker::new(double);
    let ticket = worker.request((21, None)).unwrap();
    assert_eq!(ticket, 1);
    wait_state(&worker, WorkerState::Done);
    assert_eq!(wait_result(&mut worker), (1, Ok(42)));
    // Collected: nothing more to hand back, and the worker is idle again.
    assert!(worker.poll().is_none());
    assert_eq!(worker.state(), WorkerState::Idle);
}

#[test]
fn is_busy_while_a_job_runs() {
    let mut worker = LatestWorker::new(double);
    let (open, held) = gate();
    worker.request((1, Some(held))).unwrap();
    wait_running(&worker);
    assert_eq!(worker.state(), WorkerState::Busy);
    assert!(worker.poll().is_none());
    open.send(()).unwrap();
    assert_eq!(wait_result(&mut worker), (1, Ok(2)));
}

#[test]
fn a_burst_of_requests_runs_only_the_newest_waiting_job() {
    let mut worker = LatestWorker::new(double);
    // Hold the first job running, then ask for three more.
    let (open, held) = gate();
    worker.request((1, Some(held))).unwrap();
    wait_running(&worker);
    worker.request((2, None)).unwrap();
    worker.request((3, None)).unwrap();
    let last = worker.request((4, None)).unwrap();
    assert_eq!(last, 4);
    open.send(()).unwrap();
    // The first job's result is stale and the middle two never ran: only 4 comes back.
    assert_eq!(wait_result(&mut worker), (4, Ok(8)));
    assert!(worker.poll().is_none());
}

#[test]
fn a_result_older_than_the_newest_request_is_dropped() {
    let mut worker = LatestWorker::new(double);
    worker.request((5, None)).unwrap();
    wait_state(&worker, WorkerState::Done);
    // A newer request arrives before the old result was collected.
    let (open, held) = gate();
    worker.request((6, Some(held))).unwrap();
    assert!(worker.poll().is_none());
    open.send(()).unwrap();
    assert_eq!(wait_result(&mut worker), (2, Ok(12)));
}

#[test]
fn a_panicking_job_reports_an_error_and_the_worker_carries_on() {
    let mut worker = LatestWorker::new(double);
    worker.request((PANIC_VALUE, None)).unwrap();
    let (_, result) = wait_result(&mut worker);
    let reason = result.unwrap_err();
    assert!(reason.starts_with(PANIC_MESSAGE), "{reason}");
    assert!(reason.contains("asked to panic"), "{reason}");
    worker.request((7, None)).unwrap();
    assert_eq!(wait_result(&mut worker), (2, Ok(14)));
}

#[test]
fn dropping_the_worker_stops_its_thread() {
    let mut worker = LatestWorker::new(double);
    worker.request((1, None)).unwrap();
    assert_eq!(wait_result(&mut worker), (1, Ok(2)));
    let shared = Arc::clone(&worker.shared);
    drop(worker);
    // The thread held the other reference; once joined, only ours is left.
    assert_eq!(Arc::strong_count(&shared), 1);
}

#[test]
fn dropping_the_worker_drops_a_waiting_job_and_finishes_the_running_one() {
    let mut worker = LatestWorker::new(double);
    let (open, held) = gate();
    worker.request((1, Some(held))).unwrap();
    wait_running(&worker);
    // This one waits behind the running job and must not run after the drop.
    let (_never, waiting) = gate();
    worker.request((2, Some(waiting))).unwrap();
    let shared = Arc::clone(&worker.shared);
    // Let the running job finish while the drop is joining it.
    let opener = thread::spawn(move || {
        thread::sleep(Duration::from_millis(20));
        let _ = open.send(());
    });
    drop(worker);
    opener.join().unwrap();
    let slots = shared.lock();
    assert!(slots.stop);
    assert!(slots.running.is_none());
    assert!(matches!(slots.finished, Some((1, Ok(2)))));
}

#[test]
fn a_poisoned_lock_is_still_used() {
    let worker: LatestWorker<Job, u32> = LatestWorker::new(double);
    let shared = Arc::clone(&worker.shared);
    // Poison the mutex by panicking while holding it.
    let _ = thread::spawn(move || {
        let _guard = shared.slots.lock().unwrap();
        panic!("poison the lock");
    })
    .join();
    assert!(worker.shared.slots.is_poisoned());
    assert_eq!(worker.state(), WorkerState::Idle);
}

#[test]
fn a_panic_report_reads_a_literal_or_a_formatted_message_and_copes_with_neither() {
    let literal: Box<dyn std::any::Any + Send> = Box::new("plain");
    let formatted: Box<dyn std::any::Any + Send> = Box::new(String::from("built"));
    let opaque: Box<dyn std::any::Any + Send> = Box::new(7_u8);
    assert_eq!(panic_report(&*literal), format!("{PANIC_MESSAGE}: plain"));
    assert_eq!(panic_report(&*formatted), format!("{PANIC_MESSAGE}: built"));
    assert_eq!(
        panic_report(&*opaque),
        format!("{PANIC_MESSAGE}: {PANIC_NO_DETAIL}")
    );
}

/// The name of the thread a job runs on.
fn thread_name(_: u32) -> String {
    thread::current().name().unwrap_or_default().to_owned()
}

/// Runs one `thread_name` job on `worker` and returns its answer.
fn name_of(mut worker: LatestWorker<u32, String>) -> String {
    worker.request(0).unwrap();
    let start = Instant::now();
    loop {
        if let Some((_, result)) = worker.poll() {
            return result.unwrap();
        }
        assert!(start.elapsed() < PATIENCE, "no result");
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn threads_are_named_by_new_or_named() {
    assert_eq!(name_of(LatestWorker::new(thread_name)), THREAD_NAME);
    assert_eq!(
        name_of(LatestWorker::named(thread_name, "stb-test")),
        "stb-test"
    );
}

#[test]
fn start_starts_the_thread_once() {
    let mut worker = LatestWorker::named(thread_name, "stb-test");
    worker.start().unwrap();
    assert!(worker.thread.is_some());
    worker.start().unwrap();
    assert_eq!(worker.state(), WorkerState::Idle);
}
