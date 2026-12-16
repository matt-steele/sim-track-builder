//! A pit lane body that runs beside a stretch of the main track at a fixed distance
//! (T-154): each straight piece of the stretch becomes a straight, and each bend a
//! corner of the radius that keeps the lane parallel to the road.

use super::super::build::wrap_angle;
use super::super::place::track_at_wrapped;
use super::super::spec::Side;
use crate::layout::{
    ApexType, CornerSpec, ElementSpec, Layout, MIN_STRAIGHT_LENGTH_M, StraightSpec, TurnDirection,
    corner_radius_range, effective_length_m, tightness_for_radius,
};

/// A piece of track turning less than this counts as straight, radians.
const STRAIGHT_TURN_RAD: f64 = 1e-4;

/// The places in `(from_s, to_s)` where a main-track element starts, in order. The
/// distances may run past the lap's end on a closed circuit (or start before 0), so
/// every lap the stretch touches is searched.
fn element_cuts(track: &Layout, (from_s, to_s): (f64, f64)) -> Vec<f64> {
    // Step 1: which laps the stretch touches (only the one on an open layout).
    let lap = track.length_m;
    let laps = if track.closed && lap > 0.0 {
        (from_s / lap).floor() as i64..=(to_s / lap).floor() as i64
    } else {
        0..=0
    };
    // Step 2: every element start on those laps that lies strictly inside the stretch.
    laps.flat_map(|k| track.element_starts.iter().map(move |s| s + k as f64 * lap))
        .filter(|s| *s > from_s && *s < to_s)
        .collect()
}

/// A straight of `length_m` at `width_m`.
fn straight(width_m: f64, length_m: f64) -> ElementSpec {
    ElementSpec::Straight(StraightSpec {
        width_m,
        length_m: Some(length_m),
    })
}

/// The lane's elements beside one piece of road `length_m` long that turns `turn_rad`
/// (positive left), with the lane's centre `offset_m` from the road's centre on `side`.
///
/// A bend becomes a corner of the road's radius less the offset (on the inside) or
/// plus it (outside). A corner cannot always have that radius (its slider has a widest
/// end, and it is never shorter than [`MIN_ELEMENT_LENGTH_M`](crate::layout::MIN_ELEMENT_LENGTH_M)), so the corner as built
/// sits between two straights that put it on the same tangents: longer ones when it
/// is tighter than wanted, negative ones (taken off its neighbours when joined) when
/// it is wider. That is within centimetres for the gentle kinks a pit straight has.
fn piece(
    length_m: f64,
    turn_rad: f64,
    side: Side,
    offset_m: f64,
    width_m: f64,
) -> Vec<ElementSpec> {
    // Step 1: a piece with no turn is a straight.
    let turn = turn_rad.abs();
    if turn < STRAIGHT_TURN_RAD {
        return vec![straight(width_m, length_m)];
    }
    // Step 2: the radius wanted, and the corner nearest it that a lane this wide can have.
    let inside = (turn_rad > 0.0) == (side == Side::Left);
    let wanted = length_m / turn + if inside { -offset_m } else { offset_m };
    let (tightest, widest) = corner_radius_range(width_m);
    let corner = ElementSpec::Corner(CornerSpec {
        width_m,
        direction: if turn_rad > 0.0 {
            TurnDirection::Left
        } else {
            TurnDirection::Right
        },
        tightness: tightness_for_radius(width_m, wanted.clamp(tightest, widest)),
        turn_deg: turn.to_degrees(),
        radius_change: 0.0,
        width_change: 0.0,
        apex_type: ApexType::Single,
    });
    // Step 3: the straights either side that make up the difference to the radius it is built at.
    let built = effective_length_m(&corner) / turn;
    let lead = (wanted - built) * (turn / 2.0).tan();
    vec![straight(width_m, lead), corner, straight(width_m, lead)]
}

/// `elements` with neighbouring straights joined (a negative one shortens the other)
/// and straights too short to set left out.
fn joined(elements: Vec<ElementSpec>) -> Vec<ElementSpec> {
    let mut out: Vec<ElementSpec> = Vec::with_capacity(elements.len());
    for element in elements {
        match (out.last_mut(), &element) {
            // Two straights in a row become one.
            (Some(ElementSpec::Straight(last)), ElementSpec::Straight(next)) => {
                last.length_m = Some(last.length_m.unwrap_or(0.0) + next.length_m.unwrap_or(0.0));
            }
            _ => out.push(element),
        }
    }
    out.retain(|e| match e {
        ElementSpec::Straight(s) => s.length_m.unwrap_or(0.0) >= MIN_STRAIGHT_LENGTH_M,
        ElementSpec::Corner(_) => true,
    });
    out
}

/// The body elements of a lane `width_m` wide whose centre runs `offset_m` from the
/// main road's centre on `side`, from `from_s` to `to_s` along the road (distances may
/// run past the lap's end on a closed circuit). The first element starts heading along the road.
#[must_use]
pub fn mirrored(
    track: &Layout,
    (from_s, to_s): (f64, f64),
    side: Side,
    offset_m: f64,
    width_m: f64,
) -> Vec<ElementSpec> {
    // Step 1: cut the stretch where main-track elements start, so each piece is one shape.
    let mut stops = vec![from_s];
    stops.extend(element_cuts(track, (from_s, to_s)));
    stops.push(to_s);
    // Step 2: each piece's turn, read from the road's headings at its ends.
    let heading = |s: f64| track_at_wrapped(track, s).pose.heading;
    let pieces = stops.windows(2).flat_map(|w| {
        let turn = wrap_angle(heading(w[1]) - heading(w[0]));
        piece(w[1] - w[0], turn, side, offset_m, width_m)
    });
    joined(pieces.collect())
}

#[cfg(test)]
mod tests;
