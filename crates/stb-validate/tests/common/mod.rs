//! Helpers shared by the golden test files: the export settings they use and how
//! they check a validator report.

use std::path::Path;

use stb_validate::{Report, Severity, TrackFolder, Validator};

/// Texture side for exports, small so the tests stay fast.
pub const TEXTURE_SIDE: u32 = 16;
/// The warning for walls' built-in `WALL` surface (to confirm with Formula Libre).
pub const WALL_WARNING: &str = "warning: data/surfaces.ini: meshes use AC's built-in WALL";
/// Warnings every export has today: the Time Attack prerequisites we do not write yet.
pub const TIME_ATTACK_WARNINGS: [&str; 2] = [
    "warning: ai/pit_lane.ai: missing",
    "warning: data/ideal_line.ai: missing",
];
/// Warnings of an export with land, which has the boundary wall (T-091) as well.
pub const EXPORT_WARNINGS: [&str; 3] = [
    WALL_WARNING,
    TIME_ATTACK_WARNINGS[0],
    TIME_ATTACK_WARNINGS[1],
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

/// Warnings of an export with land and a pit lane: `pit_lane.ai` is then written.
pub const PIT_EXPORT_WARNINGS: [&str; 2] = [WALL_WARNING, TIME_ATTACK_WARNINGS[1]];
