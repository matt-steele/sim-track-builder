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
/// Markers every track needs.
pub const REQUIRED: [&str; 5] = [
    "AC_START_0",
    "AC_PIT_0",
    HOTLAP,
    "AC_TIME_0_L",
    "AC_TIME_0_R",
];
/// Gate end suffixes.
const GATE_ENDS: [&str; 2] = ["_L", "_R"];

/// The number in `prefix<n>` (digits only), such as 3 for `AC_PIT_3`.
#[must_use]
pub fn numbered(name: &str, prefix: &str) -> Option<usize> {
    let digits = name.strip_prefix(prefix)?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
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

/// Checks marker names and counts.
pub(super) fn check(file: &str, dummies: &[Placed], pitboxes: Option<usize>) -> Vec<Finding> {
    let mut out = Vec::new();
    for name in REQUIRED {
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
        || numbered(name, START_PREFIX).is_some()
        || numbered(name, PIT_PREFIX).is_some()
        || gate_number(name).is_some()
}
