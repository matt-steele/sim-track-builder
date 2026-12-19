//! Rearranging the element list (U-06): duplicate an element, move one to another place
//! in the order, and split a straight in two where the user points. Every anchored
//! feature (elevation points, profile slices, drivable areas, kerbs, walls, sector lines
//! and the pit lane's places) is tied to an element id and a fraction along it, so a
//! duplicate or a move leaves them where they are, and a split hands each one to
//! whichever half now holds its place.

use super::document::{Document, EditError};
use super::state::{Editor, Placement};
use crate::layout::MIN_STRAIGHT_LENGTH_M;
use crate::layout::{ElementSpec, Station, effective_length_m};

/// Why a split was refused, for the user.
const SPLIT_STRAIGHTS_ONLY: &str = "only a straight can be split";
/// The words for a split point that is too close to an end.
const SPLIT_TOO_SHORT: &str = "each half of a split straight must be at least 1 m long";

/// Moves `station` after the straight `old` was split at `fraction` into `old` (the first
/// part) and `new` (the rest): a place in the first part keeps `old` with its fraction
/// stretched over that part, and a place in the rest moves to `new` likewise.
fn remap(station: &mut Station, old: &str, new: &str, fraction: f64) {
    if station.element != old {
        return;
    }
    if station.fraction <= fraction {
        station.fraction = (station.fraction / fraction).clamp(0.0, 1.0);
    } else {
        new.clone_into(&mut station.element);
        station.fraction = ((station.fraction - fraction) / (1.0 - fraction)).clamp(0.0, 1.0);
    }
}

impl Document {
    /// Inserts a copy of the element at `index` straight after it, under a new id, and
    /// returns the copy's index. Features anchored to the original stay on it.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`], or [`EditError::TooManyElements`] at the limit.
    pub fn duplicate(&mut self, index: usize) -> Result<usize, EditError> {
        let copy = self.element(index)?.clone();
        self.put(index + 1, copy)
    }

    /// Moves the element at `from` so it ends up at index `to`, the others closing up
    /// round it. Ids go with their elements, so everything anchored to one follows it.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`] when either index is past the end.
    pub fn move_element(&mut self, from: usize, to: usize) -> Result<(), EditError> {
        self.element(from)?;
        self.element(to)?;
        let element = self.track.elements.remove(from);
        self.track.elements.insert(to, element);
        let id = self.ids.remove(from);
        self.ids.insert(to, id);
        Ok(())
    }

    /// Splits the straight at `index` into two straights where `fraction` (0 to 1) along
    /// it says, both with lengths set explicitly. The first keeps the id; returns the
    /// second's index. The road is unchanged, and each anchored feature goes to the half
    /// that holds its place.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`]; [`EditError::BadField`] for an element that is not
    /// a straight or a split that leaves a half under 1 m; [`EditError::TooManyElements`].
    pub fn split(&mut self, index: usize, fraction: f64) -> Result<usize, EditError> {
        let element = self.element(index)?.clone();
        if !matches!(element, ElementSpec::Straight(_)) {
            return Err(EditError::BadField(SPLIT_STRAIGHTS_ONLY.to_owned()));
        }
        // Step 1: the two lengths, both long enough to be straights of their own.
        let length = effective_length_m(&element);
        let first_m = length * fraction;
        let rest_m = length - first_m;
        if !fraction.is_finite()
            || first_m < MIN_STRAIGHT_LENGTH_M
            || rest_m < MIN_STRAIGHT_LENGTH_M
        {
            return Err(EditError::BadField(SPLIT_TOO_SHORT.to_owned()));
        }
        // Step 2: insert the second half under a new id, then set both lengths.
        let mut second = element.clone();
        let (ElementSpec::Straight(a), ElementSpec::Straight(b)) =
            (&mut self.track.elements[index], &mut second)
        else {
            return Err(EditError::BadField(SPLIT_STRAIGHTS_ONLY.to_owned()));
        };
        a.length_m = Some(first_m);
        b.length_m = Some(rest_m);
        let at = self.put(index + 1, second)?;
        // Step 3: hand every anchored place to the half that holds it.
        let (old, new) = (self.ids[index].clone(), self.ids[at].clone());
        self.remap_stations(&old, &new, fraction);
        Ok(at)
    }

    /// Drops everything anchored to the element at `index`, which is being removed:
    /// elevation points, profile slices, areas, kerbs, walls and tree bands with an end on it, sector
    /// lines, a separate timing line and its corner name.
    pub(super) fn drop_places_on(&mut self, index: usize) {
        self.drop_elevation_on(index);
        self.drop_slices_on(index);
        self.drop_runoff_on(index);
        self.drop_kerbs_on(index);
        self.drop_walls_on(index);
        self.drop_edge_trims_on(index);
        self.drop_tree_bands_on(index);
        self.drop_sector_lines_on(index);
        self.drop_timing_line_on(index);
        self.drop_corner_name_on(index);
    }

    /// Applies [`remap`] to every place anchored to the main track's elements.
    fn remap_stations(&mut self, old: &str, new: &str, fraction: f64) {
        let go = |s: &mut Station| remap(s, old, new, fraction);
        self.elevation.iter_mut().for_each(|p| go(&mut p.at));
        self.slices.iter_mut().for_each(|s| go(&mut s.at));
        for area in &mut self.runoff {
            go(&mut area.start);
            go(&mut area.end);
            area.points.iter_mut().for_each(|p| go(&mut p.at));
        }
        for kerb in &mut self.kerbs {
            go(&mut kerb.start);
            go(&mut kerb.end);
        }
        for wall in &mut self.walls {
            go(&mut wall.start);
            go(&mut wall.end);
        }
        self.tree_band_stations().for_each(&go);
        self.sectors
            .iter_mut()
            .flatten()
            .for_each(|l| go(&mut l.at));
        if let Some(at) = self.timing_line.as_mut() {
            go(at);
        }
        if let Some(pit) = self.pit.as_mut() {
            for point in [&mut pit.anchor.at, &mut pit.entry.at, &mut pit.exit.at] {
                go(&mut point.station);
            }
        }
    }
}

impl Editor {
    /// Duplicates element `index` after itself and selects the copy. One undo step.
    ///
    /// # Errors
    /// See [`Document::duplicate`]; [`EditError::Layout`] if the layout would not build.
    pub fn duplicate_element(&mut self, index: usize, now_ms: u64) -> Result<(), EditError> {
        self.apply_placed(Placement::HoldStill, None, now_ms, |d| {
            d.duplicate(index).map(Some)
        })
    }

    /// Moves element `from` to index `to` and selects it there. One undo step.
    ///
    /// # Errors
    /// See [`Document::move_element`]; [`EditError::Layout`] if the layout would not build.
    pub fn move_element(&mut self, from: usize, to: usize, now_ms: u64) -> Result<(), EditError> {
        self.apply_placed(Placement::HoldStill, None, now_ms, |d| {
            d.move_element(from, to).map(|()| Some(to))
        })
    }

    /// Splits straight `index` where `fraction` along it says and selects the first
    /// half. One undo step.
    ///
    /// # Errors
    /// See [`Document::split`]; [`EditError::Layout`] if the layout would not build.
    pub fn split_element(
        &mut self,
        index: usize,
        fraction: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_placed(Placement::HoldStill, None, now_ms, |d| {
            d.split(index, fraction).map(|_| Some(index))
        })
    }
}

#[cfg(test)]
mod tests;
