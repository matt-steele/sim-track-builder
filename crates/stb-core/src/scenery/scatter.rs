//! Scattering a tree band's trees (T-043): a seeded Poisson disc scatter over the
//! band's ribbon beside the road, standing no two trees closer than the band's
//! spacing and none where the [`Keepout`] or the band's walls forbid.
//!
//! Candidates are drawn evenly over the ribbon's real ground area (the ribbon
//! stretches on the outside of a turn and shrinks on the inside, so a candidate is
//! kept in proportion to that stretch), then tested in turn; the scatter stops at the
//! band's target count or after [`ATTEMPTS_PER_TREE`] tries per tree. Each attempt
//! draws the same numbers whatever happens to it, so a tree's id (its attempt and the
//! seed) stays the same while the band's rules do.

use std::collections::HashMap;
use std::f64::consts::TAU;

use super::band::{TreeBand, TreeError};
use super::keepout::{Keepout, ROAD_CLEAR_M, WALL_CLEAR_M};
use super::rng::{SeededRng, tree_id};
use super::species::TreeSpecies;
use crate::layout::{Layout, PlanPoint, Station, offset_point, station_s};
use crate::wall::{MIN_WALL_LENGTH_M, WallSpan, on_lap};

/// Candidates tried per tree wanted before the scatter gives up (Bridson's `k`).
pub const ATTEMPTS_PER_TREE: usize = 30;
/// Most trees one band may hold, which bounds memory and export time.
pub const MAX_TREES_PER_BAND: usize = 20_000;
/// Most trees a whole track may hold, over every band: well above a Mugello-sized
/// wood, and it bounds the editor's memory and the export's size whatever the bands
/// ask for (128 dense bands would otherwise ask for millions).
pub const MAX_TREES_PER_TRACK: usize = 100_000;
/// Square metres in a hectare.
const SQUARE_M_PER_HA: f64 = 10_000.0;
/// Smallest stretch of the ribbon kept, as a share of its length along the road:
/// nearer a turn's centre than this, the ribbon folds and no tree stands.
const MIN_STRETCH: f64 = 0.05;
/// Spacing of the samples that measure the ribbon's area, metres.
const AREA_STEP_M: f64 = 2.0;

/// One tree, ready to draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tree {
    /// Stable id: the band's seed and the attempt that placed it.
    pub id: u64,
    /// Its species.
    pub species: TreeSpecies,
    /// Where its trunk stands, plan metres (x east, y north).
    pub at: PlanPoint,
    /// A first guess at the ground's height under it (the road edge's), metres; the
    /// export and the preview stand it on the ground they build.
    pub base_m: f64,
    /// Its height, metres.
    pub height_m: f64,
    /// Its crown's width, metres.
    pub width_m: f64,
    /// Its turn about the vertical, radians, so no two trees face the same way.
    pub yaw_rad: f64,
}

/// A wall on a band's side of the road, as distances along the lap and gaps from
/// the road edge, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BandWall {
    /// The stretch of centreline it covers (`to_s` may run past a circuit's lap).
    pub span: WallSpan,
    /// Gap from the road edge to its far face, metres.
    pub far_m: f64,
}

impl BandWall {
    /// Whether the wall covers lap distance `s` on `layout`.
    #[must_use]
    pub fn covers(&self, s: f64, layout: &Layout) -> bool {
        let (from, to) = (self.span.from_s, self.span.to_s);
        (from..=to).contains(&s) || (layout.closed && (from..=to).contains(&(s + layout.length_m)))
    }
}

/// What a band's trees are scattered over and kept clear of.
pub struct ScatterInput<'a> {
    /// The built layout.
    pub layout: &'a Layout,
    /// Everything a tree must keep clear of.
    pub keepout: &'a Keepout,
    /// The walls on the band's side of the road.
    pub walls: &'a [BandWall],
    /// The road edge's height on the band's side at lap distance `s`, metres.
    pub edge_height: &'a dyn Fn(f64) -> f64,
}

/// Where `band` lies on `layout`, whose element ids are `ids`.
///
/// # Errors
/// A [`TreeError`] when the band's values are bad, a station is not on this track,
/// it runs backwards on an open track or it is too short.
pub fn band_span(band: &TreeBand, ids: &[String], layout: &Layout) -> Result<WallSpan, TreeError> {
    band.check()?;
    // Step 1: both ends as distances along the centreline.
    let distance = |station: &Station| {
        station_s(station, ids, layout)
            .ok_or_else(|| TreeError::NoSuchElement(station.element.clone()))
    };
    let (from_s, mut to_s) = (distance(&band.start)?, distance(&band.end)?);
    // Step 2: an end at or before the start runs over the start line of a circuit.
    if to_s <= from_s {
        if !layout.closed {
            return Err(TreeError::Backwards);
        }
        to_s += layout.length_m;
    }
    let span = WallSpan { from_s, to_s };
    if span.length_m() < MIN_WALL_LENGTH_M {
        return Err(TreeError::TooShort(span.length_m()));
    }
    Ok(span)
}

/// How much the ribbon stretches at lap distance `s`, `gap_m` beyond the road edge on
/// the band's side (`sign`): 1 on a straight, more outside a turn, less inside.
fn stretch(layout: &Layout, s: f64, gap_m: f64, sign: f64) -> f64 {
    let sample = layout.track_at(s);
    1.0 - (sample.half_width + gap_m) * sample.curvature * sign
}

