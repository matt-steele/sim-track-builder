//! The zones where braking or acceleration leaves rubber (T-206), with gradual ends.

/// How far each end of a braking or throttle zone is stretched, as a share of the
/// zone's length: cars brake and power on earlier and later than the best line.
pub const ZONE_STRETCH: f64 = 0.35;

/// The zones `values` make above `threshold`, as a weight 0 to 1 at each entry: each
/// run above the threshold is stretched [`ZONE_STRETCH`] of its length at both ends and
/// shaped like a sine squared, so it fades in and out slowly and is strongest at the
/// middle. Zones that overlap keep the larger weight. Round a loop (`open` false) a
/// zone may cross the start; on an open road it is cut off at the ends.
#[must_use]
pub fn zone_envelope(values: &[f64], threshold: f64, open: bool) -> Vec<f64> {
    // Step 1: start the walk where no zone is running, so none is split in two.
    let n = values.len();
    let above = |i: usize| values[i % n] > threshold;
    let mut out = vec![0.0; n];
    let start = if open {
        Some(0)
    } else {
        (0..n).find(|&i| !above(i))
    };
    let Some(start) = start else {
        // Every entry above the threshold: a loop with no ends.
        return vec![1.0; n];
    };
    // Step 2: each run above the threshold, with its stretched ends.
    let mut k = 0;
    while k < n {
        if !above(start + k) {
            k += 1;
            continue;
        }
        let run = (k..n).take_while(|&j| above(start + j)).count();
        stretch_run(&mut out, start + k, run, open);
        k += run;
    }
    out
}

/// Raises `out` to the stretched, sine-squared shape of the run of `run` entries
/// that begins at `first`, cut off at its ends on an `open` road, wrapped on a loop.
fn stretch_run(out: &mut [f64], first: usize, run: usize, open: bool) {
    // The run plus its padding either side, each entry taking the larger weight.
    let n = out.len();
    let pad = (run as f64 * ZONE_STRETCH).round() as usize;
    let total = run + 2 * pad;
    for j in 0..total {
        let at = (first + j) as isize - pad as isize;
        let index = if open {
            if at < 0 || at >= n as isize {
                continue;
            }
            at as usize
        } else {
            at.rem_euclid(n as isize) as usize
        };
        let weight = (std::f64::consts::PI * (j as f64 + 0.5) / total as f64)
            .sin()
            .powi(2);
        out[index] = out[index].max(weight);
    }
}

#[cfg(test)]
mod tests;
