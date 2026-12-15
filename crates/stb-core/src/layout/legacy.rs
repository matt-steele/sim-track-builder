//! Opening files that still hold a chicane (U-37).
//!
//! The editor no longer has a chicane element: any chicane can be built from straights and
//! corners, which is the better workflow when recreating a real track. Saves written before
//! that (and the web app's) may still contain `{"kind": "chicane"}` elements, so on load each
//! one is replaced by the elements that draw the same road: a corner, a straight link (only
//! when the old chicane had one) and a corner turning the other way. Every place anchored to
//! the chicane (elevation points, kerbs, walls, sector lines, drivable areas, the pit lane's
//! attachments) is handed to the part that now holds it, so nothing moves on the road.
//!
//! The conversion works on the save's JSON, before it is read into typed elements, so the
//! typed model never has to know a chicane existed.

use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::Value;

use super::defaults::{MIN_ELEMENT_LENGTH_M, MIN_STRAIGHT_LENGTH_M, between, mix};
use super::spec::{ApexType, CornerSpec, ElementSpec, StraightSpec, TurnDirection};
use super::table::clamp_width;

/// The `kind` a chicane element is saved with.
const CHICANE_KIND: &str = "chicane";
/// Where a save keeps the main track's elements.
const TRACK_ELEMENTS: &str = "/track/elements";
/// Where a save keeps the pit lane body's elements.
const PIT_ELEMENTS: &str = "/pitLane/elements";
/// Prefix of main-track element ids (`e1`, `e2`, ...).
const TRACK_ID_PREFIX: &str = "e";
/// Prefix of pit body element ids (`p1`, `p2`, ...).
const PIT_ID_PREFIX: &str = "p";
/// Save key of a place's element id.
const STATION_ELEMENT: &str = "element";
/// Save key of a place's fraction along its element.
const STATION_FRACTION: &str = "fraction";
/// A chicane's centreline radius is at least this many half widths (as its length limit was).
const MIN_RADIUS_IN_HALF_WIDTHS: f64 = 1.5;
/// Chicane restriction used when a value is not a number: medium.
const DEFAULT_RESTRICTION: f64 = 0.5;

/// Order of a chicane's two corners (TRK-5), as saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
enum Direction {
    /// Left first, then right.
    #[serde(rename = "left-right")]
    LeftRight,
    /// Right first, then left.
    #[serde(rename = "right-left")]
    RightLeft,
}

/// A chicane as it was saved.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyChicane {
    /// Track width, metres.
    width_m: f64,
    /// Length, metres; `None` used the default.
    #[serde(default)]
    length_m: Option<f64>,
    /// Order of the two corners.
    direction: Direction,
    /// 0 open, 0.5 medium, 1 tight.
    restriction: f64,
}

/// One chicane layout in track widths.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ChicaneRule {
    /// Turn of each corner, degrees.
    turn_deg: f64,
    /// Radius of each corner, in track widths.
    radius_widths: f64,
    /// Straight link between the corners, in track widths.
    link_widths: f64,
}

/// Chicane layouts at the open, medium and tight slider points (TRK-5).
const CHICANE_ANCHORS: [ChicaneRule; 3] = [
    ChicaneRule {
        turn_deg: 25.0,
        radius_widths: 4.5,
        link_widths: 0.0,
    },
    ChicaneRule {
        turn_deg: 45.0,
        radius_widths: 2.4,
        link_widths: 0.0,
    },
    ChicaneRule {
        turn_deg: 65.0,
        radius_widths: 1.5,
        link_widths: 0.63,
    },
];

/// The chicane layout at any restriction, blended between the anchors.
fn chicane_rule(restriction: f64) -> ChicaneRule {
    let (from, to, f) = between(&CHICANE_ANCHORS, restriction, DEFAULT_RESTRICTION);
    ChicaneRule {
        turn_deg: mix(from.turn_deg, to.turn_deg, f),
        radius_widths: mix(from.radius_widths, to.radius_widths, f),
        link_widths: mix(from.link_widths, to.link_widths, f),
    }
}

