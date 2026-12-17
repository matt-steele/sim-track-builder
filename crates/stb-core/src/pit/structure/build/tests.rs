//! Unit tests for making a bridge's beams.

use super::*;
use crate::pit::Bridge;

/// Frames along +x a metre apart, 10 m wide, raised by a ramp up (frames 5 to 15),
/// a level deck (15 to 25) and a ramp down (25 to 35), 5.5 m at the top.
struct Lane {
    /// The frames.
    frames: Vec<Frame>,
    /// Their raises.
    raises: Vec<f64>,
    /// Which are deck.
    decks: Vec<bool>,
    /// How clear of the road each is.
    clear: Vec<f64>,
}

impl Lane {
    /// The lane.
    fn new() -> Self {
        let raises: Vec<f64> = (0..41)
            .map(|i| match i {
                0..=5 | 35.. => 0.0,
                6..=14 => 5.5 * (f64::from(i) - 5.0) / 10.0,
                15..=25 => 5.5,
                _ => 5.5 * (35.0 - f64::from(i)) / 10.0,
            })
            .collect();
        let frames = raises
            .iter()
            .enumerate()
            .map(|(i, r)| {
                Frame::flat(
                    Vec3::new(i as f64, r + 0.02, 0.0),
                    Vec3::new(1.0, 0.0, 0.0),
                    i as f64,
                    5.0,
                    5.0,
                )
            })
            .collect();
        let decks = (0..41).map(|i| (12..=28).contains(&i)).collect();
        Self {
            frames,
            raises,
            decks,
            clear: vec![3.0; 41],
        }
    }

    /// The lane as the bridges read it.
    fn view(&self) -> StructureLane<'_> {
        StructureLane {
            frames: &self.frames,
            raises: &self.raises,
            decks: &self.decks,
            clear_of_road_m: &self.clear,
        }
    }

    /// The crossing over the deck.
    fn crossing() -> Crossing {
        Crossing {
            end: PitEnd::Exit,
            first: 15,
            last: 25,
            clearance_m: 5.5,
            grade_before: 0,
            grade_after: 40,
        }
    }

    /// The beams of `bridge` over this lane.
    fn beams(&self, bridge: Bridge) -> PitStructure {
        bridge_beams(&self.view(), &[Self::crossing()], &|_| bridge)
    }
}

/// How many beams of `part` there are.
fn count(beams: &PitStructure, part: Part) -> usize {
    beams.iter().filter(|b| b.part == part).count()
}

#[test]
fn the_default_bridge_has_a_slab_two_parapets_and_two_abutments() {
    let beams = Lane::new().beams(Bridge::default());
    assert_eq!(count(&beams, Part::Slab), 1);
    assert_eq!(count(&beams, Part::Parapet), 2);
    assert_eq!(count(&beams, Part::Abutment), 2);
    assert_eq!(count(&beams, Part::Pier), 0);
}

#[test]
fn a_zero_size_leaves_that_part_out() {
    let lane = Lane::new();
    let none = |edit: fn(&mut Bridge)| {
        let mut b = Bridge::default();
        edit(&mut b);
        lane.beams(b)
    };
    assert_eq!(count(&none(|b| b.deck_thickness_m = 0.0), Part::Slab), 0);
    assert_eq!(count(&none(|b| b.parapet_height_m = 0.0), Part::Parapet), 0);
    assert_eq!(count(&none(|b| b.abutment_m = 0.0), Part::Abutment), 0);
}

#[test]
fn the_slab_lies_under_the_road_and_is_as_thick_as_asked() {
    let lane = Lane::new();
    let bridge = Bridge::default();
    let slab = &lane.beams(bridge)[0];
    let f = &lane.frames[20];
    // Sections cover the raised stretch, from the first frame at least half a metre up.
    assert_eq!(slab.sections.len(), 29);
    let s = slab
        .sections
        .iter()
        .find(|s| (s[0].x - f.position.x).abs() < 1e-9)
        .unwrap();
    assert!((s[0].y - (f.position.y - SLAB_TOP_GAP_M)).abs() < 1e-9);
    assert!((s[0].y - s[3].y - bridge.deck_thickness_m).abs() < 1e-9);
    // It reaches a little past each edge.
    assert!((s[0].z.abs() - (5.0 + SLAB_OVERHANG_M)).abs() < 1e-9);
}

