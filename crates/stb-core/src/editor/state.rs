//! The editor: a document, its built layout, undo history and the selection.
//! Every edit is tried on a copy and kept only if the layout still builds, so the
//! layout the preview draws and the export writes always matches the document.

use std::mem;

use serde_json::Value;

use super::anchor::Anchor;
use super::document::{Document, EditError};
use super::element::ElementKind;
use super::history::History;
use super::line_state::racing_line;
use crate::layout::{Layout, Pose, build_layout, rotate_pose};

/// Merge key for rotate drags.
const ROTATE_KEY: &str = "rotate";
/// Merge key for the all-widths control.
const WIDTHS_KEY: &str = "widths";

/// Where an edited layout goes on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Placement {
    /// Moved to best match the layout before the gesture, so it holds still overall.
    HoldStill,
    /// Exactly where the edit puts it (rotating, opening a file).
    AsEdited,
}

/// The layout being edited, with undo and a selected element.
#[derive(Debug, Clone)]
pub struct Editor {
    /// The document.
    pub(super) doc: Document,
    /// The document's layout, rebuilt on every change.
    pub(super) layout: Layout,
    /// Undo and redo snapshots of the document.
    pub(super) history: History<Document>,
    /// Id of the selected element, if any.
    pub(super) selected: Option<String>,
    /// The layout from before the current gesture, which held-still edits match.
    pub(super) anchor: Option<Anchor>,
    /// The racing line on the layout, with the document's line edits (LINE-1 to LINE-5).
    pub(super) line: crate::line::RacingLine,
}

impl Default for Editor {
    /// An editor holding the default document.
    fn default() -> Self {
        let doc = Document::default();
        let layout = build_layout(doc.track()).expect("the default layout always builds");
        let line = racing_line(&doc, &layout);
        Self {
            doc,
            layout,
            history: History::default(),
            selected: None,
            anchor: None,
            line,
        }
    }
}

impl Editor {
    /// The document.
    #[must_use]
    pub fn document(&self) -> &Document {
        &self.doc
    }

