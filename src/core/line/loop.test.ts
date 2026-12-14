// Circuits (TRK-12): the geometry closes, the line meets itself smoothly, and the line meets itself.
import { describe, expect, it } from 'vitest'
import { arcIntegratorGeometry, type TrackSpec } from '@core/geometry'
import { corner, straight } from '@test/track-arbitraries'
import { widestArcLine } from './generator'

/** A circuit whose start line falls in the middle of a 180° bend, split into two 90° corners. */
const SPLIT_BEND: TrackSpec = {
  elements: [corner('e1', { turnDeg: 90 }), straight('e2', { lengthM: 40 }), corner('e3', { turnDeg: 180 }), straight('e4', { lengthM: 40 }), corner('e5', { turnDeg: 90 })],
  closed: true,
}

/** An oval: two straights joined by two 180° left-handers, closing exactly. */
const OVAL: TrackSpec = {
  elements: [straight('e1', { lengthM: 60 }), corner('e2', { turnDeg: 180 }), straight('e3', { lengthM: 60 }), corner('e4', { turnDeg: 180 })],
  closed: true,
}

describe('closed circuits (TRK-12)', () => {
  const geometry = arcIntegratorGeometry.compute(OVAL)
  const line = widestArcLine.compute({ geometry, edgeMarginM: 0.8 })

  it('closes the oval', () => {
    expect(geometry.closed).toBe(true)
    const first = geometry.samples[0]!
    const last = geometry.samples.at(-1)!
    expect(last.x).toBeCloseTo(first.x, 9)
    expect(last.y).toBeCloseTo(first.y, 9)
  })

  it('draws a line that meets itself in place, heading and curvature', () => {
    const first = line.points[0]!
    const last = line.points.at(-1)!
    expect(Math.hypot(last.x - first.x, last.y - first.y)).toBeLessThan(1e-6)
    expect(Math.cos(last.heading - first.heading)).toBeCloseTo(1, 9)
    const second = line.points[1]!
    const beforeLast = line.points.at(-2)!
    expect(Math.abs(second.curvature - first.curvature)).toBeLessThan(0.01)
    expect(Math.abs(beforeLast.curvature - last.curvature)).toBeLessThan(0.01)
  })

  it('runs smoothly through a bend that crosses the start line', () => {
    const g = arcIntegratorGeometry.compute(SPLIT_BEND)
    const l = widestArcLine.compute({ geometry: g, edgeMarginM: 0.8 })
    expect(g.closed).toBe(true)
    // The bend's entry and exit points fall past the ends; they are not pinned onto the other side of the lap.
    const bend = (p: { trackS: number }) => p.trackS < 25 || p.trackS > g.totalLengthM - 25
    const worst = Math.max(...l.points.filter(bend).map((p) => Math.abs(p.curvature)))
    expect(worst).toBeLessThan(0.08)
    for (let i = 1; i < l.points.length; i++) expect(Math.abs(l.points[i]!.curvature - l.points[i - 1]!.curvature)).toBeLessThan(0.02)
  })

  it('leaves an open track as it was', () => {
    const open = arcIntegratorGeometry.compute({ ...OVAL, closed: false })
    expect(open.closed).toBeUndefined()
    expect(widestArcLine.compute({ geometry: open, edgeMarginM: 0.8 }).points[0]!.offsetM).not.toBeCloseTo(line.points[0]!.offsetM, 3)
  })
})
