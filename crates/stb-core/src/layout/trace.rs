//! Tracing a circuit from the background photo (T-147): the user clicks along the road
//! and the clicks become a layout of straights and constant-radius corners.
//!
//! The clicks are joined by a smooth spline and resampled evenly ([`curve`]); the
//! heading along it is cut into straights and corners ([`segment`]); a closed trace
//! starts on its longest straight and is nudged shut by the straights' lengths
//! ([`close`]). Corners may be wider than the radius slider's fast end.

mod close;
mod curve;
mod elements;
mod refine;
mod segment;

use std::fmt;

use super::build::{Layout, LayoutError, MAX_ELEMENTS, build_layout};
use super::check::MAX_LAYOUT_LENGTH_M;
use super::fit::PlanPoint;
use super::spec::{Pose, TrackSpec};
use curve::distance;
use segment::{Piece, SegmentRules};

/// Fewest distinct clicks a trace is fitted from.
pub const MIN_TRACE_POINTS: usize = 3;
/// Most clicks a trace may have, which bounds the work and memory a fit takes.
pub const MAX_TRACE_POINTS: usize = 2000;
/// A click closer than this to the one before adds nothing and is dropped, metres.
pub const MIN_CLICK_SPACING_M: f64 = 1.0;
/// Spacing of the even path the clicks are resampled to, metres.
const PATH_STEP_M: f64 = 1.0;
/// When the clicks are this close together or closer (their median spacing), metres,
/// they are dense enough for their small errors to make the spline wobble ...
const DENSE_CLICKS_M: f64 = 8.0;
/// ... so runs of them closer than this are averaged before the spline, metres. Sparser
/// clicks are used as they are, so a careful trace keeps every corner it marked.
const MIN_SPLINE_SPACING_M: f64 = 12.0;
/// A trace may be at most this much longer than the longest layout, since the fitted
/// layout comes out a little shorter than the clicked polyline's corners cut.
const LENGTH_ALLOWANCE: f64 = 1.1;
/// A closed trace's clicks must spread at least this far across their narrowest
/// direction (one standard deviation), metres, to be read as going round a circuit.
const MIN_LOOP_SPREAD_M: f64 = 5.0;
/// How the traced heading is read as straights and corners. The run penalty allows for
/// clicks a couple of metres off the road's centre.
const RULES: SegmentRules = SegmentRules {
    run_penalty: 0.006,
    min_run_points: 4,
    min_corner_turn_rad: 0.035,
    merge_radius_ratio: 1.35,
    min_straight_m: 8.0,
};

/// Why a trace could not be fitted.
#[derive(Debug, Clone, PartialEq)]
pub enum TraceError {
    /// Fewer distinct clicks than [`MIN_TRACE_POINTS`]; holds how many there were.
    TooFewPoints(usize),
    /// More clicks than [`MAX_TRACE_POINTS`]; holds how many there were.
    TooManyPoints(usize),
    /// A click is not a usable number.
    BadPoint(usize),
    /// The clicks run further than a layout may be; holds their length, metres.
    TooLong(f64),
    /// The fit needs more elements than a layout may have; holds how many.
    TooManyElements(usize),
    /// A closed trace does not go round: its clicks lie along one line.
    NotALoop,
    /// The fitted layout would not build.
    Layout(LayoutError),
}

impl fmt::Display for TraceError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewPoints(n) => write!(
                f,
                "click at least {MIN_TRACE_POINTS} points along the road ({n} so far)"
            ),
            Self::TooManyPoints(n) => {
                write!(
                    f,
                    "a trace takes at most {MAX_TRACE_POINTS} points, not {n}"
                )
            }
            Self::BadPoint(i) => write!(f, "point {} is not a usable position", i + 1),
            Self::TooLong(m) => write!(
                f,
                "the points run {m:.0} m, longer than a track may be ({MAX_LAYOUT_LENGTH_M:.0} m); check the photo's scale"
            ),
            Self::TooManyElements(n) => write!(
                f,
                "the trace needs {n} elements, more than a track may have ({MAX_ELEMENTS}); click more smoothly or trace part of it"
            ),
            Self::NotALoop => write!(
                f,
                "the points do not go round a circuit; click all the way round, or turn off Closed circuit"
            ),
            Self::Layout(e) => write!(f, "the fitted layout does not build: {e}"),
        }
    }
}

