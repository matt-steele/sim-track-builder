/**
 * The contract every projection must pass (VIZ-9): screen and world positions,
 * and screen and track positions, convert there and back without drift.
 *
 * @module render/projection.suite
 */
import { describe, expect, it } from 'vitest'
import fc from 'fast-check'
import { arcIntegratorGeometry } from '@core/geometry'
import { corner, straight } from '@test/track-arbitraries'
import type { Projection } from './contract'
import { screenDirection, screenToTrack, trackToScreen } from './projection'

/** Pixel tolerance for round trips. */
const PX_TOLERANCE = 1e-6

/** World points within a few hundred metres of the origin. */
const worldPoint = fc.record({ x: fc.double({ min: -300, max: 300, noNaN: true }), y: fc.double({ min: -300, max: 300, noNaN: true }) })

/**
 * Registers the projection contract tests.
 *
 * @param name - Name of the implementation, shown in test output.
 * @param make - Builds the projection under test.
 */
export function describeProjectionContract(name: string, make: () => Projection): void {
  describe(`${name} meets the projection contract (VIZ-9)`, () => {
    const projection = make()

    it('has an id', () => {
      expect(projection.id).toMatch(/^projection\//)
    })

    it('world to screen and back returns the same world point', () => {
      fc.assert(
        fc.property(worldPoint, (w) => {
          const back = projection.toWorld(projection.toScreen(w))
          expect(back).not.toBeNull()
          expect(back!.x).toBeCloseTo(w.x, 6)
          expect(back!.y).toBeCloseTo(w.y, 6)
        }),
      )
    })

    it('screen to world and back returns the same pixel', () => {
      fc.assert(
        fc.property(fc.double({ min: 0, max: 1000, noNaN: true }), fc.double({ min: 0, max: 1000, noNaN: true }), (x, y) => {
          const world = projection.toWorld({ x, y })
          if (!world) return
          const back = projection.toScreen(world)
          expect(Math.abs(back.x - x)).toBeLessThan(PX_TOLERANCE * 1000)
          expect(Math.abs(back.y - y)).toBeLessThan(PX_TOLERANCE * 1000)
        }),
      )
    })

    it('gives a positive size for a metre and a unit screen direction', () => {
      expect(projection.pxPerMeterAt({ x: 0, y: 0 })).toBeGreaterThan(0)
      const d = screenDirection(projection, { x: 0, y: 0 }, { x: 3, y: 0 })
      expect(Math.hypot(d.x, d.y)).toBeCloseTo(1, 9)
    })

    it('track position to screen and back returns the same track position', () => {
      const geometry = arcIntegratorGeometry.compute({ elements: [straight('a'), corner('b', { turnDeg: 120 }), straight('c')] })
      fc.assert(
        fc.property(fc.double({ min: 0, max: 1, noNaN: true }), fc.double({ min: -0.9, max: 0.9, noNaN: true }), (u, side) => {
          const s = u * geometry.totalLengthM
          const offsetM = side * 4
          const back = screenToTrack(projection, geometry, trackToScreen(projection, geometry, { s, offsetM }))
          expect(back).not.toBeNull()
          expect(back!.s).toBeCloseTo(s, 1)
          expect(back!.offsetM).toBeCloseTo(offsetM, 1)
        }),
      )
    })
  })
}