/// The band's target tree count and the most its ribbon stretches anywhere.
fn target_and_peak(band: &TreeBand, span: WallSpan, layout: &Layout) -> (usize, f64) {
    let (near, far) = (band.from_road_m, band.from_road_m + band.depth_m);
    let sign = band.side.sign();
    let (mut area_m2, mut peak) = (0.0, MIN_STRETCH);
    let distances = span.distances(AREA_STEP_M);
    for pair in distances.windows(2) {
        // The ribbon's area here is its depth times its stretch at mid-depth.
        let s = on_lap(f64::midpoint(pair[0], pair[1]), layout);
        let mid = stretch(layout, s, f64::midpoint(near, far), sign).max(0.0);
        area_m2 += (pair[1] - pair[0]) * band.depth_m * mid;
        peak = [
            peak,
            stretch(layout, s, near, sign),
            stretch(layout, s, far, sign),
        ]
        .into_iter()
        .fold(f64::MIN, f64::max);
    }
    let wanted = (area_m2 / SQUARE_M_PER_HA * band.density_per_ha).round() as usize;
    (wanted.min(MAX_TREES_PER_BAND), peak)
}

/// Whether a tree `gap_m` beyond the road edge at lap distance `s` is allowed by the
/// band's walls: never on the road side of a wall or within [`WALL_CLEAR_M`] of it,
/// and, with no wall in front, at least the band's unprotected gap from the road.
fn walls_allow(band: &TreeBand, input: &ScatterInput, s: f64, gap_m: f64) -> bool {
    let mut protected = false;
    for wall in input.walls.iter().filter(|w| w.covers(s, input.layout)) {
        if gap_m < wall.far_m + WALL_CLEAR_M {
            return false;
        }
        protected = true;
    }
    protected || gap_m >= band.clear_m
}

/// The trees of `band`, which covers `span` of the layout.
#[must_use]
pub fn scatter_band(band: &TreeBand, span: WallSpan, input: &ScatterInput) -> Vec<Tree> {
    let layout = input.layout;
    let (wanted, peak) = target_and_peak(band, span, layout);
    let mut rng = SeededRng::new(u64::from(band.seed));
    let mut spacing = SpacingGrid::new(band.min_spacing_m);
    let mut trees = Vec::with_capacity(wanted);
    let (near, sign) = (band.from_road_m, band.side.sign());
    for attempt in 0..wanted * ATTEMPTS_PER_TREE {
        if trees.len() >= wanted {
            break;
        }
        // Step 1: every draw for this attempt, so the stream never shifts.
        let draws: [f64; 6] = std::array::from_fn(|_| rng.next_f64());
        let s = on_lap(span.from_s + span.length_m() * draws[0], layout);
        let gap_m = near + band.depth_m * draws[1];
        // Step 2: keep the candidate in proportion to the ribbon's stretch there.
        let here = stretch(layout, s, gap_m, sign);
        if here < MIN_STRETCH || draws[2] * peak > here {
            continue;
        }
        // Step 3: the band's walls, then everything else, then the other trees.
        let sample = layout.track_at(s);
        let at = offset_point(&sample.pose, sign * (sample.half_width + gap_m));
        if !walls_allow(band, input, s, gap_m)
            || input.keepout.blocks(at, s, band.clear_m - ROAD_CLEAR_M)
            || !spacing.is_free(at)
        {
            continue;
        }
        spacing.add(at);
        // Step 4: the tree itself, from the rest of the attempt's draws.
        let species = band.mix.pick(draws[3]);
        let (low, high) = species.height_range_m();
        let height_m = (low + (high - low) * draws[4]) * band.height_scale;
        trees.push(Tree {
            id: tree_id(band.seed, attempt as u64),
            species,
            at,
            base_m: (input.edge_height)(s),
            height_m,
            width_m: height_m * species.width_ratio(),
            yaw_rad: draws[5] * TAU,
        });
    }
    trees
}

/// The trees placed so far, bucketed so a new one checks only its neighbours.
struct SpacingGrid {
    /// Least distance between two trees, metres.
    spacing_m: f64,
    /// Side of a cell, metres: small enough that a cell holds at most one tree.
    cell_m: f64,
    /// The trees in each cell.
    cells: HashMap<(i64, i64), Vec<PlanPoint>>,
}

impl SpacingGrid {
    /// An empty grid for trees at least `spacing_m` apart.
    fn new(spacing_m: f64) -> Self {
        Self {
            spacing_m,
            cell_m: spacing_m / std::f64::consts::SQRT_2,
            cells: HashMap::new(),
        }
    }

    /// The cell holding `p`.
    fn cell(&self, p: PlanPoint) -> (i64, i64) {
        (
            (p.0 / self.cell_m).floor() as i64,
            (p.1 / self.cell_m).floor() as i64,
        )
    }

    /// Whether no tree stands within the spacing of `p`.
    fn is_free(&self, p: PlanPoint) -> bool {
        // Two cells each way cover the spacing, since a cell is spacing / √2 across.
        let (cx, cy) = self.cell(p);
        (cx - 2..=cx + 2).all(|x| {
            (cy - 2..=cy + 2).all(|y| {
                self.cells.get(&(x, y)).is_none_or(|list| {
                    list.iter()
                        .all(|q| (p.0 - q.0).hypot(p.1 - q.1) >= self.spacing_m)
                })
            })
        })
    }

    /// Records a tree at `p`.
    fn add(&mut self, p: PlanPoint) {
        let cell = self.cell(p);
        self.cells.entry(cell).or_default().push(p);
    }
}

#[cfg(test)]
mod tests;
