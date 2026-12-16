//! Corner names (T-041): a name the user gives an element, such as `Andretti Hairpin`,
//! kept with the track and written to the export's `data/sections.ini` so AC and
//! Formula Libre show it. A name belongs to its element's id, so it follows the
//! element through reversal, moves and splits (the first half keeps it) and goes with
//! the element when it is removed.
//!
//! Saved as `cornerNames`, an object from element id to name; the web app keeps it
//! as an unknown field. A track with no names leaves the field out.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::state::Editor;
use crate::acdata::LapSection;
use crate::timing::lap_fraction;

/// Save field holding the corner names.
pub const CORNER_NAMES_FIELD: &str = "cornerNames";
/// The longest name kept, in characters; AC's timing screen has little room.
pub const MAX_CORNER_NAME_CHARS: usize = 40;
/// Merge key prefix for typing in one element's name, so a word is one undo step.
const NAME_KEY: &str = "corner-name";
/// How close, as a share of the lap, two parts must be to count as touching.
const JOIN_EPSILON: f64 = 1e-9;
/// What a control character (a line break would split the ini line) becomes.
const CONTROL_REPLACEMENT: char = ' ';
/// A part that ends exactly on the start line ends at the lap's end, not its start.
const LAP_END_SHARE: f64 = 1.0;

/// `name` as it is kept: control characters turned to spaces, trimmed, and cut to
/// [`MAX_CORNER_NAME_CHARS`]. `None` when nothing is left, which means no name.
#[must_use]
pub fn clean_corner_name(name: &str) -> Option<String> {
    // Replace control characters first, then trim and cut to length.
    let plain: String = name
        .chars()
        .map(|c| {
            if c.is_control() {
                CONTROL_REPLACEMENT
            } else {
                c
            }
        })
        .collect();
    let kept: String = plain.trim().chars().take(MAX_CORNER_NAME_CHARS).collect();
    let kept = kept.trim_end().to_owned();
    (!kept.is_empty()).then_some(kept)
}

/// Takes the names out of a save's extra fields, keeping those that read and belong
/// to one of `ids`. A field that is not an object stays an extra, written back as read.
pub(super) fn take_corner_names(
    extras: &mut Map<String, Value>,
    ids: &[String],
) -> BTreeMap<String, String> {
    // Read the field; anything but an object is left alone.
    let Some(Value::Object(fields)) = extras.get(CORNER_NAMES_FIELD) else {
        return BTreeMap::new();
    };
    let names = fields
        .iter()
        .filter(|(id, _)| ids.contains(id))
        .filter_map(|(id, v)| Some((id.clone(), clean_corner_name(v.as_str()?)?)))
        .collect();
    extras.remove(CORNER_NAMES_FIELD);
    names
}

/// `parts` with neighbours of one name that meet end to start made into one, so a corner
/// built from two elements (the usual hairpin) is one section.
fn join_touching(parts: Vec<LapSection>) -> Vec<LapSection> {
    let mut joined: Vec<LapSection> = Vec::with_capacity(parts.len());
    for part in parts {
        // Fold into the last part when it has the same name and ends where this begins.
        match joined.last_mut() {
            Some(last)
                if last.text == part.text && (part.start - last.end).abs() < JOIN_EPSILON =>
            {
                last.end = part.end;
            }
            _ => joined.push(part),
        }
    }
    joined
}

impl Document {
    /// The name of element `index`, if it has one.
    #[must_use]
    pub fn corner_name(&self, index: usize) -> Option<&str> {
        self.corner_names
            .get(self.ids.get(index)?)
            .map(String::as_str)
    }

    /// Names element `index` (see [`clean_corner_name`]); an empty name clears it.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`] for an index past the last element.
    pub fn set_corner_name(&mut self, index: usize, name: &str) -> Result<(), EditError> {
        let id = self
            .ids
            .get(index)
            .ok_or(EditError::NoSuchElement(index))?
            .clone();
        match clean_corner_name(name) {
            Some(kept) => self.corner_names.insert(id, kept),
            None => self.corner_names.remove(&id),
        };
        Ok(())
    }

    /// Writes the names into a save, when there are any.
    pub(super) fn write_corner_names(&self, save: &mut Map<String, Value>) {
        if !self.corner_names.is_empty() {
            save.insert(CORNER_NAMES_FIELD.to_owned(), json!(self.corner_names));
        }
    }

    /// Drops the name of the element at `index`, which is being removed.
    pub(super) fn drop_corner_name_on(&mut self, index: usize) {
        self.corner_names.remove(&self.ids[index]);
    }
}

impl Editor {
    /// Names element `index`; typing in one name is one undo step. Nothing is recorded
    /// when the name does not change.
    ///
    /// # Errors
    /// See [`Document::set_corner_name`].
    pub fn set_corner_name(
        &mut self,
        index: usize,
        name: &str,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{NAME_KEY}:{index}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.set_corner_name(index, name))
    }

    /// The named elements as parts of the exported lap, in lap order. The lap starts at
    /// plan distance `start_s` (the start line of the exported road); a part that runs
    /// over it ends before it starts, and `sections_ini` cuts it in two.
    #[must_use]
    pub fn lap_sections(&self, start_s: f64) -> Vec<LapSection> {
        let layout = self.layout();
        let mut parts: Vec<LapSection> = (0..self.document().ids().len())
            .filter_map(|i| {
                let text = self.document().corner_name(i)?.to_owned();
                let begin = layout.element_starts[i];
                let finish = begin + layout.element_length_m(i);
                let share = |s| lap_fraction(s, start_s, layout.length_m);
                // An element ending on the start line ends the lap, not begins it.
                let end = share(finish);
                let end = if end == 0.0 { LAP_END_SHARE } else { end };
                Some(LapSection {
                    start: share(begin),
                    end,
                    text,
                })
            })
            .collect();
        parts.sort_by(|a, b| a.start.total_cmp(&b.start));
        join_touching(parts)
    }
}

#[cfg(test)]
mod tests;
