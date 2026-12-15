use super::*;
use crate::report::CheckResult;

/// A report with one failing and one passing check.
fn report() -> Report {
    Report {
        track: "oval".into(),
        results: vec![
            CheckResult {
                id: "kn5".into(),
                description: "reads | back".into(),
                findings: vec![
                    Finding::error("oval.kn5", "50% short\nreally"),
                    Finding::new(Severity::Warning, None, "general"),
                ],
            },
            CheckResult {
                id: "structure".into(),
                description: "layout".into(),
                findings: vec![],
            },
        ],
    }
}

#[test]
fn annotations_point_at_files_in_the_repository() {
    // One line per finding, with the file under the given folder and escaped text.
    let text = github_annotations(&report(), Path::new("out/oval"));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(
        lines[0],
        "::error file=out/oval/oval.kn5,title=stb-validate oval%3A kn5::50%25 short%0Areally"
    );
    assert_eq!(
        lines[1],
        "::warning title=stb-validate oval%3A kn5::general"
    );
}

#[test]
fn annotation_paths_use_forward_slashes() {
    // Windows folders are converted; a trailing slash is not doubled.
    assert_eq!(
        annotation_path(Path::new("out\\oval"), "ui/a.json"),
        "out/oval/ui/a.json"
    );
    assert_eq!(annotation_path(Path::new("out/"), "a.kn5"), "out/a.kn5");
}

#[test]
fn escaping_follows_githubs_rules() {
    // Data escapes %, CR and LF; properties also escape : and ,.
    assert_eq!(escape_data("a%b\r\nc"), "a%25b%0D%0Ac");
    assert_eq!(escape_property("a:b,c"), "a%3Ab%2Cc");
    assert_eq!(level(Severity::Warning), "warning");
}

#[test]
fn summary_has_a_table_and_the_findings() {
    // A heading with the verdict, a row per check, and every finding listed.
    let md = markdown_summary(&report());
    assert!(md.starts_with("### `oval`: ❌ FAIL\n"));
    assert!(md.contains("| `kn5` | ❌ FAIL | reads \\| back |"));
    assert!(md.contains("| `structure` | ✅ PASS | layout |"));
    assert!(md.contains("- **error** `oval.kn5` 50% short really"));
    assert!(md.contains("- **warning** general"));
    assert_eq!(badge(Status::Warn), "⚠️ WARN");
}

#[test]
fn a_clean_report_lists_no_findings() {
    // Only the table.
    let clean = Report {
        track: "t".into(),
        results: vec![],
    };
    assert!(!markdown_summary(&clean).contains("- **"));
    assert!(github_annotations(&clean, Path::new("t")).is_empty());
}
