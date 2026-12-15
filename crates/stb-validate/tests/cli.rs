//! Runs the built `stb-validate` binary, so `main` and its exit codes are covered by a test.

use std::process::Command;

/// A command for the binary Cargo built for this test.
fn validator() -> Command {
    Command::new(env!("CARGO_BIN_EXE_stb-validate"))
}

#[test]
fn lists_checks_and_exits_zero() {
    // --list needs no track folder.
    let out = validator().arg("--list").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("structure"));
}

#[test]
fn an_empty_folder_fails_with_exit_code_one() {
    // An empty folder is missing every required file.
    let dir = tempfile::tempdir().unwrap();
    let out = validator().arg(dir.path()).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("FAIL"));
}

#[test]
fn a_missing_folder_exits_with_code_two() {
    // The command could not run at all.
    let out = validator().arg("/no/such/track/here").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}
