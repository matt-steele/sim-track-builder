/**
 * Where the direction-of-travel arrows go on the track (VIZ-1).
 *
 * @module render/direction
 */
import { trackAt, type TrackGeometry } from '@core/geometry'

/** Usual gap between arrows along the track, metres. */
const SPACING_M = 20
/** Fewest arrows on any track, so even a short one shows its direction. */
const MIN_ARROWS = 3
/** Longest arrow, metres, so arrows stay small on wide tracks. */
const MAX_SIZE_M = 2.4

/** One arrow: where it sits, which way it points and how big it is. */
export interface DirectionArrow {
  /** Centreline distance, metres. */
  readonly s: number
  /** World x, metres. */
  readonly x: number
  /** World y, metres. */
  readonly y: number
  /** Direction of travel there, radians, counter-clockwise from +x. */
  readonly heading: number
  /** Arrow length, metres. */
  readonly sizeM: number
}

/**
 * Arrows evenly spaced along the centreline, clear of both ends of the track.
 *
 * @param geometry - The track.
 * @returns The arrows, in driving order.
 */
export function directionArrows(geometry: TrackGeometry): DirectionArrow[] {
  // Step 1: about one arrow every SPACING_M, at least MIN_ARROWS, none at the very start or end.
  const total = geometry.totalLengthM
  if (!(total > 0)) return []
  const count = Math.max(MIN_ARROWS, Math.floor(total / SPACING_M))
  // Step 2: each arrow follows the centreline's heading and is sized from the track's width there.
  return Array.from({ length: count }, (_, i) => {
    const s = (total * (i + 0.5)) / count
    const at = trackAt(geometry, s)
    return { s, x: at.x, y: at.y, heading: at.heading, sizeM: Math.min(MAX_SIZE_M, at.halfWidthM * 0.8) }
  })
}
