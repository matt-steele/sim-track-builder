/**
 * Contract test suite every line generator must pass (NFR-12), covering LINE-1 and LINE-2.
 *
 * @module core/line/line-contract.suite
 */
import fc from 'fast-check'
import { describe, expect, it } from 'vitest'
import { describeCoreContract } from '@core/contract/core-contract.suite'
import { arcIntegratorGeometry, type TrackGeometry, type TrackSpec } from '@core/geometry'
import { chicane, corner, straight, trackArb } from '@test/track-arbitraries'
import type { LineGenerator, RacingLine } from './contract'

/** Kart half width (0.7 m) plus a 0.1 m gap. */
const MARGIN_M = 0.8

/**
 * Largest amount, in metres, by which any line point breaks the edge margin (0 when it never does).
 *
 * @param geometry - The track.
 * @param line - The line.
 * @returns The worst violation in metres.
 */
export function worstMarginViolation(geometry: TrackGeometry, line: RacingLine): number {
  let worst = 0
  for (const p of line.points) {
    // Find the nearest centreline sample near the point's matching track distance.
    const centre = Math.round(p.trackS / geometry.sampleStepM)
    let best = { d: Infinity, half: 0 }
    for (let k = Math.max(0, centre - 40); k <= Math.min(geometry.samples.length - 1, centre + 40); k++) {
      const c = geometry.samples[k]!
      const d = Math.hypot(p.x - c.x, p.y - c.y)
      if (d < best.d) best = { d, half: c.halfWidthM }
    }
    worst = Math.max(worst, best.d - (best.half - MARGIN_M))
  }
  return worst
}

/**
 * Registers the line contract tests for one generator.
 *
 * @param generator - The implementation under test.
 */
export function describeLineContract(generator: LineGenerator): void {
  const run = (spec: TrackSpec) => {
    const geometry = arcIntegratorGeometry.compute(spec)
    return { geometry, line: generator.compute({ geometry, edgeMarginM: MARGIN_M }) }
  }

  describeCoreContract(generator, () => [
    { geometry: arcIntegratorGeometry.compute({ elements: [straight('a'), corner('b'), straight('c')] }), edgeMarginM: MARGIN_M },
    { geometry: arcIntegratorGeometry.compute({ elements: [chicane('a'), corner('b', { apexType: 'multi' })] }), edgeMarginM: MARGIN_M },
  ])

  describe(`line contract: ${generator.id}`, () => {
    it('stays inside the track edges with a car half-width margin (LINE-1)', () => {
      fc.assert(
        fc.property(trackArb, (spec) => {
          const { geometry, line } = run(spec)
          expect(worstMarginViolation(geometry, line)).toBeLessThanOrEqual(1e-6)
        }),
        { numRuns: 30 },
      )
    })

    it('has no kinks: heading changes only as the curvature says (LINE-2)', () => {
      fc.assert(
        fc.property(trackArb, (spec) => {
          const { line } = run(spec)
          const step = line.lengthM / (line.points.length - 1)
          // Heading is the integral of curvature; a kink would turn the heading with no curvature to account for it.
          // The trapezoid estimate itself loses accuracy where the line bends very sharply (for example a tight
          // chicane straight after a much wider element), so the tolerance grows with the expected turn.
          for (let i = 1; i < line.points.length; i++) {
            const a = line.points[i - 1]!
            const b = line.points[i]!
            const expected = 0.5 * (a.curvature + b.curvature) * step
            expect(Math.abs(b.heading - a.heading - expected)).toBeLessThan(0.02 + 0.5 * Math.abs(expected))
          }
        }),
        { numRuns: 30 },
      )
    })

    it('has no curvature jumps at element joins on a typical track (LINE-2)', () => {
      const { geometry, line } = run({ elements: [straight('a'), corner('b'), straight('c'), corner('d', { direction: 'right', tightness: 1 }), straight('e')] })
      // Track curvature jumps at every corner start and end; the line must not. A join may
      // change the line's curvature no faster than the line already changes it inside the
      // corners, and never more than 0.03/sample where the corners are gentle. A tight
      // 1 m-inside hairpin ramps its curvature up and down within a metre or two, so up to
      // 40% of the line's peak curvature per sample still counts as a smooth ramp; a real
      // jump steps by the whole corner curvature at once.
      const joins = geometry.elements.slice(1).map((e) => e.startS)
      const steps = line.points.slice(1).map((b, i) => ({ s: b.trackS, step: Math.abs(b.curvature - line.points[i]!.curvature) }))
      const nearJoin = (s: number) => joins.some((j) => Math.abs(s - j) < 3)
      const away = Math.max(...steps.filter((p) => !nearJoin(p.s)).map((p) => p.step))
      const peak = Math.max(...line.points.map((p) => Math.abs(p.curvature)))
      const limit = Math.max(0.03, 2 * away, 0.4 * peak)
      for (const p of steps.filter((q) => nearJoin(q.s))) expect(p.step).toBeLessThan(limit)
    })

    it('starts at the track start and ends at the track end', () => {
      const { geometry, line } = run({ elements: [straight('a'), corner('b'), straight('c')] })
      expect(line.points[0]!.trackS).toBeCloseTo(0, 6)
      expect(line.points[line.points.length - 1]!.trackS).toBeCloseTo(geometry.totalLengthM, 6)
    })
  })
}
