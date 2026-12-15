// The path solver: the line is the least-bend path through the placement points, never a curve drawn through them (LINE-2).
import { describe, expect, it } from 'vitest'
import fc from 'fast-check'
import { arcIntegratorGeometry, offsetPoint, trackAt } from '@core/geometry'
import { corner, straight, trackArb } from '@test/track-arbitraries'
import { CONTROL_STEP_M, widestArcLine } from './generator'
import type { LineRows } from './line-sampler'
import { solvePath } from './path-solver'

/** Rows every metre along a track's centreline, all on the centreline, with a uniform usable half width. */
function rowsFor(lengthM: number, geometry: Parameters<typeof trackAt>[0]): { rows: LineRows; usable: Float64Array } {
  const n = Math.ceil(lengthM) + 1
  const s = (j: number) => (lengthM * j) / (n - 1)
  const rows: LineRows = {
    x: Float64Array.from({ length: n }, (_, j) => trackAt(geometry, s(j)).x),
    y: Float64Array.from({ length: n }, (_, j) => trackAt(geometry, s(j)).y),
    trackS: Float64Array.from({ length: n }, (_, j) => s(j)),
    offset: new Float64Array(n),
  }
  return { rows, usable: new Float64Array(n).fill(3) }
}

/** A placement point. */
const point = (_id: string, trackS: number, offsetM: number) => ({ trackS, offsetM })

