//! Editing tree bands from the map and the inspector (T-043): add a band between two
//! clicks, drag either end along the road, and change its side, rules, species mix or
//! seed. Each edit is an undo step, with drags merged.

use stb_core::editor::{BandEnd, TreeRule};
use stb_core::layout::station_s;
use stb_core::scenery::{DEFAULT_FROM_ROAD_M, MAX_FROM_ROAD_M, TreeSpecies};

use super::wall::{WALL_END, WALL_HANDLE_SEPARATOR, WALL_START, side_named};
use super::{Session, describe_error};

/// Why two clicks too close together along the road make no band.
const TOO_CLOSE: &str = "click further along the road for the band's end";
/// How far along the road a dragged band end may move in one step, metres, so it
/// never snaps across to a different road nearby (as a wall end, T-153).
const DRAG_REACH_M: f64 = 300.0;

/// A band end by its handle name.
fn end_named(name: &str) -> Option<BandEnd> {
    match name {
        WALL_START => Some(BandEnd::Start),
        WALL_END => Some(BandEnd::End),
        _ => None,
    }
}

impl Session {
    /// The centreline distance of band `id`'s `end`, or `None` for an unknown band or
    /// an end whose element is gone.
    fn tree_end_s(&self, id: &str, end: BandEnd) -> Option<f64> {
        let doc = self.editor.document();
        let band = doc.tree_bands().iter().find(|b| b.id == id)?;
        let station = match end {
            BandEnd::Start => &band.start,
            BandEnd::End => &band.end,
        };
        station_s(station, doc.ids(), self.editor.layout())
    }

    /// Adds a tree band from the road beside map position `from` to the road beside
    /// `to`, on the side of the road `from` is on. Its near edge is the default gap
    /// ([`DEFAULT_FROM_ROAD_M`]) from the road unless `free_gap` is set (Shift held),
    /// when it starts as far from the road as `from` is. Returns its id.
    ///
    /// # Errors
    /// Clicks too close together or a refused edit, as text.
    pub fn add_tree_band_between(
        &mut self,
        from: [f64; 2],
        to: [f64; 2],
        free_gap: bool,
    ) -> Result<String, String> {
        let (start, span) = self
            .click_span(from, to)
            .ok_or_else(|| TOO_CLOSE.to_owned())?;
        let gap_m = if free_gap && start.gap_m > 0.0 {
            start.gap_m.min(MAX_FROM_ROAD_M)
        } else {
            DEFAULT_FROM_ROAD_M
        };
        let now = self.now();
        self.editor
            .add_tree_band(start.side, span, gap_m, now)
            .map_err(describe_error)
    }

    /// Drags band end `handle` (`t1/start` or `t1/end`) to the road beside map position `at`.
    ///
    /// # Errors
    /// A bad handle id or a refused edit, as text.
    pub fn move_tree_handle(&mut self, handle: &str, at: [f64; 2]) -> Result<(), String> {
        let bad = || format!("unknown tree band handle `{handle}`");
        let (id, end) = handle.split_once(WALL_HANDLE_SEPARATOR).ok_or_else(bad)?;
        let end = end_named(end).ok_or_else(bad)?;
        // The end follows the pointer only along its own road.
        let near = self.tree_end_s(id, end).map(|s| (s, DRAG_REACH_M));
        let s = self.wall_spot(at, near).s;
        let now = self.now();
        self.editor
            .move_tree_band_end(id, end, s, now)
            .map_err(describe_error)
    }

    /// Sets rule `rule` ([`TreeRule::name`]) of band `id` to `value`. One drag is one undo step.
    ///
    /// # Errors
    /// An unknown rule or a refused edit, as text.
    pub fn set_tree_rule(&mut self, id: &str, rule: &str, value: f64) -> Result<(), String> {
        let rule =
            TreeRule::from_name(rule).ok_or_else(|| format!("unknown tree rule `{rule}`"))?;
        let now = self.now();
        self.editor
            .set_tree_rule(id, rule, value, now)
            .map_err(describe_error)
    }

    /// Sets the weight of species `species` (its save name) in band `id`'s mix.
    ///
    /// # Errors
    /// An unknown species or a refused edit, as text.
    pub fn set_tree_weight(&mut self, id: &str, species: &str, weight: f64) -> Result<(), String> {
        let species = TreeSpecies::from_name(species)
            .ok_or_else(|| format!("unknown tree species `{species}`"))?;
        let now = self.now();
        self.editor
            .set_tree_weight(id, species, weight, now)
            .map_err(describe_error)
    }

    /// Moves band `id` to `side` (`left` or `right`) of the road.
    ///
    /// # Errors
    /// An unknown side or a refused edit, as text.
    pub fn set_tree_side(&mut self, id: &str, side: &str) -> Result<(), String> {
        let side = side_named(side)?;
        let now = self.now();
        self.editor
            .set_tree_side(id, side, now)
            .map_err(describe_error)
    }

    /// Sets band `id`'s seed, which gives it a new set of trees.
    ///
    /// # Errors
    /// A seed out of range or a refused edit, as text.
    pub fn set_tree_seed(&mut self, id: &str, seed: i64) -> Result<(), String> {
        let seed = u32::try_from(seed).map_err(|_| format!("bad seed {seed}"))?;
        let now = self.now();
        self.editor
            .set_tree_seed(id, seed, now)
            .map_err(describe_error)
    }

    /// Removes tree band `id`.
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn remove_tree_band(&mut self, id: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_tree_band(id, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
