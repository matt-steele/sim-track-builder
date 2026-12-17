//! The resolved road: the centreline samples the exporter builds its meshes from, and the
//! layout's elements with where each lies on the lap.

use serde_json::{Map, Value, json};

use super::laps::Laps;
use super::numbers::{
    DIRECTION_DIGITS, DISTANCE_DIGITS, POSITION_DIGITS, PROFILE_DIGITS, ZERO_EPSILON, name_of,
    point, round, vec3,
};
use crate::editor::{Editor, kind_of};
use crate::layout::ElementSpec;
use crate::surface::column_u;
use crate::track::{Centreline, Frame};

/// The centreline as the contract's samples, in driving order.
#[must_use]
pub fn samples(road: &Centreline, laps: &Laps) -> Vec<Value> {
    road.frames().iter().map(|f| sample(f, laps)).collect()
}

/// One frame as a sample. The banking and the profile are written only where the road
/// is not flat, so a flat road's samples stay short.
fn sample(frame: &Frame, laps: &Laps) -> Value {
    // Step 1: the fields every sample has.
    let mut out = Map::new();
    out.insert("s".into(), json!(round(frame.distance, DISTANCE_DIGITS)));
    out.insert("p".into(), point(frame.position));
    let direction = |v: crate::math::Vec3| vec3([v.x, v.y, v.z], DIRECTION_DIGITS);
    out.insert("forward".into(), direction(frame.forward));
    out.insert("side".into(), direction(frame.side));
    let width = |m: f64| json!(round(m, POSITION_DIGITS));
    out.insert("halfWidthLeft".into(), width(frame.half_width_left));
    out.insert("halfWidthRight".into(), width(frame.half_width_right));
    out.insert("element".into(), json!(laps.element_at(frame.distance)));
    // Step 2: banking and the cross-section, only when there is some.
    if frame.cross_slope.abs() > ZERO_EPSILON {
        let slope = round(frame.cross_slope, DIRECTION_DIGITS);
        out.insert("crossSlope".into(), json!(slope));
    }
    if !frame.profile.is_flat() {
        out.insert("profile".into(), profile(frame));
    }
    Value::Object(out)
}

/// The frame's profile columns, as `u` (-1 the right edge, +1 the left) and height.
fn profile(frame: &Frame) -> Value {
    let columns = frame.profile.columns();
    let list: Vec<Value> = columns
        .iter()
        .enumerate()
        .map(|(j, h)| {
            json!({
                "u": round(column_u(j), DIRECTION_DIGITS),
                "h": round(*h, PROFILE_DIGITS),
            })
        })
        .collect();
    Value::Array(list)
}

/// The layout's elements with their resolved length and lap range, and the corner names.
#[must_use]
pub fn elements(editor: &Editor, laps: &Laps) -> Vec<Value> {
    let doc = editor.document();
    let ranges = laps.element_ranges();
    doc.track()
        .elements
        .iter()
        .enumerate()
        .zip(ranges)
        .map(|((i, spec), (range, length))| {
            // The fields every element has.
            let mut out = Map::new();
            out.insert("id".into(), json!(doc.ids()[i]));
            out.insert("kind".into(), json!(kind_of(spec).name()));
            out.insert("widthM".into(), json!(spec.width_m()));
            out.insert("lengthM".into(), json!(round(length, DISTANCE_DIGITS)));
            out.insert("sRange".into(), range);
            // A corner also has its turn and its name.
            if let ElementSpec::Corner(corner) = spec {
                out.insert("turnDeg".into(), json!(corner.turn_deg));
                out.insert("direction".into(), name_of(&corner.direction));
            }
            if let Some(name) = doc.corner_name(i) {
                out.insert("name".into(), json!(name));
            }
            Value::Object(out)
        })
        .collect()
}

#[cfg(test)]
mod tests;