/// The elements a chicane becomes, each with the share of the chicane's length it covers.
fn convert(chicane: &LegacyChicane) -> Vec<(ElementSpec, f64)> {
    // Step 1: how the chicane's length was shared between its arcs and link.
    let rule = chicane_rule(chicane.restriction);
    let width = chicane.width_m;
    let lobe_turn = rule.turn_deg.to_radians();
    let arc = rule.radius_widths * lobe_turn;
    let default_length = ((2.0 * arc + rule.link_widths) * width).max(MIN_ELEMENT_LENGTH_M);
    let length = chicane
        .length_m
        .filter(|l| l.is_finite())
        .unwrap_or(default_length);
    let lobe_fraction = arc / (2.0 * arc + rule.link_widths);
    // Step 2: each corner's radius follows from its share of the length; a squeezed
    // chicane never gets tighter than the old length limit allowed.
    let min_radius = MIN_RADIUS_IN_HALF_WIDTHS * clamp_width(width) / 2.0;
    let radius = (lobe_fraction * length / lobe_turn).max(min_radius);
    let lobe_m = radius * lobe_turn;
    let link_m = length - 2.0 * lobe_m;
    // Step 3: a corner, the link when it is long enough to be a straight, the opposite corner.
    let corner = |direction| {
        ElementSpec::Corner(CornerSpec {
            width_m: width,
            direction,
            tightness: super::defaults::tightness_for_radius(width, radius),
            turn_deg: rule.turn_deg,
            radius_change: 0.0,
            width_change: 0.0,
            apex_type: ApexType::Single,
        })
    };
    let (first, second) = match chicane.direction {
        Direction::LeftRight => (TurnDirection::Left, TurnDirection::Right),
        Direction::RightLeft => (TurnDirection::Right, TurnDirection::Left),
    };
    let mut parts = vec![(corner(first), lobe_m)];
    if link_m >= MIN_STRAIGHT_LENGTH_M {
        let straight = StraightSpec {
            width_m: width,
            length_m: Some(link_m),
        };
        parts.push((ElementSpec::Straight(straight), link_m));
    }
    parts.push((corner(second), lobe_m));
    // Step 4: turn lengths into shares of the whole.
    let total: f64 = parts.iter().map(|(_, m)| m).sum();
    parts
        .into_iter()
        .map(|(element, m)| (element, m / total))
        .collect()
}

/// One part of a converted chicane: the id it was given and the stretch of the old
/// chicane (fractions of its length) it covers.
#[derive(Debug, Clone, PartialEq)]
pub struct ChicanePart {
    /// The part's element id.
    pub id: String,
    /// Where on the old chicane the part starts, 0 to 1.
    pub from: f64,
    /// Where on the old chicane the part ends, 0 to 1.
    pub to: f64,
}

/// What became of one chicane element.
#[derive(Debug, Clone, PartialEq)]
pub struct ChicaneRemap {
    /// The chicane's id.
    pub old_id: String,
    /// The elements that replaced it, in driving order. The first keeps the old id.
    pub parts: Vec<ChicanePart>,
}

