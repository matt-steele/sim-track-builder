//! Undo and redo history (NFR-5), a port of the web app's `state/history`.
//!
//! The history holds whole snapshots of the undoable data. Rapid changes with
//! the same key (one slider drag) merge into one step, so one gesture is one undo.

/// Most undo steps kept. NFR-5 asks for at least 50.
pub const HISTORY_LIMIT: usize = 100;
/// Changes with the same key closer together than this merge into one step, milliseconds.
pub const MERGE_WINDOW_MS: u64 = 1000;

/// Undo and redo stacks of snapshots.
#[derive(Debug, Clone, PartialEq)]
pub struct History<S> {
    /// Earlier snapshots, oldest first. Undo restores the last one.
    past: Vec<S>,
    /// Undone snapshots, most recently undone last. Redo restores the last one.
    future: Vec<S>,
    /// Key of the last recorded change; `None` when the next change starts a new step.
    last_key: Option<String>,
    /// Clock time of the last recorded change, milliseconds.
    last_at: u64,
}

impl<S> Default for History<S> {
    /// An empty history.
    fn default() -> Self {
        Self {
            past: Vec::new(),
            future: Vec::new(),
            last_key: None,
            last_at: 0,
        }
    }
}

impl<S> History<S> {
    /// Records a change: `before` joins the undo stack and redo is cleared.
    ///
    /// A change whose `key` matches the last one within [`MERGE_WINDOW_MS`] joins
    /// that step instead, so the step keeps the state from before the gesture.
    pub fn record(&mut self, before: S, key: Option<&str>, now_ms: u64) {
        self.future.clear();
        let merging = key.is_some()
            && key == self.last_key.as_deref()
            && now_ms.saturating_sub(self.last_at) < MERGE_WINDOW_MS;
        self.last_at = now_ms;
        if merging {
            return;
        }
        self.last_key = key.map(str::to_owned);
        if self.past.len() == HISTORY_LIMIT {
            self.past.remove(0);
        }
        self.past.push(before);
    }

    /// Steps back: returns the snapshot to restore, after saving `current` for redo.
    pub fn undo(&mut self, current: S) -> Option<S> {
        let snapshot = self.past.pop()?;
        self.future.push(current);
        self.last_key = None;
        Some(snapshot)
    }

    /// Steps forward: returns the snapshot to restore, after saving `current` for undo.
    pub fn redo(&mut self, current: S) -> Option<S> {
        let snapshot = self.future.pop()?;
        self.past.push(current);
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
