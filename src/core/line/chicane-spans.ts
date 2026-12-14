/**
 * Gives every chicane the line with the least bend through it (LINE-1, LINE-4, TRK-5).
 *
 * Easing the offset from one side to the other, as the widest arc does for single
 * corners, makes a chicane jink: the centreline already bends through it, so the
 * eased offset adds a bend of its own. An open chicane then reads as slow as a tight
 * one. A driver instead takes the straightest path the track allows, so through each
 * chicane the line is the minimum-curvature path between the control points either side.
 *
 * @module core/line/chicane-spans
 */
import { type CornerFeature, offsetPoint, type TrackGeometry, trackAt } from '@core/geometry'
import type { ControlPoint } from './control-points'
import type { LineRows } from './line-sampler'
import { minimumCurvatureOffsets } from './min-curvature'

/** A stretch of rows, inclusive at both ends. */
interface RowSpan {
  /** First row. */
  readonly from: number
  /** Last row. */
  readonly to: number
}

/** Fewest rows worth optimising: two held at each end and at least one free. */
const MIN_ROWS = 5

/** Opposite corners closer than this, with no element labels to go by, count as one chicane, metres. */
const ADJACENT_M = 1

/**
 * Whether two neighbouring corners form a chicane. Element labels decide when both
 * have them; otherwise (raw sampled tracks, NFR-14) opposite corners that touch do.
 *
 * @param a - The earlier corner.
 * @param b - The later corner.
 * @returns True for a chicane.
 */
function isChicanePair(a: CornerFeature, b: CornerFeature): boolean {
  // Labels are optional, so fall back to the shape itself.
  if (a.elementIndex !== undefined && b.elementIndex !== undefined) return a.elementIndex === b.elementIndex
  return a.side !== b.side && b.startS - a.endS <= ADJACENT_M
}

/**
 * Finds the rows from the control point before a chicane's first apex to the one after its last apex.
 *
 * @param geometry - The track.
 * @param points - Control points in driving order.
 * @param rowAt - Row index nearest a centreline distance.
 * @returns One span per chicane.
 */
function chicaneSpans(geometry: TrackGeometry, points: readonly ControlPoint[], rowAt: (s: number) => number): RowSpan[] {
  const spans: RowSpan[] = []
  const last = rowAt(Infinity)
  for (let c = 0; c + 1 < geometry.corners.length; c++) {
    // Step 1: a chicane is two opposite corners that belong together.
    if (!isChicanePair(geometry.corners[c]!, geometry.corners[c + 1]!)) continue
    // Step 2: its span runs from the point before its first apex to the point after its last apex.
    const first = points.findIndex((p) => p.cornerIndex === c && p.kind === 'apex')
    const lastApex = points.findLastIndex((p) => p.cornerIndex === c + 1 && p.kind === 'apex')
    if (first < 0 || lastApex < 0) continue
    const from = first > 0 ? rowAt(points[first - 1]!.trackS) : 0
    const to = lastApex + 1 < points.length ? rowAt(points[lastApex + 1]!.trackS) : last
    if (to - from + 1 >= MIN_ROWS) spans.push({ from, to })
  }
  return spans
}

/**
 * Replaces one span's rows with the minimum-curvature line, keeping its two end rows on each side.
 *
 * @param geometry - The track.
 * @param rows - Control rows, changed in place.
 * @param span - The span.
 * @param usable - Usable half width at every row, metres.
 */
function smoothSpan(geometry: TrackGeometry, rows: LineRows, span: RowSpan, usable: Float64Array): void {
  // Step 1: gather the centreline, normals, bounds and current offsets for the span.
  const n = span.to - span.from + 1
  const poses = Array.from({ length: n }, (_, k) => trackAt(geometry, rows.trackS[span.from + k]!))
  const offsets = minimumCurvatureOffsets({
    cx: Float64Array.from(poses, (p) => p.x),
    cy: Float64Array.from(poses, (p) => p.y),
    nx: Float64Array.from(poses, (p) => -Math.sin(p.heading)),
    ny: Float64Array.from(poses, (p) => Math.cos(p.heading)),
    bound: usable.slice(span.from, span.to + 1),
    start: rows.offset.slice(span.from, span.to + 1),
  })
  // Step 2: write the new offsets and positions back.
  for (let k = 0; k < n; k++) {
    const p = offsetPoint(poses[k]!, offsets[k]!)
    rows.x[span.from + k] = p.x
    rows.y[span.from + k] = p.y
    rows.offset[span.from + k] = offsets[k]!
  }
}

/**
 * Runs the least-bend line through every chicane.
 *
 * @param geometry - The track.
 * @param rows - Control rows, changed in place.
 * @param points - Control points in driving order.
 * @param usable - Usable half width at every row, metres.
 */
export function smoothChicanes(geometry: TrackGeometry, rows: LineRows, points: readonly ControlPoint[], usable: Float64Array): void {
  // Rows are evenly spaced along the centreline, so a distance maps straight to an index.
  const last = rows.trackS.length - 1
  const step = rows.trackS[last]! / last
  const rowAt = (s: number) => Math.max(0, Math.min(last, Math.round(s / step)))
  for (const span of chicaneSpans(geometry, points, rowAt)) smoothSpan(geometry, rows, span, usable)
}
