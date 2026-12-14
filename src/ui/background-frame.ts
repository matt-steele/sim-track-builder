/**
 * Geometry of the background image's on-map frame (TRK-13): its corners in the world, and
 * the moves, turns and scalings a handle drag makes.
 *
 * @module ui/background-frame
 */
import type { Bounds } from '@core/geometry'
import type { Vec2 } from '@core/units'
import type { SavedBackground } from '@storage'

/** Smallest width an image can be scaled to, metres. */
export const MIN_BACKGROUND_WIDTH_M = 5

/** Largest width an image can be scaled to, metres. */
export const MAX_BACKGROUND_WIDTH_M = 20_000

/** The part of a background its frame needs. */
export type FramePlacement = Pick<SavedBackground, 'centreX' | 'centreY' | 'rotationRad' | 'widthM' | 'aspect'>

/**
 * The image's corners in world metres.
 *
 * @param b - The placement.
 * @returns Bottom-left, bottom-right, top-right and top-left, as seen when the image is upright.
 */
export function backgroundCorners(b: FramePlacement): [Vec2, Vec2, Vec2, Vec2] {
  // Turn each half-size offset by the image's rotation and add the centre.
  const cos = Math.cos(b.rotationRad)
  const sin = Math.sin(b.rotationRad)
  const hw = b.widthM / 2
  const hh = (b.widthM * b.aspect) / 2
  const at = (x: number, y: number): Vec2 => ({ x: b.centreX + x * cos - y * sin, y: b.centreY + x * sin + y * cos })
  return [at(-hw, -hh), at(hw, -hh), at(hw, hh), at(-hw, hh)]
}

/**
 * The centre after a move drag.
 *
 * @param start - The placement when the drag began.
 * @param from - World point where the drag began.
 * @param to - World point under the pointer now.
 * @returns The new centre.
 */
export function movedCentre(start: FramePlacement, from: Vec2, to: Vec2): { centreX: number; centreY: number } {
  // The image follows the pointer by the same amount.
  return { centreX: start.centreX + to.x - from.x, centreY: start.centreY + to.y - from.y }
}

/**
 * The rotation after a turn drag about the image's centre.
 *
 * @param start - The placement when the drag began.
 * @param from - World point where the drag began.
 * @param to - World point under the pointer now.
 * @returns The new rotation, radians, rounded to a tenth of a degree.
 */
export function turnedRotation(start: FramePlacement, from: Vec2, to: Vec2): number {
  // Add how far the pointer has swung about the centre; a tenth of a degree is fine enough to line up a photo.
  const angle = (p: Vec2) => Math.atan2(p.y - start.centreY, p.x - start.centreX)
  const deg = ((start.rotationRad + angle(to) - angle(from)) * 180) / Math.PI
  return ((Math.round(deg * 10) / 10) * Math.PI) / 180
}

/**
 * The width after a scale drag, with the centre held still.
 *
 * @param start - The placement when the drag began.
 * @param from - World point where the drag began.
 * @param to - World point under the pointer now.
 * @returns The new width, metres, within the allowed range.
 */
export function scaledWidth(start: FramePlacement, from: Vec2, to: Vec2): number {
  // Scale by how much farther from the centre the pointer is than when it started.
  const d = (p: Vec2) => Math.hypot(p.x - start.centreX, p.y - start.centreY)
  const k = d(to) / Math.max(d(from), 1e-6)
  return Math.min(MAX_BACKGROUND_WIDTH_M, Math.max(MIN_BACKGROUND_WIDTH_M, start.widthM * k))
}

/** How much wider than the track's box a new image starts: just covering it, so its handles start on screen. */
const START_WIDTH_FACTOR = 1

/** Opacity a new image starts at: solid enough to trace, faint enough to read the track over it. */
const START_OPACITY = 0.7

/**
 * Where a newly added image starts: centred on the track, a little wider than it, unlocked.
 *
 * @param assetId - The stored image's id.
 * @param picked - The image's shape.
 * @param bounds - The track's bounds, metres.
 * @returns The background to put in the scenario.
 */
export function startingBackground(assetId: string, picked: { aspect: number }, bounds: Bounds): SavedBackground {
  // Big enough to cover the track in both directions, whatever the image's shape.
  const w = bounds.maxX - bounds.minX
  const h = bounds.maxY - bounds.minY
  const widthM = Math.max(w, h / picked.aspect, 20) * START_WIDTH_FACTOR
  return { assetId, centreX: (bounds.minX + bounds.maxX) / 2, centreY: (bounds.minY + bounds.maxY) / 2, rotationRad: 0, widthM, aspect: picked.aspect, opacity: START_OPACITY, locked: false, hidden: false }
}
