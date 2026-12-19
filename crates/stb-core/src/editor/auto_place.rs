//! Auto-place in the editor (T-272): runs the placement rules (`scenery::autoplace`) on the
//! current layout, kerbs, pit lane, drivable areas and walls, and applies the result as one
//! undo step. The run is two steps so the person sees the counts first: [`Editor::auto_place_plan`]
//! works out what would change and changes nothing; [`Editor::apply_auto_place`] does it.

use super::document::{Document, EditError};
use super::state::Editor;
use crate::layout::Layout;
use crate::pit::Side;
use crate::scenery::autoplace::{
    AutoPlacePlan, PlacementRules, PlacementSite, RoadView, make_plan,
};
use crate::scenery::{BandWall, DecorCategory, Keepout, MAX_STRUCTURES};
use crate::wall::WallSpan;

/// Why a layout with fewer than two samples cannot be placed on.
const TOO_SHORT_TEXT: &str = "the layout is too short to place decor on";

/// A degenerate layout as the edit error the card shows.
fn curve_error(error: crate::surface::CurveError) -> EditError {
    EditError::BadField(error.to_string())
}

/// What the editor's ground allows: the keep-out, and the walls' reach on each side.
struct EditorSite<'a> {
    /// Everything items keep off, drivable areas included.
    main: Keepout,
    /// The same without the drivable areas, which braking boards may stand on.
    verge: Keepout,
    /// Each wall that fits, with its side.
    walls: Vec<(Side, BandWall)>,
    /// The layout the walls' distances run along.
    layout: &'a Layout,
}

impl PlacementSite for EditorSite<'_> {
    /// See [`PlacementSite::blocked`].
    fn blocked(&self, p: (f64, f64), s: f64, verge: bool) -> bool {
        let keepout = if verge { &self.verge } else { &self.main };
        keepout.blocks(p, s, 0.0)
    }

    /// See [`PlacementSite::barrier_m`].
    fn barrier_m(&self, s: f64, side: Side) -> f64 {
        self.walls
            .iter()
            .filter(|(wall_side, wall)| *wall_side == side && wall.covers(s, self.layout))
            .map(|(_, wall)| wall.far_m)
            .fold(0.0, f64::max)
    }
}

impl Document {
    /// Applies `plan`: removes the items it replaces, then adds its new ones with fresh ids.
    ///
    /// # Errors
    /// [`EditError::BadField`] if the result would pass the structure limit.
    pub fn apply_auto_place(&mut self, plan: &AutoPlacePlan) -> Result<(), EditError> {
        self.structures.retain(|s| !plan.replace.contains(&s.id));
        for new in &plan.add {
            if self.structures.len() >= MAX_STRUCTURES {
                return Err(EditError::BadField(format!(
                    "a track can have at most {MAX_STRUCTURES} structures"
                )));
            }
            let mut item = new.clone();
            item.id = self.next_structure_id();
            self.structures.push(item);
        }
        Ok(())
    }
}

impl Editor {
    /// The side of the road the pit lane lies on; the right when there is none.
    fn pit_side(&self) -> Side {
        self.document()
            .pit_lane()
            .map_or(Side::Right, |lane| lane.anchor.at.side)
    }

    /// The straight holding the start line as (start, end) distances: the chosen start
    /// straight, else the element the start line lies on (automatic placement).
    fn main_straight(&self) -> (f64, f64) {
        if let Some((start, length)) = self.start_straight() {
            return (start, start + length);
        }
        let layout = self.layout();
        let element = layout.track_at(self.start_line_s()).element;
        let start = layout.element_starts.get(element).copied().unwrap_or(0.0);
        (start, start + layout.element_length_m(element))
    }

    /// The ground Auto-place places on: kerbs, pit lane, areas and walls as they stand.
    fn placement_site(&self) -> Result<EditorSite<'_>, EditError> {
        let kerbs = self.fitting_kerb_bands();
        let walls = self
            .wall_spans()
            .into_iter()
            .filter_map(|(w, span)| {
                let span: WallSpan = span.ok()?;
                let far_m = w.widest_offset_m() + w.kind.thickness_m();
                Some((w.side, BandWall { span, far_m }))
            })
            .collect();
        Ok(EditorSite {
            main: self.ground_keepout(&kerbs, true).map_err(curve_error)?,
            verge: self.ground_keepout(&kerbs, false).map_err(curve_error)?,
            walls,
            layout: self.layout(),
        })
    }

    /// What Auto-place would do for `categories` with `seed` (0 gives the rules' own
    /// positions), without changing anything.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a layout too short or degenerate to place on.
    pub fn auto_place_plan(
        &self,
        categories: &[DecorCategory],
        seed: u64,
    ) -> Result<AutoPlacePlan, EditError> {
        let rules = PlacementRules::default();
        let road = RoadView::from_layout(
            self.layout(),
            self.start_line_s(),
            self.pit_side(),
            self.main_straight(),
            rules.kink_deg,
        )
        .ok_or(EditError::BadField(TOO_SHORT_TEXT.to_owned()))?;
        let site = self.placement_site()?;
        Ok(make_plan(
            &rules,
            &road,
            &site,
            self.document().structures(),
            categories,
            (seed, MAX_STRUCTURES),
        ))
    }

    /// Applies `plan` as one undo step.
    ///
    /// # Errors
    /// See [`Document::apply_auto_place`].
    pub fn apply_auto_place(&mut self, plan: &AutoPlacePlan, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.apply_auto_place(plan))
    }
}

#[cfg(test)]
mod tests;
