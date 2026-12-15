use super::*;
use crate::testing::Fixture;

/// An external check running a shell script; the track folder arrives as `$1`.
#[cfg(unix)]
fn script(body: &str) -> External {
    External::new("loader", "sh", &["-c".into(), body.into(), "sh".into()])
}

#[test]
fn output_lines_become_findings() {
    // Only prefixed lines count; anything else is ignored.
    let found =
        parse_findings("loading...\nerror: no road\n  warning: odd light\nerrors are fine\n");
    assert_eq!(found.len(), 2);
    assert_eq!(found[0], Finding::new(Severity::Error, None, "no road"));
    assert_eq!(found[1].severity, Severity::Warning);
}

#[cfg(unix)]
#[test]
fn a_passing_program_passes() {
    // It sees the track folder and reports nothing.
    let fx = Fixture::empty("t");
    let check = script("test -d \"$1\"");
    assert_eq!(check.id(), "loader");
    assert_eq!(check.description(), "external loader: sh");
    assert!(check.run(&fx.track()).is_empty());
}

#[cfg(unix)]
#[test]
fn reported_findings_are_kept() {
    // A warning on stdout and an error on exit.
    let fx = Fixture::empty("t");
    let found =
        script("echo 'warning: old shader'; echo 'error: bad kn5'; exit 1").run(&fx.track());
    assert_eq!(found.len(), 2);
    assert_eq!(found[1].message, "bad kn5");
}

#[cfg(unix)]
#[test]
fn a_silent_failure_quotes_the_output() {
    // Non-zero exit without an error line: the output's tail becomes the error.
    let fx = Fixture::empty("t");
    let found = script("echo 'segfault in loader' >&2; exit 3").run(&fx.track());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].message, "sh failed: segfault in loader");
}

#[cfg(unix)]
#[test]
fn a_hung_program_is_killed() {
    // The time limit stops it and says so.
    let fx = Fixture::empty("t");
    let check = script("sleep 30").with_timeout(Duration::from_millis(100));
    let found = check.run(&fx.track());
    assert!(
        found[0].message.contains("did not finish within 0 s"),
        "{found:?}"
    );
}

#[test]
fn a_missing_program_is_an_error() {
    // Spawning fails cleanly.
    let fx = Fixture::empty("t");
    let found = External::new("x", "/no/such/program", &[]).run(&fx.track());
    assert!(
        found[0]
            .message
            .starts_with("cannot start /no/such/program")
    );
}

#[cfg(unix)]
#[test]
fn output_is_capped() {
    // 3 MiB of output: the program still finishes, and only the cap is kept.
    let fx = Fixture::empty("t");
    let found = script("head -c 3145728 /dev/zero | tr '\\0' 'x'; echo; exit 1").run(&fx.track());
    assert_eq!(found.len(), 1);
    assert!(found[0].message.len() < 2 * MAX_OUTPUT_BYTES as usize);
}
