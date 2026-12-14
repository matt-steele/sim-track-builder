/**
 * Finds what is under a tap on the track view. Taps reach here as world points,
 * converted by the view's projection (VIZ-9).
 *
 * @module render/hit-test
 */
import type { TrackGeometry } from '@core/geometry'
import type { Vec2 } from '@core/units'

/**
 * Index of the track element under a world point.
 *
 * @param geometry - The track.
 * @param point - World point, metres.
 * @param slopM - Extra distance outside the edges that still counts as a hit, metres.
 * @returns The element index, or -1 when the point is off the track.
 */
export function elementAtPoint(geometry: TrackGeometry, point: Vec2, slopM = 1): number {
  // Find the nearest centreline sample, then check the point is within half a width of it.
  let best = { d: Infinity, index: -1, half: 0 }
  for (const p of geometry.samples) {
    const d = Math.hypot(point.x - p.x, point.y - p.y)
    if (d < best.d) best = { d, index: p.elementIndex ?? -1, half: p.halfWidthM }
  }
  return best.d <= best.half + slopM ? best.index : -1
}
