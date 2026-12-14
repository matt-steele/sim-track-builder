// Direction-of-travel arrows: spaced along the track, pointing the way the car drives (VIZ-1).
import fc from 'fast-check'
import { describe, expect, it } from 'vitest'
import { arcIntegratorGeometry, trackAt } from '@core/geometry'
import { corner, straight, trackArb } from '@test/track-arbitraries'
import { directionArrows } from './direction'

describe('direction arrows', () => {
  it('points along a straight that runs along +x', () => {
    const geometry = arcIntegratorGeometry.compute({ elements: [straight('e1', { lengthM: 100 }), straight('e2', { lengthM: 100 })] })
    const arrows = directionArrows(geometry)
    expect(arrows).toHaveLength(10)
    for (const a of arrows) expect(a.heading).toBeCloseTo(0, 9)
    // In driving order, clear of both ends.
    const along = arrows.map((a) => a.s)
    expect(along).toEqual(arrows.map((a) => a.s).sort((p, q) => p - q))
    expect(arrows[0]!.s).toBeGreaterThan(0)
    expect(arrows.at(-1)!.s).toBeLessThan(geometry.totalLengthM)
  })

  it('shows at least three arrows on a short track', () => {
    const geometry = arcIntegratorGeometry.compute({ elements: [straight('e1', { lengthM: 10 }), corner('e2'), straight('e3', { lengthM: 10 })] })
    expect(directionArrows(geometry).length).toBeGreaterThanOrEqual(3)
  })

  it('follows the centreline and stays inside the track on any track', () => {
    fc.assert(
      fc.property(trackArb, (track) => {
        const geometry = arcIntegratorGeometry.compute(track)
        for (const a of directionArrows(geometry)) {
          const at = trackAt(geometry, a.s)
          expect(Math.hypot(a.x - at.x, a.y - at.y)).toBeLessThan(1e-9)
          expect(a.heading).toBe(at.heading)
          expect(a.sizeM).toBeLessThanOrEqual(at.halfWidthM)
        }
      }),
      { numRuns: 30 },
    )
  })
})
