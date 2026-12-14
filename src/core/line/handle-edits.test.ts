// Dragged handles: two axes, clamping, reset and staying on track (LINE-3, LINE-4, LINE-5, NFR-5).
import fc from 'fast-check'
import { describe, expect, it } from 'vitest'
import { arcIntegratorGeometry, type TrackSpec } from '@core/geometry'
import { chicane, corner, straight } from '@test/track-arbitraries'
import type { HandleEdit, RacingLine } from './contract'
import { widestArcLine } from './generator'
import { worstMarginViolation } from './line-contract.suite'

const MARGIN_M = 0.8

const build = (spec: TrackSpec) => arcIntegratorGeometry.compute(spec)
const lineFor = (spec: TrackSpec, edits?: Record<string, HandleEdit>) => widestArcLine.compute({ geometry: build(spec), edgeMarginM: MARGIN_M, edits })

/** Line offset at the point closest to a centreline distance. */
const offsetNear = (line: RacingLine, trackS: number) =>
  line.points.reduce((best, p) => (Math.abs(p.trackS - trackS) < Math.abs(best.trackS - trackS) ? p : best)).offsetM

const oneCorner: TrackSpec = { elements: [straight('a'), corner('b'), straight('c')] }

describe('dragging handles (LINE-3)', () => {
  it('with no edits gives the default line exactly, so reset restores LINE-1 (LINE-5)', () => {
    const spec: TrackSpec = { elements: [straight('a'), chicane('b'), corner('c', { apexType: 'multi' })] }
    expect(lineFor(spec, {})).toEqual(lineFor(spec))
  })

  it('moves an apex across the track: the line passes through it, off the inside edge', () => {
    const before = lineFor(oneCorner)
    const apex = before.handles.find((h) => h.kind === 'apex')!
    const after = lineFor(oneCorner, { [apex.id]: { alongM: 0, offsetM: 0.5 } })
    const moved = after.handles.find((h) => h.id === apex.id)!
    expect(moved.edited).toBe(true)
    expect(moved.offsetM).toBe(0.5)
    expect(offsetNear(after, apex.trackS)).toBeCloseTo(0.5, 0)
  })

  it('lets an entry sit in the middle or on the inside of the track', () => {
    const entry = lineFor(oneCorner).handles[0]!
    for (const offsetM of [0, 2.5]) {
      const line = lineFor(oneCorner, { [entry.id]: { alongM: 0, offsetM } })
      expect(Math.abs(offsetNear(line, entry.trackS) - offsetM)).toBeLessThan(0.25)
    }
  })

  it('moves a handle along the track', () => {
    const apex = lineFor(oneCorner).handles[1]!
    const line = lineFor(oneCorner, { [apex.id]: { alongM: 6, offsetM: apex.offsetM } })
    const moved = line.handles[1]!
    expect(moved.trackS).toBeCloseTo(apex.trackS + 6, 9)
    expect(Math.abs(offsetNear(line, moved.trackS) - apex.offsetM)).toBeLessThan(0.25)
  })

  it('clamps a handle dragged off the track or past its neighbours (NFR-5)', () => {
    const [entry, apex, exit] = lineFor(oneCorner).handles
    const line = lineFor(oneCorner, { [apex!.id]: { alongM: 500, offsetM: 40 } })
    const moved = line.handles[1]!
    expect(moved.trackS).toBe(moved.maxTrackS)
    expect(moved.maxTrackS).toBeLessThan(exit!.trackS)
    expect(moved.minTrackS).toBeGreaterThan(entry!.trackS)
    expect(moved.offsetM).toBeLessThan(4 - MARGIN_M)
    expect(worstMarginViolation(build(oneCorner), line)).toBeLessThanOrEqual(1e-6)
  })

  it('leaves a far-away corner as it was (to the resampling spacing)', () => {
    const spec: TrackSpec = { elements: [straight('a'), corner('b'), straight('c', { lengthM: 80 }), corner('d', { direction: 'right' }), straight('e')] }
    const base = lineFor(spec)
    const last = base.handles.at(-1)!
    const edited = lineFor(spec, { [base.handles[1]!.id]: { alongM: 0, offsetM: 0 } })
    // The line is resampled evenly along its whole length, so points shift by a few millimetres; the shape does not.
    expect(offsetNear(edited, last.trackS)).toBeCloseTo(offsetNear(base, last.trackS), 3)
  })

  it('moves the two apexes of a double apex independently (LINE-4)', () => {
    const spec: TrackSpec = { elements: [straight('a'), corner('b', { apexType: 'multi', turnDeg: 150, widthM: 12 }), straight('c')] }
    const [, first, second] = lineFor(spec).handles
    const line = lineFor(spec, { [first!.id]: { alongM: 0, offsetM: 0 } })
    expect(Math.abs(offsetNear(line, first!.trackS))).toBeLessThan(0.3)
    expect(line.handles[2]!.offsetM).toBe(second!.offsetM)
  })

  it('always stays inside the track, whatever the edits', () => {
    const spec: TrackSpec = { elements: [straight('a'), corner('b', { turnDeg: 120 }), chicane('c'), corner('d', { apexType: 'multi' }), straight('e')] }
    const handles = lineFor(spec).handles
    const edit = fc.record({ alongM: fc.double({ min: -30, max: 30, noNaN: true }), offsetM: fc.double({ min: -10, max: 10, noNaN: true }) })
    fc.assert(
      fc.property(fc.array(fc.tuple(fc.constantFrom(...handles.map((h) => h.id)), edit), { maxLength: 5 }), (pairs) => {
        const line = lineFor(spec, Object.fromEntries(pairs))
        expect(worstMarginViolation(build(spec), line)).toBeLessThanOrEqual(1e-6)
        const order = line.handles.map((h) => h.trackS)
        expect([...order].sort((a, b) => a - b)).toEqual(order)
      }),
      { numRuns: 40 },
    )
  })
})

describe('adding points by tapping the line (LINE-3)', () => {
  const lineWith = (added: { id: string; trackS: number; offsetM: number }[]) => widestArcLine.compute({ geometry: build(oneCorner), edgeMarginM: MARGIN_M, added })

  it('puts an added point in driving order, and the line passes through it', () => {
    const line = lineWith([{ id: 'u1', trackS: 20, offsetM: 1.5 }])
    const kinds = line.handles.map((h) => h.kind)
    expect(kinds[0]).toBe('point')
    const point = line.handles.find((h) => h.id === 'u1')!
    expect(point.edited).toBe(true)
    expect(offsetNear(line, 20)).toBeCloseTo(1.5, 0)
  })

  it('holds an added point inside the usable width and drops one off the track', () => {
    const line = lineWith([{ id: 'u1', trackS: 30, offsetM: 50 }, { id: 'u2', trackS: -5, offsetM: 0 }])
    expect(line.handles.find((h) => h.id === 'u1')!.offsetM).toBeLessThan(4 - MARGIN_M)
    expect(line.handles.some((h) => h.id === 'u2')).toBe(false)
  })

  it('with no added points and no edits gives the default line exactly (LINE-5)', () => {
    expect(lineWith([])).toEqual(lineFor(oneCorner))
  })
})
