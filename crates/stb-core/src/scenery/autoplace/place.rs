//! Placing every item the rules ask for, in priority order. The start gantry goes first;
//! then each slot (see `slots`) is fitted in turn, and a fitted item's footprint joins the
//! obstacles so later items keep clear of it. Cones stand beside each marshal post that
//! found a spot. A slot with no allowed spot within the search distance is counted as
//! skipped, never forced onto the track. The same inputs and seed give the same result.

use std::collections::BTreeMap;

use super::fit::{Ask, PlacementSite, Rect, fit_along, fit_at};
use super::road::RoadView;
use super::rules::{PlacementRules, Rule};
use super::slots::{Facing, Slot, all_slots};
use super::vec2::{Point, add, left_of, scale};
use crate::pit::Side;
use crate::scenery::DecorCategory;

/// One item Auto-place made, before it gets an id.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    /// The rule that made it.
    pub rule: Rule,
    /// Its centre (east, north).
    pub centre: Point,
    /// The unit vector its front faces.
    pub front: Point,
    /// Length along its front, metres.
    pub width_m: f64,
    /// Depth front to back, metres.
    pub depth_m: f64,
    /// Height, metres.
    pub height_m: f64,
    /// What a sign says.
    pub text: Option<String>,
}

/// Everything placed, and per rule how many slots found no spot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Placement {
    /// The items in the order they were placed.
    pub items: Vec<Placed>,
    /// Slots that found no allowed spot, per rule.
    pub skipped: BTreeMap<Rule, usize>,
}

/// The placing in progress: obstacles grow as items are fitted.
struct Placer<'a> {
    /// The rules.
    rules: &'a PlacementRules,
    /// The road.
    road: &'a RoadView,
    /// What the ground allows.
    site: &'a dyn PlacementSite,
    /// Footprints of everything standing: kept items first, then each item placed.
    obstacles: Vec<Rect>,
    /// The result so far.
    out: Placement,
}

impl Placer<'_> {
    /// The footprint size of `rule`'s item: the kind's default, with the rule's own widths.
    fn size(&self, rule: Rule) -> (f64, f64, f64) {
        let d = rule.kind().default_size();
        let width = match rule {
            Rule::Grandstand => self.rules.grandstand.width_m,
            Rule::Hoarding => self.rules.hoarding.width_m,
            _ => d.width_m,
        };
        (width, d.depth_m, d.height_m)
    }

    /// Records `item` standing there, so later items keep clear of it.
    fn keep(&mut self, item: Placed) {
        self.obstacles.push(Rect {
            centre: item.centre,
            front: item.front,
            width_m: item.width_m,
            depth_m: item.depth_m,
        });
        self.out.items.push(item);
    }

    /// Counts a slot that found no spot.
    fn skip(&mut self, rule: Rule) {
        *self.out.skipped.entry(rule).or_insert(0) += 1;
    }

    /// An item of `rule` at `centre` facing `front`.
    fn item(&self, rule: Rule, centre: Point, front: Point, text: Option<String>) -> Placed {
        let (width_m, depth_m, height_m) = self.size(rule);
        Placed {
            rule,
            centre,
            front,
            width_m,
            depth_m,
            height_m,
            text,
        }
    }

    /// Fits one slot out from its road edge; records it or counts the skip.
    fn slot(&mut self, slot: &Slot) -> Option<Placed> {
        let frame = self.road.frame(slot.s, slot.side);
        let front = match slot.facing {
            Facing::Road => scale(frame.normal, -1.0),
            Facing::Oncoming => scale(frame.forward, -1.0),
        };
        let (width_m, depth_m, _) = self.size(slot.rule);
        let board = slot.rule == Rule::BrakingBoard;
        let ask = Ask {
            frame,
            s: slot.s,
            side: slot.side,
            shape: Rect {
                centre: frame.edge,
                front,
                width_m,
                depth_m,
            },
            verge: board,
            edge_gap_m: if board {
                self.rules.board.edge_gap_m
            } else {
                self.rules.edge_gap_m
            },
        };
        let Some(fitted) = fit_along(&ask, self.site, &self.obstacles, self.rules) else {
            self.skip(slot.rule);
            return None;
        };
        let placed = self.item(slot.rule, fitted.centre, fitted.front, slot.text.clone());
        self.keep(placed.clone());
        Some(placed)
    }

    /// Cones either side of a fitted marshal post, each fitted where it stands.
    fn cones(&mut self, post: &Placed, s: f64) {
        let rule = &self.rules.cone;
        let side = left_of(post.front);
        for index in 0..rule.per_post {
            let sign = if index % 2 == 0 { -1.0 } else { 1.0 };
            let off = rule.offset_m * (1 + index / 2) as f64;
            let centre = add(post.centre, scale(side, sign * off));
            let item = self.item(Rule::Cone, centre, post.front, None);
            let shape = Rect {
                centre,
                front: post.front,
                width_m: item.width_m,
                depth_m: item.depth_m,
            };
            if fit_at(&shape, s, self.site, &self.obstacles, self.rules).is_some() {
                self.keep(item);
            } else {
                self.skip(Rule::Cone);
            }
        }
    }

    /// The start gantry: across the road at the start line, its legs outside both edges.
    fn gantry(&mut self) {
        let road = self.road;
        let rule = &self.rules.gantry;
        let width = road.width(road.start_s) + 2.0 * rule.leg_gap_m;
        let frame = road.frame(road.start_s, Side::Left);
        let mut item = self.item(Rule::Gantry, road.middle(road.start_s), frame.forward, None);
        item.width_m = width;
        // Both legs must stand on ground the site allows, and the span must be one a gantry can make.
        let reach = scale(left_of(frame.forward), width / 2.0);
        let legs = [
            add(item.centre, reach),
            add(item.centre, scale(reach, -1.0)),
        ];
        let blocked = legs
            .iter()
            .any(|p| self.site.blocked(*p, road.start_s, true));
        if width > rule.max_width_m || blocked {
            self.skip(Rule::Gantry);
            return;
        }
        self.keep(item);
    }
}

/// Every item the rules ask for in `categories` that fits on `site`.
///
/// `kept` are the footprints of items that stay (hand-placed, locked, or in a category not
/// being placed), which new items keep clear of. `seed` 0 gives the rules' canonical
/// positions; another seed shifts the spacings' phase.
#[must_use]
pub fn place_all(
    rules: &PlacementRules,
    road: &RoadView,
    site: &dyn PlacementSite,
    kept: &[Rect],
    categories: &[DecorCategory],
    seed: u64,
) -> Placement {
    let wanted = |rule: Rule| categories.contains(&rule.category());
    let mut placer = Placer {
        rules,
        road,
        site,
        obstacles: kept.to_vec(),
        out: Placement::default(),
    };
    // Step 1: the gantry over the start line.
    if wanted(Rule::Gantry) {
        placer.gantry();
    }
    // Step 2: every slot in priority order, with cones beside each marshal post.
    for slot in all_slots(rules, road, seed)
        .iter()
        .filter(|s| wanted(s.rule))
    {
        if let (Some(post), Rule::MarshalPost) = (placer.slot(slot), slot.rule) {
            placer.cones(&post, slot.s);
        }
    }
    placer.out
}

#[cfg(test)]
pub(super) mod tests;
