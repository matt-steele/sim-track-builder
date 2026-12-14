// Placeholder physics-core tests (T-008): one known-answer test and one fast-check property.
import fc from 'fast-check'
import { describe, expect, it } from 'vitest'
import { degToRad, wrapAngle } from './angles'

describe('degToRad', () => {
  it('converts 180 degrees to π', () => {
    expect(degToRad(180)).toBeCloseTo(Math.PI, 12)
  })
})

describe('wrapAngle', () => {
  it('always lands in (-π, π] and keeps the same direction', () => {
    fc.assert(
      fc.property(fc.double({ min: -1e4, max: 1e4, noNaN: true }), (angle) => {
        const wrapped = wrapAngle(angle)
        expect(wrapped).toBeGreaterThan(-Math.PI)
        expect(wrapped).toBeLessThanOrEqual(Math.PI)
        // Same direction means equal sine and cosine.
        expect(Math.cos(wrapped)).toBeCloseTo(Math.cos(angle), 6)
        expect(Math.sin(wrapped)).toBeCloseTo(Math.sin(angle), 6)
      }),
    )
  })
})
