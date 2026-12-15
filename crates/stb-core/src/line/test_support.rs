//! Track builders and checks shared by the line's unit tests, matching the web app's
//! `src/test/track-arbitraries.ts` defaults (8 m wide, 90° medium left corners).

use super::{AddedPoint, HandleEdits, LineGenerator, LineInput, RacingLine, WidestArcLine};
use crate::layout::{
    ApexType, CornerSpec, ElementSpec, Layout, StraightSpec, TrackSpec, TurnDirection, build_layout,
};

/// Kart half width (0.7 m) plus a 0.1 m gap, as the web app's line tests use.
pub const MARGIN_M: f64 = 0.8;

/// A straight, 8 m wide; `None` length uses the default.
pub fn straight(length_m: Option<f64>) -> ElementSpec {
    ElementSpec::Straight(StraightSpec {
        width_m: 8.0,
        length_m,
    })
}

/// A 90° medium corner, 8 m wide, single apex, turning `direction`.
pub fn corner(direction: TurnDirection) -> CornerSpec {
    CornerSpec {
        width_m: 8.0,
        direction,
        tightness: 0.5,
        turn_deg: 90.0,
        radius_change: 0.0,
        width_change: 0.0,
        apex_type: ApexType::Single,
    }
}

/// A left corner with defaults.
pub fn left() -> ElementSpec {
    ElementSpec::Corner(corner(TurnDirection::Left))
}

/// A left-right chicane built from two 45 degree corners, 8 m wide (a chicane is no
/// element of its own, U-37).
pub fn chicane() -> Vec<ElementSpec> {
    let lobe = |direction| {
        ElementSpec::Corner(CornerSpec {
            turn_deg: 45.0,
            ..corner(direction)
        })
    };
    vec![lobe(TurnDirection::Left), lobe(TurnDirection::Right)]
}

/// The layout of `elements`, closed into a circuit when `closed` and the ends meet.
pub fn layout(elements: Vec<ElementSpec>, closed: bool) -> Layout {
    build_layout(&TrackSpec {
        elements,
        closed,
        ..TrackSpec::default()
    })
    .unwrap()
}

/// A straight, a left corner and a straight.
pub fn one_corner() -> Layout {
    layout(vec![straight(None), left(), straight(None)], false)
}

/// An oval: two 60 m straights joined by two 180° left-handers, closed.
pub fn oval() -> Layout {
    let half = ElementSpec::Corner(CornerSpec {
        turn_deg: 180.0,
        ..corner(TurnDirection::Left)
    });
    layout(
        vec![
            straight(Some(60.0)),
            half.clone(),
            straight(Some(60.0)),
            half,
        ],
        true,
    )
}

/// The widest-arc line on `layout` with the test margin and the given edits.
pub fn line_with(layout: &Layout, edits: &HandleEdits, added: &[AddedPoint]) -> RacingLine {
    WidestArcLine.compute(&LineInput {
        layout,
        edge_margin_m: MARGIN_M,
        edits,
        added,
    })
}

/// The default widest-arc line on `layout` with the test margin.
pub fn line(layout: &Layout) -> RacingLine {
    line_with(layout, &HandleEdits::new(), &[])
}

/// Line offset at the point closest to centreline distance `track_s`.
pub fn offset_near(line: &RacingLine, track_s: f64) -> f64 {
    line.points
        .iter()
        .min_by(|a, b| {
            (a.track_s - track_s)
                .abs()
                .total_cmp(&(b.track_s - track_s).abs())
        })
        .unwrap()
        .offset_m
}

/// Largest amount, metres, by which any line point breaks the edge margin (0 when it never does).
pub fn worst_margin_violation(layout: &Layout, line: &RacingLine) -> f64 {
    let step = layout.sample_step_m();
    let mut worst: f64 = 0.0;
    for p in &line.points {
        // Find the nearest centreline sample near the point's matching track distance.
        let centre = (p.track_s / step).round() as isize;
        let from = (centre - 40).max(0) as usize;
        let to = ((centre + 40) as usize).min(layout.samples.len() - 1);
        let (d, half) = layout.samples[from..=to]
            .iter()
            .map(|c| ((p.x - c.pose.x).hypot(p.y - c.pose.y), c.half_width))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        worst = worst.max(d - (half - MARGIN_M));
    }
    worst
}
