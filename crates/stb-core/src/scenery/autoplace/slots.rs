//! Where each rule wants an item: a distance, a side and which way it faces. A slot is only
//! a wish; fitting (see `fit`) then looks outward from the road edge for the first spot
//! the item may stand on. Slots come in priority order, because a fitted item keeps its
//! ground and later slots must find room round it. Rules follow docs/reference/TRACKSIDE.md.

use super::road::{Corner, RoadView};
use super::rules::{BoardRules, PlacementRules, Rule};
use crate::pit::Side;
use crate::scenery::SeededRng;

/// Which way an item's front faces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    /// Towards the road edge: posts, hoardings, tyre runs, poles and stands.
    Road,
    /// Towards cars driving at it: braking boards.
    Oncoming,
}

/// One item a rule asks for.
#[derive(Debug, Clone, PartialEq)]
pub struct Slot {
    /// The rule that asks for it.
    pub rule: Rule,
    /// Distance along the lap, metres.
    pub s: f64,
    /// The side of the road.
    pub side: Side,
    /// Which way its front faces.
    pub facing: Facing,
    /// What it says, for items with a face (a braking board's distance).
    pub text: Option<String>,
}

impl Slot {
    /// A slot with no text that faces the road.
    fn new(rule: Rule, s: f64, side: Side) -> Self {
        Self {
            rule,
            s,
            side,
            facing: Facing::Road,
            text: None,
        }
    }
}

/// Distances from `start` to `end` (inclusive) every `spacing`; none for spacing <= 0.
#[must_use]
pub fn every(start: f64, end: f64, spacing: f64) -> Vec<f64> {
    if spacing <= 0.0 || end < start {
        return Vec::new();
    }
    let count = ((end - start) / spacing + 1e-9).floor() as usize;
    (0..=count).map(|i| start + i as f64 * spacing).collect()
}

/// The countdown before `corner`, longest first; empty when it gets no boards. Real
/// circuits put boards only where drivers brake hard: a slow corner at the end of a
/// straight long enough for a countdown, never a lone board.
#[must_use]
pub fn board_distances(rule: &BoardRules, corner: &Corner, lap_m: f64) -> Vec<f64> {
    // Step 1: only corners sharp and slow enough to brake for.
    let radius = corner.radius_m(lap_m);
    if corner.turn_deg < rule.min_turn_deg || radius > rule.max_radius_m {
        return Vec::new();
    }
    // Step 2: the boards that fit on the straight, plus the hairpin's short board.
    let mut wanted = rule.distances_m.clone();
    if radius <= rule.hairpin_radius_m {
        wanted.push(rule.hairpin_distance_m);
    }
    wanted.sort_by(|a, b| b.total_cmp(a));
    wanted.dedup();
    let fits: Vec<f64> = wanted
        .into_iter()
        .filter(|d| d + rule.margin_m <= corner.approach_m)
        .collect();
    if fits.len() >= rule.min_boards {
        fits
    } else {
        Vec::new()
    }
}

/// Braking boards before every braking corner, each its distance before the turn-in.
#[must_use]
pub fn board_slots(rules: &PlacementRules, road: &RoadView) -> Vec<Slot> {
    let mut slots = Vec::new();
    for corner in &road.corners {
        for distance in board_distances(&rules.board, corner, road.lap_m) {
            slots.push(Slot {
                rule: Rule::BrakingBoard,
                s: road.wrap(corner.start_s - distance),
                side: corner.outside(),
                facing: Facing::Oncoming,
                text: Some(format!("{distance:.0}")),
            });
        }
    }
    slots
}

/// A phase shift for a spacing: nothing for seed 0, else up to `jitter_share` of the spacing
/// either way, so another seed gives another (equally valid) set.
#[must_use]
pub fn phase(rules: &PlacementRules, spacing_m: f64, seed: u64) -> f64 {
    if seed == 0 {
        return 0.0;
    }
    let share = SeededRng::new(seed).range(-1.0, 1.0);
    share * rules.jitter_share * spacing_m
}

