//! The three wear layers across the road at one place (T-204, T-205): cornering,
//! braking and on-throttle, each a spread of rubber centred on the racing line, the
//! way many cars' passes sum into a mark darkest on the commonest line.

use super::load::{PointLoad, SMOOTH_WINDOW_M, smoothed, smoothed_open};
use crate::acdata::{AiParams, GRAVITY};

/// Lateral g above which a corner leaves rubber.
pub const CORNERING_THRESHOLD_G: f64 = 0.7;
/// Braking g above which a stop leaves rubber.
pub const BRAKING_THRESHOLD_G: f64 = 0.7;
/// Acceleration g above which driving out leaves rubber: an assumption, the line's
/// own peak being about 0.5 g.
pub const THROTTLE_THRESHOLD_G: f64 = 0.4;
/// Acceleration g that wears the throttle layer fully.
pub const THROTTLE_FULL_G: f64 = 0.5;
/// Speed at and above which a corner's mark is tightest, m/s.
pub const FAST_SPEED_MPS: f64 = 60.0;
/// Speed at and below which a corner's mark is widest, m/s.
pub const SLOW_SPEED_MPS: f64 = 15.0;
/// Spread (standard deviation) of a corner's mark at fast speed, metres.
pub const CORNER_SPREAD_FAST_M: f64 = 0.6;
/// Spread of a corner's mark at slow speed, metres.
pub const CORNER_SPREAD_SLOW_M: f64 = 1.4;
/// Braking's spread as a multiple of the corner's, at fast speed.
pub const BRAKING_SPREAD_FAST: f64 = 2.0;
/// Braking's spread as a multiple of the corner's, at slow speed: wider into slow corners.
pub const BRAKING_SPREAD_SLOW: f64 = 3.0;
/// The throttle layer's spread as a multiple of the corner's.
pub const THROTTLE_SPREAD: f64 = 1.5;
/// Strength of the throttle layer against the others: lighter.
pub const THROTTLE_WEIGHT: f64 = 0.7;
/// Share of a layer's strength it has at its threshold; it grows to the full at the
/// most the line allows.
pub const ZONE_FLOOR: f64 = 0.5;
/// Fraction of the track's width, from the corner's entry edge, at which braking's
/// tail towards the inside of the corner has faded to nothing.
pub const TAIL_FRACTION: f64 = 2.0 / 3.0;
/// Shortest tail from the line, metres, so a line hard against the far side still
/// leaves some.
pub const MIN_TAIL_M: f64 = 4.0;
/// Density of the tail where it leaves the line, against the line's own 1.
pub const TAIL_PEAK: f64 = 0.85;
/// How far each end of a braking or throttle zone is stretched, as a share of the
/// zone's length: cars brake and power on earlier and later than the best line.
pub const ZONE_STRETCH: f64 = 0.35;
/// Spreads from the line beyond which a layer's rubber is too faint to see.
pub const REACH_SPREADS: f64 = 4.0;

/// How strongly each layer wears, and how wide, at one place on the road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layers {
    /// Cornering strength, 0 to 1, and its spread, metres.
    pub corner: f64,
    /// The cornering spread, metres.
    pub corner_spread_m: f64,
    /// Braking strength, 0 to 1.
    pub brake: f64,
    /// The braking spread, metres.
    pub brake_spread_m: f64,
    /// Metres from the line to where braking's tail towards the inside has faded
    /// to nothing; 0 with no tail.
    pub tail_m: f64,
    /// Which way is the inside of the corner braked for: 1 towards the frame's side.
    pub inside: f64,
    /// On-throttle strength, 0 to 1.
    pub throttle: f64,
    /// The on-throttle spread, metres.
    pub throttle_spread_m: f64,
}

/// How far `x` is from `lo` towards `hi`, 0 to 1 (1 if `hi` is not above `lo`, once
/// `x` is past `lo`).
#[must_use]
fn ramp(x: f64, lo: f64, hi: f64) -> f64 {
    if x <= lo {
        0.0
    } else if hi <= lo {
        1.0
    } else {
        ((x - lo) / (hi - lo)).min(1.0)
    }
}

/// The unit bell `exp(-d²/2s²)`: 1 on the line, easing to 0 either side.
#[must_use]
fn gauss(d: f64, spread: f64) -> f64 {
    (-0.5 * (d / spread).powi(2)).exp()
}

/// How slow the point is, 0 at [`FAST_SPEED_MPS`] and above to 1 at [`SLOW_SPEED_MPS`]
/// and below.
#[must_use]
fn slowness(speed: f64) -> f64 {
    1.0 - ramp(speed, SLOW_SPEED_MPS, FAST_SPEED_MPS)
}

