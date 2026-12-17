//! Tests for the `blender` command.

use super::*;
use crate::{Cli, Command, run};
use clap::Parser;

/// A closed square circuit as a save file, written into `dir`.
fn circuit_file(dir: &std::path::Path) -> String {
    let corner = r#"{"kind":"corner","widthM":10,"direction":"right","tightness":0.5,"turnDeg":90,"radiusChange":0,"widthChange":0,"apexType":"single"}"#;
    let straight = r#"{"kind":"straight","widthM":10,"lengthM":250}"#;
    let elements = [straight, corner].repeat(4).join(",");
    let text = format!(
        r#"{{"format":"stb-track","version":2,"track":{{"closed":true,"elements":[{elements}]}}}}"#
    );
    let path = dir.join("circuit.stbtrack");
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

/// Parses `args` as if typed after the program name.
fn parse(args: &[&str]) -> Cli {
    Cli::try_parse_from(std::iter::once("stb-export").chain(args.iter().copied())).unwrap()
}

#[test]
fn the_blender_command_defaults_to_the_layout_id() {
    let cli = parse(&["blender", "--file", "a.stbtrack", "--out", "x"]);
    let Some(Command::Blender(args)) = cli.command else {
        panic!("expected the blender command");
    };
    assert_eq!(args.id, DEFAULT_LAYOUT_ID);
    assert!(args.texture_size.is_none());
}

#[test]
fn writes_a_packet_folder_with_every_file_and_says_where() {
    let dir = tempfile::tempdir().unwrap();
    let file = circuit_file(dir.path());
    let out = dir.path().join("out");
    let mut text = Vec::new();
    run(
        &parse(&[
            "blender",
            "--file",
            &file,
            "--out",
            out.to_str().unwrap(),
            "--id",
            "sq",
            "--texture-size",
            "16",
        ]),
        &mut text,
    )
    .unwrap();
    // Step 1: the report names the folder.
    let folder = out.join("sq_blender");
    assert!(
        String::from_utf8(text)
            .unwrap()
            .contains(folder.to_str().unwrap())
    );
    // Step 2: the folder has the files.
    for name in [
        "sq.stb-intermediate.json",
        "sq_ac.zip",
        "sq_photofree.stbtrack",
        "README.md",
        "SHA256SUMS",
    ] {
        assert!(folder.join(name).is_file(), "{name}");
    }
}

#[test]
fn the_packet_checks_out_against_its_own_checksums() {
    let dir = tempfile::tempdir().unwrap();
    let file = circuit_file(dir.path());
    let out = dir.path().join("out");
    run(
        &parse(&[
            "blender",
            "--file",
            &file,
            "--out",
            out.to_str().unwrap(),
            "--id",
            "sq",
            "--texture-size",
            "16",
        ]),
        &mut Vec::new(),
    )
    .unwrap();
    let folder = out.join("sq_blender");
    let sums = std::fs::read_to_string(folder.join("SHA256SUMS")).unwrap();
    // Every listed file hashes to the value listed.
    for line in sums.lines() {
        let (hash, name) = line.split_once("  ").unwrap();
        let bytes = std::fs::read(folder.join(name)).unwrap();
        assert_eq!(stb_core::export::sha256_hex(&bytes), hash, "{name}");
    }
    assert!(sums.lines().count() >= 5);
}

#[test]
fn the_same_layout_writes_the_same_packet() {
    let dir = tempfile::tempdir().unwrap();
    let file = circuit_file(dir.path());
    let mut sums = Vec::new();
    for run_name in ["one", "two"] {
        let out = dir.path().join(run_name);
        let args = [
            "blender",
            "--file",
            &file,
            "--out",
            out.to_str().unwrap(),
            "--id",
            "sq",
            "--texture-size",
            "16",
        ];
        run(&parse(&args), &mut Vec::new()).unwrap();
        sums.push(std::fs::read_to_string(out.join("sq_blender/SHA256SUMS")).unwrap());
    }
    assert_eq!(sums[0], sums[1]);
}

#[test]
fn a_missing_file_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("none.stbtrack");
    let args = [
        "blender",
        "--file",
        missing.to_str().unwrap(),
        "--out",
        dir.path().to_str().unwrap(),
    ];
    assert!(run(&parse(&args), &mut Vec::new()).is_err());
}
