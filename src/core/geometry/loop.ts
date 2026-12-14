/**
 * Closing a track into a circuit (TRK-12). When the last element ends close enough to
 * where the first begins, in place and heading, the track can be closed: the small gap
 * is spread evenly along the whole lap so the end meets the start exactly.
 *
 * @module core/geometry/loop
 */
import type { Meters, Radians } from '@core/units'
import type { ElementGeometry, Pose, TrackSample } from './contract'

/** How close the ends must be to close the loop (Matt, Dec 14): about a metre apart, heading within 5°. */
export const LOOP_TOLERANCE = { distanceM: 1, headingRad: (5 * Math.PI) / 180 } as const

/** How far the track's end is from its start. */
export interface LoopGap {
  /** Start minus end, east, metres. */
  readonly dx: Meters
  /** Start minus end, north, metres. */
  readonly dy: Meters
  /** Straight-line distance between the ends, metres. */
  readonly distanceM: Meters
  /** Start heading minus end heading, wrapped to -π to π, radians. */
  readonly headingRad: Radians
}

/**
 * An angle wrapped into -π to π.
 *
 * @param a - Radians.
 * @returns The same direction, between -π and π.
 */
function wrap(a: number): number {
  // atan2 of the sine and cosine wraps without loops.
  return Math.atan2(Math.sin(a), Math.cos(a))
}

/**
 * The gap from one pose to another.
 *
 * @param end - Where the track ends.
 * @param start - Where it starts.
 * @returns How far the end must move, and turn, to meet the start.
 */
export function gapBetween(end: Pose, start: Pose): LoopGap {
  // Position and heading differences, heading wrapped so a full turn counts as none.
  const dx = start.x - end.x
  const dy = start.y - end.y
  return { dx, dy, distanceM: Math.hypot(dx, dy), headingRad: wrap(start.heading - end.heading) }
}

/**
 * The gap between a track's end and its start, from its placed elements (editor only, NFR-14).
 *
 * @param elements - The track's elements, in driving order.
 * @returns The gap, or null for a track with no elements.
 */
export function loopGap(elements: readonly ElementGeometry[]): LoopGap | null {
  // The first element's start and the last one's end.
  const first = elements[0]
  const last = elements[elements.length - 1]
  return first && last ? gapBetween(last.end, first.start) : null
}

/**
 * Whether a gap is small enough to close.
 *
 * @param gap - The gap between the ends.
 * @returns True within {@link LOOP_TOLERANCE}.
 */
export function canClose(gap: LoopGap | null): boolean {
  // Both the distance and the heading must be close.
  return gap !== null && gap.distanceM <= LOOP_TOLERANCE.distanceM && Math.abs(gap.headingRad) <= LOOP_TOLERANCE.headingRad
}

/**
 * Spreads a small gap evenly along the lap, so the last sample lands exactly on the first.
 * Each sample moves by the gap times its share of the lap, and turns likewise, so the bend
 * added is the same everywhere and too small to see.
 *
 * @param samples - Evenly spaced samples, start to finish.
 * @param gap - The gap from the finish to the start.
 * @returns The closed samples; the last equals the first in place and heading.
 */
export function closeSamples(samples: readonly TrackSample[], gap: LoopGap): TrackSample[] {
  // Step 1: the lap length sets each sample's share.
  const total = samples[samples.length - 1]?.s ?? 0
  if (total <= 0) return [...samples]
  const bend = gap.headingRad / total
  // Step 2: move and turn each sample by its share; the last takes the first's place exactly.
  return samples.map((p, i) => {
    if (i === samples.length - 1) return { ...p, x: samples[0]!.x, y: samples[0]!.y, heading: p.heading + gap.headingRad, curvature: p.curvature + bend }
    const k = p.s / total
    return { ...p, x: p.x + gap.dx * k, y: p.y + gap.dy * k, heading: p.heading + gap.headingRad * k, curvature: p.curvature + bend }
  })
}
