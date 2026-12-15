//! The speed an AI car should hold at each point of a closed or open line.

use super::{AiParams, GRAVITY};

/// Target speeds, m/s, for points `step` metres apart on a closed loop with
/// the given corner `radii`.
///
/// Each point is limited by grip (`sqrt(g * lateral_g * radius)`) and the top
/// speed, then braking and acceleration limits are applied by sweeping round
/// the loop twice in each direction so limits carry across the start line.
pub(super) fn speed_profile(radii: &[f64], step: f64, params: &AiParams) -> Vec<f64> {
    let n = radii.len();
    let mut speed = grip_limited(radii, params);
    // Backwards: a point can't be faster than the car could slow down from for the next one.
    for k in (0..2 * n).rev() {
        let (i, next) = (k % n, (k + 1) % n);
        speed[i] = speed[i].min((speed[next].powi(2) + 2.0 * params.braking * step).sqrt());
    }
    // Forwards: a point can't be faster than the car could reach from the one before.
    for k in 0..2 * n {
        let (i, prev) = (k % n, (k + n - 1) % n);
        speed[i] = speed[i].min((speed[prev].powi(2) + 2.0 * params.acceleration * step).sqrt());
    }
    speed
}

/// The fastest each point allows on its own: grip round its corner `radii`, and the top speed.
fn grip_limited(radii: &[f64], params: &AiParams) -> Vec<f64> {
    radii
        .iter()
        .map(|r| {
            (GRAVITY * params.lateral_g * r)
                .sqrt()
                .min(params.max_speed)
        })
        .collect()
}

/// Target speeds, m/s, for points `step` metres apart on an open line (the pit lane)
/// with the given corner `radii` and a further limit `caps` at each point (the speed
/// limiter). An open line has nothing to carry round, so it takes one braking sweep
/// backwards and one acceleration sweep forwards.
pub(super) fn open_speed_profile(
    radii: &[f64],
    step: f64,
    params: &AiParams,
    caps: &[f64],
) -> Vec<f64> {
    let mut speed = grip_limited(radii, params);
    for (s, cap) in speed.iter_mut().zip(caps) {
        *s = s.min(*cap);
    }
    for i in (0..speed.len().saturating_sub(1)).rev() {
        speed[i] = speed[i].min((speed[i + 1].powi(2) + 2.0 * params.braking * step).sqrt());
    }
    for i in 1..speed.len() {
        speed[i] = speed[i].min((speed[i - 1].powi(2) + 2.0 * params.acceleration * step).sqrt());
    }
    speed
}

#[cfg(test)]
mod tests;
