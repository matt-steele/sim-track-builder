// Undo history: steps, merging of one gesture, the step limit and redo (LINE-5, NFR-5).
import { describe, expect, it } from 'vitest'
import { EMPTY_HISTORY, HISTORY_LIMIT, MERGE_WINDOW_MS, record, redo, undo, type History } from './history'

describe('undo history', () => {
  it('keeps at least 50 steps and at most the limit (LINE-5)', () => {
    let h: History<number> = EMPTY_HISTORY
    for (let i = 0; i < HISTORY_LIMIT + 20; i++) h = record(h, i, null, i * 10_000)
    expect(HISTORY_LIMIT).toBeGreaterThanOrEqual(50)
    expect(h.past).toHaveLength(HISTORY_LIMIT)
    expect(h.past[0]).toBe(20)
  })

  it('merges changes with the same key inside the window into one step', () => {
    let h: History<number> = EMPTY_HISTORY
    h = record(h, 1, 'slider', 0)
    h = record(h, 2, 'slider', MERGE_WINDOW_MS / 2)
    h = record(h, 3, 'slider', MERGE_WINDOW_MS)
    expect(h.past).toEqual([1])
    h = record(h, 4, 'slider', 10 * MERGE_WINDOW_MS)
    h = record(h, 5, 'other', 10 * MERGE_WINDOW_MS + 1)
    expect(h.past).toEqual([1, 4, 5])
  })

  it('undoes and redoes, and a new change clears redo', () => {
    let h: History<string> = record(EMPTY_HISTORY, 'a', null, 0)
    const back = undo(h, 'b')!
    expect(back.snapshot).toBe('a')
    const forward = redo(back.history, 'a')!
    expect(forward.snapshot).toBe('b')
    h = record(back.history, 'a', null, 1)
    expect(h.future).toHaveLength(0)
    expect(undo(EMPTY_HISTORY, 'x')).toBeNull()
    expect(redo(EMPTY_HISTORY, 'x')).toBeNull()
  })

  it('never merges the first change after an undo into an older step', () => {
    const h = record(EMPTY_HISTORY, 1, 'k', 0)
    const back = undo(h, 2)!
    expect(record(back.history, 1, 'k', 1).past).toEqual([1])
  })
})