/// A fitted layout, and how closely it follows the clicks.
#[derive(Debug, Clone, PartialEq)]
pub struct TraceFit {
    /// The layout: straights and corners from the first click (a closed trace starts on
    /// its longest straight), with no rotation.
    pub track: TrackSpec,
    /// The furthest any click is from the fitted centreline, metres.
    pub max_error_m: f64,
    /// The mean distance of the clicks from the fitted centreline, metres.
    pub mean_error_m: f64,
}

/// The clicks with repeats dropped: each at least [`MIN_CLICK_SPACING_M`] from the one
/// before, and on a closed trace the last also that far from the first.
///
/// # Errors
/// [`TraceError::BadPoint`], [`TraceError::TooManyPoints`], [`TraceError::TooFewPoints`],
/// or [`TraceError::TooLong`] before any memory is sized from the clicks' extent.
fn distinct_clicks(clicks: &[PlanPoint], closed: bool) -> Result<Vec<PlanPoint>, TraceError> {
    // Step 1: every click must be a number, and there must not be too many.
    if let Some(i) = clicks
        .iter()
        .position(|p| !(p.0.is_finite() && p.1.is_finite()))
    {
        return Err(TraceError::BadPoint(i));
    }
    if clicks.len() > MAX_TRACE_POINTS {
        return Err(TraceError::TooManyPoints(clicks.len()));
    }
    // Step 2: drop repeats, including a closing click back on the first.
    let mut kept: Vec<PlanPoint> = Vec::with_capacity(clicks.len());
    for &p in clicks {
        if kept
            .last()
            .is_none_or(|&q| distance(p, q) >= MIN_CLICK_SPACING_M)
        {
            kept.push(p);
        }
    }
    while closed && kept.len() > 1 && distance(kept[0], kept[kept.len() - 1]) < MIN_CLICK_SPACING_M
    {
        kept.pop();
    }
    if kept.len() < MIN_TRACE_POINTS {
        return Err(TraceError::TooFewPoints(kept.len()));
    }
    // Step 3: the path is sized from its length, so too long (or a wrong photo scale) stops here.
    let length = clicked_length(&kept, closed);
    if length.is_nan() || length > MAX_LAYOUT_LENGTH_M * LENGTH_ALLOWANCE {
        return Err(TraceError::TooLong(length));
    }
    Ok(kept)
}

/// The distance from `point` to the layout's centreline, metres (past an open end, to
/// that end).
fn distance_to_layout(layout: &Layout, point: PlanPoint) -> f64 {
    let (s, _) = layout.position_of(point.0, point.1, None);
    let pose = layout.track_at(s).pose;
    distance(point, (pose.x, pose.y))
}

/// How far the clicks spread across their narrowest direction: the standard deviation
/// along the minor axis of their scatter, metres. Near zero when they lie along a line.
fn minor_spread(clicks: &[PlanPoint]) -> f64 {
    // Step 1: the mean and the covariance of the clicks.
    let n = clicks.len() as f64;
    let (mx, my) = clicks
        .iter()
        .fold((0.0, 0.0), |(x, y), p| (x + p.0 / n, y + p.1 / n));
    let (mut xx, mut xy, mut yy) = (0.0, 0.0, 0.0);
    for p in clicks {
        let (dx, dy) = (p.0 - mx, p.1 - my);
        (xx, xy, yy) = (xx + dx * dx / n, xy + dx * dy / n, yy + dy * dy / n);
    }
    // Step 2: the smaller eigenvalue of the 2×2 covariance, never below 0 from rounding.
    let half_trace = f64::midpoint(xx, yy);
    let gap = (((xx - yy) / 2.0).powi(2) + xy * xy).sqrt();
    (half_trace - gap).max(0.0).sqrt()
}

