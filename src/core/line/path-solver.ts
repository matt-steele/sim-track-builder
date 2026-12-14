/**
 * The path solver (LINE-2): the line through the placement points is the
 * minimum-curvature path that passes exactly through every point and stays
 * inside the usable width. The gentlest bend carries the most speed, so this is
 * the most physical path between the points the user sets; it is never a
 * geometric curve drawn through them.
 *
 * @module core/line/path-solver
 */
import { offsetPoint, type TrackGeometry, trackAt } from '@core/geometry'
/** What the path solver needs of a placement point: where it is. */
export interface PathPoint {
  /** Centreline distance, metres. */
  readonly trackS: number
  /** Offset from the centreline, metres; positive is left. */
  readonly offsetM: number
}
import type { LineRows } from './line-sampler'
import { minimumCurvature, type CurvatureProblem } from './min-curvature'
import { keepMiddleLap, loopPad, wrapValues } from './loop-rows'

/** Rows each side averaged into a row's spacing, so its weight changes smoothly along the line. */
const WEIGHT_WINDOW = 4

/**
 * Bend weights from the line's row spacing: 1 / spacing², relative to the centreline's spacing.
 *
 * @param p - Centreline positions and normals.
 * @param p.cx - Centreline east positions, metres.
 * @param p.cy - Centreline north positions, metres.
 * @param p.nx - Left normal, east part.
 * @param p.ny - Left normal, north part.
 * @param offsets - The current line's offsets, metres.
 * @returns One weight per row.
 */
function spacingWeights(p: { cx: Float64Array; cy: Float64Array; nx: Float64Array; ny: Float64Array }, offsets: Float64Array): Float64Array {
  // Step 1: the line's and the centreline's segment lengths between neighbouring rows.
  const n = offsets.length
  const at = (j: number) => [p.cx[j]! + offsets[j]! * p.nx[j]!, p.cy[j]! + offsets[j]! * p.ny[j]!] as const
  const seg = Float64Array.from({ length: n - 1 }, (_, j) => Math.hypot(at(j + 1)[0] - at(j)[0], at(j + 1)[1] - at(j)[1]))
  const step = Math.hypot(p.cx[1]! - p.cx[0]!, p.cy[1]! - p.cy[0]!)
  // Step 2: the mean spacing over a few rows each side, so the weights vary smoothly and add no ripple of their own.
  const mean = Float64Array.from({ length: n }, (_, j) => {
    const from = Math.max(0, j - WEIGHT_WINDOW)
    const to = Math.min(n - 2, j + WEIGHT_WINDOW - 1)
    let sum = 0
    for (let k = from; k <= to; k++) sum += seg[k]!
    return sum / (to - from + 1)
  })
  // Step 3: weight each row by the inverse square of that spacing, guarding against a zero step.
  return Float64Array.from(mean, (ds) => (step / Math.max(ds, 0.05 * step)) ** 2)
}

/**
 * Index of the row nearest a centreline distance, or -1 if it lies off the track.
 *
 * @param rows - Evenly spaced rows.
 * @param s - Centreline distance, metres.
 * @param closed - True on a circuit, where the last row is the first.
 * @returns The row index, or -1.
 */
function rowOf(rows: LineRows, s: number, closed: boolean): number {
  // Rows are evenly spaced, so a distance maps straight to an index. Points past either end are not pinned, even
  // on a circuit: there they belong to a corner running across the start line, whose own points on the far side
  // already shape it (TRK-12). On a circuit the closing row is the opening row.
  const last = rows.trackS.length - 1
  const j = Math.round((s / rows.trackS[last]!) * last)
  if (j < 0 || j > last) return -1
  return closed && j === last ? 0 : j
}

/**
 * Solves a circuit's offsets: the problem is extended past both ends with copies from the other
 * end of the lap, solved as an open line, and the middle lap kept, so the line meets itself
 * smoothly at the start and finish (TRK-12).
 *
 * @param base - The lap's problem; its last row repeats the first.
 * @returns The lap's offsets, the last equal to the first.
 */
function solveLoop(base: Omit<CurvatureProblem, 'weight'> & { pins: Float64Array }): Float64Array {
  // Step 1: extend every per-row array; the ends of the extension keep their default offsets.
  const pad = loopPad(base.cx.length)
  const wide = { cx: wrapValues(base.cx, pad), cy: wrapValues(base.cy, pad), nx: wrapValues(base.nx, pad), ny: wrapValues(base.ny, pad), bound: wrapValues(base.bound, pad), start: wrapValues(base.start, pad), pins: wrapValues(base.pins, pad) }
  // Step 2: solve the open problem, then keep the middle lap.
  const { offsets } = minimumCurvature({ ...wide, weight: spacingWeights(wide, wide.start) })
  const lap = new Float64Array(base.cx.length)
  keepMiddleLap(offsets, pad, lap)
  return lap
}

/**
 * Replaces the rows with the minimum-curvature path through the placement points (LINE-2).
 *
 * On an open track the two rows at each end keep their current offsets, so the line
 * starts and finishes where the default line does. On a circuit the line has no ends (TRK-12).
 *
 * @param geometry - The track.
 * @param rows - Rows every metre along the centreline, changed in place. Their current offsets are the starting guess.
 * @param usable - Usable half width at every row, metres.
 * @param points - The placement points the path must pass through.
 */
export function solvePath(geometry: TrackGeometry, rows: LineRows, usable: Float64Array, points: readonly PathPoint[]): void {
  // Step 1: the solver needs five rows; shorter tracks keep their rows.
  const n = rows.trackS.length
  if (n < 5) return
  // Step 2: pin the row under every placement point on the track at that point's offset.
  const closed = geometry.closed === true
  const pins = new Float64Array(n).fill(Number.NaN)
  for (const p of points) {
    const j = rowOf(rows, p.trackS, closed)
    if (j >= 0) pins[j] = p.offsetM
  }
  if (closed) pins[n - 1] = pins[0]!
  // Step 3: solve the least-bend offsets over the whole track, with each row's bend scaled by the
  // line's own row spacing, so the bend measured is true curvature (LINE-2). The default rows
  // already lie close to the answer, so their spacing sets the weights.
  const poses = Array.from({ length: n }, (_, j) => trackAt(geometry, rows.trackS[j]!))
  const base = {
    cx: Float64Array.from(poses, (p) => p.x),
    cy: Float64Array.from(poses, (p) => p.y),
    nx: Float64Array.from(poses, (p) => -Math.sin(p.heading)),
    ny: Float64Array.from(poses, (p) => Math.cos(p.heading)),
    bound: usable,
    start: rows.offset,
    pins,
  }
  const offsets = closed ? solveLoop(base) : minimumCurvature({ ...base, weight: spacingWeights(base, rows.offset) }).offsets
  // Step 4: write the solved offsets and positions back.
  for (let j = 0; j < n; j++) {
    const p = offsetPoint(poses[j]!, offsets[j]!)
    rows.x[j] = p.x
    rows.y[j] = p.y
    rows.offset[j] = offsets[j]!
  }
}
