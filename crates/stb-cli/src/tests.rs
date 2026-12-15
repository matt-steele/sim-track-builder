//! Unit tests for the command logic.

use super::*;

/// Parses `args` as if typed after the program name.
fn parse(args: &[&str]) -> Cli {
    Cli::try_parse_from(std::iter::once("stb-export").chain(args.iter().copied())).unwrap()
}

#[test]
fn no_command_prints_the_version() {
    let mut out = Vec::new();
    run(&parse(&[]), &mut out).unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap().trim(),
        format!("stb-export {}", stb_core::VERSION)
    );
}

#[test]
fn oval_defaults_come_from_the_core() {
    let cli = parse(&["oval", "--out", "x"]);
    let Some(Command::Oval(args)) = cli.command else {
        panic!("expected the oval command");
    };
    assert_eq!(args.oval_spec(), OvalSpec::default());
    assert_eq!(args.id, "stb_oval");
}

#[test]
fn oval_options_override_the_defaults() {
    let cli = parse(&[
        "oval",
        "--out",
        "x",
        "--straight",
        "700",
        "--radius",
        "90",
        "--width",
        "12",
        "--turn",
        "right",
    ]);
    let Some(Command::Oval(args)) = cli.command else {
        panic!("expected the oval command");
    };
    let spec = args.oval_spec();
    assert_eq!(
        (spec.straight_m, spec.radius_m, spec.width_m),
        (700.0, 90.0, 12.0)
    );
    assert_eq!(spec.turn, Turn::Right);
    let left = parse(&["oval", "--out", "x", "--turn", "left"]);
    let Some(Command::Oval(args)) = left.command else {
        panic!("expected the oval command");
    };
    assert_eq!(args.oval_spec().turn, Turn::Left);
}

#[test]
fn exports_a_verified_folder() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().to_str().unwrap();
    let cli = parse(&["oval", "--out", out, "--id", "t1", "--texture-size", "16"]);
    let mut text = Vec::new();
    run(&cli, &mut text).unwrap();
    assert!(String::from_utf8(text).unwrap().contains("Wrote 9 files"));
    assert!(dir.path().join("t1/t1.kn5").is_file());
    assert!(dir.path().join("t1/ai/fast_lane.ai").is_file());
}

#[test]
fn bad_settings_are_errors_not_panics() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().to_str().unwrap();
    // Each of these parses but cannot be built.
    for extra in [
        "--radius=-5",
        "--width=0",
        "--texture-size=1",
        "--id=bad id!",
    ] {
        let cli = parse(&["oval", "--out", out, extra]);
        assert!(run(&cli, &mut Vec::new()).is_err(), "{extra}");
    }
    // A negative number is read as a value, not a flag, so the core explains the problem.
    let cli = parse(&["oval", "--out", out, "--radius", "-5"]);
    assert!(run(&cli, &mut Vec::new()).is_err());
}
