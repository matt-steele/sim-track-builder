//! Runs the built `stb-export` binary, so `main` is covered by a test.

use std::process::Command;

#[test]
fn prints_its_version() {
    // Run the binary Cargo built for this test and check its one-line output.
    let out = Command::new(env!("CARGO_BIN_EXE_stb-export"))
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.trim(), format!("stb-export {}", stb_core::VERSION));
}
