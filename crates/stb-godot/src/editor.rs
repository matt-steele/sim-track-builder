//! The top-down track editor's state (VIZ-12): the layout being built, the
//! selected element, undo history and the geometry rebuilt after every edit.
//!
//! Plain Rust with no Godot types, so it is fully unit tested; `lib.rs` only
//! forwards calls to it. A port of the web app's `state/scenario-store`.

pub mod export;
pub mod fields;
pub mod history;
pub mod io;
pub mod kinds;
pub mod preview;

use stb_core::layout::{Layout, TrackSpec, build_layout, exit_width_m};

use fields::Field;
use history::History;
use kinds::{ElementKind, KindMemory};

/// Fewest elements a layout may have (TRK-1).
pub const MIN_ELEMENTS: usize = 2;
/// Width of the starting layout, metres.
pub const START_WIDTH_M: f64 = 8.0;
/// Merge key for one drag of the whole-track width.
const ALL_WIDTHS_KEY: &str = "all-widths";

/// The part of the state that undo and redo restore: everything the user edits.
#[derive(Debug, Clone, PartialEq)]
struct Snapshot {
    /// The layout.
    track: TrackSpec,
    /// Per element, the settings it last had as each type.
    memory: Vec<KindMemory>,
}

/// The editor's state.
#[derive(Debug, Clone)]
pub struct Editor {
    /// What the user has built.
    doc: Snapshot,
    /// Index of the element open in the editor.
    selected: Option<usize>,
    /// Undo and redo stacks.
    history: History<Snapshot>,
    /// The geometry for `doc.track`, or why it could not be built.
    layout: Result<Layout, String>,
}

impl Default for Editor {
    /// The starting layout: a straight into a 120° right-hander and out onto another straight.
    fn default() -> Self {
        let elements = [
            ElementKind::Straight,
            ElementKind::Corner,
            ElementKind::Straight,
        ]
        .map(|k| k.create(START_WIDTH_M))
        .to_vec();
        Self::with_track(TrackSpec {
            elements,
            ..TrackSpec::default()
        })
    }
}

impl Editor {
    /// An editor holding `track`, with no history and nothing selected.
    #[must_use]
    pub fn with_track(track: TrackSpec) -> Self {
        let memory = vec![KindMemory::default(); track.elements.len()];
        let mut editor = Self {
            doc: Snapshot { track, memory },
            selected: None,
            history: History::default(),
            layout: Err(String::new()),
        };
        editor.rebuild();
        editor
    }

    /// The layout being edited.
    #[must_use]
    pub fn track(&self) -> &TrackSpec {
        &self.doc.track
    }

    /// The built geometry, or why the layout cannot be built.
    ///
    /// # Errors
    /// The build error as text for the UI.
    pub fn layout(&self) -> Result<&Layout, &str> {
        self.layout.as_ref().map_err(String::as_str)
    }

    /// The selected element's index.
    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Opens an element in the editor, or closes it with `None` or an index past the end.
    pub fn select(&mut self, index: Option<usize>) {
        self.selected = index.filter(|&i| i < self.doc.track.elements.len());
    }

    /// True when there is an edit to undo.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// True when there is an undone edit to redo.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// Rebuilds the geometry after the layout changed.
    fn rebuild(&mut self) {
        self.layout = build_layout(&self.doc.track).map_err(|e| e.to_string());
    }

    /// Records an undo step, applies `change` and rebuilds.
    fn commit(&mut self, key: Option<&str>, now_ms: u64, change: impl FnOnce(&mut Snapshot)) {
        self.history.record(self.doc.clone(), key, now_ms);
        change(&mut self.doc);
        self.rebuild();
    }

    /// The element at `index`, checked.
    fn check_index(&self, index: usize) -> Result<(), String> {
        if index < self.doc.track.elements.len() {
            Ok(())
        } else {
            Err(format!("there is no element {}", index + 1))
        }
    }

    /// Adds a new element after the selected one, or at the end with nothing
    /// selected, and selects it. It starts at the width the element before it ends at (TRK-8).
    pub fn add(&mut self, kind: ElementKind) {
        let elements = &self.doc.track.elements;
        let at = self.selected.map_or(elements.len(), |i| i + 1);
        let width = elements
            .get(at.wrapping_sub(1))
            .map_or(START_WIDTH_M, exit_width_m);
        self.commit(None, 0, |doc| {
            doc.track.elements.insert(at, kind.create(width));
            doc.memory.insert(at, KindMemory::default());
        });
        self.selected = Some(at);
    }