impl ChicaneRemap {
    /// The part holding place `fraction` of the old chicane, and the place's fraction along it.
    fn locate(&self, fraction: f64) -> (&str, f64) {
        let last = self.parts.len().saturating_sub(1);
        let index = self
            .parts
            .iter()
            .position(|p| fraction <= p.to)
            .unwrap_or(last);
        let part = &self.parts[index];
        let span = part.to - part.from;
        let within = if span > 0.0 {
            ((fraction - part.from) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (&part.id, within)
    }
}

/// The numbers after `prefix` in every id of `list`, and the ids themselves.
fn used_ids(list: &[Value], prefix: &str) -> (u64, BTreeSet<String>) {
    let ids: BTreeSet<String> = list
        .iter()
        .filter_map(|e| e.get("id").and_then(Value::as_str).map(str::to_owned))
        .collect();
    let max = ids
        .iter()
        .filter_map(|id| id.strip_prefix(prefix)?.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    (max, ids)
}

/// An element's JSON: its id first, then the element's own fields.
fn element_json(id: &str, element: &ElementSpec) -> Value {
    let mut fields = serde_json::Map::new();
    fields.insert("id".to_owned(), Value::String(id.to_owned()));
    if let Ok(Value::Object(rest)) = serde_json::to_value(element) {
        fields.extend(rest);
    }
    Value::Object(fields)
}

/// Replaces every chicane in an element list; returns what became of each.
fn convert_list(list: &mut Vec<Value>, prefix: &str) -> Vec<ChicaneRemap> {
    let (mut next, mut taken) = used_ids(list, prefix);
    let mut remaps = Vec::new();
    let mut out = Vec::with_capacity(list.len());
    for value in list.drain(..) {
        // Step 1: anything that is not a readable chicane stays exactly as it is.
        let is_chicane = value.get("kind").and_then(Value::as_str) == Some(CHICANE_KIND);
        let chicane = is_chicane
            .then(|| serde_json::from_value::<LegacyChicane>(value.clone()).ok())
            .flatten();
        let Some(chicane) = chicane else {
            out.push(value);
            continue;
        };
        // Step 2: the first part keeps the chicane's id, the rest get fresh numbered ids.
        let old_id = value
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let mut remap = ChicaneRemap {
            old_id: old_id.clone(),
            parts: Vec::new(),
        };
        let mut start = 0.0;
        for (i, (element, share)) in convert(&chicane).into_iter().enumerate() {
            let id = if i == 0 && !old_id.is_empty() {
                old_id.clone()
            } else {
                loop {
                    next += 1;
                    let candidate = format!("{prefix}{next}");
                    if taken.insert(candidate.clone()) {
                        break candidate;
                    }
                }
            };
            out.push(element_json(&id, &element));
            remap.parts.push(ChicanePart {
                id,
                from: start,
                to: start + share,
            });
            start += share;
        }
        remaps.push(remap);
    }
    *list = out;
    remaps
}

/// Hands every place in `value` that sits on a converted chicane to the part holding it.
fn remap_places(value: &mut Value, remaps: &[ChicaneRemap]) {
    match value {
        Value::Object(fields) => {
            // A place is an object with an element id and a fraction along it.
            let fraction = fields.get(STATION_FRACTION).and_then(Value::as_f64);
            let remap = fields
                .get(STATION_ELEMENT)
                .and_then(Value::as_str)
                .and_then(|id| remaps.iter().find(|r| r.old_id == id));
            if let (Some(remap), Some(fraction)) = (remap, fraction) {
                let (id, within) = remap.locate(fraction);
                let (id, within) = (id.to_owned(), within);
                fields.insert(STATION_ELEMENT.to_owned(), Value::String(id));
                fields.insert(STATION_FRACTION.to_owned(), Value::from(within));
            }
            fields.values_mut().for_each(|v| remap_places(v, remaps));
        }
        Value::Array(items) => items.iter_mut().for_each(|v| remap_places(v, remaps)),
        _ => {}
    }
}

/// Replaces every chicane in a save (the JSON of a `.stbtrack` scenario) with the straights
/// and corners that draw the same road, in the main track and in the pit lane body, and moves
/// every place anchored to a main-track chicane onto the part that holds it. A save with no
/// chicane is left untouched. Returns what became of each main-track chicane.
pub fn migrate_chicanes(save: &mut Value) -> Vec<ChicaneRemap> {
    // Step 1: the pit lane body's chicanes become elements; nothing is anchored to them.
    if let Some(list) = save.pointer_mut(PIT_ELEMENTS).and_then(Value::as_array_mut) {
        convert_list(list, PIT_ID_PREFIX);
    }
    // Step 2: the main track's, remembering where each part sits on the old chicane.
    let remaps = save
        .pointer_mut(TRACK_ELEMENTS)
        .and_then(Value::as_array_mut)
        .map(|list| convert_list(list, TRACK_ID_PREFIX))
        .unwrap_or_default();
    // Step 3: everything else in the save that points at one follows its part.
    if let (false, Some(fields)) = (remaps.is_empty(), save.as_object_mut()) {
        for (_, value) in fields.iter_mut().filter(|(k, _)| *k != "track") {
            remap_places(value, &remaps);
        }
    }
    remaps
}

#[cfg(test)]
mod tests;
