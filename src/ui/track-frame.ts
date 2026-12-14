/**
 * The box around the whole track that carries the rotate handle (TRK-18), and the
 * angle snapping used while rotating.
 *
 * @module ui/track-frame
 */
import type { TrackGeometry } from '@core/geometry'
import type { Vec2 } from '@core/units'

/** Space between the track edges and the box, metres. */
const FRAME_PAD_M = 3

/** Within this many degrees of a multiple of 15°, the angle snaps to it. */
const SNAP_WINDOW_DEG = 2

/** The box around the track, turned with it. */
export interface TrackFrame {
  /** Corners in world metres, counter-clockwise from the bottom-left of the unrotated box. */
  readonly corners: readonly [Vec2, Vec2, Vec2, Vec2]
  /** Centre of the box, world metres: the pivot the track turns about. */
  readonly centre: Vec2
}

/**
 * Rotates a point about the world origin.
 *
 * @param p - The point, metres.
 * @param angle - Radians, counter-clockwise.
 * @returns The rotated point.
 */
function rotate(p: Vec2, angle: number): Vec2 {
  // Plain 2D rotation.
  const cos = Math.cos(angle)
  const sin = Math.sin(angle)
  return { x: p.x * cos - p.y * sin, y: p.x * sin + p.y * cos }
}

/**
 * The box around the track edges in the track's own frame, so it turns with the track.
 *
 * @param geometry - The track, already rotated.
 * @param rotationRad - The track's rotation, radians.
 * @returns The box corners and centre, in world metres.
 */
export function trackFrame(geometry: TrackGeometry, rotationRad: number): TrackFrame {
  // Step 1: undo the rotation and measure the edges' box there.
  let minX = Infinity
  let minY = Infinity
  let maxX = -Infinity
  let maxY = -Infinity
  for (const sample of geometry.samples) {
    const p = rotate(sample, -rotationRad)
    const h = sample.halfWidthM
    minX = Math.min(minX, p.x - h)
    minY = Math.min(minY, p.y - h)
    maxX = Math.max(maxX, p.x + h)
    maxY = Math.max(maxY, p.y + h)
  }
  // Step 2: pad it, then turn its corners and centre back with the track.
  const pad = FRAME_PAD_M
  const box: Vec2[] = [
    { x: minX - pad, y: minY - pad },
    { x: maxX + pad, y: minY - pad },
    { x: maxX + pad, y: maxY + pad },
    { x: minX - pad, y: maxY + pad },
  ]
  const [a, b, c, d] = box.map((p) => rotate(p, rotationRad)) as [Vec2, Vec2, Vec2, Vec2]
  return { corners: [a, b, c, d], centre: rotate({ x: (minX + maxX) / 2, y: (minY + maxY) / 2 }, rotationRad) }
}

/**
 * Rounds a rotation to a whole degree, snapping to multiples of 15° when close.
 *
 * @param rotationRad - Raw rotation, radians.
 * @returns The snapped rotation, radians.
 */
export function snapRotation(rotationRad: number): number {
  // Step 1: whole degrees are plenty for lining a track up.
  const deg = (rotationRad * 180) / Math.PI
  const fifteen = Math.round(deg / 15) * 15
  // Step 2: close to a multiple of 15°, stick to it.
  const snapped = Math.abs(deg - fifteen) <= SNAP_WINDOW_DEG ? fifteen : Math.round(deg)
  return (snapped * Math.PI) / 180
}

/**
 * A rotation as a readout from -179° to 180°.
 *
 * @param rotationRad - Rotation, radians.
 * @returns For example "45°" or "-90°".
 */
export function rotationLabel(rotationRad: number): string {
  // Wrap into one turn centred on zero.
  const deg = Math.round((rotationRad * 180) / Math.PI)
  const wrapped = ((((deg + 180) % 360) + 360) % 360) - 180
  return `${wrapped === -180 ? 180 : wrapped}°`
}

/**
 * Where the rotate handle sits: just outside the box's top-right corner, on the line from the centre.
 *
 * @param corner - The corner on screen, pixels.
 * @param centre - The box centre on screen, pixels.
 * @param gapPx - Distance past the corner, pixels.
 * @returns The handle's centre, pixels.
 */
export function handleAnchor(corner: Vec2, centre: Vec2, gapPx: number): Vec2 {
  // Step out along the diagonal so the handle never sits on the track.
  const length = Math.hypot(corner.x - centre.x, corner.y - centre.y) || 1
  return { x: corner.x + ((corner.x - centre.x) / length) * gapPx, y: corner.y + ((corner.y - centre.y) / length) * gapPx }
}
