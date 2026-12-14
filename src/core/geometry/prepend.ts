/**
 * Placing an element in front of the track's first one, so a track can be built
 * backwards without moving the existing pieces (TRK-1, PREF-6).
 *
 * @module core/geometry/prepend
 */
import type { Pose } from './contract'
import { buildElementTable } from './element-table'
import type { TrackElementSpec } from './spec'

/** Where a track starts when its spec names no start: the origin, heading east. */
export const TRACK_ORIGIN: Pose = { x: 0, y: 0, heading: 0 }

/**
 * The start pose an element needs so that it ends exactly at a given pose.
 *
 * @param element - The element to place in front.
 * @param end - Where it must end: the current start of the track.
 * @returns The pose the element (and so the whole track) must start at.
 */
export function startBefore(element: TrackElementSpec, end: Pose): Pose {
  // Step 1: build the element from the origin to see how it moves and turns.
  const table = buildElementTable(element, TRACK_ORIGIN)
  const dx = table.x[table.steps]!
  const dy = table.y[table.steps]!
  const turn = table.heading[table.steps]!
  // Step 2: the start heading is the end heading less the turn; rotate the offset into it and step back.
  const heading = end.heading - turn
  const cos = Math.cos(heading)
  const sin = Math.sin(heading)
  return { x: end.x - (dx * cos - dy * sin), y: end.y - (dx * sin + dy * cos), heading }
}

/**
 * Rotates a pose about the world origin (TRK-18).
 *
 * @param pose - The pose.
 * @param angle - Rotation, radians, counter-clockwise.
 * @returns The rotated pose; its heading turns by the same angle.
 */
export function rotatePose(pose: Pose, angle: number): Pose {
  // A plain 2D rotation of the position, plus the same turn of the heading.
  if (angle === 0) return pose
  const cos = Math.cos(angle)
  const sin = Math.sin(angle)
  return { x: pose.x * cos - pose.y * sin, y: pose.x * sin + pose.y * cos, heading: pose.heading + angle }
}

/**
 * The start pose that turns a track to a new rotation about a pivot, so the pivot stays put on the map (TRK-18).
 *
 * @param start - The track's start pose before rotation (its spec's start, or the origin).
 * @param from - Current rotation, radians.
 * @param to - New rotation, radians.
 * @param pivot - World point that must not move, metres; usually the track's centre.
 * @returns The new start pose (still before rotation); pair it with rotation `to`.
 */
export function startForRotation(start: Pose, from: number, to: number, pivot: { x: number; y: number }): Pose {
  // Step 1: where the pivot sits in the unrotated track, and where it must sit for the new rotation.
  const before = rotatePose({ ...pivot, heading: 0 }, -from)
  const after = rotatePose({ ...pivot, heading: 0 }, -to)
  // Step 2: slide the unrotated track by the difference; rotating it then lands the pivot back in place.
  return { x: start.x + after.x - before.x, y: start.y + after.y - before.y, heading: start.heading }
}
