/**
 * Converting between the store and a saved scenario (PREF-2).
 *
 * @module state/scenario-io
 */
import type { TrackSpec } from '@core/geometry'
import type { AddedPoint, HandleEdit } from '@core/line'
import type { SavedBackground, ScenarioData } from '@storage'

/** The named save the scenario came from or was last saved as, so Save can update it. */
export interface OpenSave {
  /** Id of the save in storage. */
  readonly id: string
  /** Its name, shown in the saves panel. */
  readonly name: string
}

/** The store fields a saved scenario is made from. */
export interface ScenarioFields {
  /** The track being built. */
  readonly track: TrackSpec
  /** The image behind the track, or null (TRK-13). */
  readonly background: SavedBackground | null
  /** Moves of the racing line's own points, by id (LINE-3). */
  readonly lineEdits: Readonly<Record<string, HandleEdit>>
  /** Points the user added to the racing line (LINE-3). */
  readonly addedPoints: readonly AddedPoint[]
}

/**
 * The saved form of the store's scenario: only what the user built, never selection or history.
 *
 * @param state - The store's scenario fields.
 * @returns The scenario to save.
 */
export function scenarioOf(state: ScenarioFields): ScenarioData {
  // The track, the line's changes when there are any, and the background image's place.
  const edits = Object.keys(state.lineEdits).length > 0 ? { lineEdits: state.lineEdits } : {}
  const added = state.addedPoints.length > 0 ? { addedPoints: state.addedPoints } : {}
  return { track: state.track, ...edits, ...added, ...(state.background ? { background: state.background } : {}) }
}

/**
 * The next free element id counter for a loaded track, so new elements never reuse an id.
 *
 * @param track - The loaded track.
 * @returns One more than the largest number in an `e<number>` id, and at least 1.
 */
export function nextIdFor(track: TrackSpec): number {
  // Ids that are not e<number> (from another version, say) are ignored; they cannot clash.
  const numbers = track.elements.map((e) => Number(/^e(\d+)$/.exec(e.id)?.[1] ?? 0))
  return Math.max(0, ...numbers) + 1
}
