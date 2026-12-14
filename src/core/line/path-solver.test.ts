// The path solver: the line is the least-bend path through the placement points, never a curve drawn through them (LINE-2).
import { describe, expect, it } from 'vitest'
import fc from 'fast-check'
import { arcIntegratorGeometry, offsetPoint, trackAt } from '@core/geometry'
import { corner, straight, trackArb } from '@test/track-arbitraries'
import { widestArcLine } from './generator'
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

  it('keeps every default point on the line for any track', () => {
    fc.assert(
      fc.property(trackArb, (spec) => {
        const g = arcIntegratorGeometry.compute(spec)
        const line = widestArcLine.compute({ geometry: g, edgeMarginM: 0.8 })
        for (const h of line.handles.filter((q) => q.trackS >= 1 && q.trackS <= g.totalLengthM - 1)) {
          const nearest = line.points.reduce((best, p) => (Math.abs(p.trackS - h.trackS) < Math.abs(best.trackS - h.trackS) ? p : best))
          expect(Math.abs(nearest.offsetM - h.offsetM)).toBeLessThan(0.25)
        }
      }),
      { numRuns: 30 },
    )
  })
})
