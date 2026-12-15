//! Runs the built `stb-export` binary, so `main` is covered by a test.

use std::process::Command;

/// A command for the binary Cargo built for this test.
fn exporter() -> Command {
    Command::new(env!("CARGO_BIN_EXE_stb-export"))
}

#[test]
fn prints_its_version() {
    let out = exporter().output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.trim(), format!("stb-export {}", stb_core::VERSION));
}

#[test]
fn exports_an_oval_end_to_end() {
    let dir = tempfile::tempdir().unwrap();
    let out = exporter()
        .args(["oval", "--id", "e2e", "--texture-size", "16", "--out"])
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    for file in [
        "e2e.kn5",
        "models.ini",
        "map.png",
        "ai/fast_lane.ai",
        "ui/ui_track.json",
    ] {
        assert!(dir.path().join("e2e").join(file).is_file(), "{file}");
    }
}

#[test]
fn failures_exit_non_zero_with_a_message() {
    let dir = tempfile::tempdir().unwrap();
    let out = exporter()
        .args(["oval", "--id", "bad id!", "--out"])
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("stb-export:"));
}
