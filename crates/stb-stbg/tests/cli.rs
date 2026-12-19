//! Runs the built `stbg-check` binary, as the editor and the Godot tool will.

use std::process::Command;

/// The path of the built binary.
const BIN: &str = env!("CARGO_BIN_EXE_stbg-check");

#[test]
fn stbg_check_exits_2_on_an_unreadable_package() {
    let output = Command::new(BIN)
        .arg("/no/such/package.stbg")
        .output()
        .expect("runs");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stdout).contains("is not a folder"));
}

#[test]
fn stbg_check_exits_1_on_a_broken_package() {
    let dir = tempfile::tempdir().expect("temp dir");
    std::fs::write(dir.path().join("manifest.json"), "{\"format\": \"stbg\"}").expect("write");
    let output = Command::new(BIN).arg(dir.path()).output().expect("runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("missing field"));
}

#[test]
fn stbg_check_needs_a_package_argument() {
    let output = Command::new(BIN).output().expect("runs");
    assert_eq!(output.status.code(), Some(2));
}
