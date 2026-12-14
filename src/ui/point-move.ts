/**
 * Where a selected placement point may go, and how a move is stored (LINE-3, NFR-5).
 *
 * @module ui/point-move
 */
import { trackAt, type TrackGeometry } from '@core/geometry'
import type { LineHandle, RacingLine } from '@core/line'
import { LINE_EDGE_MARGIN_M, useScenarioStore } from '@state'

/** Gap an added point keeps from the points either side of it, metres. */
const NEIGHBOUR_GAP_M = 0.5

/** The room a point has. */
export interface PointRoom {
  /** Earliest and latest distance along the track, metres. */
  readonly fromS: number
  /** Latest distance along the track, metres. */
  readonly toS: number
  /** How far either side of the centreline the line may sit at the point's distance, metres. */
  readonly usableM: number
}

/**
 * The room a point has: along the track between its neighbours, and across the track less the car's margin.
 * Entry, apex and exit points keep the fixed range the line gives them; an added point may go up to its neighbours.
 *
 * @param geometry - The track.
 * @param line - The racing line, with every handle.
 * @param handle - The selected point.
 * @returns Its room.
 */
export function pointRoom(geometry: TrackGeometry, line: RacingLine, handle: LineHandle): PointRoom {
  // Step 1: along the track.
  let fromS = handle.minTrackS
  let toS = handle.maxTrackS
  if (handle.added) {
    const others = line.handles.filter((h) => h.id !== handle.id).map((h) => h.trackS)
    fromS = Math.max(0, ...others.filter((s) => s < handle.trackS).map((s) => s + NEIGHBOUR_GAP_M))
    toS = Math.min(geometry.totalLengthM, ...others.filter((s) => s > handle.trackS).map((s) => s - NEIGHBOUR_GAP_M))
  }
  // Step 2: across the track at the point's distance.
  const usableM = Math.max(0, trackAt(geometry, handle.trackS).halfWidthM - LINE_EDGE_MARGIN_M)
  return { fromS, toS, usableM }
}

/**
 * Stores a point's new place: an entry, apex or exit keeps its move from the default, an
 * added point keeps its absolute place. One slider drag on one point is one undo step.
 *
 * @param handle - The point.
 * @param spot - Its new place on the track.
 * @param spot.trackS - Centreline distance, metres.
 * @param spot.offsetM - Offset from the centreline, metres; positive is left.
 */
export function storeMove(handle: LineHandle, spot: { trackS: number; offsetM: number }) {
  // Added points and default points live in different store fields.
  const store = useScenarioStore.getState()
  if (handle.added) store.movePoint({ id: handle.id, ...spot, ...(handle.kind !== 'point' ? { kind: handle.kind } : {}) })
  else store.moveHandle(handle.id, { alongM: spot.trackS - handle.defaultTrackS, offsetM: spot.offsetM })
}
