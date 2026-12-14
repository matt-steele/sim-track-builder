/**
 * Sampling a circuit's line (TRK-12): the spline runs on past both ends with copies of
 * the rows from the other end of the lap, so its shape and curvature at the start and
 * finish are the same, and the lap is cut out of the middle.
 *
 * @module core/line/loop-sampler
 */
import type { Meters } from '@core/units'
import type { LinePoint } from './contract'
import { arcLengthTable, parameterAt, pointAt, SUBSTEPS, type LineRows } from './line-sampler'
import { extendRows } from './loop-rows'

/** Rows added each side for sampling: enough for the cubic spline to see past the seam. */
const SAMPLE_PAD_ROWS = 4

/**
 * Samples a circuit's line evenly by its own length, the last point meeting the first.
 *
 * @param rows - The lap's solved rows; the last row repeats the first.
 * @param targetStepM - Desired spacing; the actual spacing divides the lap evenly.
 * @returns Points from the start line round to it again, and the lap length.
 */
export function sampleLoop(rows: LineRows, targetStepM: Meters): { points: LinePoint[]; lengthM: Meters } {
  // Step 1: extend the rows and measure the lap between the start row and the same row a lap on.
  const pad = Math.min(SAMPLE_PAD_ROWS, rows.trackS.length - 1)
  const period = rows.trackS.length - 1
  const wide = extendRows(rows, pad)
  const lengths = arcLengthTable(wide)
  const from = lengths[pad * SUBSTEPS]!
  const lengthM = lengths[(pad + period) * SUBSTEPS]! - from
  const count = Math.max(1, Math.ceil(lengthM / targetStepM))
  // Step 2: place a point at every whole step of the lap, measured from the start line.
  const points: LinePoint[] = []
  let hint = pad * SUBSTEPS
  for (let i = 0; i <= count; i++) {
    const s = (lengthM * i) / count
    const found = parameterAt(lengths, from + s, hint)
    hint = found.index
    points.push({ ...pointAt(wide, found.u, s, points[i - 1]?.heading ?? Number.NaN) })
  }
  // Step 3: the closing point is the opening one a lap on: same place and curvature, distance and heading counted on.
  const first = points[0]!
  const last = points[count]!
  points[count] = { ...first, s: lengthM, trackS: rows.trackS[period]!, heading: last.heading }
  return { points, lengthM }
}
