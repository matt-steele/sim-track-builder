/**
 * Length limits that keep every element drawable (TRK-3).
 *
 * A corner squeezed into too short a length would curve so tightly that its
 * inside edge folds back over itself. Each element therefore has a minimum
 * length at which its tightest point still leaves the inside edge a real
 * radius. The length slider never goes below it.
 *
 * @module core/geometry/limits
 */
import type { Meters } from '@core/units'
import { defaultLengthM, MIN_ELEMENT_LENGTH_M, MIN_STRAIGHT_LENGTH_M } from './defaults'
import { curvatureShape, exitWidthMultiplier } from './shapes'
import type { TrackElementSpec } from './spec'
import { clampWidth } from './width'

/** At its tightest point the centreline radius must be at least this many half widths (inside edge radius ≥ 0.5 half width). */
const MIN_RADIUS_IN_HALF_WIDTHS = 1.5

/** Slices used to find a shape's peak-to-mean curvature ratio. */
const PEAK_SLICES = 200

/**
 * Ratio of a shape's peak curvature weight to its mean weight.
 *
 * @param weight - Curvature weight as a function of u.
 * @returns Peak divided by mean (1 for a constant shape).
 */
function peakToMean(weight: (u: number) => number): number {
  // Sample the weight across the element and compare its largest value with its average.
  let peak = 0
  let sum = 0
  for (let i = 0; i <= PEAK_SLICES; i++) {
    const w = Math.abs(weight(i / PEAK_SLICES))
    peak = Math.max(peak, w)
    sum += w
  }
  const mean = sum / (PEAK_SLICES + 1)
  return mean > 0 ? peak / mean : 1
}

/**
 * Shortest length at which an element's inside edge does not fold over.
 *
 * @param spec - The element.
 * @returns Minimum length in metres.
 */
export function minimumLengthM(spec: TrackElementSpec): Meters {
  // Step 0: a straight cannot fold, so it may be as short as the straight minimum (TRK-3).
  if (spec.kind === 'straight') return MIN_STRAIGHT_LENGTH_M
  // Step 1: widest half width the element reaches (a fully widening corner grows to 130%).
  const growth = spec.kind === 'corner' ? Math.max(1, exitWidthMultiplier(spec.widthChange)) : 1
  const halfWidth = clampWidth(spec.widthM * growth) / 2
  const minRadius = MIN_RADIUS_IN_HALF_WIDTHS * halfWidth
  // Step 2: total turn spread over the length, sharpened by the shape's peak.
  const shape = curvatureShape(spec)
  const turn = shape.signed ? 2 * shape.lobeTurn : Math.abs(shape.totalTurn)
  // Step 3: peak curvature = turn × peak/mean ÷ length, which must stay ≤ 1 / minRadius.
  return Math.max(MIN_ELEMENT_LENGTH_M, turn * peakToMean(shape.weight) * minRadius)
}

/**
 * The length an element is actually built at: the slider value if set, else the default, never below the minimum.
 *
 * @param spec - The element.
 * @returns Length in metres.
 */
export function effectiveLengthM(spec: TrackElementSpec): Meters {
  // Step 1: corners always use radius × degrees; any length stored by an older version is ignored (TRK-3).
  const set = spec.kind === 'corner' ? undefined : spec.lengthM
  // Step 2: respect the slider, but never let the element fold over.
  return Math.max(minimumLengthM(spec), set ?? defaultLengthM(spec))
}

/**
 * Range the length slider offers for an element.
 *
 * @param spec - The element.
 * @returns Smallest and largest length in metres.
 */
export function lengthRangeM(spec: TrackElementSpec): { min: Meters; max: Meters } {
  // A third to three times the default covers tight to sweeping versions, within the fold limit.
  // Straights go all the way down to their minimum (1 m), for future flexibility (TRK-3).
  const base = Math.max(defaultLengthM(spec), minimumLengthM(spec))
  const min = spec.kind === 'straight' ? MIN_STRAIGHT_LENGTH_M : Math.max(minimumLengthM(spec), base / 3)
  return { min, max: Math.max(base * 3, 20) }
}
