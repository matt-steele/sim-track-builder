/**
 * The v1 projection, a top-down view, and helpers that work with any projection (VIZ-9).
 *
 * @module render/projection
 */
import { trackPositionOf, worldPointOf, type TrackGeometry, type TrackPosition, type TrackRange } from '@core/geometry'
import type { Vec2 } from '@core/units'
import type { Projection } from './contract'
import type { ViewTransform } from './view-transform'

/**
 * The top-down projection for a pan, zoom and turn: the world is scaled with y flipped (north
 * up), turned by the view's rotation, then moved by (tx, ty). The same matrix as the SVG's.
 *
 * @param view - Current pan, zoom and rotation.
 * @returns A projection that maps world metres to pixels.
 */
export function topDownProjection(view: ViewTransform): Projection {
  // World y points up and screen y points down, so y flips; the rotation turns the result.
  const c = Math.cos(view.rotation ?? 0)
  const n = Math.sin(view.rotation ?? 0)
  const k = view.scale
  return {
    id: 'projection/top-down',
    toScreen: (w) => ({ x: k * (c * w.x + n * w.y) + view.tx, y: k * (n * w.x - c * w.y) + view.ty }),
    toWorld: (p) => {
      const dx = (p.x - view.tx) / k
      const dy = (p.y - view.ty) / k
      return { x: c * dx + n * dy, y: n * dx - c * dy }
    },
    pxPerMeterAt: () => k,
  }
}

/**
 * On-screen direction of a world direction at a world point, as a unit vector.
 *
 * Found by projecting a point one metre along the direction, so it is right for any projection.
 *
 * @param projection - The projection.
 * @param at - World point, metres.
 * @param direction - World direction; need not be a unit vector.
 * @returns Unit vector in screen pixels (y down), or zero when the direction has no on-screen length.
 */
export function screenDirection(projection: Projection, at: Vec2, direction: Vec2): Vec2 {
  // Step 1: project the point and a point one metre ahead.
  const size = Math.hypot(direction.x, direction.y) || 1
  const a = projection.toScreen(at)
  const b = projection.toScreen({ x: at.x + direction.x / size, y: at.y + direction.y / size })
  // Step 2: normalise the screen difference.
  const length = Math.hypot(b.x - a.x, b.y - a.y)
  return length > 0 ? { x: (b.x - a.x) / length, y: (b.y - a.y) / length } : { x: 0, y: 0 }
}

/**
 * Track position under a screen point: distance along and offset across the track (LINE-3).
 *
 * @param projection - The projection.
 * @param geometry - The track.
 * @param screen - Pixels from the view's top-left corner.
 * @param range - Only consider this stretch of the track, so a drag stays on its own leg of a hairpin; the whole track when absent.
 * @returns The track position, or null when the pixel shows no ground.
 */
export function screenToTrack(projection: Projection, geometry: TrackGeometry, screen: Vec2, range?: TrackRange): TrackPosition | null {
  // Screen to world through the projection, then world to track through the geometry.
  const world = projection.toWorld(screen)
  return world ? trackPositionOf(geometry, world, range) : null
}

/**
 * Screen point of a track position, the inverse of {@link screenToTrack}.
 *
 * @param projection - The projection.
 * @param geometry - The track.
 * @param position - Distance along and offset across the track, metres.
 * @returns Pixels from the view's top-left corner.
 */
export function trackToScreen(projection: Projection, geometry: TrackGeometry, position: TrackPosition): Vec2 {
  // Track to world through the geometry, then world to screen through the projection.
  return projection.toScreen(worldPointOf(geometry, position))
}