#[test]
fn parapets_stand_on_the_road_edge_with_their_outer_face_flush() {
    let lane = Lane::new();
    let bridge = Bridge::default();
    let beams = lane.beams(bridge);
    let parapets: Vec<&Beam> = beams.iter().filter(|b| b.part == Part::Parapet).collect();
    let f = &lane.frames[20];
    for p in parapets {
        let s = p
            .sections
            .iter()
            .find(|s| (s[0].x - f.position.x).abs() < 1e-9)
            .unwrap();
        // Its top is the parapet height over the road, 0.4 m thick, outer face on the edge.
        assert!((s[0].y - (f.position.y + bridge.parapet_height_m)).abs() < 1e-9);
        let outer = s[0].z.abs().max(s[1].z.abs());
        assert!((outer - 5.0).abs() < 1e-9);
        assert!(((s[0].z - s[1].z).abs() - PARAPET_THICKNESS_M).abs() < 1e-9);
    }
}

#[test]
fn abutments_run_from_the_slab_down_to_the_ground_at_each_end_of_the_deck() {
    let lane = Lane::new();
    let bridge = Bridge::default();
    let beams = lane.beams(bridge);
    let abutments: Vec<&Beam> = beams.iter().filter(|b| b.part == Part::Abutment).collect();
    assert_eq!(abutments.len(), 2);
    // One starts at the deck's first frame and reaches back; one starts at its last and reaches on.
    let xs: Vec<(f64, f64)> = abutments
        .iter()
        .map(|b| (b.sections[0][0].x, b.sections[b.sections.len() - 1][0].x))
        .collect();
    assert!(
        xs.contains(&(12.0, 11.0)) || xs.contains(&(12.0, 10.0)),
        "{xs:?}"
    );
    assert!(xs.iter().any(|&(from, to)| from == 28.0 && to > from));
    for b in abutments {
        for s in &b.sections {
            let x = s[0].x as usize;
            let ground = lane.frames[x].position.y - lane.raises[x] - FOOT_SINK_M;
            assert!((s[3].y - ground).abs() < 1e-9);
            assert!(s[0].y > s[3].y);
        }
    }
}

#[test]
fn an_abutment_too_short_to_see_is_left_out() {
    let mut lane = Lane::new();
    // A deck hardly above the ground has no room for the slab and an abutment under it.
    lane.raises.iter_mut().for_each(|r| *r = r.min(0.6));
    let beams = lane.beams(Bridge::default());
    assert_eq!(count(&beams, Part::Abutment), 0);
}

#[test]
fn piers_stand_where_the_lane_is_high_and_clear_of_the_road() {
    let mut lane = Lane::new();
    let bridge = Bridge {
        pier_spacing_m: 6.0,
        ..Bridge::default()
    };
    let beams = lane.beams(bridge);
    let piers: Vec<&Beam> = beams.iter().filter(|b| b.part == Part::Pier).collect();
    assert!(piers.len() >= 3);
    for p in &piers {
        let x = f64::midpoint(p.sections[0][0].x, p.sections[1][0].x);
        assert!(lane.raises[x.round() as usize] >= PIER_MIN_RAISE_M);
        assert_eq!(p.sections.len(), 2);
    }
    // Over the main road there are none.
    lane.clear = vec![0.0; 41];
    assert_eq!(count(&lane.beams(bridge), Part::Pier), 0);
    lane.clear.clear();
    assert_eq!(count(&lane.beams(bridge), Part::Pier), 0);
}

#[test]
fn a_lane_that_stays_low_has_no_bridge() {
    let mut lane = Lane::new();
    lane.raises.iter_mut().for_each(|r| *r = 0.1);
    assert!(lane.beams(Bridge::default()).is_empty());
    // And a lane with no crossing has none either.
    let lane = Lane::new();
    assert!(bridge_beams(&lane.view(), &[], &|_| Bridge::default()).is_empty());
}

#[test]
fn a_lane_with_no_decks_still_has_its_slab_and_parapets() {
    let mut lane = Lane::new();
    lane.decks.clear();
    let beams = lane.beams(Bridge::default());
    assert_eq!(count(&beams, Part::Slab), 1);
    assert_eq!(count(&beams, Part::Abutment), 0);
}
