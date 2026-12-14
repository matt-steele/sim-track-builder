/**
 * Track geometry from raw centreline samples alone, with no element list (NFR-14).
 *
 * This is how an imported track or a telemetry trace will enter the app in v2.
 * Corners are found from the curvature itself, so the line, solver and scoring
 * work on any sampled track, not only one built from elements.
 *
 * @module core/geometry/from-samples
 */
import type { PhysicsComponent } from '@core/contract'
import { degToRad, type Meters } from '@core/units'
import type { CornerFeature, TrackGeometry, TrackSample } from './contract'
import { computeBounds } from './edges'

/** Raw input: evenly spaced centreline samples, start to finish. */
export interface RawTrack {
  /** At least two samples, evenly spaced in `s`, starting at s = 0. */
  readonly samples: readonly TrackSample[]
}

/** Curvature below this counts as straight, 1/m (a 500 m radius). */
const STRAIGHT_CURVATURE = 1 / 500

/** Runs that turn less than this in total are not corners. */
const MIN_CORNER_TURN = degToRad(1)

/**
 * One corner from a run of samples that all bend the same way.
 *
 * @param samples - All samples.
 * @param from - First sample index of the run.
 * @param to - Last sample index of the run.
 * @returns The corner, or null if it barely turns.
 */
function cornerOf(samples: readonly TrackSample[], from: number, to: number): CornerFeature | null {
  // Step 1: total turn and curvature-weighted centre, which is the geometric apex.
  let turn = 0
  let weighted = 0
  for (let i = from; i <= to; i++) {
    const k = Math.abs(samples[i]!.curvature)
    turn += k
    weighted += k * samples[i]!.s
  }
  const step = samples[1]!.s - samples[0]!.s
  if (turn * step < MIN_CORNER_TURN) return null
  // Step 2: the side comes from the sign of the curvature.
  const side = samples[from]!.curvature > 0 ? 1 : -1
  return { startS: samples[from]!.s, endS: samples[to]!.s, apexS: [weighted / turn], side }
}

/**
 * Finds every corner: maximal runs of samples bending the same way beyond the straight threshold.
 *
 * @param samples - All samples.
 * @returns Corners in driving order.
 */
export function cornersFromSamples(samples: readonly TrackSample[]): CornerFeature[] {
  const corners: CornerFeature[] = []
  let start = -1
  for (let i = 0; i <= samples.length; i++) {
    // Step 1: the sign of the bend here, or 0 on a straight (and past the end, to close the last run).
    const k = samples[i]?.curvature ?? 0
    const sign = Math.abs(k) < STRAIGHT_CURVATURE ? 0 : Math.sign(k)
    const runSign = start >= 0 ? Math.sign(samples[start]!.curvature) : 0
    if (start >= 0 && sign === runSign) continue
    // Step 2: a run ends where the bend stops or changes direction.
    if (start >= 0) {
      const corner = cornerOf(samples, start, i - 1)
      if (corner) corners.push(corner)
    }
    start = sign === 0 ? -1 : i
  }
  return corners
}

/**
 * Builds geometry from raw samples.
 *
 * @param raw - The samples.
 * @returns Geometry with corners found from curvature and no element list.
 */
function fromSamples(raw: RawTrack): TrackGeometry {
  // Spacing and length come straight from the samples; there are no elements to summarise.
  const samples = raw.samples
  const last = samples[samples.length - 1]!
  const sampleStepM: Meters = samples[1]!.s - samples[0]!.s
  return { samples, sampleStepM, elements: [], corners: cornersFromSamples(samples), totalLengthM: last.s, bounds: computeBounds(samples) }
}

/** Geometry from raw samples, for imported tracks (NFR-14). */
export const sampledGeometry: PhysicsComponent<RawTrack, TrackGeometry> = {
  id: 'geometry/from-samples',
  description: 'Takes evenly spaced centreline samples as given and finds corners from runs of curvature in one direction.',
  compute: fromSamples,
}