describe('path solver (LINE-2)', () => {
  const geometry = arcIntegratorGeometry.compute({ elements: [straight('a', { lengthM: 40 }), corner('b'), straight('c', { lengthM: 40 })] })

  it('passes exactly through every placement point and stays inside the usable width', () => {
    const { rows, usable } = rowsFor(geometry.totalLengthM, geometry)
    const points = [point('p1', 20, -2.5), point('p2', 55, 2.9), point('p3', 90, -1)]
    solvePath(geometry, rows, usable, points)
    const last = rows.trackS.length - 1
    for (const p of points) expect(rows.offset[Math.round((p.trackS / rows.trackS[last]!) * last)]).toBe(p.offsetM)
    rows.offset.forEach((o) => expect(Math.abs(o)).toBeLessThanOrEqual(3 + 1e-9))
    // Positions match the offsets.
    const j = 40
    const at = offsetPoint(trackAt(geometry, rows.trackS[j]!), rows.offset[j]!)
    expect(rows.x[j]).toBeCloseTo(at.x, 9)
    expect(rows.y[j]).toBeCloseTo(at.y, 9)
  })

  it('runs straight between two points on a straight', () => {
    const straightTrack = arcIntegratorGeometry.compute({ elements: [straight('a', { lengthM: 60 }), straight('b', { lengthM: 60 })] })
    const { rows, usable } = rowsFor(straightTrack.totalLengthM, straightTrack)
    solvePath(straightTrack, rows, usable, [point('p1', 30, -2), point('p2', 90, 2)])
    // Halfway between them the line sits halfway across, as a straight segment would.
    expect(rows.offset[60]).toBeCloseTo(0, 2)
  })

  it('moving a point moves the line through its new place (LINE-3)', () => {
    const base = rowsFor(geometry.totalLengthM, geometry)
    solvePath(geometry, base.rows, base.usable, [point('p', 55, 2)])
    const moved = rowsFor(geometry.totalLengthM, geometry)
    solvePath(geometry, moved.rows, moved.usable, [point('p', 55, -1)])
    const last = moved.rows.trackS.length - 1
    expect(moved.rows.offset[Math.round((55 / moved.rows.trackS[last]!) * last)]).toBe(-1)
    expect(moved.rows.offset[50]).toBeLessThan(base.rows.offset[50]!)
  })

  /*
   * The line is a cubic B-spline over control rows about a metre apart, and the solver pins each handle to its nearest
   * row. So "on the line" means: at the handle's own row, the line misses the handle's offset by no more than the
   * spline's own smoothing there. A uniform cubic B-spline lands (P[j-1] + 4 P[j] + P[j+1]) / 6 at a knot, so its miss
   * is about a sixth of the line's second difference across the neighbouring rows, plus a small allowance.
   * Measuring at the handle's trackS instead (as this test once did) adds the row snap: up to half a row times the
   * line's slope, 0.3 m and more on chicanes, which is what made the old 0.25 m bound flaky. The row must be found
   * exactly as the solver finds it: a handle half way between rows otherwise lands on the wrong one.
   */

  /** Extra miss (m) allowed on top of the spline's smoothing; 30,000 random handles peaked near 0.04 m. */
  const SPLINE_MISS_ALLOWANCE_M = 0.075
  /** Rows (each side) that must be free of other handles, and kept from the clamped ends, for the check to apply. */
  const ISOLATION_ROWS = 3

  /** The line's offset at `trackS`, linearly interpolated between the neighbouring samples. */
  function lineOffsetAt(points: readonly { trackS: number; offsetM: number }[], trackS: number): number {
    const after = points.findIndex((p) => p.trackS >= trackS)
    if (after <= 0) return points[after === 0 ? 0 : points.length - 1]!.offsetM
    const a = points[after - 1]!
    const b = points[after]!
    const span = b.trackS - a.trackS
    return span > 0 ? a.offsetM + ((trackS - a.trackS) / span) * (b.offsetM - a.offsetM) : b.offsetM
  }

  /** How many control-row gaps the generator uses for a track: the nominal step, adjusted to divide the length evenly. */
  const rowCountFor = (lengthM: number) => Math.max(2, Math.ceil(lengthM / CONTROL_STEP_M))

  /** The distance of the control row a handle is pinned to, rounded exactly as the solver rounds (ties included). */
  const pinnedRowS = (trackS: number, lengthM: number) => {
    const count = rowCountFor(lengthM)
    return (lengthM * Math.round((trackS / lengthM) * count)) / count
  }

  it('interpolates the line offset between neighbouring samples', () => {
    const pts = [
      { trackS: 0, offsetM: 0 },
      { trackS: 2, offsetM: 2 },
      { trackS: 2, offsetM: 3 },
      { trackS: 4, offsetM: 1 },
    ]
    expect(lineOffsetAt(pts, 1)).toBeCloseTo(1, 12)
    expect(lineOffsetAt(pts, 3)).toBeCloseTo(2, 12)
    expect(lineOffsetAt(pts, -1)).toBe(0)
    expect(lineOffsetAt(pts, 9)).toBe(1)
    expect(lineOffsetAt(pts, 2)).toBe(2)
  })

  it('counts control rows at no more than the nominal step, and never fewer than two gaps', () => {
    expect(rowCountFor(10)).toBe(10)
    expect(rowCountFor(10.5)).toBe(11)
    expect(rowCountFor(1)).toBe(2)
  })

  it('finds the row a handle is pinned to', () => {
    expect(pinnedRowS(3.4, 10)).toBeCloseTo(3, 12)
    expect(pinnedRowS(3.6, 10)).toBeCloseTo(4, 12)
    // Exactly half way (row 5.5 of 11) rounds up, as Math.round does in the solver.
    expect(pinnedRowS(5.25, 10.5)).toBeCloseTo(6 * (10.5 / 11), 12)
  })

  it('keeps every default point on the line for any track', () => {
    fc.assert(
      fc.property(trackArb, (spec) => {
        const g = arcIntegratorGeometry.compute(spec)
        const line = widestArcLine.compute({ geometry: g, edgeMarginM: 0.8 })
        const step = g.totalLengthM / rowCountFor(g.totalLengthM)
        const clear = ISOLATION_ROWS * step
        // Handles a row or two apart (a double apex) can kink the pins, which the spline smooths by design; skip those.
        const isolated = line.handles.filter(
          (h) => h.trackS >= clear && h.trackS <= g.totalLengthM - clear && line.handles.every((q) => q === h || Math.abs(q.trackS - h.trackS) > clear),
        )
        for (const h of isolated) {
          const rowS = pinnedRowS(h.trackS, g.totalLengthM)
          const at = (s: number) => lineOffsetAt(line.points, s)
          const smoothing = Math.abs(at(rowS - step) - 2 * at(rowS) + at(rowS + step)) / 6
          expect(Math.abs(at(rowS) - h.offsetM)).toBeLessThan(smoothing + SPLINE_MISS_ALLOWANCE_M)
        }
      }),
      { numRuns: 30 },
    )
  })
})
