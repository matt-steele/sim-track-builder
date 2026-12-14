// Map button anchors: the + sits past the track's open end and the red X sits outside the selected element (PREF-6).
import { describe, expect, it } from 'vitest'
import { renderHook } from '@testing-library/react'
import { INITIAL_STATE, useScenarioStore, useTrackGeometry } from '@state'
import { topDownProjection } from '@render'
import { addAnchor, deleteAnchor, seamAnchor, startAddAnchor } from './map-anchors'

const view = { scale: 2, tx: 100, ty: 100 }
const projection = topDownProjection(view)

/** Geometry for the starting track: straight, 120° right corner, straight. */
function startingGeometry() {
  useScenarioStore.setState(INITIAL_STATE)
  return renderHook(() => useTrackGeometry()).result.current
}

describe('map anchors', () => {
  it('puts the + just past the open end, in the direction of travel', () => {
    const g = startingGeometry()
    const end = g.samples.at(-1)!
    const endPx = { x: end.x * view.scale + view.tx, y: -end.y * view.scale + view.ty }
    const at = addAnchor(g, projection)
    expect(Math.hypot(at.x - endPx.x, at.y - endPx.y)).toBeCloseTo(34, 6)
    // The last straight heads down the screen after a 120° right turn from heading east.
    expect(at.y).toBeGreaterThan(endPx.y)
  })

  it('puts the start + just before the first element, against the direction of travel', () => {
    const g = startingGeometry()
    const start = g.samples[0]!
    const startPx = { x: start.x * view.scale + view.tx, y: -start.y * view.scale + view.ty }
    const at = startAddAnchor(g, projection)
    expect(Math.hypot(at.x - startPx.x, at.y - startPx.y)).toBeCloseTo(34, 6)
    // The track heads east from the start, so the + sits to its left on screen.
    expect(at.x).toBeLessThan(startPx.x)
  })

  it('puts the red X outside the corner, clear of the track', () => {
    const g = startingGeometry()
    const corner = g.elements[1]!
    const mid = g.samples[Math.round((corner.startS + corner.lengthM / 2) / g.sampleStepM)]!
    const midPx = { x: mid.x * view.scale + view.tx, y: -mid.y * view.scale + view.ty }
    const at = deleteAnchor(g, projection, 1)!
    expect(Math.hypot(at.x - midPx.x, at.y - midPx.y)).toBeCloseTo(mid.halfWidthM * view.scale + 26, 0)
    expect(deleteAnchor(g, projection, 9)).toBeNull()
  })
})

describe('seam anchors (TRK-1)', () => {
  it('puts a seam + just off the track edge beside the join, outside the turn', () => {
    const g = startingGeometry()
    const join = g.samples[Math.round(g.elements[1]!.startS / g.sampleStepM)]!
    const joinPx = { x: join.x * view.scale + view.tx, y: -join.y * view.scale + view.ty }
    const at = seamAnchor(g, projection, 1)!
    expect(Math.hypot(at.x - joinPx.x, at.y - joinPx.y)).toBeCloseTo(join.halfWidthM * view.scale + 22, 0)
    // The corner turns right (down the screen), so its outside, and the +, is up the screen.
    expect(at.y).toBeLessThan(joinPx.y)
    expect(seamAnchor(g, projection, 0)).toBeNull()
    expect(seamAnchor(g, projection, 3)).toBeNull()
  })
})
