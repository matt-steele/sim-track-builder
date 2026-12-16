//! The AI points placed on the road (T-175): how far round the lap each one is and
//! how far across, with its smoothed load, then resampled evenly along the lap.

use super::load::{PointLoad, smoothed, smoothed_open};
use crate::acdata::AiPoint;
use crate::math::Vec3;
use crate::track::{Centreline, Frame};

/// Metres of lap a point's load is averaged over, so the wear fades in and out over
/// a braking zone or a corner rather than following each point.
pub const SMOOTH_WINDOW_M: f64 = 30.0;
/// How far ahead along the road the next point's frame is looked for, metres: more
/// than the AI spacing and the road's frame spacing, less than a hairpin's length.
pub const LOOKAHEAD_M: f64 = 40.0;
/// Spacing of the resampled profile, metres: a quarter of a macro texel at the
/// default size, so the band's edge is smooth.
pub const PROFILE_STEP_M: f64 = 0.25;
/// Strength of the wear on a straight at steady speed, 0 to 1: faint but there.
pub const BASE_STRENGTH: f64 = 0.25;
/// Half the band's width with no braking, metres: about a car's track.
pub const BAND_HALF_WIDTH_M: f64 = 1.0;
/// Extra half width under full braking, metres: cars brake on varied lines.
pub const BRAKING_WIDEN_M: f64 = 0.4;

/// One AI point placed on the road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WearSample {
    /// Distance round the lap from the road's start line, metres.
    pub along_m: f64,
    /// Metres from the road's centre, positive towards the frames' side (left).
    pub lateral_m: f64,
    /// Smoothed load and braking, 0 to 1.
    pub load: PointLoad,
}

/// The AI `points` (with their `loads`, the points `spacing_m` apart) placed on
/// `road`, in the AI line's order. Both lines start at the start line, so each
/// point's frame is looked for a little ahead of the last one's.
#[must_use]
pub fn wear_samples(
    road: &Centreline,
    points: &[AiPoint],
    loads: &[PointLoad],
    spacing_m: f64,
) -> Vec<WearSample> {
    // Step 1: smooth the loads and the braking round the loop, or along an open road.
    let radius = (SMOOTH_WINDOW_M / 2.0 / spacing_m).round() as usize;
    let smooth = if road.is_open() {
        smoothed_open
    } else {
        smoothed
    };
    let load = smooth(&loads.iter().map(|l| l.load).collect::<Vec<_>>(), radius);
    let braking = smooth(&loads.iter().map(|l| l.braking).collect::<Vec<_>>(), radius);
    // Step 2: the first point's frame from the whole lap, then each next one ahead.
    let frames = road.frames();
    let mut at = points.first().map_or(0, |p| nearest(frames, p.position));
    points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            at = nearest_ahead(road, at, p.position);
            let (along_m, lateral_m) = place(&frames[at], p.position);
            WearSample {
                along_m: along_m.rem_euclid(road.length()),
                lateral_m,
                load: PointLoad {
                    load: load[i],
                    braking: braking[i],
                },
            }
        })
        .collect()
}

/// Plan distance between two points, metres (heights do not place a point).
fn plan_distance(a: Vec3, b: Vec3) -> f64 {
    (a.x - b.x).hypot(a.z - b.z)
}

/// The index of the frame nearest `p` of all `frames`.
fn nearest(frames: &[Frame], p: Vec3) -> usize {
    (0..frames.len())
        .min_by(|&a, &b| {
            plan_distance(frames[a].position, p).total_cmp(&plan_distance(frames[b].position, p))
        })
        .unwrap_or(0)
}

/// The index of the frame nearest `p` from frame `from` up to [`LOOKAHEAD_M`] on
/// round the lap, or on to the end of an open road.
fn nearest_ahead(road: &Centreline, from: usize, p: Vec3) -> usize {
    // Walk on while the frames are within the lookahead, keeping the nearest; an open
    // road stops at its last frame instead of wrapping to its first.
    let frames = road.frames();
    let end = if road.is_open() {
        frames.len()
    } else {
        from + frames.len()
    };
    let start = frames[from].distance;
    let ahead = |k: usize| (frames[k % frames.len()].distance - start).rem_euclid(road.length());
    (from..end)
        .take_while(|&k| k == from || ahead(k) <= LOOKAHEAD_M)
        .min_by(|&a, &b| {
            let d = |k: usize| plan_distance(frames[k % frames.len()].position, p);
            d(a).total_cmp(&d(b))
        })
        .map_or(from, |k| k % frames.len())
}

