//! The 3D preview's road wear, made off the main thread (T-175). Painting the macro
//! image takes tens of milliseconds, too slow for every edit of a live drag, so each
//! edit sends the editor's snapshot to a newest-only worker (as the ground fit does,
//! T-183) and the preview polls for the image. Plain Rust, unit tested; the Godot
//! class is in `road_wear_api.rs`.

use stb_core::editor::Editor;
use stb_core::texture::Image;

use crate::worker::{LatestWorker, WorkerState};

/// Name of the wear thread, as debuggers and crash reports show it.
pub const WEAR_THREAD_NAME: &str = "stb-preview-wear";
/// How often [`WearQueue::finish`] looks whether the image is done.
const FINISH_POLL: std::time::Duration = std::time::Duration::from_millis(1);

/// One request: a copy of the editor and the export texture side to paint for.
pub struct WearJob {
    /// The editor as it was when asked, without its history.
    editor: Editor,
    /// The export texture side the image is made for.
    side: u32,
}

impl WearJob {
    /// The wear of `editor`'s track as an export of `side` pixels paints it.
    #[must_use]
    pub fn new(editor: &Editor, side: u32) -> Self {
        Self {
            editor: editor.export_snapshot(),
            side,
        }
    }

    /// Paints the image; `None` when the track does not export as a lap.
    #[must_use]
    pub fn run(self) -> Option<Image> {
        self.editor.road_macro_image(self.side)
    }
}

/// The worker and the newest image it made.
pub struct WearQueue {
    /// Runs [`WearJob::run`]; starts its thread on the first job, joins it on drop.
    worker: LatestWorker<WearJob, Option<Image>>,
    /// The newest image, `None` before one arrives or for a track with no lap.
    image: Option<Image>,
}

impl Default for WearQueue {
    /// A queue with no thread yet and no image.
    fn default() -> Self {
        Self {
            worker: LatestWorker::named(WearJob::run, WEAR_THREAD_NAME),
            image: None,
        }
    }
}

impl WearQueue {
    /// Asks for the wear of `editor`'s track at export side `side`, replacing a
    /// request not yet started. If the thread cannot start, it is painted here.
    pub fn request(&mut self, editor: &Editor, side: u32) {
        let job = WearJob::new(editor, side);
        if self.worker.start().is_err() {
            self.image = job.run();
            return;
        }
        // Not refused once the thread runs; a refusal leaves the old image showing.
        let _ = self.worker.request(job);
    }

    /// Takes the newest finished image, if one arrived: true when the image changed
    /// (it may have become `None`). A job that panicked keeps the old image.
    pub fn poll(&mut self) -> bool {
        match self.worker.poll() {
            Some((_, Ok(image))) => {
                self.image = image;
                true
            }
            _ => false,
        }
    }

    /// Waits for the image on its way, then takes it as [`WearQueue::poll`] does. For
    /// tests and screenshots that need the settled preview.
    pub fn finish(&mut self) -> bool {
        while self.worker.state() == WorkerState::Busy {
            std::thread::sleep(FINISH_POLL);
        }
        self.poll()
    }

    /// The newest image, if any.
    #[must_use]
    pub fn image(&self) -> Option<&Image> {
        self.image.as_ref()
    }
}

#[cfg(test)]
mod tests;
