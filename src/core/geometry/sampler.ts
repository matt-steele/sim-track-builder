/**
 * Resamples the per-element fine tables into evenly spaced track samples.
 *
 * @module core/geometry/sampler
 */
import type { Meters } from '@core/units'
import { NEUTRAL_SURFACE, type TrackSample } from './contract'
import type { ElementTable } from './element-table'

/** An element table placed on the track. */
export interface PlacedTable {
  /** The fine table. */
  readonly table: ElementTable
  /** Centreline distance where the element starts, in metres. */
  readonly startS: Meters
}

/**
 * Linear interpolation between two entries of an array.
 *
 * @param values - The array.
 * @param index - Lower entry index.
 * @param t - Fraction toward the next entry, 0 to 1.
 * @returns The interpolated value.
 */
function lerpAt(values: Float64Array, index: number, t: number): number {
  // Blend the entry with its neighbour; the last entry has no neighbour.
  const a = values[index]!
  const b = values[Math.min(index + 1, values.length - 1)]!
  return a + (b - a) * t
}

/**
 * Reads one element's table at a centreline distance.
 *
 * @param placed - The element's table and start distance.
 * @param s - Centreline distance, in metres, inside this element.
 * @param elementIndex - The element's index, copied into the sample.
 * @returns The track sample.
 */
function sampleTable(placed: PlacedTable, s: Meters, elementIndex: number): TrackSample {
  // Convert s to a fractional table index, then interpolate every channel.
  const { table } = placed
  const position = Math.min(table.steps, Math.max(0, ((s - placed.startS) / table.lengthM) * table.steps))
  const index = Math.min(table.steps, Math.floor(position))
  const t = position - index
  return {
    s,
    x: lerpAt(table.x, index, t),
    y: lerpAt(table.y, index, t),
    heading: lerpAt(table.heading, index, t),
    curvature: lerpAt(table.curvature, index, t),
    halfWidthM: lerpAt(table.halfWidth, index, t),
    ...NEUTRAL_SURFACE,
    elementIndex,
  }
}

/**
 * Samples the whole track at even spacing, both ends included.
 *
 * @param placed - Element tables in driving order.
 * @param targetStepM - Desired spacing; the actual spacing divides the track length evenly.
 * @returns The samples and the actual spacing.
 */
export function resampleTrack(placed: readonly PlacedTable[], targetStepM: Meters): { samples: TrackSample[]; stepM: Meters } {
  // Step 1: choose a spacing that divides the total length into whole steps.
  const last = placed[placed.length - 1]!
  const total = last.startS + last.table.lengthM
  const count = Math.max(1, Math.ceil(total / targetStepM))
  const stepM = total / count
  // Step 2: walk along the track, moving to the next element when its start is reached.
  const samples: TrackSample[] = []
  let element = 0
  for (let k = 0; k <= count; k++) {
    const s = k === count ? total : k * stepM
    while (element < placed.length - 1 && s >= placed[element + 1]!.startS) element++
    samples.push(sampleTable(placed[element]!, s, element))
  }
  return { samples, stepM }
}
