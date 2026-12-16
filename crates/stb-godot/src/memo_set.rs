//! A cache of costly results for a list of inputs (T-163): the many-entry sibling of
//! [`crate::memo::Memo`]. It keeps one result per input from the last call, and on the
//! next call makes results only for the inputs that are new.
//!
//! The drivable areas' ground is solved per cluster of touching areas. Dragging one
//! area's point changes one cluster; the others' ground is the same as before, so
//! it is handed back instead of solved again.

use std::cell::RefCell;

/// The results for the inputs of the last call, kept with those inputs.
///
/// It holds only the last call's entries, so its memory is bounded by one list of
/// inputs and results; results for inputs that went away are dropped at once.
#[derive(Debug, Clone)]
pub struct MemoSet<K, V> {
    /// The inputs and results of the last call, in that call's order.
    kept: RefCell<Vec<(K, V)>>,
    /// How many calls changed the results (made, dropped or reordered one); see
    /// [`MemoSet::changes`].
    changes: RefCell<u64>,
}

impl<K, V> Default for MemoSet<K, V> {
    /// An empty cache.
    fn default() -> Self {
        Self {
            kept: RefCell::new(Vec::new()),
            changes: RefCell::new(0),
        }
    }
}

impl<K: PartialEq, V: Clone> MemoSet<K, V> {
    /// The results for `keys`, in their order: a kept result for each key equal to
    /// one of the last call's, and new ones from `make` for the rest. `make` is called
    /// once, with every new key together (so it can work on them side by side), and
    /// must return one result per key, in order. The kept entries become exactly
    /// `keys` and their results.
    ///
    /// # Panics
    /// If `make` returns a different number of results than it was given keys.
    pub fn get_all(&self, keys: Vec<K>, make: impl FnOnce(&[&K]) -> Vec<V>) -> Vec<V> {
        // Take each key's kept result, if any, noting whether it sat at the same place.
        // Nothing stays borrowed while `make` runs.
        let mut old: Vec<Option<(K, V)>> = std::mem::take(&mut *self.kept.borrow_mut())
            .into_iter()
            .map(Some)
            .collect();
        let mut moved = false;
        let found: Vec<Option<V>> = keys
            .iter()
            .enumerate()
            .map(|(place, key)| {
                let at = old
                    .iter()
                    .position(|entry| entry.as_ref().is_some_and(|(kept, _)| kept == key))?;
                moved |= at != place;
                old[at].take().map(|(_, value)| value)
            })
            .collect();
        // Make the missing ones in one batch.
        let missing: Vec<&K> = keys
            .iter()
            .zip(&found)
            .filter_map(|(key, value)| value.is_none().then_some(key))
            .collect();
        let fresh = if missing.is_empty() {
            Vec::new()
        } else {
            make(&missing)
        };
        assert_eq!(fresh.len(), missing.len(), "one result per new key");
        // Anything made, moved or left over from last time means the results changed.
        if !fresh.is_empty() || moved || old.iter().any(Option::is_some) {
            *self.changes.borrow_mut() += 1;
        }
        // Fill the gaps in order and keep this call's entries.
        let mut fresh = fresh.into_iter();
        let values: Vec<V> = found
            .into_iter()
            .map(|value| value.unwrap_or_else(|| fresh.next().expect("counted above")))
            .collect();
        *self.kept.borrow_mut() = keys.into_iter().zip(values.iter().cloned()).collect();
        values
    }

    /// How many calls changed the results: made a new one, dropped an old one or
    /// returned them in a new order. It
    /// changes exactly when [`MemoSet::get_all`] may return different results, so a
    /// caller holding something built from them can tell whether it is current.
    #[must_use]
    pub fn changes(&self) -> u64 {
        *self.changes.borrow()
    }

    /// The kept results, in the last call's order, without changing anything; for
    /// tests that check which results were reused.
    #[cfg(test)]
    pub(crate) fn kept_values(&self) -> Vec<V> {
        self.kept.borrow().iter().map(|(_, v)| v.clone()).collect()
    }
}

#[cfg(test)]
mod tests;
