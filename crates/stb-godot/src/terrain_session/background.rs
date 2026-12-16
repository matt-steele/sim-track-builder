//! Fitting the preview ground to the road off the main thread (T-183).
//!
//! Fitting (conforming) the natural ground to the road is the costliest step of a
//! road edit in the 3D preview: about a tenth of a second on Laguna Seca even split
//! across threads. With background fitting on, an edit that refits the ground keeps
//! showing the ground it has and hands the fit to [`ConformQueue`], which runs it on
//! a worker thread; the new ground is swapped in, and only its changed tiles are
//! redrawn, when the editor next polls. A burst of edits (a drag) fits only the
//! newest road, because the worker keeps only the newest job.
//!
//! The first ground on a new grid is still fitted at once, so the preview never
//! shows a grid with no ground (the preview sets the terrain points before the road,
//! so that first ground has its hills). Every fit carries a generation number; a result
//! for anything but the newest fit is dropped, so a slow old fit can never replace
//! newer ground.

use stb_core::terrain::{ConformSpec, Heightfield, RoadSample, conform_to_road};

use super::TerrainSession;
use crate::worker::LatestWorker;

/// Whether fits run in the background, and the fit waiting to be sent.
#[derive(Debug, Clone, Default)]
pub(super) struct Background {
    /// Whether refits after the first run on a worker; off by default (tests and
    /// headless tools want the ground at once).
    on: bool,
    /// The newest fit asked for, numbered; the shown ground matches it once done.
    generation: u64,
    /// The fit waiting for [`ConformQueue::send`], if any.
    waiting: Option<ConformJob>,
    /// The generation of the ground shown now; behind `generation` while a fit is on
    /// its way, or after one failed (the shown ground is then stale).
    shown_at: u64,
    /// Whether the last background fit failed, so the next `set_road` fits again
    /// even for the same road.
    pub(super) failed: bool,
}

/// One fit of the ground to the road, ready to run on any thread.
#[derive(Debug, Clone, PartialEq)]
pub struct ConformJob {
    /// Which fit this is (see the module notes).
    generation: u64,
    /// The natural ground to fit.
    natural: Heightfield,
    /// The road's centre line.
    road: Vec<RoadSample>,
    /// How the ground meets the road.
    spec: ConformSpec,
}

/// A finished fit: the ground to show, and which fit it was.
#[derive(Debug, Clone, PartialEq)]
pub struct Conformed {
    /// The fit's generation.
    generation: u64,
    /// The natural ground fitted to the road.
    shown: Heightfield,
}

impl ConformJob {
    /// Runs the fit. A plain function of the job, so the worker can call it.
    #[must_use]
    pub fn run(self) -> Conformed {
        let mut shown = self.natural;
        conform_to_road(&mut shown, &self.road, &self.spec);
        Conformed {
            generation: self.generation,
            shown,
        }
    }
}

impl TerrainSession {
    /// Turns background fitting on or off (see the module notes). Turning it off
    /// fits any waiting job at once, so the shown ground is current again, and returns
    /// the tiles that fit changed (empty when nothing was waiting).
    pub fn set_background(&mut self, on: bool) -> Vec<usize> {
        self.background.on = on;
        match self.background.waiting.take() {
            Some(job) if !on => self.finish_conform(job.run()).unwrap_or_default(),
            waiting => {
                self.background.waiting = waiting;
                Vec::new()
            }
        }
    }

    /// Whether a fit is waiting to be sent to a worker.
    #[must_use]
    pub fn conform_waiting(&self) -> bool {
        self.background.waiting.is_some()
    }

    /// Recomputes the shown ground from the natural ground and the road: at once, or
    /// with background fitting on and ground already shown on the same grid, by
    /// leaving a job for [`ConformQueue::send`] and keeping the old ground meanwhile.
    pub(super) fn reconform(&mut self) {
        self.refit(true);
    }

    /// As [`TerrainSession::reconform`], but always at once: for the height handle's
    /// drag, which shows its result under the mouse on every move. When the ground it
    /// replaces was stale (a background fit was on its way, or failed), the change
    /// reaches beyond the drag, so this returns every tile that changed; otherwise
    /// `None`, and the caller redraws the tiles near the drag.
    pub(super) fn reconform_now(&mut self) -> Option<Vec<usize>> {
        let stale = self.background.shown_at != self.background.generation;
        let before = if stale { self.shown.clone() } else { None };
        self.refit(false);
        stale.then(|| self.changed_tiles(before.as_ref()))
    }

