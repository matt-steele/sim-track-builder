//! Tracing a circuit from the background photo (T-147): the user clicks along the road
//! and the clicks become a layout of straights and constant-radius corners.
//!
//! The clicks are joined by a smooth spline and resampled evenly ([`curve`]); the
//! heading along it is cut into straights and corners ([`segment`]); a closed trace
//! starts on its longest straight and is nudged shut by the straights' lengths
//! ([`close`]). Corners may be wider than the radius slider's fast end.

mod close;
mod curve;
mod refine;
mod segment;

use std::fmt;

use super::build::{Layout, LayoutError, MAX_ELEMENTS, build_layout};
use super::defaults::tightness_for_radius;
use super::fit::PlanPoint;
use super::shapes::MAX_TURN_DEG;
use super::spec::{
    ApexType, CornerSpec, ElementSpec, Pose, StraightSpec, TrackSpec, TurnDirection,
};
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
/// [`TraceError::BadPoint`], [`TraceError::TooManyPoints`] or [`TraceError::TooFewPoints`].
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
    Ok(kept)
}

/// The element(s) for one piece: a straight, or a corner split into equal parts when it
/// turns more than one corner may.
fn piece_elements(piece: &Piece, width_m: f64) -> Vec<ElementSpec> {
    if piece.is_straight() {
        return vec![ElementSpec::Straight(StraightSpec {
            width_m,
            length_m: Some(piece.length_m),
        })];
    }
    let turn_deg = piece.turn_rad.abs().to_degrees();
    let parts = (turn_deg / MAX_TURN_DEG).ceil().max(1.0);
    let corner = CornerSpec {
        width_m,
        direction: if piece.turn_rad > 0.0 {
            TurnDirection::Left
        } else {
            TurnDirection::Right
        },
        tightness: tightness_for_radius(width_m, piece.radius_m()),
        turn_deg: turn_deg / parts,
        radius_change: 0.0,
        width_change: 0.0,
        apex_type: ApexType::Single,
    };
    vec![ElementSpec::Corner(corner); parts as usize]
}

/// The shortest distance from `point` to any of the layout's samples, metres.
fn distance_to_layout(layout: &Layout, point: PlanPoint) -> f64 {
    layout
        .samples
        .iter()
        .map(|s| distance(point, (s.pose.x, s.pose.y)))
        .fold(f64::INFINITY, f64::min)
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
    let path = curve::trace_path(&clicks, closed, PATH_STEP_M);
    let mut pieces = segment::segment(&path, &RULES);
    if closed {
        pieces = close::start_on_longest_straight(&pieces, &RULES);
        close::balance_turns(&mut pieces);
    }
    segment::chain_headings(&mut pieces);
    // Step 2: the pieces' lengths and the start fitted to the whole path.
    let (x, y) = refine::refine(&path, &mut pieces, closed);
    // Step 3: the pieces as elements, from the fitted start.
    let elements: Vec<ElementSpec> = pieces
        .iter()
        .flat_map(|p| piece_elements(p, width_m))
        .collect();
    if elements.len() > MAX_ELEMENTS {
        return Err(TraceError::Layout(LayoutError::BadElementCount(
            elements.len(),
        )));
    }
    let mut track = TrackSpec {
        elements,
        start: Some(Pose {
            x,
            y,
            heading: pieces[0].heading_rad,
        }),
        rotation_rad: None,
        closed,
    };
    // Step 4: a closed trace's last small gap is shut by its straights.
    if closed {
        close::close_gap(&mut track).map_err(TraceError::Layout)?;
    }
    // Step 5: how far the clicks are from the result.
    let layout = build_layout(&track).map_err(TraceError::Layout)?;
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
