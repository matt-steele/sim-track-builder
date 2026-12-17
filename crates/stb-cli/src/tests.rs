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
    assert!(String::from_utf8(text).unwrap().contains("Wrote 12 files"));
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

/// A closed square circuit with long straights, as a save file.
fn circuit_file(dir: &std::path::Path) -> String {
    square_file(dir, 250.0)
}

/// A closed square circuit with straights of `side_m`, as a save file.
fn square_file(dir: &std::path::Path, side_m: f64) -> String {
    let corner = r#"{"kind":"corner","widthM":10,"direction":"right","tightness":0.5,"turnDeg":90,"radiusChange":0,"widthChange":0,"apexType":"single"}"#;
    let straight = format!(r#"{{"kind":"straight","widthM":10,"lengthM":{side_m}}}"#);
    let elements = [straight.as_str(), corner].repeat(4).join(",");
    let text = format!(
        r#"{{"format":"stb-track","version":2,"track":{{"closed":true,"elements":[{elements}]}}}}"#
    );
    let path = dir.join("circuit.stbtrack");
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn exports_a_layout_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = circuit_file(dir.path());
    let out = dir.path().to_str().unwrap();
    let mut text = Vec::new();
    run(
        &parse(&[
            "layout",
            "--file",
            &file,
            "--out",
            out,
            "--texture-size",
            "16",
        ]),
        &mut text,
    )
    .unwrap();
    assert!(dir.path().join("stb_layout/stb_layout.kn5").is_file());
    // A file over the size cap is refused before it is read.
    let big = dir.path().join("big.stbtrack");
    std::fs::File::create(&big)
        .unwrap()
        .set_len(stb_core::layout::MAX_FILE_BYTES as u64 + 1)
        .unwrap();
    let big = big.to_str().unwrap();
    assert!(
        run(
            &parse(&["layout", "--file", big, "--out", out]),
            &mut Vec::new()
        )
        .is_err()
    );
    // A missing file and an open preset are errors.
    assert!(
        run(
            &parse(&["layout", "--file", "/nope", "--out", out]),
            &mut Vec::new()
        )
        .is_err()
    );
    let preset = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../presets/tracks/03-medium-90.stbtrack"
    );
    assert!(
        run(
            &parse(&["layout", "--file", preset, "--out", out]),
            &mut Vec::new()
        )
        .is_err()
    );
}

#[test]
fn a_short_straight_exports_with_a_note_about_the_grid() {
    let dir = tempfile::tempdir().unwrap();
    let file = square_file(dir.path(), 60.0);
    let out = dir.path().to_str().unwrap();
    let mut text = Vec::new();
    run(
        &parse(&[
            "layout",
            "--file",
            &file,
            "--out",
            out,
            "--texture-size",
            "16",
        ]),
        &mut text,
    )
    .unwrap();
    let text = String::from_utf8(text).unwrap();
    assert!(
        text.contains("grid slots") && text.contains("172 m"),
        "{text}"
    );
}

#[test]
fn auto_close_exports_an_open_preset() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().to_str().unwrap();
    let preset = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../presets/tracks/03-medium-90.stbtrack"
    );
    let args = ["layout", "--file", preset, "--out", out, "--id", "p3"];
    let mut text = Vec::new();
    let closing = [&args[..], &["--auto-close", "--texture-size", "16"]].concat();
    run(&parse(&closing), &mut text).unwrap();
    let text = String::from_utf8(text).unwrap();
    assert!(text.contains("Auto-closed the layout with"), "{text}");
    assert!(dir.path().join("p3/p3.kn5").is_file());
}

#[test]
fn auto_close_reports_a_closed_layout_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let mut editor = Editor::default();
    let file = circuit_file(dir.path());
    editor
        .open(
            open_file(&std::fs::read_to_string(file).unwrap()).unwrap(),
            0,
        )
        .unwrap();
    let mut text = Vec::new();
    auto_close(&mut editor, &mut text).unwrap();
    assert!(
        String::from_utf8(text)
            .unwrap()
            .contains("with 0 new elements")
    );
}

#[test]
fn default_areas_export_a_circuit_with_gravel_and_run_off() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().to_str().unwrap();
    let file = circuit_file(dir.path());
    let args = [
        "layout",
        "--file",
        &file,
        "--out",
        out,
        "--id",
        "areas",
        "--default-areas",
        "--texture-size",
        "16",
    ];
    let mut text = Vec::new();
    run(&parse(&args), &mut text).unwrap();
    let text = String::from_utf8(text).unwrap();
    assert!(
        text.contains("Placed ") && text.contains("default drivable areas"),
        "{text}"
    );
    assert!(dir.path().join("areas/areas.kn5").is_file());
}
