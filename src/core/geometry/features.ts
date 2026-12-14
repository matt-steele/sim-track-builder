/**
 * Finds the corners (and their apexes) the racing line must negotiate (TRK-4, TRK-5, LINE-4).
 *
 * @module core/geometry/features
 */
import { degToRad, type Meters } from '@core/units'
import type { CornerFeature } from './contract'
import { curvatureShape } from './shapes'
import type { TrackElementSpec } from './spec'

/** Corners turning less than this are treated as straight by the line. */
const MIN_CORNER_TURN = degToRad(1)

/** Number of slices used to find the curvature centroid. */
const CENTROID_SLICES = 400

/**
 * Finds where curvature is centred between two positions: the corner's geometric apex.
 *
 * @param weight - Relative curvature as a function of u.
 * @param from - Start of the range, in u.
 * @param to - End of the range, in u.
 * @returns The curvature-weighted mean u in the range.
 */
function curvatureCentroid(weight: (u: number) => number, from: number, to: number): number {
  // Weighted average of u, using the midpoint of each slice.
  let sum = 0
  let weighted = 0
  for (let i = 0; i < CENTROID_SLICES; i++) {
    const u = from + ((i + 0.5) / CENTROID_SLICES) * (to - from)
    const w = Math.abs(weight(u))
    sum += w
    weighted += w * u
  }
  return sum > 0 ? weighted / sum : 0.5 * (from + to)
}

/**
 * Lists the corner features of one placed element.
 *
 * @param spec - The element.
 * @param elementIndex - Its index in the track.
 * @param startS - Centreline distance where it starts, in metres.
 * @param lengthM - Its length, in metres.
 * @returns Zero features for straights and near-zero corners, one for a corner, two for a chicane.
 */
export function elementCornerFeatures(spec: TrackElementSpec, elementIndex: number, startS: Meters, lengthM: Meters): CornerFeature[] {
  // Step 1: straights and nearly straight corners have nothing for the line to negotiate.
  const shape = curvatureShape(spec)
  const at = (u: number) => startS + u * lengthM
  if (spec.kind === 'straight') return []
  // Step 2: a chicane is two short corners in opposite directions, one apex each (TRK-5).
  if (spec.kind === 'chicane') {
    // Each apex sits in the middle of its arc; the corners meet halfway along any link.
    const first = shape.weight(0) > 0 ? 1 : -1
    const half = shape.lobeFraction / 2
    return [
      { elementIndex, startS: at(0), endS: at(0.5), apexS: [at(half)], side: first },
      { elementIndex, startS: at(0.5), endS: at(1), apexS: [at(1 - half)], side: first === 1 ? -1 : 1 },
    ]
  }
  if (Math.abs(shape.totalTurn) < MIN_CORNER_TURN) return []
  // Step 3: a corner has one apex at its curvature centre, or one per half for a double apex.
  const apexU =
    spec.apexType === 'multi'
      ? [curvatureCentroid(shape.weight, 0, 0.5), curvatureCentroid(shape.weight, 0.5, 1)]
      : [curvatureCentroid(shape.weight, 0, 1)]
  return [{ elementIndex, startS: at(0), endS: at(1), apexS: apexU.map(at), side: shape.totalTurn > 0 ? 1 : -1 }]
}
