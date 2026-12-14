/**
 * Reads track geometry at any centreline distance by interpolating its even samples.
 *
 * @module core/geometry/lookup
 */
import type { TrackGeometry, TrackSample } from './contract'
import type { Meters } from '@core/units'

/**
 * Interpolates the track at a centreline distance.
 *
 * @param geometry - The track.
 * @param s - Centreline distance in metres; clamped to the track.
 * @returns A sample at exactly `s`.
 */
export function trackAt(geometry: TrackGeometry, s: Meters): TrackSample {
  // Step 1: find the two samples either side of s.
  const { samples, sampleStepM } = geometry
  const position = Math.min(samples.length - 1, Math.max(0, s / sampleStepM))
  const index = Math.min(samples.length - 2, Math.floor(position))
  const a = samples[Math.max(0, index)]!
  const b = samples[Math.max(0, index) + 1] ?? a
  const t = position - Math.max(0, index)
  // Step 2: blend every channel linearly.
  const mix = (p: number, q: number) => p + (q - p) * t
  return {
    s: mix(a.s, b.s),
    x: mix(a.x, b.x),
    y: mix(a.y, b.y),
    heading: mix(a.heading, b.heading),
    curvature: mix(a.curvature, b.curvature),
    halfWidthM: mix(a.halfWidthM, b.halfWidthM),
    slopeRad: mix(a.slopeRad, b.slopeRad),
    // A profile cannot be blended as a whole, so take the nearer sample's; crossSlopeUnder blends values.
    crossSlope: t < 0.5 ? a.crossSlope : b.crossSlope,
    verticalCurvature: mix(a.verticalCurvature, b.verticalCurvature),
    gripFactor: mix(a.gripFactor, b.gripFactor),
    elementIndex: t < 1 ? a.elementIndex : b.elementIndex,
  }
}
