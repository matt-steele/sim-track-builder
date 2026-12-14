/**
 * Places the line's points where the user has dragged them (LINE-3, LINE-4).
 *
 * Each point keeps its default place unless the user moved it, so no edits gives
 * the default line exactly (LINE-5). The path solver then finds the line through
 * the placed points (LINE-2), so it always passes through them and is never pulled
 * to an edge there.
 *
 * Points are clamped: along the track to halfway between their neighbours (so
 * they never cross), across it to the usable width (NFR-5).
 *
 * @module core/line/handle-edits
 */
import type { Meters } from '@core/units'
import type { HandleEdit } from './contract'

/** Closest two handles may come along the track, in metres. */
export const MIN_HANDLE_GAP_M = 1

/** A handle's default place, as the generator first lays it out. */
export interface DefaultHandle {
  /** Handle id. */
  readonly id: string
  /** Default centreline distance, metres. */
  readonly trackS: Meters
  /** Default offset (the default line's own offset there), metres. */
  readonly offsetM: Meters
}

/** A handle after edits are applied, with its clamping range. */
export interface PlacedHandle extends DefaultHandle {
  /** Default centreline distance, metres. */
  readonly defaultTrackS: Meters
  /** Earliest allowed distance, metres. */
  readonly minTrackS: Meters
  /** Latest allowed distance, metres. */
  readonly maxTrackS: Meters
  /** True when an edit moved it. */
  readonly edited: boolean
}

/**
 * Along-track range each handle may move in: halfway to each neighbour (less half the minimum gap), within the track.
 *
 * @param handles - Default handles in driving order.
 * @param totalM - Track length, metres.
 * @returns Per handle, the earliest and latest distance.
 */
function alongRanges(handles: readonly DefaultHandle[], totalM: Meters): { lo: number; hi: number }[] {
  // Halfway points between neighbours never overlap, so handles can never swap order.
  return handles.map((h, i) => {
    const prev = handles[i - 1]
    const next = handles[i + 1]
    const lo = prev ? (prev.trackS + h.trackS) / 2 + MIN_HANDLE_GAP_M / 2 : 0
    const hi = next ? (h.trackS + next.trackS) / 2 - MIN_HANDLE_GAP_M / 2 : totalM
    return { lo: Math.max(0, Math.min(lo, h.trackS)), hi: Math.min(totalM, Math.max(hi, h.trackS)) }
  })
}

/**
 * Places every handle: default ones stay put, edited ones move within their clamps.
 *
 * @param handles - Default handles in driving order.
 * @param edits - The user's edits by handle id.
 * @param usableAt - Usable half width at a centreline distance, metres.
 * @param totalM - Track length, metres.
 * @returns The placed handles.
 */
export function placeHandles(
  handles: readonly DefaultHandle[],
  edits: Readonly<Record<string, HandleEdit>>,
  usableAt: (s: Meters) => Meters,
  totalM: Meters,
): PlacedHandle[] {
  // Step 1: the clamp ranges come from the default layout, so they do not shift while dragging.
  const ranges = alongRanges(handles, totalM)
  return handles.map((h, i) => {
    const { lo, hi } = ranges[i]!
    const base = { ...h, defaultTrackS: h.trackS, minTrackS: lo, maxTrackS: hi, edited: false }
    // Step 2: handles off the track's ends, and handles without an edit, keep their default place.
    const edit = edits[h.id]
    if (!edit || h.trackS < 0 || h.trackS > totalM) return base
    // Step 3: clamp along the track, then across it at the new distance.
    const trackS = Math.min(hi, Math.max(lo, h.trackS + edit.alongM))
    const usable = usableAt(trackS)
    const offsetM = Math.min(usable, Math.max(-usable, edit.offsetM))
    return { ...base, trackS, offsetM, edited: true }
  })
}