    /// Removes an element, unless the layout would drop below [`MIN_ELEMENTS`].
    ///
    /// # Errors
    /// A message for a bad index or a layout at the minimum.
    pub fn remove(&mut self, index: usize) -> Result<(), String> {
        self.check_index(index)?;
        if self.doc.track.elements.len() <= MIN_ELEMENTS {
            return Err(format!("a track needs at least {MIN_ELEMENTS} elements"));
        }
        self.commit(None, 0, |doc| {
            doc.track.elements.remove(index);
            doc.memory.remove(index);
        });
        self.selected = match self.selected {
            Some(s) if s == index => None,
            Some(s) if s > index => Some(s - 1),
            other => other,
        };
        Ok(())
    }

    /// Changes an element's type, restoring that type's last settings if it had any (TRK-1).
    ///
    /// # Errors
    /// A message for a bad index.
    pub fn change_kind(&mut self, index: usize, kind: ElementKind) -> Result<(), String> {
        self.check_index(index)?;
        if ElementKind::of(&self.doc.track.elements[index]) != kind {
            self.commit(None, 0, |doc| {
                kinds::switch_kind(&mut doc.track.elements[index], kind, &mut doc.memory[index]);
            });
        }
        Ok(())
    }

    /// Sets one field of an element. Rapid changes to the same field are one undo step.
    ///
    /// # Errors
    /// A message for a bad index, a field the element lacks, or a value that is not a number.
    pub fn set_field(
        &mut self,
        index: usize,
        field: Field,
        value: f64,
        now_ms: u64,
    ) -> Result<(), String> {
        self.check_index(index)?;
        let mut element = self.doc.track.elements[index].clone();
        fields::set(&mut element, field, value)?;
        let key = format!("field:{index}:{}", field.name());
        self.commit(Some(&key), now_ms, |doc| {
            doc.track.elements[index] = element;
        });
        Ok(())
    }

    /// Returns a straight's or chicane's length to automatic (TRK-3).
    ///
    /// # Errors
    /// A message for a bad index.
    pub fn reset_length(&mut self, index: usize) -> Result<(), String> {
        self.check_index(index)?;
        if !fields::length_is_auto(&self.doc.track.elements[index]) {
            self.commit(None, 0, |doc| {
                fields::reset_length(&mut doc.track.elements[index]);
            });
        }
        Ok(())
    }

    /// Sets every element to one width (TRK-2). One drag is one undo step.
    ///
    /// # Errors
    /// A message for a width that is not a number.
    pub fn set_all_widths(&mut self, width_m: f64, now_ms: u64) -> Result<(), String> {
        let mut elements = self.doc.track.elements.clone();
        for element in &mut elements {
            fields::set(element, Field::Width, width_m)?;
        }
        self.commit(Some(ALL_WIDTHS_KEY), now_ms, |doc| {
            doc.track.elements = elements;
        });
        Ok(())
    }

    /// Closes the layout into a circuit, or opens it again (TRK-12).
    pub fn set_closed(&mut self, closed: bool) {
        if self.doc.track.closed != closed {
            self.commit(None, 0, |doc| doc.track.closed = closed);
        }
    }

    /// Opens a track file in place of the current layout. Undoable, so a mistaken load costs nothing.
    ///
    /// # Errors
    /// The reason the text is not a usable track file; the layout is unchanged.
    pub fn load(&mut self, text: &str) -> Result<(), String> {
        let track = io::load_text(text)?;
        let count = track.elements.len();
        if count < MIN_ELEMENTS {
            return Err(format!("a track needs at least {MIN_ELEMENTS} elements"));
        }
        self.commit(None, 0, |doc| {
            *doc = Snapshot {
                track,
                memory: vec![KindMemory::default(); count],
            };
        });
        self.selected = None;
        Ok(())
    }

    /// The layout as save-file text.
    #[must_use]
    pub fn save_text(&self) -> String {
        io::save_text(&self.doc.track)
    }

    /// Steps back one edit, if there is one.
    pub fn undo(&mut self) {
        if let Some(snapshot) = self.history.undo(self.doc.clone()) {
            self.restore(snapshot);
        }
    }

    /// Steps forward one undone edit, if there is one.
    pub fn redo(&mut self) {
        if let Some(snapshot) = self.history.redo(self.doc.clone()) {
            self.restore(snapshot);
        }
    }

    /// Puts back a snapshot, keeping the selection only if that element still exists.
    fn restore(&mut self, snapshot: Snapshot) {
        self.doc = snapshot;
        self.select(self.selected);
        self.rebuild();
    }
}

#[cfg(test)]
mod tests;
