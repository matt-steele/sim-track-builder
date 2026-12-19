//! What placement reads about the track: road edges by distance, corners, the start line
//! and the pit side. Distances `s` are metres along the centreline; on a circuit they wrap
//! at the lap length. Plan points are (east, north).

use super::vec2::{Point, add, left_of, lerp, scale, sub, unit};
use crate::layout::Layout;
use crate::pit::Side;

/// Half the distance over which the driving direction is measured, metres.
const TANGENT_STEP_M: f64 = 1.0;

/// One cross-section of the road: both edges at a distance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Station {
    /// Distance along the lap, metres.
    pub s: f64,
    /// The left edge (in the driving direction).
    pub left: Point,
    /// The right edge.
    pub right: Point,
}

/// A corner: where it lies, how far it turns and the straight before it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corner {
    /// Where the turn starts, metres.
    pub start_s: f64,
    /// Where it ends, metres.
    pub end_s: f64,
    /// How far it turns, degrees.
    pub turn_deg: f64,
    /// Whether it turns left.
    pub left: bool,
    /// Distance since the end of the last real corner, metres.
    pub approach_m: f64,
}

impl Corner {
    /// The mean radius: length over turn (infinite with no turn), metres.
    #[must_use]
    pub fn radius_m(&self, lap_m: f64) -> f64 {
        if self.turn_deg <= 0.0 {
            return f64::INFINITY;
        }
        (self.end_s - self.start_s).rem_euclid(lap_m) / self.turn_deg.to_radians()
    }

    /// The side of the road on the outside of the turn.
    #[must_use]
    pub fn outside(&self) -> Side {
        if self.left { Side::Right } else { Side::Left }
    }
}

/// The road at one distance and side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// The edge point.
    pub edge: Point,
    /// The outward unit normal (from the middle to the edge).
    pub normal: Point,
    /// The driving direction as a unit vector.
    pub forward: Point,
}

/// The road as placement sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct RoadView {
    /// Lap length, metres.
    pub lap_m: f64,
    /// Whether the track is a circuit.
    pub closed: bool,
    /// Cross-sections by increasing distance.
    pub stations: Vec<Station>,
    /// The corners in driving order.
    pub corners: Vec<Corner>,
    /// Distance of the start line.
    pub start_s: f64,
    /// The side the pit lane lies on.
    pub pit_side: Side,
    /// (start, end) of the straight holding the start line.
    pub main: (f64, f64),
}

impl RoadView {
    /// The view of `layout`: its edges, corners (`kink_deg` and below are kinks), the
    /// start line, pit side and main straight. `None` for a layout with fewer than two samples.
    #[must_use]
    pub fn from_layout(
        layout: &Layout,
        start_s: f64,
        pit_side: Side,
        main: (f64, f64),
        kink_deg: f64,
    ) -> Option<Self> {
        if layout.samples.len() < 2 {
            return None;
        }
        // Step 1: both edges of every sample, half a width either side of the centreline.
        let stations = layout
            .samples
            .iter()
            .map(|sample| {
                let pose = sample.pose;
                let centre = (pose.x, pose.y);
                let left = left_of((pose.heading.cos(), pose.heading.sin()));
                let reach = scale(left, sample.half_width);
                Station {
                    s: sample.s,
                    left: add(centre, reach),
                    right: sub(centre, reach),
                }
            })
            .collect();
        // Step 2: the corners, each with the straight before it.
        let corners = corners_of(layout, kink_deg);
        Some(Self {
            lap_m: layout.length_m,
            closed: layout.closed,
            stations,
            corners,
            start_s,
            pit_side,
            main,
        })
    }

    /// `s` brought into [0, lap) on a circuit; clipped to the road on an open track.
    #[must_use]
    pub fn wrap(&self, s: f64) -> f64 {
        if self.closed {
            s.rem_euclid(self.lap_m)
        } else {
            let last = self.stations.last().map_or(0.0, |st| st.s);
            s.clamp(0.0, last)
        }
    }

    /// Distance driven from `from` to `to` (wrapping on a circuit).
    #[must_use]
    pub fn gap(&self, from: f64, to: f64) -> f64 {
        if self.closed {
            (to - from).rem_euclid(self.lap_m)
        } else {
            to - from
        }
    }

    /// The station pair around `s` and how far between them `s` lies (0 to 1).
    fn between(&self, s: f64) -> (&Station, &Station, f64) {
        let along = self.wrap(s);
        let last = self.stations.len() - 1;
        let index = self
            .stations
            .partition_point(|station| station.s <= along)
            .saturating_sub(1)
            .min(last - 1);
        let (lower, upper) = (&self.stations[index], &self.stations[index + 1]);
        let span = upper.s - lower.s;
        let share = if span > 0.0 {
            (along - lower.s) / span
        } else {
            0.0
        };
        (lower, upper, share.clamp(0.0, 1.0))
    }

    /// The edge point on `side` at distance `s`.
    #[must_use]
    pub fn edge(&self, s: f64, side: Side) -> Point {
        let (lower, upper, share) = self.between(s);
        match side {
            Side::Left => lerp(lower.left, upper.left, share),
            Side::Right => lerp(lower.right, upper.right, share),
        }
    }

    /// The road's middle at distance `s`.
    #[must_use]
    pub fn middle(&self, s: f64) -> Point {
        scale(
            add(self.edge(s, Side::Left), self.edge(s, Side::Right)),
            0.5,
        )
    }

    /// The road's width at distance `s`, metres.
    #[must_use]
    pub fn width(&self, s: f64) -> f64 {
        let across = sub(self.edge(s, Side::Left), self.edge(s, Side::Right));
        super::vec2::length(across)
    }

    /// The edge point, outward normal and driving direction at `s` on `side`.
    #[must_use]
    pub fn frame(&self, s: f64, side: Side) -> Frame {
        let edge = self.edge(s, side);
        let normal = unit(sub(edge, self.middle(s)));
        let forward = unit(sub(
            self.middle(s + TANGENT_STEP_M),
            self.middle(s - TANGENT_STEP_M),
        ));
        Frame {
            edge,
            normal,
            forward,
        }
    }

    /// Whether distance `s` lies on the main straight.
    #[must_use]
    pub fn on_main(&self, s: f64) -> bool {
        self.gap(self.main.0, s) <= self.gap(self.main.0, self.main.1)
    }
}

/// The layout's corners, each with the distance since the last real corner ended.
fn corners_of(layout: &Layout, kink_deg: f64) -> Vec<Corner> {
    let real: Vec<_> = layout
        .corners
        .iter()
        .enumerate()
        .filter(|(_, c)| c.turn_deg >= kink_deg)
        .collect();
    layout
        .corners
        .iter()
        .enumerate()
        .map(|(own, c)| {
            // The nearest end of another real corner behind this one (wrapping the lap).
            let approach = real
                .iter()
                .filter(|(index, _)| *index != own)
                .map(|(_, r)| (c.start_s - r.end_s).rem_euclid(layout.length_m))
                .fold(layout.length_m, f64::min);
            Corner {
                start_s: c.start_s,
                end_s: c.end_s,
                turn_deg: c.turn_deg,
                left: c.side > 0.0,
                approach_m: approach,
            }
        })
        .collect()
}

#[cfg(test)]
pub(super) mod tests;
