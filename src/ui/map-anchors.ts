/**
 * Where the on-map editing buttons sit, in screen pixels (PREF-6).
 *
 * Positions go through the view's projection only (VIZ-9), so the buttons follow
 * the track in any view, top-down now and 3D later.
 *
 * @module ui/map-anchors
 */
import { trackAt, type LoopGap, type TrackGeometry } from '@core/geometry'
import { formatLength, screenDirection, trackToScreen, type DisplayUnits, type Projection } from '@render'
import type { Vec2 } from '@core/units'

/** Gap between the track's open end and the centre of the + button, in pixels. */
const ADD_GAP_PX = 34

/** Gap between the track edge and the centre of a seam's +, in pixels. */
const SEAM_GAP_PX = 22

/** Gap between the track edge and the centre of the red X, in pixels. */
const DELETE_GAP_PX = 26

/**
 * A point a fixed number of pixels from a centreline point, in the on-screen direction of travel.
 *
 * @param geometry - The track.
 * @param projection - The view's projection.
 * @param s - Centreline distance, metres.
 * @param gapPx - Pixels to step; negative steps backward against the direction of travel.
 * @returns Pixel position.
 */
function stepAlong(geometry: TrackGeometry, projection: Projection, s: number, gapPx: number): Vec2 {
  // Project the centreline point, then step along the projected heading.
  const pose = trackAt(geometry, s)
  const screen = projection.toScreen(pose)
  const dir = screenDirection(projection, pose, { x: Math.cos(pose.heading), y: Math.sin(pose.heading) })
  return { x: screen.x + dir.x * gapPx, y: screen.y + dir.y * gapPx }
}

/**
 * Screen position of the + button, just past the open end of the last element.
 *
 * @param geometry - The track.
 * @param projection - The view's projection.
 * @returns Pixel position of the button's centre.
 */
export function addAnchor(geometry: TrackGeometry, projection: Projection): Vec2 {
  // Step forward from the end of the centreline.
  return stepAlong(geometry, projection, geometry.totalLengthM, ADD_GAP_PX)
}

/**
 * Screen position of the start + button, just before the start of the first element (PREF-6).
 *
 * @param geometry - The track.
 * @param projection - The view's projection.
 * @returns Pixel position of the button's centre.
 */
export function startAddAnchor(geometry: TrackGeometry, projection: Projection): Vec2 {
  // Step backward from the start of the centreline.
  return stepAlong(geometry, projection, 0, -ADD_GAP_PX)
}

/**
 * Screen position of the red X for an element: beside its middle, on the
 * outside of a corner so it stays clear of the apex and the racing line.
 *
 * @param geometry - The track.
 * @param projection - The view's projection.
 * @param index - Index of the element.
 * @returns Pixel position of the button's centre, or null when the element does not exist.
 */
export function deleteAnchor(geometry: TrackGeometry, projection: Projection, index: number): Vec2 | null {
  // Step 1: the element's middle.
  const element = geometry.elements[index]
  if (!element) return null
  const s = element.startS + element.lengthM / 2
  const mid = trackAt(geometry, s)
  // Step 2: the outside is right of a left turn (positive curvature) and left otherwise.
  const side = mid.curvature > 0 ? -1 : 1
  const edgeWorld = { s, offsetM: side * mid.halfWidthM }
  const edge = trackToScreen(projection, geometry, edgeWorld)
  // Step 3: push out past the edge by a fixed number of pixels, in the on-screen outward direction.
  const outward = screenDirection(projection, mid, { x: -Math.sin(mid.heading) * side, y: Math.cos(mid.heading) * side })
  return { x: edge.x + outward.x * DELETE_GAP_PX, y: edge.y + outward.y * DELETE_GAP_PX }
}

/**
 * Screen position of the + for the seam in front of an element: just off the track
 * edge beside the join, on the outside of the turn there so it stays clear of the line (TRK-1).
 *
 * @param geometry - The track.
 * @param projection - The view's projection.
 * @param index - Index of the element after the seam (1 to element count - 1).
 * @returns Pixel position of the button's centre, or null when there is no such seam.
 */
export function seamAnchor(geometry: TrackGeometry, projection: Projection, index: number): Vec2 | null {
  // Step 1: the join, which is where the later element starts.
  const element = geometry.elements[index]
  if (index < 1 || !element) return null
  const s = element.startS
  const join = trackAt(geometry, s)
  // Step 2: the outside of the turn around the join, judged a little either side so a straight next to a corner still picks the corner's outside.
  const bend = trackAt(geometry, s - 2).curvature + trackAt(geometry, s + 2).curvature
  const side = bend > 0 ? -1 : 1
  const edge = trackToScreen(projection, geometry, { s, offsetM: side * join.halfWidthM })
  // Step 3: push out past the edge by a fixed number of pixels, in the on-screen outward direction.
  const outward = screenDirection(projection, join, { x: -Math.sin(join.heading) * side, y: Math.cos(join.heading) * side })
  return { x: edge.x + outward.x * SEAM_GAP_PX, y: edge.y + outward.y * SEAM_GAP_PX }
}

/** Gap between the track's right edge at the start line and the button's centre, pixels. */
const LOOP_GAP_PX = 34

/** Closest the button's centre comes to the map's edge, pixels. */
export const LOOP_EDGE_PX = 56

/**
 * Where the loop button sits: just off the right edge of the track at the start line, clear of the + buttons at the ends.
 *
 * @param geometry - The track.
 * @param projection - The view's projection.
 * @returns The button's centre, pixels.
 */
export function loopAnchor(geometry: TrackGeometry, projection: Projection): Vec2 {
  // Step out from the start's right edge along the projected right normal.
  const pose = trackAt(geometry, 0)
  const right = { x: Math.sin(pose.heading), y: -Math.cos(pose.heading) }
  const edge = projection.toScreen({ x: pose.x + right.x * pose.halfWidthM, y: pose.y + right.y * pose.halfWidthM })
  const dir = screenDirection(projection, pose, right)
  return { x: edge.x + dir.x * LOOP_GAP_PX, y: edge.y + dir.y * LOOP_GAP_PX }
}

/**
 * How far apart the ends are, for the broken-loop note.
 *
 * @param gap - The gap between the ends.
 * @param units - Display units.
 * @returns For example "3.2 m, 7° apart".
 */
export function gapText(gap: LoopGap, units: DisplayUnits): string {
  // Distance in the chosen units, heading in whole degrees.
  return `${formatLength(gap.distanceM, units)}, ${Math.round(Math.abs((gap.headingRad * 180) / Math.PI))}° apart`
}
