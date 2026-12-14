// The top-down projection passes the projection contract at several pans and zooms (VIZ-9).
import { describe, expect, it } from 'vitest'
import { describeProjectionContract } from './projection.suite'
import { topDownProjection } from './projection'

describeProjectionContract('top-down, zoomed in', () => topDownProjection({ scale: 12, tx: 40, ty: 300 }))
describeProjectionContract('top-down, zoomed out', () => topDownProjection({ scale: 0.7, tx: -120, ty: 80 }))
describeProjectionContract('top-down, turned by a twist', () => topDownProjection({ scale: 5, tx: 60, ty: 140, rotation: 0.9 }))

describe('top-down projection', () => {
  it('puts north up on screen', () => {
    const p = topDownProjection({ scale: 2, tx: 100, ty: 100 })
    expect(p.toScreen({ x: 0, y: 10 }).y).toBeLessThan(p.toScreen({ x: 0, y: 0 }).y)
    expect(p.pxPerMeterAt({ x: 5, y: 5 })).toBe(2)
  })

  it('turns the drawing clockwise on screen for a positive rotation, matching the SVG matrix', () => {
    const p = topDownProjection({ scale: 1, tx: 0, ty: 0, rotation: Math.PI / 2 })
    // East (world +x) points right when north is up; a quarter turn clockwise points it down the screen.
    const east = p.toScreen({ x: 1, y: 0 })
    expect(east.x).toBeCloseTo(0, 9)
    expect(east.y).toBeCloseTo(1, 9)
  })
})
