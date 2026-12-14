// Closing a track into a circuit (TRK-12): the tolerance, and the gap spread round the lap.
import { describe, expect, it } from 'vitest'
import { corner, straight } from '@test/track-arbitraries'
import { arcIntegratorGeometry } from './builder'
import { canClose, gapBetween, LOOP_TOLERANCE, loopGap } from './loop'

const oval = (lastStraightM: number, lastTurnDeg = 180) => ({
  elements: [straight('e1', { lengthM: 60 }), corner('e2', { turnDeg: 180 }), straight('e3', { lengthM: lastStraightM }), corner('e4', { turnDeg: lastTurnDeg })],
})

describe('closing the loop (TRK-12)', () => {
  it('measures the gap between the ends, wrapping the heading', () => {
    const gap = gapBetween({ x: 1, y: 0, heading: 2 * Math.PI - 0.01 }, { x: 0, y: 0, heading: 0 })
    expect(gap.distanceM).toBeCloseTo(1)
    expect(gap.headingRad).toBeCloseTo(0.01)
  })

  it('allows closing within about a metre and 5°', () => {
    expect(LOOP_TOLERANCE.distanceM).toBe(1)
    expect(canClose(loopGap(arcIntegratorGeometry.compute(oval(60)).elements))).toBe(true)
    expect(canClose(loopGap(arcIntegratorGeometry.compute(oval(60.9)).elements))).toBe(true)
    expect(canClose(loopGap(arcIntegratorGeometry.compute(oval(61.5)).elements))).toBe(false)
    expect(canClose(loopGap(arcIntegratorGeometry.compute(oval(60, 186)).elements))).toBe(false)
    expect(canClose(null)).toBe(false)
  })

  it('joins a closed track exactly, spreading the small gap evenly', () => {
    const open = arcIntegratorGeometry.compute(oval(60.8))
    const closed = arcIntegratorGeometry.compute({ ...oval(60.8), closed: true })
    expect(closed.closed).toBe(true)
    const first = closed.samples[0]!
    const last = closed.samples.at(-1)!
    expect(Math.hypot(last.x - first.x, last.y - first.y)).toBeLessThan(1e-9)
    expect(Math.cos(last.heading - first.heading)).toBeCloseTo(1, 9)
    // Halfway round, each sample has moved by half the gap.
    const mid = Math.floor(open.samples.length / 2)
    const moved = Math.hypot(closed.samples[mid]!.x - open.samples[mid]!.x, closed.samples[mid]!.y - open.samples[mid]!.y)
    expect(moved).toBeCloseTo(0.4, 1)
    expect(closed.totalLengthM).toBe(open.totalLengthM)
  })

  it('stays open while a closed track’s ends are too far apart', () => {
    const g = arcIntegratorGeometry.compute({ ...oval(70), closed: true })
    expect(g.closed).toBeUndefined()
  })
})
