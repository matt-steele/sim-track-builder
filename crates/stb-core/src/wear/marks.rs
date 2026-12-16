//! Rare one-off marks on the road (T-207): a few faint, narrow streaks that stand in
//! for lock-ups and spins, placed from a fixed seed so the export and the 3D preview
//! draw them in the same places.

use super::load::PointLoad;
use super::track::WearSample;

/// Seed of the generator that picks and offsets the lock-ups, fixed so every build of
/// the same track gets the same marks.
pub const MARK_SEED: u64 = 7;
/// Most lock-up streaks on a lap, with the one slide making the "about 3 to 5".
pub const LOCKUP_MARKS: usize = 4;
/// Braking g from which a stop is heavy enough to lock a wheel.
pub const HEAVY_BRAKING_G: f64 = 0.85;
/// How far before the end of the heavy stop a streak starts, metres.
pub const LOCKUP_BACK_M: f64 = 35.0;
/// Length of a lock-up streak, metres.
pub const LOCKUP_LENGTH_M: f64 = 30.0;
/// Most a streak sits to either side of the racing line, metres.
pub const LOCKUP_OFFSET_M: f64 = 1.0;
/// Width of a lock-up streak, metres.
pub const LOCKUP_WIDTH_M: f64 = 0.7;
/// How dark a lock-up streak starts: faint.
pub const LOCKUP_ALPHA: f64 = 0.3;
/// Where round the lap the angled slide is, as a share of the lap.
pub const SLIDE_AT: f64 = 0.37;
/// Length of the slide along the road, metres.
pub const SLIDE_LENGTH_M: f64 = 18.0;
/// How far across the road the slide drifts from its start to its end, metres.
pub const SLIDE_DRIFT_M: f64 = 5.0;
/// Where the slide starts, metres from the racing line.
pub const SLIDE_START_M: f64 = -2.5;
/// Width of the slide, metres.
pub const SLIDE_WIDTH_M: f64 = 0.8;
/// How dark the slide starts.
pub const SLIDE_ALPHA: f64 = 0.25;
/// Share of its darkness a mark has lost by its far end: tyres cool and the smear thins.
pub const MARK_TAPER: f64 = 0.5;
/// Multiplier of the minimal standard random number generator.
const RNG_MULTIPLIER: u64 = 16_807;
/// Modulus of the minimal standard random number generator.
const RNG_MODULUS: u64 = 2_147_483_647;

/// One mark: a thin straight streak that may run across the road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    /// Where it starts round the lap, metres.
    pub along_m: f64,
    /// Its length along the road, metres.
    pub length_m: f64,
    /// Metres from the road's centre at its start (left positive).
    pub lateral_m: f64,
    /// How far across it moves by its end, metres.
    pub drift_m: f64,
    /// Its width, metres.
    pub width_m: f64,
    /// How dark it is at its start, 0 to 1.
    pub alpha: f64,
}

/// A mark's place across the road at one row: where it is and how dark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarkSpan {
    /// Metres from the road's centre.
    pub centre_m: f64,
    /// Half its width, metres.
    pub half_width_m: f64,
    /// How dark, 0 to 1.
    pub alpha: f64,
}

impl MarkSpan {
    /// How dark the mark is `lateral_m` from the road's centre: its alpha inside its
    /// width, 0 outside.
    #[must_use]
    pub fn darkness_at(&self, lateral_m: f64) -> f64 {
        if (lateral_m - self.centre_m).abs() <= self.half_width_m {
            self.alpha
        } else {
            0.0
        }
    }
}

impl Mark {
    /// The mark's span at `along_m` round a lap `lap_m` long, `None` outside it.
    #[must_use]
    pub fn at(&self, along_m: f64, lap_m: f64) -> Option<MarkSpan> {
        // How far along the mark, 0 to 1, with the lap wrapped.
        let t = (along_m - self.along_m).rem_euclid(lap_m) / self.length_m;
        (t < 1.0).then(|| MarkSpan {
            centre_m: self.lateral_m + self.drift_m * t,
            half_width_m: self.width_m / 2.0,
            alpha: self.alpha * (1.0 - MARK_TAPER * t),
        })
    }
}

/// The minimal standard random number generator the marks are drawn from.
#[derive(Debug, Clone, Copy)]
struct MarkRng(u64);

impl MarkRng {
    /// The next number in 0 to 1.
    fn next(&mut self) -> f64 {
        self.0 = self.0 * RNG_MULTIPLIER % RNG_MODULUS;
        self.0 as f64 / RNG_MODULUS as f64
    }
}

/// The marks of a lap `lap_m` long driven through `samples` (with their `loads`, in
/// the AI line's order; `open` for a point-to-point road): up to [`LOCKUP_MARKS`]
/// lock-up streaks at the ends of the heaviest stops, picked from [`MARK_SEED`], and
/// one slide across the road.
#[must_use]
pub fn rare_marks(
    samples: &[WearSample],
    loads: &[PointLoad],
    lap_m: f64,
    open: bool,
) -> Vec<Mark> {
    // Step 1: the ends of heavy stops, picked in a fixed random order.
    let mut rng = MarkRng(MARK_SEED);
    let n = samples.len().min(loads.len());
    let mut ends: Vec<usize> = (0..n)
        .filter(|&i| ends_heavy_stop(loads, i, open))
        .filter(|&i| !open || samples[i].along_m >= LOCKUP_BACK_M)
        .collect();
    for i in (1..ends.len()).rev() {
        ends.swap(i, (rng.next() * (i + 1) as f64) as usize % (i + 1));
    }
    // Step 2: a streak back from each, a little to either side of the line.
    let mut marks: Vec<Mark> = ends
        .iter()
        .take(LOCKUP_MARKS)
        .map(|&i| Mark {
            along_m: samples[i].along_m - LOCKUP_BACK_M,
            length_m: LOCKUP_LENGTH_M,
            lateral_m: samples[i].lateral_m + (rng.next() - 0.5) * 2.0 * LOCKUP_OFFSET_M,
            drift_m: 0.0,
            width_m: LOCKUP_WIDTH_M,
            alpha: LOCKUP_ALPHA,
        })
        .collect();
    // Step 3: the slide, starting across from the line wherever the lap is at its spot.
    let slide_m = SLIDE_AT * lap_m;
    let nearest = samples.iter().min_by(|a, b| {
        (a.along_m - slide_m)
            .abs()
            .total_cmp(&(b.along_m - slide_m).abs())
    });
    if let Some(line) = nearest.filter(|_| !open || slide_m + SLIDE_LENGTH_M <= lap_m) {
        marks.push(Mark {
            along_m: slide_m,
            length_m: SLIDE_LENGTH_M,
            lateral_m: line.lateral_m + SLIDE_START_M,
            drift_m: SLIDE_DRIFT_M,
            width_m: SLIDE_WIDTH_M,
            alpha: SLIDE_ALPHA,
        });
    }
    marks
}

/// Whether point `i` is the last of a heavy stop: braking at least
/// [`HEAVY_BRAKING_G`] and the next point (round the loop, or none at the end of an
/// open road) not.
fn ends_heavy_stop(loads: &[PointLoad], i: usize, open: bool) -> bool {
    // The point's own braking, against the next point's.
    let heavy = |k: usize| loads[k].braking_g >= HEAVY_BRAKING_G;
    let next = i + 1;
    heavy(i)
        && (if next < loads.len() {
            !heavy(next)
        } else {
            open || !heavy(0)
        })
}

#[cfg(test)]
mod tests;
