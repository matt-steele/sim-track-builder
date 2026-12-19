//! What running Auto-place would change, worked out before anything is changed so the
//! editor can show the counts (kept, replaced, added) and the person can cancel. Only items
//! Auto-place made that nothing has touched since (`origin` auto, unlocked) in the chosen
//! categories are replaced; everything else is kept and new items keep clear of it.

use std::collections::BTreeMap;

use super::fit::{PlacementSite, Rect};
use super::place::{Placed, place_all};
use super::road::RoadView;
use super::rules::{PlacementRules, Rule};
use super::vec2::Point;
use crate::scenery::{DecorCategory, DecorOrigin, SignFace, Structure};

/// What an Auto-place run would do.
#[derive(Debug, Clone, PartialEq)]
pub struct AutoPlacePlan {
    /// Ids of the existing items it would remove (made by Auto-place, untouched).
    pub replace: Vec<String>,
    /// The new items it would add, with empty ids (the document gives each one).
    pub add: Vec<Structure>,
    /// How many existing items in the chosen categories it leaves alone.
    pub kept: usize,
    /// Per rule, how many slots found no allowed spot.
    pub skipped: BTreeMap<Rule, usize>,
}

/// The footprint an item occupies in the plan view (east, north).
#[must_use]
pub fn footprint_of(s: &Structure) -> Rect {
    let turn = s.rotation_deg.to_radians();
    Rect {
        centre: (s.x, -s.z),
        front: (turn.sin(), turn.cos()),
        width_m: s.width_m,
        depth_m: s.depth_m,
    }
}

/// Whether Auto-place may remove `item` when running for `categories`.
#[must_use]
pub fn replaceable(item: &Structure, categories: &[DecorCategory]) -> bool {
    item.origin == DecorOrigin::Auto && !item.locked && categories.contains(&item.kind.category())
}

/// The new item for what the rules placed, with an empty id.
#[must_use]
pub fn structure_of(placed: &Placed) -> Structure {
    let (x, y): Point = placed.centre;
    let mut item = Structure::new("", placed.rule.kind(), x, -y);
    // The front faces (sin turn, cos turn) in the plan, so the turn is its bearing.
    item.rotation_deg = placed
        .front
        .0
        .atan2(placed.front.1)
        .to_degrees()
        .rem_euclid(360.0);
    (item.width_m, item.depth_m, item.height_m) = (placed.width_m, placed.depth_m, placed.height_m);
    item.origin = DecorOrigin::Auto;
    if let (Some(text), Some(face)) = (&placed.text, item.face.as_mut()) {
        face.text.clone_from(text);
    }
    item
}

/// Runs the rules for `categories` over `existing` and says what would change, adding at
/// most `room` items (the track's limit less what stays).
#[must_use]
pub fn make_plan(
    rules: &PlacementRules,
    road: &RoadView,
    site: &dyn PlacementSite,
    existing: &[Structure],
    categories: &[DecorCategory],
    (seed, limit): (u64, usize),
) -> AutoPlacePlan {
    // Step 1: split the items into those Auto-place may replace and those that stay.
    let (replace, stay): (Vec<_>, Vec<_>) = existing
        .iter()
        .partition(|item| replaceable(item, categories));
    // Step 2: place new items clear of everything that stays.
    let kept: Vec<Rect> = stay.iter().map(|item| footprint_of(item)).collect();
    let placement = place_all(rules, road, site, &kept, categories, seed);
    // Step 3: add as many as the track has room for, in placement order.
    let room = limit.saturating_sub(stay.len());
    let add = placement
        .items
        .iter()
        .take(room)
        .map(structure_of)
        .collect();
    AutoPlacePlan {
        replace: replace.iter().map(|item| item.id.clone()).collect(),
        add,
        kept: stay
            .iter()
            .filter(|item| categories.contains(&item.kind.category()))
            .count(),
        skipped: placement.skipped,
    }
}

/// (kept, replaced, added) for the confirmation.
#[must_use]
pub fn plan_counts(plan: &AutoPlacePlan) -> (usize, usize, usize) {
    (plan.kept, plan.replace.len(), plan.add.len())
}

/// A sign face's text with the face's other fields left alone (kept for the tests' sake).
#[must_use]
pub fn face_text(item: &Structure) -> Option<&str> {
    item.face.as_ref().map(|f: &SignFace| f.text.as_str())
}

#[cfg(test)]
mod tests;
