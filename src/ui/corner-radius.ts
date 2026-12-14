/**
 * A corner's radius as drivers read it, and the Radius slider position that gives a typed one (TRK-4, Matt, Dec 14).
 *
 * @module ui/corner-radius
 */
import { degToRad } from '@core/units'
import { effectiveLengthM, type CornerSpec } from '@core/geometry'
import { formatLength, fromDisplayLength, lengthUnit, toDisplayLength, type DisplayUnits } from '@render'
import type { TypedEntry } from './TypedValue'

/** Readout for a corner that does not turn, so has no radius to show. */
const NO_RADIUS = '—'

/** Halvings of the slider's range when finding a typed radius: far finer than a millimetre. */
const SEARCH_STEPS = 40

/**
 * Average inside (apex-side) edge radius of a corner.
 *
 * @param spec - The corner.
 * @returns Radius in metres, or null for a 0° corner, which has none.
 */
export function insideRadiusM(spec: CornerSpec): number | null {
  // Average centreline radius is length over turn, less half the width for the inside edge.
  const turn = degToRad(spec.turnDeg)
  return turn > 0 ? effectiveLengthM(spec) / turn - spec.widthM / 2 : null
}

/**
 * Readout for the corner Radius slider, the figure drivers use for a corner.
 *
 * @param spec - The corner.
 * @param units - Display units.
 * @returns For example "21.0 m", or a dash for a 0° corner.
 */
export function radiusReadout(spec: CornerSpec, units: DisplayUnits): string {
  // A 0° corner has no radius worth showing.
  const radius = insideRadiusM(spec)
  return radius === null ? NO_RADIUS : formatLength(radius, units)
}

/**
 * The Radius slider position (tightness) whose inside radius is closest to a wanted one.
 *
 * @param spec - The corner; only its tightness is searched.
 * @param radiusM - The wanted inside radius, metres.
 * @returns Tightness from 0 (widest) to 1 (tightest).
 */
export function tightnessForRadius(spec: CornerSpec, radiusM: number): number {
  // Radius only shrinks as tightness rises, so halve the range towards the wanted radius.
  let wide = 0
  let tight = 1
  for (let i = 0; i < SEARCH_STEPS; i += 1) {
    const mid = (wide + tight) / 2
    const radius = insideRadiusM({ ...spec, tightness: mid }) ?? 0
    if (radius > radiusM) wide = mid
    else tight = mid
  }
  return (wide + tight) / 2
}

/**
 * Lets the Radius readout be typed: the user types the inside radius and the slider moves to give it.
 *
 * @param spec - The corner.
 * @param units - Display units.
 * @param onPatch - Applies a change to the corner.
 * @returns The typed entry, or undefined for a 0° corner, which has no radius to type.
 */
export function radiusEntry(spec: CornerSpec, units: DisplayUnits, onPatch: (patch: Partial<CornerSpec>) => void): TypedEntry | undefined {
  // Step 1: a 0° corner has no radius, so its readout stays a plain dash.
  const radius = insideRadiusM(spec)
  if (radius === null) return undefined
  // Step 2: the range is what the slider can reach, from tightest to widest, in display units.
  const show = (m: number) => toDisplayLength(m, units)
  const min = show(insideRadiusM({ ...spec, tightness: 1 }) ?? 0)
  const max = show(insideRadiusM({ ...spec, tightness: 0 }) ?? 0)
  // Step 3: a typed radius becomes the slider position that gives it.
  const onCommit = (v: number) => onPatch({ tightness: tightnessForRadius(spec, fromDisplayLength(v, units)) })
  return { value: show(radius), unit: lengthUnit(units), min, max, decimals: units === 'imperial' ? 0 : 1, onCommit }
}
