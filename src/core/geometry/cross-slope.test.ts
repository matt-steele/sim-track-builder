// SIM-6: cross-slope profiles across the width, for crowned and banked surfaces.
import { describe, expect, it } from 'vitest'
import { crossSlopeAt, FLAT_CROSS_SLOPE, isFlatCrossSlope, uniformCrossSlope } from './cross-slope'

/** A crowned road: each half falls toward its own edge. */
const crown = { offsetsM: [-4, 0, 4], slopesRad: [-0.04, 0, 0.04] }

describe('cross-slope profile (SIM-6)', () => {
  it('is flat everywhere with no points', () => {
    expect(crossSlopeAt(FLAT_CROSS_SLOPE, 3)).toBe(0)
    expect(isFlatCrossSlope(FLAT_CROSS_SLOPE)).toBe(true)
  })

  it('is the same at every offset when uniform', () => {
    expect(crossSlopeAt(uniformCrossSlope(0.1), -6)).toBe(0.1)
    expect(crossSlopeAt(uniformCrossSlope(0.1), 6)).toBe(0.1)
    expect(isFlatCrossSlope(uniformCrossSlope(0.1))).toBe(false)
  })

  it('blends linearly between points and holds beyond the outermost', () => {
    expect(crossSlopeAt(crown, 2)).toBeCloseTo(0.02, 12)
    expect(crossSlopeAt(crown, -2)).toBeCloseTo(-0.02, 12)
    expect(crossSlopeAt(crown, 9)).toBe(0.04)
    expect(crossSlopeAt(crown, -9)).toBe(-0.04)
  })

  it('survives structured cloning, so tracks can be saved', () => {
    expect(structuredClone(crown)).toEqual(crown)
  })
})
