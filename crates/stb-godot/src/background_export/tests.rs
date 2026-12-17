//! Unit tests for background exports.

use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use super::*;
use crate::session::tests::stadium;

/// How long a test waits for an export before it fails.
const PATIENCE: Duration = Duration::from_mins(1);

/// Polls until the newest export finishes, failing after [`PATIENCE`].
fn wait(exports: &mut BackgroundExport) -> ExportOutcome {
    let start = Instant::now();
    loop {
        if let Some(outcome) = exports.poll() {
            return outcome;
        }
        assert!(start.elapsed() < PATIENCE, "the export never finished");
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn exports_the_layout_in_the_background() {
    let dir = tempfile::tempdir().expect("temp");
    let mut exports = BackgroundExport::default();
    assert!(!exports.is_busy());
    assert!(exports.poll().is_none());
    exports
        .start(&stadium(), dir.path(), "bg")
        .expect("started");
    let report = wait(&mut exports).expect("exported");
    assert!(Path::new(&report.folder).join("bg.kn5").is_file());
    assert!(!exports.is_busy());
}

#[test]
fn a_build_error_comes_back_from_poll() {
    let dir = tempfile::tempdir().expect("temp");
    let mut exports = BackgroundExport::default();
    // The default layout is open, so it starts but fails to build.
    exports
        .start(&Session::default(), dir.path(), "open")
        .expect("started");
    assert!(wait(&mut exports).unwrap_err().contains("close"));
}

#[test]
fn no_folder_is_refused_at_once() {
    let mut exports = BackgroundExport::default();
    let refused = exports.start(&stadium(), Path::new(""), "x").unwrap_err();
    assert!(refused.contains("folder"));
    assert!(!exports.is_busy());
}

#[test]
fn the_newest_of_several_exports_is_the_one_reported() {
    let dir = tempfile::tempdir().expect("temp");
    let mut exports = BackgroundExport::default();
    exports
        .start(&stadium(), dir.path(), "first")
        .expect("started");
    exports
        .start(&stadium(), dir.path(), "second")
        .expect("started");
    let report = wait(&mut exports).expect("exported");
    assert!(report.folder.ends_with("second"), "got {}", report.folder);
    assert!(exports.poll().is_none());
}

#[test]
fn the_blender_packet_is_built_in_the_background() {
    let dir = tempfile::tempdir().expect("temp");
    let mut exports = BackgroundExport::default();
    exports
        .start_blender(&stadium(), dir.path(), "bgp")
        .expect("started");
    let report = wait(&mut exports).expect("built");
    assert!(report.folder.ends_with("bgp_blender"));
    assert!(dir.path().join("bgp_blender/README.md").is_file());
    // A missing folder is refused at once, as for the track export.
    let refused = exports
        .start_blender(&stadium(), Path::new(""), "x")
        .unwrap_err();
    assert!(refused.contains("folder"));
}
