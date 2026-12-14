/**
 * Reading the racing line's changes from a save (LINE-3, TRK-9): moved default points and added points.
 * Both this app's version 2 saves and the Racing Line Simulator's saves store them the same way.
 *
 * @module storage/line-format
 */
import type { ScenarioData } from './contract'

/** The line fields of a scenario. */
type LineData = Pick<ScenarioData, 'lineEdits' | 'addedPoints'>

/** Kinds an added point may carry; a point with none is a plain added point. */
const POINT_KINDS = new Set(['entry', 'apex', 'exit'])

/**
 * Checks one added point: a string id, finite numbers, and a known kind or none.
 *
 * @param p - Whatever the save holds for the point.
 * @returns True if it can be handed to the line generator.
 */
function isAddedPoint(p: unknown): p is NonNullable<ScenarioData['addedPoints']>[number] {
  // Every field is checked, so a damaged point is dropped rather than crashing the line.
  const e = p as { id?: unknown; trackS?: unknown; offsetM?: unknown; kind?: unknown } | null
  const kindOk = e?.kind === undefined || POINT_KINDS.has(String(e.kind))
  return typeof e?.id === 'string' && Number.isFinite(e.trackS) && Number.isFinite(e.offsetM) && kindOk
}

/**
 * Checks one moved default point: finite shifts, and a removed flag that is true when present.
 *
 * @param e - Whatever the save holds for the edit.
 * @returns True if it is a well-formed edit.
 */
function isHandleEdit(e: unknown): e is NonNullable<ScenarioData['lineEdits']>[string] {
  // Numbers must be finite; the flag is optional.
  const h = e as { alongM?: unknown; offsetM?: unknown; removed?: unknown } | null
  return Number.isFinite(h?.alongM) && Number.isFinite(h?.offsetM) && (h?.removed === undefined || h.removed === true)
}

/**
 * The line changes a save holds, keeping only well-formed entries.
 *
 * @param raw - The parsed save.
 * @returns The line fields that are present and non-empty.
 */
export function lineOf(raw: Record<string, unknown>): LineData {
  // Step 1: moved points, by id.
  const edits = raw.lineEdits && typeof raw.lineEdits === 'object' ? Object.entries(raw.lineEdits).filter(([, e]) => isHandleEdit(e)) : []
  // Step 2: added points.
  const added = Array.isArray(raw.addedPoints) ? raw.addedPoints.filter(isAddedPoint) : []
  return { ...(edits.length > 0 ? { lineEdits: Object.fromEntries(edits) } : {}), ...(added.length > 0 ? { addedPoints: added } : {}) }
}

/**
 * The line fields to write, leaving out empty ones so a default line adds nothing to the save.
 *
 * @param data - The scenario.
 * @returns The non-empty line fields.
 */
export function encodeLine(data: ScenarioData): LineData {
  // Empty means the default line, which needs no field.
  const edits = data.lineEdits && Object.keys(data.lineEdits).length > 0 ? { lineEdits: data.lineEdits } : {}
  const added = data.addedPoints && data.addedPoints.length > 0 ? { addedPoints: data.addedPoints } : {}
  return { ...edits, ...added }
}