/// Marshal posts every `spacing_m` round the lap, on the outside of the corner ahead; with
/// no corner within `corner_look_m` ahead, posts alternate sides.
#[must_use]
pub fn marshal_slots(rules: &PlacementRules, road: &RoadView, seed: u64) -> Vec<Slot> {
    let rule = &rules.marshal;
    let length = if road.closed {
        road.lap_m
    } else {
        road.gap(0.0, road.stations.last().map_or(0.0, |st| st.s))
    };
    let first = rule.spacing_m / 2.0 + phase(rules, rule.spacing_m, seed);
    let mut slots = Vec::new();
    for (index, offset) in every(first, length, rule.spacing_m).into_iter().enumerate() {
        let s = road.wrap(road.start_s + offset);
        // The nearest real corner ahead decides the side.
        let ahead = road
            .corners
            .iter()
            .filter(|c| c.turn_deg >= rules.kink_deg)
            .map(|c| (road.gap(s, c.start_s), c))
            .filter(|(gap, _)| (0.0..=rule.corner_look_m).contains(gap))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let side = ahead.map_or(
            if index % 2 == 0 {
                Side::Left
            } else {
                Side::Right
            },
            |(_, corner)| corner.outside(),
        );
        slots.push(Slot::new(Rule::MarshalPost, s, side));
    }
    slots
}

/// Grandstand modules centred on the start line, on the main straight, opposite the pit lane
/// so spectators look across the track at the pits.
#[must_use]
pub fn grandstand_slots(rules: &PlacementRules, road: &RoadView) -> Vec<Slot> {
    let rule = &rules.grandstand;
    let pitch = rule.width_m + rule.gap_m;
    let middle = (rule.count as f64 - 1.0) / 2.0;
    (0..rule.count)
        .map(|i| road.wrap(road.start_s + (i as f64 - middle) * pitch))
        .filter(|s| road.on_main(*s))
        .map(|s| Slot::new(Rule::Grandstand, s, road.pit_side.opposite()))
        .collect()
}

/// Light poles every `spacing_m` along the main straight, on the pit side.
#[must_use]
pub fn pole_slots(rules: &PlacementRules, road: &RoadView, seed: u64) -> Vec<Slot> {
    let rule = &rules.pole;
    let length = road.gap(road.main.0, road.main.1);
    let first = rule.spacing_m / 2.0 + phase(rules, rule.spacing_m, seed);
    every(first.max(0.0), length, rule.spacing_m)
        .into_iter()
        .map(|o| Slot::new(Rule::LightPole, road.wrap(road.main.0 + o), road.pit_side))
        .collect()
}

/// A tyre run on the outside at the entry of every fast corner with a long enough approach.
#[must_use]
pub fn tecpro_slots(rules: &PlacementRules, road: &RoadView) -> Vec<Slot> {
    let rule = &rules.tecpro;
    road.corners
        .iter()
        .filter(|c| c.turn_deg >= rule.min_turn_deg && c.approach_m >= rule.min_approach_m)
        .map(|c| Slot::new(Rule::Tecpro, c.start_s, c.outside()))
        .collect()
}

/// Hoardings round the outside of every corner turning `min_turn_deg` or more, from its middle.
#[must_use]
pub fn hoarding_slots(rules: &PlacementRules, road: &RoadView) -> Vec<Slot> {
    let rule = &rules.hoarding;
    let mut slots = Vec::new();
    for corner in road
        .corners
        .iter()
        .filter(|c| c.turn_deg >= rule.min_turn_deg)
    {
        let middle = corner.start_s + road.gap(corner.start_s, corner.end_s) / 2.0;
        for index in 0..rule.count {
            let s = road.wrap(middle + index as f64 * rule.spacing_m);
            slots.push(Slot::new(Rule::Hoarding, s, corner.outside()));
        }
    }
    slots
}

/// Every rule's slots in priority order (boards first: drivers brake by them). The start
/// gantry and the cones are not slots: the gantry spans the road and cones follow their post.
#[must_use]
pub fn all_slots(rules: &PlacementRules, road: &RoadView, seed: u64) -> Vec<Slot> {
    let mut slots = board_slots(rules, road);
    slots.extend(marshal_slots(rules, road, seed));
    slots.extend(grandstand_slots(rules, road));
    slots.extend(tecpro_slots(rules, road));
    slots.extend(hoarding_slots(rules, road));
    slots.extend(pole_slots(rules, road, seed));
    slots
}

#[cfg(test)]
mod tests;