impl Layers {
    /// The layers at a point with `load`, driven with `params`, where `brake_zone` and
    /// `throttle_zone` (0 to 1) say how far into a braking or throttle zone it is.
    #[must_use]
    pub fn new(load: &PointLoad, brake_zone: f64, throttle_zone: f64, params: &AiParams) -> Self {
        // Step 1: the spreads: the faster the point, the tighter the mark.
        let slow = slowness(load.speed);
        let corner_spread_m =
            CORNER_SPREAD_FAST_M + (CORNER_SPREAD_SLOW_M - CORNER_SPREAD_FAST_M) * slow;
        let brake_factor = BRAKING_SPREAD_FAST + (BRAKING_SPREAD_SLOW - BRAKING_SPREAD_FAST) * slow;
        // Step 2: each layer's strength: nothing under its threshold, growing to full.
        let grow = |zone: f64, g: f64, lo: f64, hi: f64| {
            zone * (ZONE_FLOOR + (1.0 - ZONE_FLOOR) * ramp(g, lo, hi))
        };
        let braking_max = params.braking / GRAVITY;
        // Step 3: braking's tail from the corner's entry edge, towards its inside.
        let width = load.left_m + load.right_m;
        let entry_m = if load.turn > 0.0 {
            load.right_m
        } else {
            load.left_m
        };
        let tail_m = if load.turn == 0.0 {
            0.0
        } else {
            (TAIL_FRACTION * width - entry_m).max(MIN_TAIL_M)
        };
        Self {
            corner: ramp(load.cornering_g, CORNERING_THRESHOLD_G, params.lateral_g),
            corner_spread_m,
            brake: grow(brake_zone, load.braking_g, BRAKING_THRESHOLD_G, braking_max),
            brake_spread_m: corner_spread_m * brake_factor,
            tail_m,
            inside: load.turn,
            throttle: throttle_zone
                * THROTTLE_WEIGHT
                * (ZONE_FLOOR
                    + (1.0 - ZONE_FLOOR)
                        * ramp(load.accel_g, THROTTLE_THRESHOLD_G, THROTTLE_FULL_G)),
            throttle_spread_m: corner_spread_m * THROTTLE_SPREAD,
        }
    }

    /// The summed density, 0 to 1, `across_m` from the line (positive towards the
    /// frame's side): the three layers added and capped.
    #[must_use]
    pub fn density(&self, across_m: f64) -> f64 {
        // Step 1: cornering and on-throttle are plain bells on the line.
        let corner = self.corner * gauss(across_m, self.corner_spread_m);
        let throttle = self.throttle * gauss(across_m, self.throttle_spread_m);
        // Step 2: braking is a bell, with a tail towards the inside of the corner.
        let bell = gauss(across_m, self.brake_spread_m);
        let inward = self.inside * across_m;
        let brake = if inward > 0.0 && self.tail_m > 0.0 {
            let tail = (1.0 - inward / self.tail_m).max(0.0).powi(2) * TAIL_PEAK;
            bell.max(tail)
        } else {
            bell
        };
        (corner + self.brake * brake + throttle).min(1.0)
    }

    /// Metres either side of the line past which nothing wears: the widest spread,
    /// or the tail's end on the inside.
    #[must_use]
    pub fn reach_m(&self) -> f64 {
        let widest = self
            .corner_spread_m
            .max(self.brake_spread_m)
            .max(self.throttle_spread_m);
        (widest * REACH_SPREADS).max(self.tail_m)
    }

    /// The layers `t` of the way from `self` to `other` (0 to 1): strengths and
    /// spreads blend, the inside of the corner is taken from the nearer.
    #[must_use]
    pub fn mix(&self, other: &Self, t: f64) -> Self {
        let m = |a: f64, b: f64| a + (b - a) * t;
        Self {
            corner: m(self.corner, other.corner),
            corner_spread_m: m(self.corner_spread_m, other.corner_spread_m),
            brake: m(self.brake, other.brake),
            brake_spread_m: m(self.brake_spread_m, other.brake_spread_m),
            tail_m: m(self.tail_m, other.tail_m),
            inside: if t < 0.5 { self.inside } else { other.inside },
            throttle: m(self.throttle, other.throttle),
            throttle_spread_m: m(self.throttle_spread_m, other.throttle_spread_m),
        }
    }
}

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

/// The layers at each of `loads` (the AI points `params.spacing_m` apart), with the
/// cornering and acceleration smoothed over [`SMOOTH_WINDOW_M`]; `open` for a
/// point-to-point road, whose smoothing stops at its ends instead of wrapping.
#[must_use]
pub fn point_layers(loads: &[PointLoad], params: &AiParams, open: bool) -> Vec<Layers> {
    // Step 1: smooth the series that jitter with the line's radius.
    let radius = (SMOOTH_WINDOW_M / 2.0 / params.spacing_m).round() as usize;
    let smooth = if open { smoothed_open } else { smoothed };
    let series = |f: &dyn Fn(&PointLoad) -> f64| -> Vec<f64> {
        smooth(&loads.iter().map(f).collect::<Vec<_>>(), radius)
    };
    let cornering = series(&|l| l.cornering_g);
    let accel = series(&|l| l.accel_g);
    // Step 2: the zones the braking and throttle fall in, with gradual ends.
    let braking: Vec<f64> = loads.iter().map(|l| l.braking_g).collect();
    let brake_zone = zone_envelope(&braking, BRAKING_THRESHOLD_G, open);
    let throttle_zone = zone_envelope(&accel, THROTTLE_THRESHOLD_G, open);
    // Step 3: each point's layers from its smoothed loads.
    loads
        .iter()
        .enumerate()
        .map(|(i, load)| {
            let smoothed_load = PointLoad {
                cornering_g: cornering[i],
                accel_g: accel[i],
                ..*load
            };
            Layers::new(&smoothed_load, brake_zone[i], throttle_zone[i], params)
        })
        .collect()
}

#[cfg(test)]
mod tests;
