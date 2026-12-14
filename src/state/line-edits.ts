/**
 * The user's changes to the racing line (LINE-3, LINE-5): moved default points and points
 * added by tapping the track. Pure helpers, and the store actions built on them.
 *
 * @module state/line-edits
 */
import type { AddedPoint, CornerHandleKind, HandleEdit } from '@core/line'

/** The line fields of the scenario state. */
export interface LineFields {
  /** The user's moves of the default entry, apex and exit points, by id. Empty means the default line. */
  readonly lineEdits: Readonly<Record<string, HandleEdit>>
  /** Points the user added by tapping the track, in any order. */
  readonly addedPoints: readonly AddedPoint[]
}

/** The line's store actions. */
export interface LineActions {
  /** Moves a line handle: a distance along the track from its default place and an offset across it (LINE-3). One drag is one undo step. */
  moveHandle(id: string, edit: HandleEdit): void
  /** Adds a point to the line, as an entry, apex or exit when one is given (LINE-3). Undoable. Returns its id. */
  addPoint(trackS: number, offsetM: number, kind?: CornerHandleKind): string
  /** Moves an added point to a new centreline distance and offset. One drag is one undo step. */
  movePoint(point: AddedPoint): void
  /** Removes an added point. Undoable. */
  removePoint(id: string): void
  /** Removes one of the line's own entry, apex or exit points; reset line and undo bring it back. Undoable. */
  removeHandle(id: string): void
  /** Puts the line back to the default line: no moved or added points (LINE-5). Undoable. */
  resetLine(): void
}

/** Applies an edit with an undo step; the scenario store's own commit, handed in so this file need not import the store. */
export type LineCommit = (patch: Partial<LineFields>, key?: string | null) => void

/** The line fields of a fresh scenario: the default line. */
export const DEFAULT_LINE: LineFields = { lineEdits: {}, addedPoints: [] }

/**
 * The id for the next added point: one more than the largest `u<number>` in use.
 *
 * @param points - The points already added.
 * @returns A new id, such as "u4".
 */
export function nextPointId(points: readonly AddedPoint[]): string {
  // Numbers only grow, so a deleted point's id is never handed out again in the same list.
  const used = points.map((p) => Number(/^u(\d+)$/.exec(p.id)?.[1] ?? 0))
  return `u${Math.max(0, ...used) + 1}`
}

/**
 * True when the line differs from the default: something moved or added.
 *
 * @param line - Current line fields.
 * @returns Whether reset has anything to undo.
 */
export const isLineEdited = (line: LineFields): boolean => Object.keys(line.lineEdits).length > 0 || line.addedPoints.length > 0

/**
 * Builds the line actions for the scenario store.
 *
 * @param get - Reads the store's current line fields.
 * @param commit - Applies a patch with an undo step.
 * @returns The actions.
 */
export function lineActions(get: () => LineFields, commit: LineCommit): LineActions {
  // Each action works out the new line fields from the current ones and commits them.
  return {
    moveHandle: (id, edit) => commit({ lineEdits: { ...get().lineEdits, [id]: edit } }, `handle:${id}`),
    addPoint: (trackS, offsetM, kind) => {
      // New points go at the end; the line generator sorts them into driving order. The id comes back so the caller can select it.
      const points = get().addedPoints
      const id = nextPointId(points)
      commit({ addedPoints: [...points, { id, trackS, offsetM, ...(kind ? { kind } : {}) }] })
      return id
    },
    movePoint: (point) => commit({ addedPoints: get().addedPoints.map((p) => (p.id === point.id ? point : p)) }, `point:${point.id}`),
    removePoint: (id) => commit({ addedPoints: get().addedPoints.filter((p) => p.id !== id) }),
    removeHandle: (id) => commit({ lineEdits: { ...get().lineEdits, [id]: { alongM: 0, offsetM: 0, removed: true } } }),
    resetLine: () => {
      // Nothing to reset makes no undo step.
      if (isLineEdited(get())) commit({ ...DEFAULT_LINE })
    },
  }
}
