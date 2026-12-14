// The background image's frame: corners, and what each handle drag does (TRK-13).
import { describe, expect, it } from 'vitest'
import { backgroundCorners, MIN_BACKGROUND_WIDTH_M, movedCentre, scaledWidth, startingBackground, turnedRotation } from './background-frame'

const placed = { centreX: 10, centreY: 20, rotationRad: 0, widthM: 100, aspect: 0.5 }

describe('background frame (TRK-13)', () => {
  it('puts the corners around the centre, turned with the image', () => {
    expect(backgroundCorners(placed)[2]).toEqual({ x: 60, y: 45 })
    const [, , topRight] = backgroundCorners({ ...placed, rotationRad: Math.PI / 2 })
    expect(topRight.x).toBeCloseTo(-15)
    expect(topRight.y).toBeCloseTo(70)
  })

  it('moves by the pointer, turns about the centre and scales from it', () => {
    expect(movedCentre(placed, { x: 0, y: 0 }, { x: 5, y: -2 })).toEqual({ centreX: 15, centreY: 18 })
    expect((turnedRotation(placed, { x: 20, y: 20 }, { x: 10, y: 30 }) * 180) / Math.PI).toBeCloseTo(90)
    expect(scaledWidth(placed, { x: 20, y: 20 }, { x: 30, y: 20 })).toBeCloseTo(200)
    expect(scaledWidth(placed, { x: 20, y: 20 }, { x: 10.001, y: 20 })).toBe(MIN_BACKGROUND_WIDTH_M)
  })

  it('starts a new image centred under the track, wider than it, unlocked and shown', () => {
    const b = startingBackground('img-1', { aspect: 0.5 }, { minX: 0, minY: 0, maxX: 100, maxY: 80 })
    expect(b).toMatchObject({ centreX: 50, centreY: 40, rotationRad: 0, locked: false, hidden: false })
    // Tall enough as well as wide enough: 80 m of track needs 160 m of width at aspect 0.5.
    expect(b.widthM).toBeCloseTo(160)
  })
})
