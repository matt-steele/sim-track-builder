//! The 3D preview's road wear, made off the main thread (T-175). Painting the macro
//! image takes tens of milliseconds, too slow for every edit of a live drag, so each
//! edit sends the editor's snapshot to a newest-only worker (as the ground fit does,
//! T-183) and the preview polls for the image. The land's photo macro (T-218) is laid
//! on the same worker: it takes as long, and changes with the same edits. Plain Rust,
//! unit tested; the Godot class is in `road_wear_api.rs`.

use stb_core::editor::{Editor, LandMacro};
use stb_core::texture::Image;

use crate::worker::{LatestWorker, WorkerState};

/// Name of the wear thread, as debuggers and crash reports show it.
pub const WEAR_THREAD_NAME: &str = "stb-preview-wear";
/// How often [`WearQueue::finish`] looks whether the image is done.
const FINISH_POLL: std::time::Duration = std::time::Duration::from_millis(1);

/// What one job made: the road's worn macro and the land's photo macro.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WearImages {
    /// The road's macro with its wear; `None` for a track that does not export as a lap.
    pub road: Option<Image>,
    /// The land's macro from the site photo; `None` unless the ground is the site photo.
    pub land: Option<LandMacro>,
}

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

    /// Paints the images; each is `None` when the track has none to make.
    #[must_use]
    pub fn run(self) -> WearImages {
        WearImages {
            road: self.editor.road_macro_image(self.side),
            land: self.editor.land_macro_image(self.side),
        }
    }
}

/// The worker and the newest image it made.
pub struct WearQueue {
    /// Runs [`WearJob::run`]; starts its thread on the first job, joins it on drop.
    worker: LatestWorker<WearJob, WearImages>,
    /// The newest images, empty before they arrive or for a track with no lap.
    images: WearImages,
}

impl Default for WearQueue {
    /// A queue with no thread yet and no image.
    fn default() -> Self {
        Self {
            worker: LatestWorker::named(WearJob::run, WEAR_THREAD_NAME),
            images: WearImages::default(),
        }
    }
}

impl WearQueue {
    /// Asks for the wear of `editor`'s track at export side `side`, replacing a
    /// request not yet started. If the thread cannot start, it is painted here.
    pub fn request(&mut self, editor: &Editor, side: u32) {
        let job = WearJob::new(editor, side);
        if self.worker.start().is_err() {
            self.images = job.run();
            return;
        }
        // Not refused once the thread runs; a refusal leaves the old image showing.
        let _ = self.worker.request(job);
    }

    /// Takes the newest finished images, if they arrived: true when they changed (an
    /// image may have become `None`). A job that panicked keeps the old ones.
    pub fn poll(&mut self) -> bool {
        match self.worker.poll() {
            Some((_, Ok(images))) => {
                self.images = images;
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

    /// The newest road macro, if any.
    #[must_use]
    pub fn image(&self) -> Option<&Image> {
        self.images.road.as_ref()
    }

    /// The newest land macro (T-218), if any.
    #[must_use]
    pub fn land(&self) -> Option<&LandMacro> {
        self.images.land.as_ref()
    }
}

#[cfg(test)]
mod tests;