    /// The current layout.
    #[must_use]
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// Index of the selected element, if any.
    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        let id = self.selected.as_ref()?;
        self.doc.ids().iter().position(|i| i == id)
    }

    /// Selects the element at `index`, or clears the selection with `None`. Not an undo step.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`] past the end.
    pub fn select(&mut self, index: Option<usize>) -> Result<(), EditError> {
        self.selected = match index {
            Some(i) => Some(
                self.doc
                    .ids()
                    .get(i)
                    .ok_or(EditError::NoSuchElement(i))?
                    .clone(),
            ),
            None => None,
        };
        Ok(())
    }

    /// Runs `edit` on a copy; keeps it, with an undo step, only if the layout builds.
    /// `edit` returns the index to select, if any. An edit that changes nothing records nothing.
    fn apply<F>(&mut self, key: Option<&str>, now_ms: u64, edit: F) -> Result<(), EditError>
    where
        F: FnOnce(&mut Document) -> Result<Option<usize>, EditError>,
    {
        self.apply_placed(Placement::HoldStill, key, now_ms, edit)
    }

    /// As [`Self::apply`], placing the result as `placement` says.
    pub(super) fn apply_placed<F>(
        &mut self,
        placement: Placement,
        key: Option<&str>,
        now_ms: u64,
        edit: F,
    ) -> Result<(), EditError>
    where
        F: FnOnce(&mut Document) -> Result<Option<usize>, EditError>,
    {
        let mut next = self.doc.clone();
        let pick = edit(&mut next)?;
        if next == self.doc {
            return Ok(());
        }
        let mut layout = build_layout(next.track()).map_err(EditError::Layout)?;
        if placement == Placement::HoldStill {
            layout = self.hold_still(&mut next, layout, key, now_ms)?;
        } else {
            self.anchor = None;
        }
        // The line is built on the final, placed layout.
        self.line = racing_line(&next, &layout);
        self.layout = layout;
        self.history
            .record(mem::replace(&mut self.doc, next), key, now_ms);
        if pick.is_some() {
            self.select(pick)?;
        } else if self.selected().is_none() {
            self.selected = None;
        }
        Ok(())
    }

    /// Moves `next` (built as `layout`) to best match the layout from before this
    /// gesture, so the track holds still overall; returns the moved layout. A new
    /// gesture takes the current layout as its anchor, so one drag never drifts.
    fn hold_still(
        &mut self,
        next: &mut Document,
        layout: Layout,
        key: Option<&str>,
        now_ms: u64,
    ) -> Result<Layout, EditError> {
        if self.anchor.is_none() || !self.history.continues(key, now_ms) {
            self.anchor = Some(Anchor::of(&self.doc, &self.layout));
        }
        let motion = self
            .anchor
            .as_ref()
            .and_then(|a| a.motion_to(next, &layout));
        let Some(motion) = motion else {
            return Ok(layout);
        };
        next.move_by(motion);
        build_layout(next.track()).map_err(EditError::Layout)
    }

    /// Adds an element at the open end and selects it.
    ///
    /// # Errors
    /// See [`Document::append`].
    pub fn append(&mut self, kind: ElementKind, now_ms: u64) -> Result<(), EditError> {
        self.apply(None, now_ms, |d| d.append(kind).map(Some))
    }

    /// Adds an element before the first and selects it.
    ///
    /// # Errors
    /// See [`Document::prepend`].
    pub fn prepend(&mut self, kind: ElementKind, now_ms: u64) -> Result<(), EditError> {
        self.apply(None, now_ms, |d| d.prepend(kind).map(Some))
    }

    /// Inserts an element at the seam before `index` and selects it.
    ///
    /// # Errors
    /// See [`Document::insert`].
    pub fn insert(
        &mut self,
        kind: ElementKind,
        index: usize,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply(None, now_ms, |d| d.insert(kind, index).map(Some))
    }

    /// Removes an element.
    ///
    /// # Errors
    /// See [`Document::remove`].
    pub fn remove(&mut self, index: usize, now_ms: u64) -> Result<(), EditError> {
        self.apply(None, now_ms, |d| d.remove(index).map(|()| None))
    }

    /// Changes an element's kind.
    ///
    /// # Errors
    /// See [`Document::change_kind`].
    pub fn change_kind(
        &mut self,
        index: usize,
        kind: ElementKind,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply(None, now_ms, |d| d.change_kind(index, kind).map(|()| None))
    }

    /// Sets one field of an element. Rapid changes to the same field make one undo step.
    ///
    /// # Errors
    /// See [`Document::set_field`].
    pub fn set_field(
        &mut self,
        index: usize,
        name: &str,
        value: Value,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!(
            "field:{}:{name}",
            self.doc
                .ids()
                .get(index)
                .ok_or(EditError::NoSuchElement(index))?
        );
        self.apply(Some(&key), now_ms, |d| {
            d.set_field(index, name, value).map(|()| None)
        })
    }

    /// Sets every element's width. Rapid changes make one undo step.
    ///
    /// # Errors
    /// [`EditError::Layout`] if the layout would not build.
    pub fn set_all_widths(&mut self, width_m: f64, now_ms: u64) -> Result<(), EditError> {
        self.apply(Some(WIDTHS_KEY), now_ms, |d| {
            d.set_all_widths(width_m);
            Ok(None)
        })
    }

    /// Closes the layout into a circuit, or opens it.
    ///
    /// # Errors
    /// Never in practice; kept for a uniform API.
    pub fn set_closed(&mut self, closed: bool, now_ms: u64) -> Result<(), EditError> {
        self.apply(None, now_ms, |d| {
            d.set_closed(closed);
            Ok(None)
        })
    }

    /// Turns the layout to `rotation_rad` about its own centre. One drag is one undo step.
    ///
    /// # Errors
    /// [`EditError::Layout`] if the layout would not build.
    pub fn rotate_to(&mut self, rotation_rad: f64, now_ms: u64) -> Result<(), EditError> {
        let pivot = self.rotation_pivot();
        self.apply_placed(Placement::AsEdited, Some(ROTATE_KEY), now_ms, |d| {
            d.rotate_to(rotation_rad, pivot);
            Ok(None)
        })
    }

    /// Replaces the document with an opened file or preset, clearing the selection. Undoable.
    ///
    /// # Errors
    /// [`EditError::Layout`] if the file's layout cannot be built.
    pub fn open(&mut self, doc: Document, now_ms: u64) -> Result<(), EditError> {
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            *d = doc;
            Ok(None)
        })?;
        self.selected = None;
        Ok(())
    }

    /// Steps back one edit; false when there is none.
    pub fn undo(&mut self) -> bool {
        let Some(snapshot) = self.history.undo(self.doc.clone()) else {
            return false;
        };
        self.restore(snapshot);
        true
    }

    /// Steps forward one undone edit; false when there is none.
    pub fn redo(&mut self) -> bool {
        let Some(snapshot) = self.history.redo(self.doc.clone()) else {
            return false;
        };
        self.restore(snapshot);
        true
    }

    /// True when there is an edit to undo.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// True when there is an edit to redo.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// Puts back a snapshot. Snapshots were all built when recorded, so they build again.
    fn restore(&mut self, mut snapshot: Document) {
        // Where the track exports to is not an edit, so undo and redo leave it alone.
        snapshot.keep_export_target(&self.doc);
        if let Ok(layout) = build_layout(snapshot.track()) {
            self.layout = layout;
        }
        self.line = racing_line(&snapshot, &self.layout);
        self.doc = snapshot;
        self.anchor = None;
        if self.selected().is_none() {
            self.selected = None;
        }
    }

    /// The point a rotation turns about: the centre of the layout's box, measured
    /// unrotated, so repeated turns do not drift (TRK-18). Plan metres `(x, y)`.
    #[must_use]
    pub fn rotation_pivot(&self) -> (f64, f64) {
        let rotation = self.doc.track().rotation_rad.unwrap_or(0.0);
        let (mut lo, mut hi) = (
            (f64::INFINITY, f64::INFINITY),
            (f64::NEG_INFINITY, f64::NEG_INFINITY),
        );
        for sample in &self.layout.samples {
            let p = rotate_pose(sample.pose, -rotation);
            lo = (lo.0.min(p.x), lo.1.min(p.y));
            hi = (hi.0.max(p.x), hi.1.max(p.y));
        }
        let centre = Pose {
            x: f64::midpoint(lo.0, hi.0),
            y: f64::midpoint(lo.1, hi.1),
            heading: 0.0,
        };
        let world = rotate_pose(centre, rotation);
        (world.x, world.y)
    }
}

#[cfg(test)]
mod tests;
