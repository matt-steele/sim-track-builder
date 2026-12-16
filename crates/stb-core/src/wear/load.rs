//! How hard each AI point works its tyres (T-204): the g it pulls cornering, braking
//! and accelerating, the speed it does it at, and which way the next corner turns.

use crate::acdata::{AiParams, AiPoint, GRAVITY};

/// Metres of lap a point's loads are averaged over, so wear fades in and out over
/// a corner rather than following each point's noise.
pub const SMOOTH_WINDOW_M: f64 = 30.0;
/// Lateral g above which a point counts as in a corner, for finding which way the
/// braking zone before it turns.
pub const CORNER_SIDE_G: f64 = 0.3;
/// How far ahead of a braking point the corner it brakes for is looked for, metres:
/// the length of a heavy stop from a fast straight.
pub const CORNER_LOOKAHEAD_M: f64 = 400.0;

/// One AI point's loads, in g, with the room round it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointLoad {
    /// Lateral g, always positive.
    pub cornering_g: f64,
    /// Braking g, always positive.
    pub braking_g: f64,
    /// Acceleration g from the speed profile, never negative.
    pub accel_g: f64,
    /// Target speed, m/s.
    pub speed: f64,
    /// Which way the point's corner, or the next one within [`CORNER_LOOKAHEAD_M`],
    /// turns: 1 towards the frame's side (left), -1 away, 0 with no corner ahead.
    pub turn: f64,
    /// Room from the line to the track edge on the frame's side, metres.
    pub left_m: f64,
    /// Room from the line to the track edge on the other side, metres.
    pub right_m: f64,
}

/// The loads at each of `points`, written with `params`; `open` for a point-to-point
/// road, whose last point has no point after it to accelerate towards.
#[must_use]
pub fn point_loads(points: &[AiPoint], params: &AiParams, open: bool) -> Vec<PointLoad> {
    // Step 1: the braking in g a full brake pedal asks, and the other series.
    let braking_g = params.braking / GRAVITY;
    let accel = accelerations(points, open);
    let turns = corner_turns(points, open);
    // Step 2: each point's loads and room.
    points
        .iter()
        .enumerate()
        .map(|(i, p)| PointLoad {
            cornering_g: f64::from(p.lateral_g).abs(),
            braking_g: f64::from(p.brake).clamp(0.0, 1.0) * braking_g,
            accel_g: accel[i],
            speed: f64::from(p.speed),
            turn: turns[i],
            left_m: f64::from(p.left),
            right_m: f64::from(p.right),
        })
        .collect()
}

/// The metres between `points`, which the AI line spaces evenly (never 0).
fn point_step(points: &[AiPoint]) -> f64 {
    // The first gap stands for them all.
    match points {
        [a, b, ..] => f64::from(b.distance - a.distance).max(f64::EPSILON),
        _ => 1.0,
    }
}

/// The forward acceleration in g at each of `points`, from the speed change to the
/// next point (round the loop, or held from the one before at the end of an open
/// road), never below 0: braking has its own series.
fn accelerations(points: &[AiPoint], open: bool) -> Vec<f64> {
    // Step 1: each point's gain over the next, with the step before it for the last.
    let n = points.len();
    if n < 2 {
        return vec![0.0; n];
    }
    let step = point_step(points);
    let gain = |from: &AiPoint, to: &AiPoint, metres: f64| {
        let (v0, v1) = (f64::from(from.speed), f64::from(to.speed));
        ((v1 * v1 - v0 * v0) / (2.0 * metres) / GRAVITY).max(0.0)
    };
    let mut out: Vec<f64> = (0..n - 1)
        .map(|i| gain(&points[i], &points[i + 1], step))
        .collect();
    // Step 2: the last point, which closes the loop or repeats the one before it.
    let last = if open {
        out[n - 2]
    } else {
        gain(&points[n - 1], &points[0], step)
    };
    out.push(last);
    out
}

/// Which way the corner at each of `points`, or the next one within
/// [`CORNER_LOOKAHEAD_M`], turns: the sign of its lateral g, 0 with none ahead.
fn corner_turns(points: &[AiPoint], open: bool) -> Vec<f64> {
    // Walk backwards, carrying the last corner seen and how far back from it we are;
    // a loop is walked twice so the end of the lap sees the corners of its start.
    let n = points.len();
    let mut out = vec![0.0; n];
    let (mut turn, mut left_m) = (0.0, 0.0);
    let step = point_step(points);
    let laps = if open { 1 } else { 2 };
    for k in (0..laps * n).rev() {
        let p = &points[k % n];
        if f64::from(p.lateral_g).abs() >= CORNER_SIDE_G {
            turn = f64::from(p.lateral_g).signum();
            left_m = CORNER_LOOKAHEAD_M;
        } else if left_m > 0.0 {
            left_m -= step;
            if left_m <= 0.0 {
                turn = 0.0;
            }
        }
        if k < n {
            out[k] = turn;
        }
    }
    out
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
