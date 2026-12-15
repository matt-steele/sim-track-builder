use super::*;
use crate::testing::Fixture;

/// Parses arguments as the binary would.
fn parse(args: &[&str]) -> Cli {
    Cli::try_parse_from(std::iter::once("stb-validate").chain(args.iter().copied())).unwrap()
}

/// Runs and returns the exit code and output.
fn run_text(cli: &Cli) -> (u8, String) {
    let mut out = Vec::new();
    let code = run(cli, &mut out).unwrap();
    (code, String::from_utf8(out).unwrap())
}

#[test]
fn a_good_track_passes() {
    // The exported oval passes the checks in this build.
    let fx = Fixture::oval("oval");
    let (code, text) = run_text(&parse(&[fx.root.to_str().unwrap()]));
    assert!(text.starts_with("oval: "), "{text}");
    assert!(!text.contains("FAIL"), "{text}");
    assert_eq!(code, EXIT_PASS);
}

#[test]
fn a_broken_track_fails() {
    // Removing a required file fails the run.
    let fx = Fixture::oval("oval");
    fx.remove(crate::track::UI_JSON);
    let (code, text) = run_text(&parse(&[fx.root.to_str().unwrap()]));
    assert_eq!(code, EXIT_FAIL);
    assert!(text.contains("error: ui/ui_track.json: missing"));
}

#[test]
fn strict_fails_on_warnings() {
    // A missing preview image is only a warning, unless strict.
    let fx = Fixture::oval("oval");
    fx.remove(crate::track::PREVIEW_PNG);
    let path = fx.root.to_str().unwrap();
    assert_eq!(
        run_text(&parse(&["--only", "structure", path])).0,
        EXIT_PASS
    );
    assert_eq!(
        run_text(&parse(&["--strict", "--only", "structure", path])).0,
        EXIT_FAIL
    );
}

#[test]
fn only_selects_checks_and_rejects_unknown_ids() {
    // A known id runs just that check; an unknown one is a usage error.
    let fx = Fixture::oval("oval");
    let path = fx.root.to_str().unwrap();
    let (_, text) = run_text(&parse(&["--only", "structure", path]));
    assert!(text.contains("structure") && !text.contains("data-files"));
    let (code, text) = run_text(&parse(&["--only", "nope", path]));
    assert_eq!(code, EXIT_USAGE);
    assert!(text.contains("unknown check nope"));
}

#[test]
fn list_prints_every_check() {
    // --list needs no folder.
    let (code, text) = run_text(&parse(&["--list"]));
    assert_eq!(code, EXIT_PASS);
    for id in Validator::builtin().ids() {
        assert!(text.contains(id));
    }
}

#[test]
fn a_missing_folder_is_a_usage_error() {
    // Not a validation failure: the command could not run.
    let (code, text) = run_text(&parse(&["/definitely/not/here"]));
    assert_eq!(code, EXIT_USAGE);
    assert!(text.contains("/definitely/not/here"));
}

#[test]
fn github_format_adds_annotations_and_a_summary() {
    // A broken track: annotations name the file, and the summary file gets a section.
    let fx = Fixture::oval("oval");
    fx.remove(crate::track::UI_JSON);
    let summary = fx.root.parent().unwrap().join("summary.md");
    let path = fx.root.to_str().unwrap();
    let cli = parse(&[
        "--format",
        "github",
        "--summary",
        summary.to_str().unwrap(),
        path,
    ]);
    let (code, text) = run_text(&cli);
    assert_eq!(code, EXIT_FAIL);
    // Annotation paths use / and escape the drive colon on Windows.
    let root = path.replace('\\', "/").replace(':', "%3A");
    let expected = format!("::error file={root}/ui/ui_track.json,");
    assert!(text.contains(&expected), "{text}");
    let md = std::fs::read_to_string(&summary).unwrap();
    assert!(md.starts_with("### `oval`: ❌ FAIL"));
}

#[test]
fn external_options_parse() {
    // ID=PROGRAM ARGS; anything else is refused.
    let check = parse_external("fl=loader --headless").unwrap();
    assert_eq!(crate::check::Check::id(&check), "fl");
    for bad in ["noequals", "=prog", "id=", "id=  "] {
        assert!(parse_external(bad).is_err(), "{bad}");
    }
}

#[test]
fn external_checks_join_the_run() {
    // A missing program fails the run as an error under its own id; a bad spec is a usage error.
    let fx = Fixture::oval("oval");
    let path = fx.root.to_str().unwrap();
    let (code, text) = run_text(&parse(&[
        "--external",
        "fl=/no/such/loader",
        "--only",
        "fl",
        path,
    ]));
    assert_eq!(code, EXIT_FAIL);
    assert!(
        text.contains("[FAIL] fl: external loader: /no/such/loader"),
        "{text}"
    );
    let (code, _) = run_text(&parse(&["--external", "broken", path]));
    assert_eq!(code, EXIT_USAGE);
}
