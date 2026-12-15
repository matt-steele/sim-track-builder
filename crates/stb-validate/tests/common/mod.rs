//! Helpers shared by the golden test files: the export settings they use and how
//! they check a validator report.

use std::path::Path;

use stb_validate::{Report, Severity, TrackFolder, Validator};

/// Texture side for exports, small so the tests stay fast.
pub const TEXTURE_SIDE: u32 = 16;
/// Warnings every export has today: the Time Attack prerequisites we do not write yet.
pub const EXPORT_WARNINGS: [&str; 2] = [
    "warning: ai/pit_lane.ai: missing",
    "warning: data/ideal_line.ai: missing",
];

/// Validates a folder with every built-in check.
pub fn validate(folder: &Path) -> Report {
    Validator::builtin().run(&TrackFolder::open(folder).unwrap())
}

/// Asserts the report has no errors and its warnings start with exactly `expected`, in order.
pub fn assert_warnings(report: &Report, expected: &[&str]) {
    let text = report.to_text();
    assert_eq!(report.count(Severity::Error), 0, "{text}");
    let warnings: Vec<String> = report.findings().map(ToString::to_string).collect();
    assert_eq!(warnings.len(), expected.len(), "{text}");
    for (warning, prefix) in warnings.iter().zip(expected) {
        assert!(
            warning.starts_with(prefix),
            "{warning} should start with {prefix}"
        );
    }
}
