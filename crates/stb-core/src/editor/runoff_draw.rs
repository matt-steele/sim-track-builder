//! Drawing an area as a curve (T-223): the user picks a surface and clicks an open
//! curve beside the track; making it joins each end of the curve to the nearest
//! boundary, the track edge or the outer edge of an existing area on the same side,
//! and adds an ordinary drivable area whose points are all editable. Drawing the
//! nearest area first and the next one after it layers them (tarmac, then gravel):
//! an area that joins another is put under it, as the default areas are.

use super::document::{Document, EditError};
use super::state::Editor;
use crate::ground::{
    BoundaryPoint, MAX_OFFSET_M, MAX_POINTS, MIN_CURVE_CLICKS, MIN_OFFSET_M, SurfaceKind, knots,
    locate_past_kerbs, locate_side, nearest_sample, outer_edge, thin_curve,
};
use crate::kerb::KerbBands;
use crate::layout::{Layout, PlanPoint, station_at};
use crate::pit::Side;

/// A drawn click placed beside the road: how far along, and how far out.
type Spot = (f64, f64);

/// Where one end of the curve joins: its spot, and the id of the area it joins (none
/// for the track edge, where the end simply drops to the edge).
struct Join {
    /// Where the curve's end meets the boundary it joins.
    spot: Spot,
    /// The area joined, if the nearest boundary is an area's outer edge.
    area: Option<String>,
}

/// The error for a curve with more points than an area may have.
fn too_many() -> EditError {
    bad_curve(&format!("a curve may have at most {MAX_POINTS} points"))
}

/// The error for a curve that cannot make an area.
fn bad_curve(reason: &str) -> EditError {
    EditError::BadField(reason.to_owned())
}

impl Document {
    /// Places each click of `curve` beside the edge on `side`, chaining the search so
    /// a curve that passes near the track twice keeps to one stretch.
    fn place_clicks(&self, curve: &[PlanPoint], side: Side, layout: &Layout) -> Vec<Spot> {
        let kerbs = KerbBands::resolve_fitting(&self.kerbs, &self.ids, layout);
        let mut near = None;
        curve
            .iter()
            .map(|&click| {
                let place = locate_past_kerbs(layout, &kerbs, side, click, near);
                near = Some(place.s);
                (place.s, place.out_m)
            })
            .collect()
    }

