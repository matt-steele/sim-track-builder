/**
 * Samples a smooth line, given as B-spline control rows, evenly by its own arc length (LINE-2).
 *
 * @module core/line/line-sampler
 */
import type { Meters } from '@core/units'
import { evaluateBSpline } from './bspline'
import type { LinePoint } from './contract'

/** B-spline control rows for the line, one entry per control point. */
export interface LineRows {
  /** East positions, metres. */
  readonly x: Float64Array
  /** North positions, metres. */
  readonly y: Float64Array
  /** Matching centreline distances, metres. */
  readonly trackS: Float64Array
  /** Matching lateral offsets, metres. */
  readonly offset: Float64Array
}

/** Dense evaluations per spline segment when measuring arc length. */
export const SUBSTEPS = 8

/**
 * Cumulative arc length at evenly spaced spline parameters.
 *
 * @param rows - Control rows.
 * @returns Arc length at u = k / SUBSTEPS for every k.
 */
export function arcLengthTable(rows: LineRows): Float64Array {
  // Sum chord lengths between dense evaluations; chords this short match the arc closely.
  const count = (rows.x.length - 1) * SUBSTEPS
  const lengths = new Float64Array(count + 1)
  let px = evaluateBSpline(rows.x, 0).v
  let py = evaluateBSpline(rows.y, 0).v
  for (let k = 1; k <= count; k++) {
    const u = k / SUBSTEPS
    const qx = evaluateBSpline(rows.x, u).v
    const qy = evaluateBSpline(rows.y, u).v
    lengths[k] = lengths[k - 1]! + Math.hypot(qx - px, qy - py)
    px = qx
    py = qy
  }
  return lengths
}

/**
 * Finds the spline parameter at a given arc length.
 *
 * @param lengths - Arc length table from {@link arcLengthTable}.
 * @param target - Arc length, metres.
 * @param hint - Table index to start searching from (keeps the walk linear overall).
 * @returns The parameter u and the table index reached.
 */
export function parameterAt(lengths: Float64Array, target: Meters, hint: number): { u: number; index: number } {
  // Walk forward until the interval containing the target is found, then interpolate inside it.
  let k = hint
  while (k < lengths.length - 2 && lengths[k + 1]! < target) k++
  const span = lengths[k + 1]! - lengths[k]!
  const t = span > 0 ? Math.min(1, Math.max(0, (target - lengths[k]!) / span)) : 0
  return { u: (k + t) / SUBSTEPS, index: k }
}

/**
 * Builds one line point at a spline parameter.
 *
 * @param rows - Control rows.
 * @param u - Spline parameter.
 * @param s - Arc length at u, metres.
 * @param previousHeading - Heading of the previous point, to keep heading continuous; NaN for the first.
 * @returns The line point.
 */
export function pointAt(rows: LineRows, u: number, s: Meters, previousHeading: number): LinePoint {
  // Step 1: position and its derivatives.
  const x = evaluateBSpline(rows.x, u)
  const y = evaluateBSpline(rows.y, u)
  // Step 2: heading from the tangent, unwrapped to stay close to the previous heading.
  let heading = Math.atan2(y.d1, x.d1)
  if (!Number.isNaN(previousHeading)) heading += 2 * Math.PI * Math.round((previousHeading - heading) / (2 * Math.PI))
  // Step 3: signed curvature of a parametric curve: (x'y'' - y'x'') / |v|³.
  const speed = Math.hypot(x.d1, y.d1)
  const curvature = speed > 0 ? (x.d1 * y.d2 - y.d1 * x.d2) / speed ** 3 : 0
  return { s, x: x.v, y: y.v, heading, curvature, trackS: evaluateBSpline(rows.trackS, u).v, offsetM: evaluateBSpline(rows.offset, u).v }
}

/**
 * Samples the line evenly by arc length.
 *
 * @param rows - Control rows (at least two entries).
 * @param targetStepM - Desired spacing; the actual spacing divides the length evenly.
 * @returns The points and the total line length.
 */
export function sampleLine(rows: LineRows, targetStepM: Meters): { points: LinePoint[]; lengthM: Meters } {
  // Step 1: measure the line.
  const lengths = arcLengthTable(rows)
  const lengthM = lengths[lengths.length - 1]!
  const count = Math.max(1, Math.ceil(lengthM / targetStepM))
  // Step 2: place a point at every whole step of arc length.
  const points: LinePoint[] = []
  let hint = 0
  for (let i = 0; i <= count; i++) {
    const s = (lengthM * i) / count
    const found = parameterAt(lengths, s, hint)
    hint = found.index
    points.push(pointAt(rows, found.u, s, points[i - 1]?.heading ?? Number.NaN))
  }
  return { points, lengthM }
}
