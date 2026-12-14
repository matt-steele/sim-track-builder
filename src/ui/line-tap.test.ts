// Tapping the racing line finds the spot to add a placement point (LINE-3).
import { describe, expect, it } from 'vitest'
import { arcIntegratorGeometry } from '@core/geometry'
import { widestArcLine } from '@core/line'
import { topDownProjection, trackToScreen } from '@render'
import { INITIAL_STATE } from '@state'
import { lineSpotAt, trackSpotAt } from './line-tap'

const geometry = arcIntegratorGeometry.compute(INITIAL_STATE.track)
const line = widestArcLine.compute({ geometry, edgeMarginM: 0.6 })
const projection = topDownProjection({ scale: 10, tx: 500, ty: 500 })

/**
 * Screen position of the line point at an index.
 *
 * @param i - Index into the line's points.
 * @returns Pixels on the map.
 */
const screenOf = (i: number) => projection.toScreen(line.points[i]!)

/**
 * The line point index farthest, in track distance, from every handle.
 *
 * @returns An index of a point between handles.
 */
function clearIndex(): number {
  // Score each point by its distance to the nearest handle and keep the best.
  const gap = (s: number) => Math.min(...line.handles.map((h) => Math.abs(h.trackS - s)))
  return line.points.reduce((best, p, i) => (gap(p.trackS) > gap(line.points[best]!.trackS) ? i : best), 0)
}

describe('lineSpotAt', () => {
  it('returns the line point under a tap on the line', () => {
    const i = clearIndex()
    const at = screenOf(i)
    const spot = lineSpotAt(geometry, line, projection, { x: at.x + 3, y: at.y })
    expect(spot).not.toBeNull()
    expect(Math.abs(spot!.trackS - line.points[i]!.trackS)).toBeLessThan(1)
  })

  it('ignores a tap far from the line', () => {
    const at = screenOf(clearIndex())
    expect(lineSpotAt(geometry, line, projection, { x: at.x + 300, y: at.y + 300 })).toBeNull()
  })

  it('ignores a tap on a handle, which already holds the line there', () => {
    const apex = line.handles.find((h) => h.kind === 'apex')!
    const i = line.points.findIndex((p) => p.trackS >= apex.trackS)
    expect(lineSpotAt(geometry, line, projection, screenOf(i))).toBeNull()
  })
})

describe('trackSpotAt (Matt, Dec 13)', () => {
  it('snaps to the line near it, and otherwise takes the tap\'s own place on the track', () => {
    const p = line.points[clearIndex()]!
    const near = projection.toScreen(p)
    expect(trackSpotAt(geometry, line, projection, near)?.trackS).toBeCloseTo(p.trackS, 0)
    // Move across the track, away from the line: the spot follows the tap, inside the usable width.
    const across = { s: p.trackS, offsetM: p.offsetM > 0 ? p.offsetM - 3 : p.offsetM + 3 }
    const tap = trackToScreen(projection, geometry, across)
    const spot = trackSpotAt(geometry, line, projection, tap)!
    expect(spot.trackS).toBeCloseTo(across.s, 0)
    expect(spot.offsetM).toBeCloseTo(across.offsetM, 0)
  })

  it('ignores a tap off the track', () => {
    const at = screenOf(clearIndex())
    expect(trackSpotAt(geometry, line, projection, { x: at.x + 2000, y: at.y + 2000 })).toBeNull()
  })
})
