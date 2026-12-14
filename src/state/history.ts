/**
 * Undo and redo history for the scenario (LINE-5, NFR-5).
 *
 * The history holds whole snapshots of the undoable data. Snapshots are plain,
 * immutable objects that share unchanged parts, so keeping a hundred costs little.
 * Rapid changes with the same key (one slider drag, one handle drag) merge into a
 * single step, so one gesture is one undo.
 *
 * @module state/history
 */

/** Most undo steps kept. LINE-5 asks for at least 50. */
export const HISTORY_LIMIT = 100

/** Changes with the same key closer together than this merge into one undo step, in milliseconds. */
export const MERGE_WINDOW_MS = 1000

/** Undo and redo stacks of snapshots. */
export interface History<Snapshot> {
  /** Earlier snapshots, oldest first. Undo restores the last one. */
  readonly past: readonly Snapshot[]
  /** Snapshots undone, most recently undone last. Redo restores the last one. */
  readonly future: readonly Snapshot[]
  /** Key of the last recorded change, for merging; null when the next change must start a new step. */
  readonly lastKey: string | null
  /** Clock time of the last recorded change, in milliseconds. */
  readonly lastAt: number
}

/** An empty history. */
export const EMPTY_HISTORY: History<never> = { past: [], future: [], lastKey: null, lastAt: 0 }

/**
 * Records a change: the snapshot from before it joins the undo stack and redo is cleared.
 *
 * @param history - Current history.
 * @param before - The undoable data as it was before the change.
 * @param key - Merge key; a change with the same key as the last one, inside the merge window, joins its step. Null never merges.
 * @param now - Clock time, milliseconds.
 * @returns The new history.
 */
export function record<S>(history: History<S>, before: S, key: string | null, now: number): History<S> {
  // Step 1: the same gesture continuing: keep the step that already holds its starting point.
  const merging = key !== null && key === history.lastKey && now - history.lastAt < MERGE_WINDOW_MS
  if (merging) return { ...history, future: [], lastAt: now }
  // Step 2: a new step, dropping the oldest when the stack is full.
  const past = [...history.past, before].slice(-HISTORY_LIMIT)
  return { past, future: [], lastKey: key, lastAt: now }
}

/**
 * Steps back one change.
 *
 * @param history - Current history.
 * @param current - The undoable data as it is now, which redo will restore.
 * @returns The snapshot to restore and the new history, or null when there is nothing to undo.
 */
export function undo<S>(history: History<S>, current: S): { snapshot: S; history: History<S> } | null {
  // Pop the undo stack and push the current data onto the redo stack; the next change starts a fresh step.
  const snapshot = history.past.at(-1)
  if (snapshot === undefined) return null
  return { snapshot, history: { past: history.past.slice(0, -1), future: [...history.future, current], lastKey: null, lastAt: 0 } }
}

/**
 * Steps forward one undone change.
 *
 * @param history - Current history.
 * @param current - The undoable data as it is now, which undo will restore.
 * @returns The snapshot to restore and the new history, or null when there is nothing to redo.
 */
export function redo<S>(history: History<S>, current: S): { snapshot: S; history: History<S> } | null {
  // Pop the redo stack and push the current data back onto the undo stack.
  const snapshot = history.future.at(-1)
  if (snapshot === undefined) return null
  return { snapshot, history: { past: [...history.past, current], future: history.future.slice(0, -1), lastKey: null, lastAt: 0 } }
}
