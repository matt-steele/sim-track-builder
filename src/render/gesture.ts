/**
 * Turns pointer movement into pan, pinch-zoom and two-finger twist (VIZ-1). One code path for mouse, pen and touch.
 *
 * @module render/gesture
 */
import { panBy, rotateAt, zoomAt, type ViewTransform } from './view-transform'

/** A pointer position in viewport pixels. */
export interface PointerPoint {
  /** X in pixels from the viewport's left. */
  readonly x: number
  /** Y in pixels from the viewport's top. */
  readonly y: number
}

/**
 * Midpoint and spread of up to two pointers.
 *
 * @param points - One or two pointer positions.
 * @returns Their midpoint and the distance between them (0 for one pointer).
 */
function centroid(points: readonly PointerPoint[]): { x: number; y: number; spread: number; angle: number } {
  // One pointer: its own position. Two: the midpoint, the finger distance and the line's angle.
  const [a, b] = points
  if (!a) return { x: 0, y: 0, spread: 0, angle: 0 }
  if (!b) return { x: a.x, y: a.y, spread: 0, angle: 0 }
  return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2, spread: Math.hypot(a.x - b.x, a.y - b.y), angle: Math.atan2(b.y - a.y, b.x - a.x) }
}

/**
 * The smallest turn from one angle to another.
 *
 * @param from - Start angle, radians.
 * @param to - End angle, radians.
 * @returns The turn, between -π and π.
 */
const turnBetween = (from: number, to: number): number => Math.atan2(Math.sin(to - from), Math.cos(to - from))

/**
 * Applies one pointer move to the view.
 *
 * With one pointer the drawing follows it (pan). With two, the drawing follows
 * their midpoint, scales with the distance between them (pinch) and turns with them (twist).
 *
 * @param view - View before the move.
 * @param before - Active pointers before the move (same order as `after`).
 * @param after - Active pointers after the move.
 * @returns The new view.
 */
export function applyPointerMove(view: ViewTransform, before: readonly PointerPoint[], after: readonly PointerPoint[]): ViewTransform {
  // Step 1: compare the centroids before and after.
  const from = centroid(before)
  const to = centroid(after)
  // Step 2: pan by how far the centroid moved.
  let next = panBy(view, to.x - from.x, to.y - from.y)
  // Step 3: with two fingers, zoom and turn about the new midpoint by the change in spread and angle.
  if (before.length >= 2 && after.length >= 2 && from.spread > 0) {
    next = zoomAt(next, to.spread / from.spread, to.x, to.y)
    next = rotateAt(next, turnBetween(from.angle, to.angle), to.x, to.y)
  }
  return next
}
