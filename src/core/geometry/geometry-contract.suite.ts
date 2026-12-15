/**
 * Contract test suite every track geometry builder must pass (NFR-12), covering
 * the acceptance criteria of TRK-1, TRK-3, TRK-4 and TRK-5.
 *
 * @module core/geometry/geometry-contract.suite
 */
import fc from 'fast-check'
import { describe, expect, it } from 'vitest'
import { describeCoreContract } from '@core/contract/core-contract.suite'
import { chicane, corner, mirrorTrack, straight, trackArb } from '@test/track-arbitraries'
import type { TrackGeometry, TrackGeometryBuilder } from './contract'
import { lengthRangeM } from './limits'
import type { TrackSpec } from './spec'

/**
 * Heading change from start to finish of a geometry.
 *
 * @param g - The geometry.
 * @returns Final heading minus initial heading, in radians.
 */
function netTurn(g: TrackGeometry): number {
  return g.samples[g.samples.length - 1]!.heading - g.samples[0]!.heading
}

/**
 * How much faster than `maxCurvature * step` the heading may turn between two samples.
 * Curvature is only known at the samples, so it can peak between two of them. Measured
 * over 600 random tracks the worst case is about 1.10, and the old 1.01 limit failed on
 * some seeds by a hair. A real heading jump is many times larger, so this still catches it.
 */
const HEADING_STEP_TOLERANCE = 1.25

/**
 * Registers the geometry contract tests for one builder.
 *
 * @param builder - The implementation under test.
 */
export function describeGeometryContract(builder: TrackGeometryBuilder): void {
  const build = (spec: TrackSpec) => builder.compute(spec)

  describeCoreContract(builder, () => [
    { elements: [straight('a'), corner('b')] },
    { elements: [corner('a', { apexType: 'multi' }), chicane('b'), straight('c')] },
  ])

  describe(`geometry contract: ${builder.id}`, () => {
    it('a 90° corner turns heading by exactly 90° (TRK-4)', () => {
      const g = build({ elements: [straight('a'), corner('b', { turnDeg: 90 })] })
      expect(netTurn(g)).toBeCloseTo(Math.PI / 2, 9)
    })

    it('elements join with no gap and continuous heading and edges (TRK-1)', () => {
      fc.assert(
        fc.property(trackArb, (spec) => {
          const g = build(spec)
          for (let i = 1; i < g.elements.length; i++) {
            const prev = g.elements[i - 1]!.end
            const next = g.elements[i]!.start
            expect(Math.hypot(prev.x - next.x, prev.y - next.y)).toBeLessThan(1e-9)
            expect(Math.abs(prev.heading - next.heading)).toBeLessThan(1e-9)
          }
          // Heading may only change about as fast as the sharpest curvature allows: no jumps.
          const maxCurvature = Math.max(...g.samples.map((p) => Math.abs(p.curvature)))
          for (let k = 1; k < g.samples.length; k++) {
            const a = g.samples[k - 1]!
            const b = g.samples[k]!
            expect(Math.hypot(b.x - a.x, b.y - a.y)).toBeLessThanOrEqual(g.sampleStepM * 1.0001)
            expect(Math.abs(b.heading - a.heading)).toBeLessThanOrEqual(maxCurvature * g.sampleStepM * HEADING_STEP_TOLERANCE + 1e-7)
            // Width changes fade in over 10 m even across short elements, so the edge never jumps.
            expect(Math.abs(b.halfWidthM - a.halfWidthM)).toBeLessThan(0.6)
          }
        }),
        { numRuns: 40 },
      )
    })

    it('a width change fades in and stays between the two widths (TRK-2)', () => {
      const g = build({ elements: [straight('a', { widthM: 6 }), corner('b', { widthM: 12, turnDeg: 0 }), straight('c', { widthM: 12 })] })
      const halves = g.samples.map((p) => p.halfWidthM)
      expect(Math.min(...halves)).toBeGreaterThanOrEqual(3 - 1e-9)
      expect(Math.max(...halves)).toBeLessThanOrEqual(6 + 1e-9)
      // The 2 m element is too short for the whole fade, so it carries on into the next straight.
      const firstOfC = g.samples.find((p) => p.elementIndex === 2)!
      expect(firstOfC.halfWidthM).toBeLessThan(6)
      expect(g.samples[g.samples.length - 1]!.halfWidthM).toBeCloseTo(6, 9)
    })

    it('total heading change equals the sum of corner turns', () => {
      fc.assert(
        fc.property(trackArb, (spec) => {
          const expected = spec.elements.reduce(
            (sum, e) => sum + (e.kind === 'corner' ? ((e.direction === 'left' ? 1 : -1) * e.turnDeg * Math.PI) / 180 : 0),
            0,
          )
          expect(netTurn(build(spec))).toBeCloseTo(expected, 9)
        }),
        { numRuns: 40 },
      )
    })

    it('a mirrored track draws as an exact mirror image (TRK-4)', () => {
      fc.assert(
        fc.property(trackArb, (spec) => {
          const g = build(spec)
          const m = build(mirrorTrack(spec))
          expect(m.samples.length).toBe(g.samples.length)
          g.samples.forEach((p, k) => {
            const q = m.samples[k]!
            expect(q.x).toBeCloseTo(p.x, 9)
            expect(q.y).toBeCloseTo(-p.y, 9)
            expect(q.halfWidthM).toBeCloseTo(p.halfWidthM, 12)
          })
        }),
        { numRuns: 25 },
      )
    })

    it('the drawn element matches the set length within 1% (TRK-3)', () => {
      fc.assert(
        fc.property(fc.double({ min: 0, max: 1, noNaN: true }), fc.integer({ min: 0, max: 1 }), (fraction, kind) => {
          // Pick any length the slider offers; only straights and chicanes have one (corners follow radius and degrees).
          const base = [straight('x'), chicane('x')][kind]!
          const range = lengthRangeM(base)
          const lengthM = range.min + fraction * (range.max - range.min)
          const element = { ...base, lengthM }
          const g = build({ elements: [element] })
          // Measure the drawn centreline as a polyline through every sample.
          const drawn = g.samples.reduce((acc, p, k, arr) => (k === 0 ? 0 : acc + Math.hypot(p.x - arr[k - 1]!.x, p.y - arr[k - 1]!.y)), 0)
          expect(Math.abs(drawn - lengthM) / lengthM).toBeLessThan(0.01)
          expect(g.elements[0]!.lengthM).toBeCloseTo(lengthM, 9)
        }),
        { numRuns: 30 },
      )
    })
  })
}
