//! Exports that run off the UI thread (T-051), so a live re-export after every
//! edit never freezes the editor. The session hands over a snapshot of the layout
//! ([`Session::export_job`]) and the [`LatestWorker`] builds and writes it; while
//! an export runs, a newer request replaces any waiting one, and only the newest
//! export's result is reported. One thread writes, so exports never overlap.
//!
//! Plain Rust with no Godot types, so it is fully unit tested; `export_api.rs`
//! only converts types.

use std::path::Path;

use crate::session::{ExportJob, ExportReport, Session};
use crate::worker::LatestWorker;

/// The result of one export: the report, or the reason it failed, as UI text.
pub type ExportOutcome = Result<ExportReport, String>;

/// The track's background exports.
pub struct BackgroundExport {
    /// Runs the newest export job on its own thread.
    worker: LatestWorker<ExportJob, ExportOutcome>,
}

impl Default for BackgroundExport {
    /// No export yet; the thread starts with the first one.
    fn default() -> Self {
        Self {
            worker: LatestWorker::new(ExportJob::run),
        }
    }
}

impl BackgroundExport {
    /// Starts exporting the session's layout as it is now to `<out_dir>/<id>/`, in
    /// place of any export still waiting. Returns the export's ticket.
    ///
    /// # Errors
    /// The reason, as UI text, when the export cannot start (no folder chosen, or
    /// the system refused the thread). Build errors come later, from [`Self::poll`].
    pub fn start(&mut self, session: &Session, out_dir: &Path, id: &str) -> Result<u64, String> {
        let job = session.export_job(out_dir, id)?;
        self.worker.request(job)
    }

    /// Starts building the Blender Toolkit packet of the session's layout as it is now
    /// into `<out_dir>/<id>_blender/`, in place of any export still waiting (T-244).
    /// Returns the export's ticket.
    ///
    /// # Errors
    /// The reason, as UI text, when it cannot start (no folder chosen, or the system
    /// refused the thread). Build errors come later, from [`Self::poll`].
    pub fn start_blender(
        &mut self,
        session: &Session,
        out_dir: &Path,
        id: &str,
    ) -> Result<u64, String> {
        let job = session.blender_job(out_dir, id)?;
        self.worker.request(job)
    }

    /// True while the newest export waits or runs.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        self.worker.state() == crate::worker::WorkerState::Busy
    }

    /// The newest export's outcome, once, when it has finished; `None` before then
    /// or when there is nothing new. A crash inside the export becomes an error.
    pub fn poll(&mut self) -> Option<ExportOutcome> {
        self.worker
            .poll()
            .map(|(_, result)| result.and_then(|outcome| outcome))
    }
}

#[cfg(test)]
mod tests;
