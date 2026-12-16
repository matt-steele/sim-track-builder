//! Reporting where a fitted road is too steep (T-230): the fit does not flatten the road
//! to obey the validator's grade warning, so it names the stretches that exceed it.

/// The grade above which `road-shape` warns (20 %), as rise over run.
pub const REPORT_GRADE: f64 = 0.20;

/// A stretch of road steeper than the report's limit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SteepStretch {
    /// Where it starts, metres along the lap.
    pub start_s: f64,
    /// Where it ends, metres along the lap.
    pub end_s: f64,
    /// The steepest grade in it, rise over run (absolute).
    pub max_grade: f64,
}

/// The stretches of the profile `heights_m` (samples `spacing_m` apart; a circuit's last
/// sample runs on to its first) whose grade exceeds `limit`. Neighbouring steep steps
/// join into one stretch.
#[must_use]
pub fn steep_stretches(
    heights_m: &[f64],
    spacing_m: f64,
    closed: bool,
    limit: f64,
) -> Vec<SteepStretch> {
    let n = heights_m.len();
    let steps = if closed { n } else { n.saturating_sub(1) };
    let mut stretches: Vec<SteepStretch> = Vec::new();
    for i in 0..steps {
        // The grade of the step from sample i to the next.
        let grade = ((heights_m[(i + 1) % n] - heights_m[i]) / spacing_m).abs();
        if grade <= limit {
            continue;
        }
        let (start_s, end_s) = (i as f64 * spacing_m, (i + 1) as f64 * spacing_m);
        match stretches.last_mut() {
            Some(last) if (last.end_s - start_s).abs() < f64::EPSILON => {
                last.end_s = end_s;
                last.max_grade = last.max_grade.max(grade);
            }
            _ => stretches.push(SteepStretch {
                start_s,
                end_s,
                max_grade: grade,
            }),
        }
    }
    stretches
}
