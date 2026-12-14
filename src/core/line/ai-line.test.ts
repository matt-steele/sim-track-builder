// The AI line for an AC1 track's fast_lane.ai, for Formula Libre: spacing, distances along the line and edge distances.
import { describe, expect, it } from 'vitest'
import { arcIntegratorGeometry, type TrackSpec } from '@core/geometry'
import { corner, straight } from '@test/track-arbitraries'
import { AI_POINT_STEP_M, aiLineOf } from './ai-line'
import { widestArcLine } from './generator'

/** Builds a track and its default line. */
const build = (spec: TrackSpec) => {
  const geometry = arcIntegratorGeometry.compute(spec)
  return { geometry, line: widestArcLine.compute({ geometry, edgeMarginM: 1 }) }
}

describe('AI line', () => {
  it('spaces points about the AI step apart and keeps both ends of an open track', () => {
    const { geometry, line } = build({ elements: [straight('a'), corner('b'), straight('c')] })
    const ai = aiLineOf(geometry, line)
    expect(ai.points[0]!.s).toBe(0)
    expect(ai.points.at(-1)!.s).toBeCloseTo(line.lengthM, 6)
    for (let i = 1; i < ai.points.length - 1; i++) expect(ai.points[i]!.s - ai.points[i - 1]!.s).toBeCloseTo(AI_POINT_STEP_M, 0)
  })

  it('splits the track width between the two edges', () => {
    const { geometry, line } = build({ elements: [straight('a', { widthM: 12 }), corner('b', { widthM: 12 }), straight('c', { widthM: 12 })] })
    for (const p of aiLineOf(geometry, line).points) {
      expect(p.leftEdgeM + p.rightEdgeM).toBeCloseTo(12, 3)
      expect(Math.min(p.leftEdgeM, p.rightEdgeM)).toBeGreaterThanOrEqual(1 - 0.2)
    }
  })

  it('does not repeat the start point on a circuit', () => {
    const oval: TrackSpec = {
      elements: [straight('e1', { lengthM: 60 }), corner('e2', { turnDeg: 180 }), straight('e3', { lengthM: 60 }), corner('e4', { turnDeg: 180 })],
      closed: true,
    }
    const { geometry, line } = build(oval)
    const ai = aiLineOf(geometry, line, 2)
    const first = ai.points[0]!
    const last = ai.points.at(-1)!
    expect(line.lengthM - last.s).toBeGreaterThan(1)
    expect(Math.hypot(last.x - first.x, last.y - first.y)).toBeGreaterThan(0.5)
  })
})
