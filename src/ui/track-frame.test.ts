// The box around the track, its rotate handle and angle snapping (TRK-18).
import { describe, expect, it } from 'vitest'
import { arcIntegratorGeometry } from '@core/geometry'
import { corner, straight } from '@test/track-arbitraries'
import { handleAnchor, rotationLabel, snapRotation, trackFrame } from './track-frame'

const deg = (d: number) => (d * Math.PI) / 180
const base = { elements: [straight('a'), corner('b', { turnDeg: 120 }), straight('c')] }

describe('track frame (TRK-18)', () => {
  it('encloses every edge point, and turns with the track without changing size', () => {
    const plain = trackFrame(arcIntegratorGeometry.compute(base), 0)
    const turned = trackFrame(arcIntegratorGeometry.compute({ ...base, rotationRad: deg(40) }), deg(40))
    const side = (f: typeof plain) => Math.hypot(f.corners[1].x - f.corners[0].x, f.corners[1].y - f.corners[0].y)
    expect(side(turned)).toBeCloseTo(side(plain), 6)
    const g = arcIntegratorGeometry.compute(base)
    for (const p of g.samples) {
      expect(p.x).toBeGreaterThan(plain.corners[0].x)
      expect(p.x).toBeLessThan(plain.corners[2].x)
    }
  })

  it('snaps to whole degrees, and to multiples of 15 degrees when close', () => {
    expect(snapRotation(deg(43.6))).toBeCloseTo(deg(45), 9)
    expect(snapRotation(deg(41.4))).toBeCloseTo(deg(41), 9)
    expect(snapRotation(deg(-89))).toBeCloseTo(deg(-90), 9)
  })

  it('labels angles from -179 to 180 degrees', () => {
    expect(rotationLabel(deg(45))).toBe('45°')
    expect(rotationLabel(deg(270))).toBe('-90°')
    expect(rotationLabel(deg(-180))).toBe('180°')
  })

  it('puts the handle just past the corner, away from the centre', () => {
    expect(handleAnchor({ x: 100, y: 0 }, { x: 0, y: 0 }, 20)).toEqual({ x: 120, y: 0 })
  })
})
