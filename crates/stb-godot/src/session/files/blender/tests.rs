//! Unit tests for the Blender Toolkit export job.

use super::*;
use crate::session::Session;
use crate::session::tests::stadium;

#[test]
fn a_blender_job_writes_the_packet_folder() {
    let dir = tempfile::tempdir().expect("temp");
    let report = stadium()
        .blender_job(dir.path(), "pkt")
        .expect("job")
        .run()
        .expect("runs");
    // Step 1: the report names the packet folder, which has the contract and the zip.
    let folder = dir.path().join("pkt_blender");
    assert_eq!(report.folder, folder.display().to_string());
    assert!(folder.join("pkt.stb-intermediate.json").is_file());
    assert!(folder.join("pkt_ac.zip").is_file());
    assert!(folder.join("SHA256SUMS").is_file());
    // Step 2: no AC track folder is written beside it.
    assert!(!dir.path().join("pkt").exists());
}

#[test]
fn a_named_track_keeps_its_name_in_the_packet() {
    let dir = tempfile::tempdir().expect("temp");
    let mut s = stadium();
    s.save_path(&dir.path().join("t.stbtrack"), "My Stadium")
        .expect("save");
    s.blender_job(dir.path(), "named")
        .expect("job")
        .run()
        .expect("runs");
    let json =
        std::fs::read_to_string(dir.path().join("named_blender/named.stb-intermediate.json"))
            .unwrap();
    assert!(json.contains("\"trackId\":\"named\""));
}

#[test]
fn an_open_layout_fails_with_the_build_step_named() {
    let dir = tempfile::tempdir().expect("temp");
    let failure = Session::default()
        .blender_job(dir.path(), "open")
        .expect("job")
        .run()
        .unwrap_err();
    assert!(failure.starts_with(BUILD_STEP), "{failure}");
}

#[test]
fn no_folder_is_refused_when_the_job_is_taken() {
    assert!(
        stadium()
            .blender_job(std::path::Path::new(""), "x")
            .is_err()
    );
}

#[test]
fn a_folder_that_cannot_be_written_fails_with_the_write_step_named() {
    // A plain file where the output folder should be makes the write fail.
    let dir = tempfile::tempdir().expect("temp");
    let blocker = dir.path().join("not_a_folder");
    std::fs::write(&blocker, "x").expect("write");
    let failure = stadium()
        .blender_job(&blocker, "pkt")
        .expect("job")
        .run()
        .unwrap_err();
    assert!(failure.starts_with(WRITE_STEP), "{failure}");
}
