// NFR-14: geometry from raw centreline samples, with corners found from curvature alone.
import { describe, expect, it } from 'vitest'
import { arcIntegratorGeometry } from './builder'
import { crossSlopeUnder, uniformCrossSlope } from './cross-slope'
import { NEUTRAL_SURFACE, type TrackSample } from './contract'
import { cornersFromSamples, sampledGeometry } from './from-samples'
import { corner, straight } from '@test/track-arbitraries'

/** Samples every metre along a curvature profile, integrated from the origin heading +x. */
function samplesOf(curvatures: readonly number[]): TrackSample[] {
  let x = 0
  let y = 0
  let heading = 0
  return curvatures.map((curvature, s) => {
    const sample = { s, x, y, heading, curvature, halfWidthM: 4, ...NEUTRAL_SURFACE }
    heading += curvature
    x += Math.cos(heading)
    y += Math.sin(heading)
    return sample
  })
}

describe('geometry from raw samples (NFR-14)', () => {
  it('finds a left then a right corner, ignoring a near-straight drift and a tiny wiggle', () => {
    const k = [...Array(20).fill(0), ...Array(30).fill(0.05), ...Array(10).fill(0.001), ...Array(30).fill(-0.04), ...Array(2).fill(0.005), ...Array(10).fill(0)]
    const corners = cornersFromSamples(samplesOf(k))
    expect(corners.map((c) => c.side)).toEqual([1, -1])
    expect(corners[0]).toMatchObject({ startS: 20, endS: 49 })
    expect(corners[0]!.apexS[0]).toBeCloseTo(34.5, 6)
    expect(corners[1]).toMatchObject({ startS: 60, endS: 89 })
  })

  it('closes a corner that runs to the last sample', () => {
    const corners = cornersFromSamples(samplesOf([0, 0, ...Array(20).fill(-0.1)]))
    expect(corners).toEqual([expect.objectContaining({ startS: 2, endS: 21, side: -1 })])
  })

  it('builds geometry with no element list, length and bounds from the samples', () => {
    const samples = samplesOf([...Array(10).fill(0), ...Array(31).fill(0.05)])
    const geometry = sampledGeometry.compute({ samples })
    expect(geometry).toMatchObject({ elements: [], sampleStepM: 1, totalLengthM: 40 })
    expect(geometry.corners).toHaveLength(1)
    expect(geometry.bounds.minX).toBeLessThanOrEqual(0)
    expect(geometry.bounds.maxX).toBeGreaterThan(9)
  })

  it('finds the same corners in a built track as its elements give', () => {
    const built = arcIntegratorGeometry.compute({ elements: [straight('e1'), corner('e2', { direction: 'left' }), straight('e3'), corner('e4', { direction: 'right' }), straight('e5')] })
    expect(cornersFromSamples(built.samples).map((c) => c.side)).toEqual(built.corners.map((c) => c.side))
  })
})

describe('cross-slope under a point (SIM-6)', () => {
  it('reads each side\'s profile at the offset and blends along the track, clamped to the ends', () => {
    const flat = samplesOf([0, 0, 0])
    const samples = flat.map((p, i) => ({ ...p, crossSlope: uniformCrossSlope(i * 0.1) }))
    const geometry = sampledGeometry.compute({ samples })
    expect(crossSlopeUnder(geometry, 0.5, 2)).toBeCloseTo(0.05, 9)
    expect(crossSlopeUnder(geometry, 1.25, -3)).toBeCloseTo(0.125, 9)
    expect(crossSlopeUnder(geometry, -5, 0)).toBe(0)
    expect(crossSlopeUnder(geometry, 99, 0)).toBeCloseTo(0.2, 9)
  })
})