/// The even path through `clicks` (already distinct), averaging dense clicks first.
///
/// # Errors
/// [`TraceError::NotALoop`] for a closed trace along one line, or
/// [`TraceError::TooFewPoints`] when averaging leaves too few.
fn trace_path(clicks: &[PlanPoint], closed: bool) -> Result<curve::Path, TraceError> {
    // Step 1: a lap must go round something.
    if closed && minor_spread(clicks) < MIN_LOOP_SPREAD_M {
        return Err(TraceError::NotALoop);
    }
    // Step 2: dense clicks are averaged in runs, sparse ones kept as they are.
    let thinned = if curve::median_spacing(clicks) <= DENSE_CLICKS_M {
        curve::thin_clicks(clicks, MIN_SPLINE_SPACING_M)
    } else {
        clicks.to_vec()
    };
    if thinned.len() < MIN_TRACE_POINTS {
        return Err(TraceError::TooFewPoints(thinned.len()));
    }
    Ok(curve::trace_path(&thinned, closed, PATH_STEP_M))
}

/// Checks the pieces make no more elements than a layout may have.
///
/// # Errors
/// [`TraceError::TooManyElements`] with how many they would make.
fn check_element_count(pieces: &[Piece]) -> Result<(), TraceError> {
    let count: usize = pieces.iter().map(elements::parts).sum();
    if count > MAX_ELEMENTS {
        return Err(TraceError::TooManyElements(count));
    }
    Ok(())
}

/// The polyline length through the clicks, metres, with the closing span on a loop.
fn clicked_length(clicks: &[PlanPoint], closed: bool) -> f64 {
    let open: f64 = clicks.windows(2).map(|w| distance(w[0], w[1])).sum();
    let closing = if closed {
        distance(clicks[clicks.len() - 1], clicks[0])
    } else {
        0.0
    };
    open + closing
}

/// Fits a layout of straights and corners `width_m` wide to `clicks` (plan metres, in
/// driving order). A `closed` trace becomes a circuit when the fit can be nudged shut;
/// otherwise it is left open for Auto-close.
///
/// # Errors
/// See [`TraceError`].
pub fn fit_trace(clicks: &[PlanPoint], closed: bool, width_m: f64) -> Result<TraceFit, TraceError> {
    // Step 1: the clicks as an even path, cut into pieces.
    let clicks = distinct_clicks(clicks, closed)?;
    let path = trace_path(&clicks, closed)?;
    let mut pieces = segment::segment(&path, &RULES);
    if closed {
        pieces = close::start_on_longest_straight(&pieces, &RULES);
        close::balance_turns(&mut pieces);
    }
    segment::chain_headings(&mut pieces);
    // Step 2: refuse too many elements before the solve, whose work grows with them.
    check_element_count(&pieces)?;
    // Step 3: the pieces' sizes and the start fitted to the whole path, within the sizes
    // the elements can be; if the solve fails the first estimates stand.
    let bounds: Vec<(f64, f64)> = pieces
        .iter()
        .map(|p| elements::size_bounds(p, width_m))
        .collect();
    let (x, y) = refine::refine(&path, &mut pieces, &bounds, closed)
        .unwrap_or(path.points[pieces[0].start % path.points.len()]);
    let mut track = TrackSpec {
        elements: pieces
            .iter()
            .flat_map(|p| elements::piece_elements(p, width_m))
            .collect(),
        start: Some(Pose {
            x,
            y,
            heading: pieces[0].heading_rad,
        }),
        rotation_rad: None,
        closed,
    };
    // Step 4: a closed trace's last small gap is shut by its straights; the track says
    // closed only if it really is.
    if closed {
        close::close_gap(&mut track).map_err(TraceError::Layout)?;
    }
    let layout = build_layout(&track).map_err(TraceError::Layout)?;
    track.closed = layout.closed;
    // Step 5: how far the clicks are from the result.
    let errors: Vec<f64> = clicks
        .iter()
        .map(|&p| distance_to_layout(&layout, p))
        .collect();
    Ok(TraceFit {
        track,
        max_error_m: errors.iter().copied().fold(0.0, f64::max),
        mean_error_m: errors.iter().sum::<f64>() / errors.len() as f64,
    })
}

#[cfg(test)]
mod tests;
