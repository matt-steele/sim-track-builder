use super::*;

/// A result with the given findings.
fn result(id: &str, findings: Vec<Finding>) -> CheckResult {
    CheckResult {
        id: id.to_owned(),
        description: "does a thing".to_owned(),
        findings,
    }
}

#[test]
fn status_is_the_worst_severity() {
    // No findings pass, warnings warn, any error fails.
    assert_eq!(Status::of(&[]), Status::Pass);
    let warn = Finding::warning("a", "w");
    let err = Finding::error("a", "e");
    assert_eq!(Status::of(std::slice::from_ref(&warn)), Status::Warn);
    assert_eq!(Status::of(&[warn, err]), Status::Fail);
    assert_eq!(Status::Fail.to_string(), "FAIL");
    assert_eq!(Status::Warn.label(), "WARN");
    assert_eq!(Status::Pass.label(), "PASS");
}

#[test]
fn strict_mode_fails_on_warnings() {
    // A warning passes normally but not when strict; an error never passes.
    let warned = Report {
        track: "t".into(),
        results: vec![
            result("a", vec![]),
            result("b", vec![Finding::warning("x", "w")]),
        ],
    };
    assert_eq!(warned.status(), Status::Warn);
    assert!(warned.passes(false));
    assert!(!warned.passes(true));
    let failed = Report {
        track: "t".into(),
        results: vec![result("a", vec![Finding::error("x", "e")])],
    };
    assert!(!failed.passes(false));
    let empty = Report {
        track: "t".into(),
        results: vec![],
    };
    assert!(empty.passes(true));
}

#[test]
fn text_report_lists_checks_and_findings() {
    // Each check gets a status line and its findings beneath, then a tally.
    let report = Report {
        track: "oval".into(),
        results: vec![
            result("kn5-read", vec![Finding::error("oval.kn5", "truncated")]),
            result(
                "structure",
                vec![Finding::warning("ui/preview.png", "missing")],
            ),
            result("ini", vec![]),
        ],
    };
    assert_eq!(report.count(Severity::Error), 1);
    assert_eq!(report.findings().count(), 2);
    let text = report.to_text();
    assert!(text.starts_with("oval: FAIL\n"));
    assert!(text.contains("[FAIL] kn5-read: does a thing"));
    assert!(text.contains("error: oval.kn5: truncated"));
    assert!(text.contains("[PASS] ini"));
    assert!(text.contains("1 error(s), 1 warning(s)"));
}
