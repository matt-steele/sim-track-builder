//! How hard each AI point works its tyres (T-175): its combined g, lateral and
//! braking together, against the most the line's settings allow.

use crate::acdata::{AiParams, AiPoint, GRAVITY};

/// One AI point's tyre load and braking, each 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointLoad {
    /// Combined g (lateral and braking) as a share of the most the line allows.
    pub load: f64,
    /// Braking as a share of the line's braking.
    pub braking: f64,
}

/// The load at each of `points`, written with `params`. Lateral g and braking g add
/// as vectors (the friction circle), measured against the larger of the line's grip
/// and its braking, so a hard corner or a hard stop reads near 1 and a straight at
/// steady speed reads 0. Acceleration does not count: Matt's rule darkens cornering
/// and braking only.
#[must_use]
pub fn point_loads(points: &[AiPoint], params: &AiParams) -> Vec<PointLoad> {
    // Step 1: the line's braking in g, and the most either can reach.
    let braking_g = params.braking / GRAVITY;
    let most = params.lateral_g.max(braking_g);
    // Step 2: each point's combined g against that.
    points
        .iter()
        .map(|p| {
            let braking = f64::from(p.brake).clamp(0.0, 1.0);
            let total = f64::from(p.lateral_g).hypot(braking * braking_g);
            PointLoad {
                load: (total / most).clamp(0.0, 1.0),
                braking,
            }
        })
        .collect()
}

/// The running mean of `values` over ±`radius` entries round a closed loop, so a
/// braking zone fades in and out over a few tens of metres. The window shrinks to
/// the whole loop when `radius` would reach round it.
#[must_use]
pub fn smoothed(values: &[f64], radius: usize) -> Vec<f64> {
    // Step 1: a window of at most every entry once.
    let n = values.len();
    if n == 0 {
        return Vec::new();
    }
    let r = radius.min((n - 1) / 2);
    let width = (2 * r + 1) as f64;
    // Step 2: the first window's sum, then slide it round, adding the entry coming in
    // and dropping the one going out.
    let at = |i: isize| values[i.rem_euclid(n as isize) as usize];
    let r = r as isize;
    let mut sum: f64 = (-r..=r).map(at).sum();
    let mut out = Vec::with_capacity(n);
    for i in 0..n as isize {
        out.push(sum / width);
        sum += at(i + r + 1) - at(i - r);
    }
    out
}

/// The running mean of `values` over ±`radius` entries along an open line (a
/// point-to-point road, T-071): the window is cut short at each end rather than
/// reaching round to the other.
#[must_use]
pub fn smoothed_open(values: &[f64], radius: usize) -> Vec<f64> {
    // Each entry's mean over the part of its window that lies on the line.
    let n = values.len();
    (0..n)
        .map(|i| {
            let window = &values[i.saturating_sub(radius)..(i + radius + 1).min(n)];
            window.iter().sum::<f64>() / window.len() as f64
        })
        .collect()
}

#[cfg(test)]
mod tests;