    /// Whether the shown ground is behind the newest fit asked for: one is on its way,
    /// or the last one failed.
    #[must_use]
    pub fn ground_stale(&self) -> bool {
        self.background.shown_at != self.background.generation
    }

    /// Refits the shown ground; on a worker only when `may_wait` and background
    /// fitting is on (see [`TerrainSession::reconform`]).
    fn refit(&mut self, may_wait: bool) {
        self.background.generation += 1;
        self.background.failed = false;
        let Some(natural) = self.natural.clone() else {
            self.shown = None;
            self.background.waiting = None;
            return;
        };
        let job = ConformJob {
            generation: self.background.generation,
            natural,
            road: self.road.clone(),
            spec: self.conform,
        };
        let same_grid = self
            .shown
            .as_ref()
            .is_some_and(|shown| shown.spec() == job.natural.spec());
        if may_wait && self.background.on && same_grid {
            self.background.waiting = Some(job);
        } else {
            // Fitted now; this also supersedes any fit still on its way.
            self.background.waiting = None;
            self.shown = Some(job.run().shown);
            self.background.shown_at = self.background.generation;
        }
    }

    /// Shows a finished background fit. Returns the indexes of the tiles whose ground
    /// changed, or `None` when the fit is stale (a newer one was asked for since).
    pub fn finish_conform(&mut self, done: Conformed) -> Option<Vec<usize>> {
        if done.generation != self.background.generation {
            return None;
        }
        let before = self.shown.replace(done.shown);
        self.background.shown_at = done.generation;
        Some(self.changed_tiles(before.as_ref()))
    }
}

/// Name of the fitting thread, as debuggers and crash reports show it.
pub const CONFORM_THREAD_NAME: &str = "stb-preview-ground";

/// The worker thread that runs background fits, newest only.
pub struct ConformQueue {
    /// Runs [`ConformJob::run`]; starts its thread on the first job, joins it on drop.
    worker: LatestWorker<ConformJob, Conformed>,
    /// Why the last fit failed (it panicked), until [`ConformQueue::take_failure`].
    failure: Option<String>,
}

impl Default for ConformQueue {
    /// A queue with no thread yet.
    fn default() -> Self {
        Self {
            worker: LatestWorker::named(ConformJob::run, CONFORM_THREAD_NAME),
            failure: None,
        }
    }
}

impl ConformQueue {
    /// Sends `terrain`'s waiting fit, if any, to the worker. A fit not yet started is
    /// replaced. If the thread cannot start, the fit runs here instead, so the ground
    /// is never left stale.
    pub fn send(&mut self, terrain: &mut TerrainSession) {
        let Some(job) = terrain.background.waiting.take() else {
            return;
        };
        // Start the thread first, so the job is still here to run if it cannot.
        if self.worker.start().is_err() {
            terrain.finish_conform(job.run());
            return;
        }
        if let Err(reason) = self.worker.request(job) {
            // Not reached once the thread runs; kept so no failure goes unreported.
            self.failure = Some(reason);
        }
    }

    /// Shows the newest finished fit on `terrain`, if one has arrived: the indexes
    /// of the tiles whose ground changed, or `None` when nothing new arrived or it was
    /// stale. A failed fit (it panicked) leaves the old ground shown and marked stale
    /// ([`TerrainSession::ground_stale`]): the next edit or handle drag fits it again,
    /// and its reason waits in [`ConformQueue::take_failure`] for the editor to report.
    pub fn poll(&mut self, terrain: &mut TerrainSession) -> Option<Vec<usize>> {
        let (_, result) = self.worker.poll()?;
        match result {
            Ok(done) => terrain.finish_conform(done),
            Err(reason) => {
                self.failure = Some(reason);
                terrain.background.failed = true;
                None
            }
        }
    }

    /// Why the last fit failed, once; `None` when none has since the last call.
    pub fn take_failure(&mut self) -> Option<String> {
        self.failure.take()
    }

    /// Whether a fit is still waiting or running.
    #[must_use]
    pub fn busy(&self) -> bool {
        self.worker.state() == crate::worker::WorkerState::Busy
    }

    /// Waits for the fit on its way, then shows it on `terrain` as [`ConformQueue::poll`]
    /// does. For tests and screenshots that need the settled ground.
    pub fn finish(&mut self, terrain: &mut TerrainSession) -> Option<Vec<usize>> {
        self.send(terrain);
        while self.busy() {
            std::thread::sleep(FINISH_POLL);
        }
        self.poll(terrain)
    }
}

/// How often [`ConformQueue::finish`] looks whether the fit is done.
const FINISH_POLL: std::time::Duration = std::time::Duration::from_millis(1);

#[cfg(test)]
mod tests;
