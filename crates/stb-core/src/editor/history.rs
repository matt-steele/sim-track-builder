//! Undo and redo for the editor (NFR-5), a port of the web app's `state/history`.
//!
//! The history keeps whole snapshots. Rapid changes with the same key (one slider
//! drag, one rotate drag) merge into a single step, so one gesture is one undo.

use std::collections::VecDeque;

/// Most undo steps kept. NFR-5 asks for at least 50.
pub const HISTORY_LIMIT: usize = 100;
/// Changes with the same key closer together than this merge into one step, milliseconds.
pub const MERGE_WINDOW_MS: u64 = 1000;

/// Undo and redo stacks of snapshots.
#[derive(Debug, Clone, PartialEq)]
pub struct History<S> {
    /// Earlier snapshots, oldest first; undo restores the last.
    past: VecDeque<S>,
    /// Undone snapshots, most recently undone last; redo restores the last.
    future: Vec<S>,
    /// Key of the last recorded change, or `None` when the next change starts a new step.
    last_key: Option<String>,
    /// Clock time of the last recorded change, milliseconds.
    last_at: u64,
}

impl<S> Default for History<S> {
    /// An empty history.
    fn default() -> Self {
        Self {
            past: VecDeque::new(),
            future: Vec::new(),
            last_key: None,
            last_at: 0,
        }
    }
}

impl<S> History<S> {
    /// Records a change: `before` joins the undo stack and redo is cleared. A change
    /// with the same `key` as the last, inside the merge window, joins its step instead.
    pub fn record(&mut self, before: S, key: Option<&str>, now_ms: u64) {
        self.future.clear();
        // The same gesture continuing keeps the step that holds its starting point.
        let merging = self.continues(key, now_ms);
        self.last_at = now_ms;
        if merging {
            return;
        }
        // A new step, dropping the oldest when the stack is full.
        if self.past.len() == HISTORY_LIMIT {
            self.past.pop_front();
        }
        self.past.push_back(before);
        self.last_key = key.map(str::to_owned);
    }

    /// True when a change with `key` at `now_ms` would join the last step: the
    /// same gesture, inside the merge window.
    #[must_use]
    pub fn continues(&self, key: Option<&str>, now_ms: u64) -> bool {
        key.is_some()
            && key == self.last_key.as_deref()
            && now_ms.saturating_sub(self.last_at) < MERGE_WINDOW_MS
    }

    /// Steps back: returns the snapshot to restore, keeping `current` for redo.
    pub fn undo(&mut self, current: S) -> Option<S> {
        let snapshot = self.past.pop_back()?;
        self.future.push(current);
        self.last_key = None;
        Some(snapshot)
    }

    /// Steps forward: returns the snapshot to restore, keeping `current` for undo.
    pub fn redo(&mut self, current: S) -> Option<S> {
        let snapshot = self.future.pop()?;
        self.past.push_back(current);
        self.last_key = None;
        Some(snapshot)
    }

    /// True when there is a step to undo.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    /// True when there is a step to redo.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
}

#[cfg(test)]
mod tests;
