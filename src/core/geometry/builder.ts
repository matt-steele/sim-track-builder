/**
 * The default track geometry component: integrates each element's curvature
 * into a continuous centreline with continuous edges (TRK-1 to TRK-5).
 *
 * @module core/geometry/builder
 */
import type { CornerFeature, ElementGeometry, Pose, TrackGeometry, TrackGeometryBuilder } from './contract'
import { computeBounds } from './edges'
import { buildElementTable, type ElementTable } from './element-table'
import { elementCornerFeatures } from './features'
import { resampleTrack, type PlacedTable } from './sampler'
import { blendWidthJoins } from './width-blend'
import { canClose, closeSamples, loopGap } from './loop'
import { rotatePose, TRACK_ORIGIN } from './prepend'
import type { TrackSpec } from './spec'

/** Spacing of the output samples, in metres. */
const SAMPLE_STEP_M = 0.25

/**
 * Reads the pose at one end of a table.
 *
 * @param table - The element table.
 * @param index - 0 for the start, `table.steps` for the end.
 * @returns The pose there.
 */
function poseAt(table: ElementTable, index: number): Pose {
  // Copy the three channels into a plain pose.
  return { x: table.x[index]!, y: table.y[index]!, heading: table.heading[index]! }
}

/**
 * Builds the geometry for a whole track.
 *
 * @param spec - The track; it should have at least two elements (TRK-1), but any non-empty list works.
 * @returns The track geometry.
 */
function computeGeometry(spec: TrackSpec): TrackGeometry {
  // Step 1: place each element where the previous one ended, carrying heading across the join.
  const placed: PlacedTable[] = []
  const elements: ElementGeometry[] = []
  const corners: CornerFeature[] = []
  // The whole-track rotation turns the start pose; every element follows it rigidly (TRK-18).
  let start = rotatePose(spec.start ?? TRACK_ORIGIN, spec.rotationRad ?? 0)
  let startS = 0
  spec.elements.forEach((element, index) => {
    const table = buildElementTable(element, start)
    const end = poseAt(table, table.steps)
    placed.push({ table, startS })
    elements.push({ index, id: element.id, kind: element.kind, startS, lengthM: table.lengthM, start, end })
    corners.push(...elementCornerFeatures(element, index, startS, table.lengthM))
    // Step 2: the next element starts exactly at this one's end.
    start = end
    startS += table.lengthM
  })
  // Step 3: fade width changes across joins, then resample evenly and measure the bounds.
  blendWidthJoins(placed)
  const { samples: open, stepM } = resampleTrack(placed, SAMPLE_STEP_M)
  // Step 4: a closed track whose ends line up is joined exactly (TRK-12); otherwise it stays open.
  const gap = loopGap(elements)
  const closed = spec.closed === true && canClose(gap)
  const samples = closed ? closeSamples(open, gap!) : open
  return { samples, sampleStepM: stepM, elements, corners, totalLengthM: startS, bounds: computeBounds(samples), ...(closed ? { closed } : {}) }
}

/** The default geometry builder. */
export const arcIntegratorGeometry: TrackGeometryBuilder = {
  id: 'geometry/arc-integrator',
  description: 'Integrates each element’s curvature profile into a continuous centreline, sampled every 0.25 m.',
  compute: computeGeometry,
}
