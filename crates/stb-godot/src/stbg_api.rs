//! `StbgPacker`: the headless Godot tool's way into `stb_stbg::tool` (STBG-22). Like the
//! other bridges this only converts types; packing, checking, progress lines and exit codes
//! are engine-free in `stb-stbg`, and the `GDScript` tests cover this file.

use std::path::Path;

use godot::prelude::*;
use stb_stbg::tool::{AssetLoader, answer_to_result, run};

/// An [`AssetLoader`] that asks a `GDScript` callable, which takes the file path and returns
/// an empty string when the engine loaded it, or the reason it could not.
struct CallableLoader(Callable);

impl AssetLoader for CallableLoader {
    /// Calls the callable with the path and reads its text answer.
    fn load(&self, path: &Path) -> Result<(), String> {
        let path_text = GString::from(path.to_string_lossy().as_ref());
        let answer = self.0.call(&[path_text.to_variant()]);
        answer_to_result(&answer.to_string())
    }
}

/// Packs a handoff folder into a `.stbg`; one call does the whole job.
#[derive(GodotClass)]
#[class(base=RefCounted, init)]
pub struct StbgPacker {}

#[godot_api]
impl StbgPacker {
    /// Exit code of a run that passed.
    #[constant]
    const EXIT_OK: i64 = stb_stbg::cli::EXIT_OK as i64;
    /// Exit code of a run whose package has errors.
    #[constant]
    const EXIT_FAILED: i64 = stb_stbg::cli::EXIT_FAILED as i64;
    /// Exit code of a run that could not happen.
    #[constant]
    const EXIT_ERROR: i64 = stb_stbg::cli::EXIT_ERROR as i64;

    /// Packs `handoff` into the new folder `out`, appending progress lines to `progress`
    /// (blank for none) and having `loader` load every mesh and image. Returns the exit code.
    #[func]
    fn pack(handoff: GString, out: GString, progress: GString, loader: Callable) -> i64 {
        let progress = progress.to_string();
        let progress = (!progress.is_empty()).then(|| Path::new(&progress).to_path_buf());
        i64::from(run(
            Path::new(&handoff.to_string()),
            Path::new(&out.to_string()),
            progress.as_deref(),
            &CallableLoader(loader),
        ))
    }
}
