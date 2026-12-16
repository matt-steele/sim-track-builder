//! Which markers exist: required names, numbering, duplicates and pit box count.

use std::collections::BTreeMap;

use crate::check::Finding;
use crate::geometry::Placed;
use crate::track::UI_JSON;

/// Grid slot prefix: `AC_START_0` to `AC_START_23`.
pub const START_PREFIX: &str = "AC_START_";
/// Pit box prefix: `AC_PIT_0` and up.
pub const PIT_PREFIX: &str = "AC_PIT_";
/// Timing gate prefix: `AC_TIME_0_L` and `AC_TIME_0_R`, then 1, 2...
pub const GATE_PREFIX: &str = "AC_TIME_";
/// Hotlap start.
pub const HOTLAP: &str = "AC_HOTLAP_START_0";
/// The point-to-point (A-to-B) start and finish gates (T-071), which replace a
/// circuit's lap gate: left and right end of each.
pub const AB_GATES: [&str; 4] = [
    "AC_AB_START_L",
    "AC_AB_START_R",
    "AC_AB_FINISH_L",
    "AC_AB_FINISH_R",
];
/// Markers every point-to-point track needs: the spawns and the A-to-B gates.
pub const REQUIRED_POINT_TO_POINT: [&str; 7] = [
    "AC_START_0",
    "AC_PIT_0",
    HOTLAP,
    AB_GATES[0],
    AB_GATES[1],
    AB_GATES[2],
    AB_GATES[3],
];
/// Markers every circuit needs.
pub const REQUIRED: [&str; 5] = [
    "AC_START_0",
    "AC_PIT_0",
    HOTLAP,
    "AC_TIME_0_L",
    "AC_TIME_0_R",
];
/// Gate end suffixes.
const GATE_ENDS: [&str; 2] = ["_L", "_R"];
/// Highest timing gate AC reads: start/finish (0) plus two intermediates (the AC track guide).
pub const MAX_GATE: usize = 2;

/// The number in `prefix<n>`, such as 3 for `AC_PIT_3`. Only plain numbers count:
/// AC does not read `AC_PIT_01` as pit box 1 (the AC track guide).
#[must_use]
pub fn numbered(name: &str, prefix: &str) -> Option<usize> {
    let digits = name.strip_prefix(prefix)?;
    if !is_number(digits) || is_padded(digits) {
        return None;
    }
    digits.parse().ok()
}

/// Whether `digits` is one or more ASCII digits.
fn is_number(digits: &str) -> bool {
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

/// Whether a number has a leading zero, such as `01`.
fn is_padded(digits: &str) -> bool {
    digits.len() > 1 && digits.starts_with('0')
}

/// Whether `name` is a grid, pit or gate marker numbered with a leading zero, such as `AC_PIT_01`.
pub(super) fn zero_padded(name: &str) -> bool {
    let gate = name
        .strip_prefix(GATE_PREFIX)
        .and_then(|rest| GATE_ENDS.iter().find_map(|end| rest.strip_suffix(end)));
    let number = [START_PREFIX, PIT_PREFIX]
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .or(gate);
    number.is_some_and(|n| is_number(n) && is_padded(n))
}

/// Warns about markers AC ignores: zero-padded numbers and gates past [`MAX_GATE`].
fn ignored(file: &str, dummies: &[Placed], gates: &[usize], out: &mut Vec<Finding>) {
    for d in dummies.iter().filter(|d| zero_padded(&d.name)) {
        out.push(Finding::warning(
            file,
            format!("{} has a leading zero, so AC ignores it", d.name),
        ));
    }
    if gates.iter().any(|g| *g > MAX_GATE) {
        out.push(Finding::warning(file, format!("AC reads timing gates 0 to {MAX_GATE} only (start/finish and two intermediates); higher gates are ignored")));
    }
}

/// The gate number of `AC_TIME_<n>_L` or `_R`.
fn gate_number(name: &str) -> Option<usize> {
    let rest = name.strip_prefix(GATE_PREFIX)?;
    GATE_ENDS
        .iter()
        .find_map(|end| numbered(rest.strip_suffix(end)?, ""))
}

/// Warns when numbers do not run 0, 1, 2... (AC stops at the first gap) and returns how many do.
fn contiguous(file: &str, what: &str, numbers: &[usize], out: &mut Vec<Finding>) -> usize {
    let run = (0..=numbers.len())
        .take_while(|n| numbers.contains(n))
        .count();
    if run < numbers.len() {
        out.push(Finding::warning(
            file,
            format!("{what} numbers have a gap after {run}; AC ignores the rest"),
        ));
    }
    run
}

/// Checks marker names and counts: a circuit's, or a point-to-point track's when
/// `point_to_point` (A-to-B gates in place of the lap gate).
pub(super) fn check(
    file: &str,
    dummies: &[Placed],
    pitboxes: Option<usize>,
    point_to_point: bool,
) -> Vec<Finding> {
    let mut out = Vec::new();
    let required: &[&str] = if point_to_point {
        &REQUIRED_POINT_TO_POINT
    } else {
        &REQUIRED
    };
    for &name in required {
        if !dummies.iter().any(|d| d.name == name) {
            out.push(Finding::error(file, format!("missing dummy {name}")));
        }
    }
    // Duplicates confuse AC about which one is meant.
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for d in dummies.iter().filter(|d| is_gameplay(&d.name)) {
        *seen.entry(d.name.as_str()).or_default() += 1;
    }
    for (name, _) in seen.iter().filter(|(_, n)| **n > 1) {
        out.push(Finding::error(
            file,
            format!("dummy {name} appears more than once"),
        ));
    }
    let numbers =
        |prefix: &str| -> Vec<usize> { seen.keys().filter_map(|n| numbered(n, prefix)).collect() };
    contiguous(file, "AC_START", &numbers(START_PREFIX), &mut out);
    let pits = contiguous(file, "AC_PIT", &numbers(PIT_PREFIX), &mut out);
    let mut gates: Vec<usize> = seen.keys().filter_map(|n| gate_number(n)).collect();
    gates.sort_unstable();
    gates.dedup();
    contiguous(file, "AC_TIME", &gates, &mut out);
    ignored(file, dummies, &gates, &mut out);
    for gate in gates {
        for end in GATE_ENDS {
            if !seen.contains_key(format!("{GATE_PREFIX}{gate}{end}").as_str()) {
                out.push(Finding::error(
                    file,
                    format!("timing gate {gate} has no {GATE_PREFIX}{gate}{end}"),
                ));
            }
        }
    }
    if let Some(boxes) = pitboxes.filter(|b| pits < *b) {
        out.push(Finding::error(
            UI_JSON,
            format!("declares {boxes} pit boxes but the model has {pits} AC_PIT dummies"),
        ));
    }
    out
}

/// Whether `name` is a start, pit, hotlap or timing marker.
fn is_gameplay(name: &str) -> bool {
    name == HOTLAP
        || AB_GATES.contains(&name)
        || numbered(name, START_PREFIX).is_some()
        || numbered(name, PIT_PREFIX).is_some()
        || gate_number(name).is_some()
}