    /// The nearest same-side area's outer edge to `end`, with its distance and id.
    fn nearest_area_edge(
        &self,
        end: PlanPoint,
        side: Side,
        layout: &Layout,
    ) -> Option<(PlanPoint, f64, String)> {
        let surface = self.elevation_baseline(layout).ok()?;
        let kerbs = KerbBands::resolve_fitting(&self.kerbs, &self.ids, layout);
        self.runoff
            .iter()
            .filter(|a| a.side == side)
            .filter_map(|area| {
                let spots = knots(area, &self.ids, layout, &surface, &kerbs).ok()?;
                let (at, gap) = nearest_sample(&outer_edge(&spots), end)?;
                Some((at, gap, area.id.clone()))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Joins the curve's `end` click (placed at `spot`): to an area's outer edge when
    /// that is nearer than the track edge, otherwise to the track edge.
    fn join_end(&self, end: PlanPoint, spot: Spot, side: Side, layout: &Layout) -> Join {
        let kerbs = KerbBands::resolve_fitting(&self.kerbs, &self.ids, layout);
        // The track edge is `spot.1` away; an area's edge wins only when it is nearer.
        match self.nearest_area_edge(end, side, layout) {
            Some((at, gap, id)) if gap < spot.1 => {
                let place = locate_past_kerbs(layout, &kerbs, side, at, Some(spot.0));
                Join {
                    spot: (place.s, place.out_m),
                    area: Some(id),
                }
            }
            _ => Join { spot, area: None },
        }
    }

    /// Adds an area of `surface` from the open `curve` drawn beside the track (map
    /// points, in either direction). Each end joins the nearest boundary; an end on
    /// another area's outer edge becomes a point there, and the new area goes under
    /// the areas it joins. Returns the new area's id.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a curve of fewer than [`MIN_CURVE_CLICKS`] distinct
    /// clicks or more than [`MAX_POINTS`] points, a place off the track, or an area
    /// that does not build there (with the reason).
    pub fn add_runoff_curve(
        &mut self,
        surface: SurfaceKind,
        curve: &[PlanPoint],
        layout: &Layout,
    ) -> Result<String, EditError> {
        // Step 1: thin the clicks and put them in driving order on the first click's side.
        let mut curve = thin_curve(curve);
        if curve.len() < MIN_CURVE_CLICKS {
            return Err(bad_curve("draw at least two points beside the track"));
        }
        if curve.len() > MAX_POINTS {
            return Err(too_many());
        }
        let side = locate_side(layout, curve[0]).0;
        let mut spots = self.place_clicks(&curve, side, layout);
        if runs_backwards(spots[0].0, spots[spots.len() - 1].0, layout) {
            curve.reverse();
            spots.reverse();
        }
        // Step 2: join each end, then assemble the boundary points and anchors.
        let last = curve.len() - 1;
        let start = self.join_end(curve[0], spots[0], side, layout);
        let end = self.join_end(curve[last], spots[last], side, layout);
        let anchors = (
            self.curve_station(start.spot.0, layout)?,
            self.curve_station(end.spot.0, layout)?,
        );
        let line = boundary_spots(&start, &spots, &end);
        if line.len() > MAX_POINTS {
            return Err(too_many());
        }
        let points = line
            .iter()
            .map(|&(s, out)| self.curve_point(s, out, layout))
            .collect::<Result<Vec<_>, _>>()?;
        // Step 3: add the area, then put it under every area it joined.
        let id = self.add_runoff_area(surface, side, anchors, points, layout)?;
        let joined: Vec<String> = [start.area, end.area].into_iter().flatten().collect();
        self.sink_below(&id, &joined);
        Ok(id)
    }

    /// A boundary point `out` metres out at distance `s` along.
    fn curve_point(&self, s: f64, out: f64, layout: &Layout) -> Result<BoundaryPoint, EditError> {
        Ok(BoundaryPoint {
            at: self.curve_station(s, layout)?,
            offset_m: out.clamp(MIN_OFFSET_M, MAX_OFFSET_M),
            height_offset_m: 0.0,
        })
    }

    /// The station at distance `s`, wrapped on a circuit.
    fn curve_station(&self, s: f64, layout: &Layout) -> Result<crate::layout::Station, EditError> {
        let s = if layout.closed {
            s.rem_euclid(layout.length_m)
        } else {
            s.clamp(0.0, layout.length_m)
        };
        station_at(s, &self.ids, layout).ok_or(bad_curve("that place is not on the track"))
    }

    /// Moves area `id` down the stack until it is under every area in `others`.
    fn sink_below(&mut self, id: &str, others: &[String]) {
        for _ in 0..self.runoff.len() {
            let order = super::runoff_edit::stack_order(&self.runoff);
            let place = |wanted: &str| {
                order
                    .iter()
                    .position(|&i| self.runoff[i].id == wanted)
                    .unwrap_or(0)
            };
            let lowest_joined = others.iter().map(|o| place(o)).min();
            match lowest_joined {
                Some(low) if place(id) > low => {
                    let _ = self.shift_runoff_layer(id, false);
                }
                _ => return,
            }
        }
    }
}

/// The boundary's spots in order: an end that joined an area's edge adds a point there.
fn boundary_spots(start: &Join, clicks: &[Spot], end: &Join) -> Vec<Spot> {
    let mut line = Vec::with_capacity(clicks.len() + 2);
    if start.area.is_some() {
        line.push(start.spot);
    }
    line.extend_from_slice(clicks);
    if end.area.is_some() {
        line.push(end.spot);
    }
    line
}

/// Whether a curve from `first` to `last` (distances along) runs against the driving
/// direction: on a circuit it takes the shorter way round, as a band does.
fn runs_backwards(first: f64, last: f64, layout: &Layout) -> bool {
    if layout.closed {
        (last - first).rem_euclid(layout.length_m) > layout.length_m / 2.0
    } else {
        last < first
    }
}

impl Editor {
    /// Adds an area from a drawn curve and returns its id; one undo step.
    ///
    /// # Errors
    /// See [`Document::add_runoff_curve`].
    pub fn add_runoff_curve(
        &mut self,
        surface: SurfaceKind,
        curve: &[PlanPoint],
        now_ms: u64,
    ) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            d.add_runoff_curve(surface, curve, layout)
        })
    }
}

#[cfg(test)]
mod tests;
