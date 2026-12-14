// World points and track positions convert both ways (VIZ-9, LINE-3).
import { describe, expect, it } from 'vitest'
import fc from 'fast-check'
import { corner, straight } from '@test/track-arbitraries'
import { arcIntegratorGeometry } from './builder'
import { trackPositionOf, worldPointOf } from './track-position'

const geometry = arcIntegratorGeometry.compute({ elements: [straight('a'), corner('b', { turnDeg: 150, direction: 'right' }), straight('c')] })

describe('track positions', () => {
  it('round-trips a track position through a world point', () => {
    fc.assert(
      fc.property(fc.double({ min: 0, max: 1, noNaN: true }), fc.double({ min: -1, max: 1, noNaN: true }), (u, side) => {
        const s = u * geometry.totalLengthM
        const offsetM = side * 3.9
        const back = trackPositionOf(geometry, worldPointOf(geometry, { s, offsetM }))
        expect(back.s).toBeCloseTo(s, 1)
        expect(back.offsetM).toBeCloseTo(offsetM, 1)
      }),
    )
  })

  it('measures offset as positive to the left of the direction of travel', () => {
    // The first straight heads east from the origin, so north of it is left.
    expect(trackPositionOf(geometry, { x: 5, y: 2 }).offsetM).toBeCloseTo(2, 6)
    expect(trackPositionOf(geometry, { x: 5, y: -3 }).offsetM).toBeCloseTo(-3, 6)
  })

  it('clamps points beyond either end onto the track', () => {
    expect(trackPositionOf(geometry, { x: -50, y: 0 }).s).toBe(0)
  })
})

describe('track positions within a range', () => {
  it('only looks at the given stretch, so a hairpin drag stays on its own leg', () => {
    const hairpin = arcIntegratorGeometry.compute({ elements: [straight('a', { lengthM: 30 }), corner('b', { turnDeg: 180, tightness: 1 }), straight('c', { lengthM: 30 })] })
    // A point on the second leg, near its start.
    const onSecondLeg = worldPointOf(hairpin, { s: hairpin.totalLengthM - 25, offsetM: 0 })
    expect(trackPositionOf(hairpin, onSecondLeg).s).toBeCloseTo(hairpin.totalLengthM - 25, 1)
    expect(trackPositionOf(hairpin, onSecondLeg, { fromS: 0, toS: 30 }).s).toBeLessThanOrEqual(30 + hairpin.sampleStepM)
  })
})
