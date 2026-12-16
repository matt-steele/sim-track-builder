//! A one-entry cache for a costly result (T-162): it keeps the last result with the
//! input it was made from, and hands it back while the input stays the same.
//!
//! The editor redraws after every edit, but most edits leave most of the track
//! alone: moving a kerb changes nothing about the ground under the drivable areas.
//! Comparing the inputs is far cheaper than solving the ground again, and unlike a
//! "changed" flag set by each edit it cannot be forgotten by a new kind of edit.

use std::cell::RefCell;

/// The last result of a costly function, kept with the input it came from.
///
/// Interior mutability lets a read-only query fill it. It holds one entry, so its
/// memory is bounded by one input and one result.
#[derive(Debug, Clone)]
pub struct Memo<K, V> {
    /// The input and result last made, if any.
    last: RefCell<Option<(K, V)>>,
    /// How many times a result was made; see [`Memo::made`].
    made: RefCell<u64>,
}

impl<K, V> Default for Memo<K, V> {
    /// An empty cache.
    fn default() -> Self {
        Self {
            last: RefCell::new(None),
            made: RefCell::new(0),
        }
    }
}

impl<K: PartialEq, V: Clone> Memo<K, V> {
    /// The result for `key`: the kept one when `key` equals the last input, else a
    /// new one from `make`, which is then kept in place of the old.
    pub fn get_or(&self, key: K, make: impl FnOnce(&K) -> V) -> V {
        // The kept result, when the input is unchanged.
        if let Some((kept, value)) = self.last.borrow().as_ref()
            && *kept == key
        {
            return value.clone();
        }
        // Otherwise make a new one. Nothing is borrowed while `make` runs, so it
        // may read this cache again without a panic.
        let value = make(&key);
        *self.last.borrow_mut() = Some((key, value.clone()));
        *self.made.borrow_mut() += 1;
        value
    }

    /// How many results this cache has made. It changes exactly when the result
    /// [`Memo::get_or`] returns may have changed, so a caller holding a copy of the
    /// result (meshes already sent to the GPU) can tell whether its copy is current.
    #[must_use]
    pub fn made(&self) -> u64 {
        *self.made.borrow()
    }
}

#[cfg(test)]
mod tests;
