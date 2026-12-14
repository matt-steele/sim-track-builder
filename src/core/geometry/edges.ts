/**
 * Track edge helpers: points on the left and right edges, and the track's bounding box.
 *
 * @module core/geometry/edges
 */
import type { Meters, Vec2 } from '@core/units'
import type { Bounds, Pose, TrackSample } from './contract'

/**
 * Point at a signed lateral offset from a centreline pose.
 *
 * @param pose - Centreline position and heading.
 * @param offsetM - Offset in metres; positive is left of the direction of travel.
 * @returns The offset point.
 */
export function offsetPoint(pose: Pose, offsetM: Meters): Vec2 {
  // The left normal is the heading rotated 90° counter-clockwise: (-sin, cos).
  return { x: pose.x - offsetM * Math.sin(pose.heading), y: pose.y + offsetM * Math.cos(pose.heading) }
}

/**
 * Point on the left or right track edge at a sample.
 *
 * @param sample - Centreline sample.
 * @param side - +1 for the left edge, -1 for the right edge.
 * @returns The edge point.
 */
export function edgePoint(sample: TrackSample, side: 1 | -1): Vec2 {
  // An edge is the centreline offset by half the width.
  return offsetPoint(sample, side * sample.halfWidthM)
}

/**
 * Box around both track edges.
 *
 * @param samples - Centreline samples.
 * @returns The bounding box in metres.
 */
export function computeBounds(samples: readonly TrackSample[]): Bounds {
  // Grow the box to include both edge points of every sample.
  let minX = Infinity
  let minY = Infinity
  let maxX = -Infinity
  let maxY = -Infinity
  for (const sample of samples) {
    for (const p of [edgePoint(sample, 1), edgePoint(sample, -1)]) {
      minX = Math.min(minX, p.x)
      minY = Math.min(minY, p.y)
      maxX = Math.max(maxX, p.x)
      maxY = Math.max(maxY, p.y)
    }
  }
  return { minX, minY, maxX, maxY }
}
