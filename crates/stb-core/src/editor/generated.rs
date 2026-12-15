//! Remembering which elements auto-close made (B-03), so pressing it again replaces
//! them instead of piling more on top.
//!
//! The memory is the element's id and its settings as made. An element the user has
//! since edited no longer matches and is treated as theirs. The memory lives in the
//! document (so undo keeps it in step) but is not saved to files.

use super::document::{Document, EditError, MIN_ELEMENTS};
use crate::layout::ElementSpec;

impl Document {
    /// Whether the element at `index` is still exactly as auto-close made it.
    fn is_generated(&self, index: usize) -> bool {
        self.ids
            .get(index)
            .zip(self.track.elements.get(index))
            .is_some_and(|(id, element)| {
                self.generated
                    .iter()
                    .any(|(gid, spec)| gid == id && spec == element)
            })
    }

    /// Removes the run of untouched auto-closed elements at the end of the layout, never
    /// going below [`MIN_ELEMENTS`]. Returns how many went.
    ///
    /// # Errors
    /// Any error from removing an element.
    pub(super) fn remove_generated_tail(&mut self) -> Result<usize, EditError> {
        let mut removed = 0;
        while self.track.elements.len() > MIN_ELEMENTS
            && self.is_generated(self.track.elements.len() - 1)
        {
            self.remove(self.track.elements.len() - 1)?;
            removed += 1;
        }
        self.generated.clear();
        Ok(removed)
    }

    /// Remembers the elements from `first` to the end as made by auto-close.
    pub(super) fn mark_generated(&mut self, first: usize) {
        self.generated = (first..self.track.elements.len())
            .map(|i| (self.ids[i].clone(), self.track.elements[i].clone()))
            .collect();
    }

    /// The elements auto-close made and the user has not touched, in order.
    #[must_use]
    pub fn generated_elements(&self) -> Vec<&ElementSpec> {
        (0..self.track.elements.len())
            .filter(|&i| self.is_generated(i))
            .map(|i| &self.track.elements[i])
            .collect()
    }
}

#[cfg(test)]
mod tests;
