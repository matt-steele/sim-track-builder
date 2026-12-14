/**
 * Cross-slope across the track width: camber, banking and crowned surfaces (SIM-6).
 *
 * A single bank angle per sample cannot describe a crowned road, where the two halves
 * fall away from the middle. Each sample instead carries a profile of cross-slope
 * against lateral offset, and the solver reads it at the racing line's own offset.
 * Every v1 sample is flat.
 *
 * @module core/geometry/cross-slope
 */
import type { Meters, Radians } from '@core/units'
import type { TrackGeometry } from './contract'

/**
 * Cross-slope at points across the width, linear between them and held flat beyond the
 * outermost ones. Offsets are from the centreline, positive to the left, in ascending order.
 * A slope is positive where the road falls toward the left, which helps left turns.
 * No points at all means flat everywhere. Plain arrays, so it can be saved and cloned.
 */
export interface CrossSlopeProfile {
  /** Lateral offsets of the points, metres, ascending. */
  readonly offsetsM: readonly Meters[]
  /** Cross-slope at each point, radians. */
  readonly slopesRad: readonly Radians[]
}

/** The flat profile every v1 sample carries. */
export const FLAT_CROSS_SLOPE: CrossSlopeProfile = { offsetsM: [], slopesRad: [] }

/**
 * A profile with the same cross-slope at every offset: a plain banked or cambered road.
 *
 * @param slopeRad - The cross-slope, radians; positive falls toward the left.
 * @returns The profile.
 */
export function uniformCrossSlope(slopeRad: Radians): CrossSlopeProfile {
  // One point is enough: values are held beyond the outermost point.
  return { offsetsM: [0], slopesRad: [slopeRad] }
}

/**
 * Whether a profile is flat at every offset.
 *
 * @param profile - The profile.
 * @returns True when every point's slope is 0 (or there are none).
 */
export function isFlatCrossSlope(profile: CrossSlopeProfile): boolean {
  // Linear between zeros and held beyond them stays zero.
  return profile.slopesRad.every((slope) => slope === 0)
}

/**
 * Reads a profile at one lateral offset.
 *
 * @param profile - The profile.
 * @param offsetM - Offset from the centreline, metres, positive left.
 * @returns The cross-slope there, radians.
 */
export function crossSlopeAt(profile: CrossSlopeProfile, offsetM: Meters): Radians {
  // Step 1: flat with no points; held at the ends beyond the outermost points.
  const { offsetsM, slopesRad } = profile
  const last = offsetsM.length - 1
  if (last < 0) return 0
  if (offsetM <= offsetsM[0]!) return slopesRad[0]!
  if (offsetM >= offsetsM[last]!) return slopesRad[last]!
  // Step 2: find the two points either side and blend linearly.
  let j = 0
  while (offsetsM[j + 1]! < offsetM) j++
  const span = offsetsM[j + 1]! - offsetsM[j]!
  const f = span > 0 ? (offsetM - offsetsM[j]!) / span : 0
  return slopesRad[j]! + (slopesRad[j + 1]! - slopesRad[j]!) * f
}

/**
 * Cross-slope at any point on the track surface: read at the offset on the two samples
 * either side, then blended along the track.
 *
 * @param geometry - The track.
 * @param s - Centreline distance, metres; clamped to the track.
 * @param offsetM - Offset from the centreline, metres, positive left.
 * @returns The cross-slope there, radians.
 */
export function crossSlopeUnder(geometry: TrackGeometry, s: Meters, offsetM: Meters): Radians {
  // Step 1: the two samples either side of s, as in trackAt.
  const { samples, sampleStepM } = geometry
  const position = Math.min(samples.length - 1, Math.max(0, s / sampleStepM))
  const index = Math.max(0, Math.min(samples.length - 2, Math.floor(position)))
  const a = samples[index]!
  const b = samples[index + 1] ?? a
  // Step 2: read each profile at the offset, then blend along the track.
  const t = position - index
  const fromA = crossSlopeAt(a.crossSlope, offsetM)
  return fromA + (crossSlopeAt(b.crossSlope, offsetM) - fromA) * t
}