/// Where `p` lies from `frame`: metres along the lap and across (towards its side).
fn place(frame: &Frame, p: Vec3) -> (f64, f64) {
    let d = p - frame.position;
    (frame.distance + d.dot(frame.forward), d.dot(frame.side))
}

/// The wear along a lap, evenly resampled every [`PROFILE_STEP_M`]: where the band's
/// centre is across the road, how strong it is and how wide.
#[derive(Debug, Clone, PartialEq)]
pub struct WearProfile {
    /// The lap's length, metres.
    pub length_m: f64,
    /// The band's centre from the road's centre at each step, metres (left positive).
    pub lateral_m: Vec<f64>,
    /// The band's strength at each step, 0 to 1.
    pub strength: Vec<f64>,
    /// The band's half width at each step, metres.
    pub half_width_m: Vec<f64>,
}

impl WearProfile {
    /// The profile of a lap `length_m` long through `samples`, interpolated between
    /// the nearest samples either side (round the start line). Empty with no samples.
    #[must_use]
    pub fn new(samples: &[WearSample], length_m: f64) -> Self {
        Self::along(samples, length_m, false)
    }

    /// The profile of an open road `length_m` long (a point-to-point track, T-071)
    /// through `samples`: as [`Self::new`], but past the first or last sample it holds
    /// that sample's wear instead of blending with the other end's.
    #[must_use]
    pub fn open(samples: &[WearSample], length_m: f64) -> Self {
        Self::along(samples, length_m, true)
    }

    /// The profile through `samples` along `length_m`, round a lap or, when `open`,
    /// from one end to the other.
    fn along(samples: &[WearSample], length_m: f64, open: bool) -> Self {
        // Step 1: the samples in lap order.
        let mut sorted = samples.to_vec();
        sorted.sort_by(|a, b| a.along_m.total_cmp(&b.along_m));
        let steps = if sorted.is_empty() {
            0
        } else {
            (length_m / PROFILE_STEP_M).ceil() as usize
        };
        // Step 2: each step between the samples either side of it.
        let mut profile = Self {
            length_m,
            lateral_m: Vec::with_capacity(steps),
            strength: Vec::with_capacity(steps),
            half_width_m: Vec::with_capacity(steps),
        };
        let mut next = 0;
        for k in 0..steps {
            let s = k as f64 * PROFILE_STEP_M;
            next += sorted[next..].iter().take_while(|w| w.along_m < s).count();
            let (a, b) = around(&sorted, next, length_m, open);
            let gap = b.along_m - a.along_m;
            let t = if gap > 0.0 {
                ((s - a.along_m) / gap).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mix = |x: f64, y: f64| x + (y - x) * t;
            let load = mix(a.load.load, b.load.load);
            let braking = mix(a.load.braking, b.load.braking);
            profile.lateral_m.push(mix(a.lateral_m, b.lateral_m));
            profile
                .strength
                .push(BASE_STRENGTH + (1.0 - BASE_STRENGTH) * load);
            profile
                .half_width_m
                .push(BAND_HALF_WIDTH_M + BRAKING_WIDEN_M * braking);
        }
        profile
    }

    /// The band at `along_m` round the lap (any distance, wrapped onto the lap): its
    /// centre across the road, strength and half width; `None` for an empty profile.
    #[must_use]
    pub fn at(&self, along_m: f64) -> Option<(f64, f64, f64)> {
        // The step nearest the wrapped distance.
        let n = self.strength.len();
        if n == 0 {
            return None;
        }
        let k = (along_m.rem_euclid(self.length_m) / PROFILE_STEP_M).round() as usize % n;
        Some((self.lateral_m[k], self.strength[k], self.half_width_m[k]))
    }
}

/// The samples either side of the one at `next` in `sorted` (the first at or past
/// the step), the last before the start line counting a lap back and the first a lap on.
/// On an `open` road an end sample stands on both sides instead.
fn around(
    sorted: &[WearSample],
    next: usize,
    length_m: f64,
    open: bool,
) -> (WearSample, WearSample) {
    let last = sorted.len() - 1;
    match next {
        0 if open => (sorted[0], sorted[0]),
        n if open && n > last => (sorted[last], sorted[last]),
        0 => {
            let mut a = sorted[last];
            a.along_m -= length_m;
            (a, sorted[0])
        }
        n if n > last => {
            let mut b = sorted[0];
            b.along_m += length_m;
            (sorted[last], b)
        }
        n => (sorted[n - 1], sorted[n]),
    }
}

#[cfg(test)]
mod tests;
