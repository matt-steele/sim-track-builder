//! Single grid slot and pit box overrides (T-090, SURF-4). The designed grid and pit
//! boxes come from the shape's rules; a [`Nudge`] moves one slot or box away from where
//! those rules put it. Slots and boxes are numbered by position in the list, so removing
//! one renumbers the rest and carries their nudges with them.

use serde::{Deserialize, Serialize};

use super::design::{GridDesign, GridError, MAX_SLOTS, MIN_SLOTS};

/// Furthest a slot or box may be moved along the road from its designed place, metres.
pub const MAX_NUDGE_ALONG_M: f64 = 40.0;
/// Furthest a slot or box may be moved across the road from its designed place, metres.
pub const MAX_NUDGE_LATERAL_M: f64 = 20.0;

/// Which kind of marker an edit is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerKind {
    /// A grid slot (`AC_START_n`), behind the start line.
    Slot,
    /// A pit box beside the road (`AC_PIT_n`), ahead of the start line.
    Box,
}

/// How far one slot or box is moved from its designed place.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Nudge {
    /// Metres further along the direction of travel (negative is back).
    pub along_m: f64,
    /// Metres further left of the centreline (negative is right).
    pub lateral_m: f64,
}

impl Nudge {
    /// No move: the slot or box stays where the design puts it.
    pub const NONE: Self = Self {
        along_m: 0.0,
        lateral_m: 0.0,
    };

    /// Whether this leaves the marker where the design puts it.
    #[must_use]
    pub fn is_none(&self) -> bool {
        *self == Self::NONE
    }

    /// Checks both distances against their limits (NaN fails).
    ///
    /// # Errors
    /// [`GridError::BadDistance`] naming the field.
    pub fn check(&self) -> Result<(), GridError> {
        if !self.along_m.abs().le(&MAX_NUDGE_ALONG_M) {
            return Err(GridError::BadDistance("alongM", self.along_m));
        }
        if !self.lateral_m.abs().le(&MAX_NUDGE_LATERAL_M) {
            return Err(GridError::BadDistance("lateralM", self.lateral_m));
        }
        Ok(())
    }
}

/// One nudge per possible slot or box.
pub type Nudges = [Nudge; MAX_SLOTS];

/// No nudges at all.
pub const NO_NUDGES: Nudges = [Nudge::NONE; MAX_SLOTS];

/// Whether every nudge is none (used to leave the field out of a save).
#[must_use]
pub fn all_none(nudges: &Nudges) -> bool {
    nudges.iter().all(Nudge::is_none)
}

impl GridDesign {
    /// The count and nudges of `kind`, for editing.
    fn parts_mut(&mut self, kind: MarkerKind) -> (&mut usize, &mut Nudges) {
        match kind {
            MarkerKind::Slot => (&mut self.slots, &mut self.shape.slot_nudges),
            MarkerKind::Box => (&mut self.boxes, &mut self.shape.box_nudges),
        }
    }

    /// Moves slot or box `index` to `nudge` from its designed place.
    ///
    /// # Errors
    /// [`GridError::BadCount`] when there is no such marker, or the nudge's error.
    pub fn nudge(&mut self, kind: MarkerKind, index: usize, nudge: Nudge) -> Result<(), GridError> {
        nudge.check()?;
        let (count, nudges) = self.parts_mut(kind);
        if index >= *count {
            return Err(GridError::BadCount("index", index));
        }
        nudges[index] = nudge;
        Ok(())
    }

    /// Adds a slot or box at the end, moved by `nudge` from its designed place.
    ///
    /// # Errors
    /// [`GridError::BadCount`] when the track already has the most, or the nudge's error.
    pub fn add_marker(&mut self, kind: MarkerKind, nudge: Nudge) -> Result<(), GridError> {
        nudge.check()?;
        let (count, nudges) = self.parts_mut(kind);
        if *count >= MAX_SLOTS {
            return Err(GridError::BadCount("count", *count + 1));
        }
        nudges[*count] = nudge;
        *count += 1;
        Ok(())
    }

    /// Removes slot or box `index`: the ones after it move up a number, keeping their nudges.
    ///
    /// # Errors
    /// [`GridError::BadCount`] when there is no such marker or it is the last one.
    pub fn remove_marker(&mut self, kind: MarkerKind, index: usize) -> Result<(), GridError> {
        let (count, nudges) = self.parts_mut(kind);
        if index >= *count || *count <= MIN_SLOTS {
            return Err(GridError::BadCount("index", index));
        }
        // Close the gap, then clear the freed last place.
        nudges.copy_within(index + 1..*count, index);
        *count -= 1;
        nudges[*count] = Nudge::NONE;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
