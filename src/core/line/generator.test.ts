// Default widest-arc line tests (LINE-1, LINE-2, T-018, T-019, T-022).
import { describe, expect, it } from 'vitest'
import { arcIntegratorGeometry, type TrackSpec } from '@core/geometry'
import { chicane, corner, straight } from '@test/track-arbitraries'
import { evaluateBSpline } from './bspline'
import { widestArcLine } from './generator'
import { describeLineContract } from './line-contract.suite'
import { widestArcLead } from './widest-arc'

describeLineContract(widestArcLine)

const run = (spec: TrackSpec) => {
  const geometry = arcIntegratorGeometry.compute(spec)
  return { geometry, line: widestArcLine.compute({ geometry, edgeMarginM: 0.8 }) }
}

/** Line offset at the point closest to a centreline distance. */
const offsetNear = (line: ReturnType<typeof run>['line'], trackS: number) =>
  line.points.reduce((best, p) => (Math.abs(p.trackS - trackS) < Math.abs(best.trackS - trackS) ? p : best)).offsetM

describe('widest-arc line (LINE-1)', () => {
  it('uses outside-inside-outside on a left corner', () => {
    const { line } = run({ elements: [straight('a'), corner('b'), straight('c')] })
    expect(line.handles.map((h) => h.kind)).toEqual(['entry', 'apex', 'exit'])
    const [entry, apex, exit] = line.handles
    expect(entry!.offsetM).toBeLessThan(-2.5)
    expect(apex!.offsetM).toBeGreaterThan(2.5)
    expect(exit!.offsetM).toBeLessThan(-2.5)
    // The line actually reaches the inside near the apex.
    expect(offsetNear(line, apex!.trackS)).toBeGreaterThan(2.5)
  })

  it('mirrors on a right corner', () => {
    const left = run({ elements: [straight('a'), corner('b'), straight('c')] }).line
    const right = run({ elements: [straight('a'), corner('b', { direction: 'right' }), straight('c')] }).line
    left.handles.forEach((h, i) => expect(right.handles[i]!.offsetM).toBeCloseTo(-h.offsetM, 9))
  })

  it('turns in before the corner and unwinds after it', () => {
    const { geometry, line } = run({ elements: [straight('a'), corner('b'), straight('c')] })
    const c = geometry.corners[0]!
    expect(line.handles[0]!.trackS).toBeLessThan(c.startS)
    expect(line.handles[2]!.trackS).toBeGreaterThan(c.endS)
  })

  it('gives a double-apex corner two apex handles (LINE-4)', () => {
    const { line } = run({ elements: [straight('a'), corner('b', { apexType: 'multi' }), straight('c')] })
    expect(line.handles.filter((h) => h.kind === 'apex').map((h) => h.id)).toEqual(['c0-apex-0', 'c0-apex-1'])
  })

  it('runs straight from apex to apex through a chicane', () => {
    const { line } = run({ elements: [straight('a'), chicane('b'), straight('c')] })
    expect(line.handles.map((h) => `${h.cornerIndex}:${h.kind}`)).toEqual(['0:entry', '0:apex', '1:apex', '1:exit'])
    expect(line.handles[1]!.offsetM).toBeGreaterThan(0)
    expect(line.handles[2]!.offsetM).toBeLessThan(0)
  })

  it('treats corners joined by a short straight as one complex: one entry, an apex each, one exit (LINE-3)', () => {
    const { line } = run({ elements: [corner('a', { turnDeg: 45 }), straight('s', { lengthM: 2 }), corner('b', { turnDeg: 45 })] })
    expect(line.handles.map((h) => h.kind)).toEqual(['entry', 'apex', 'apex', 'exit'])
    expect(new Set(line.handles.map((h) => h.complexIndex))).toEqual(new Set([0]))
  })

  it('gives corners an entry and exit each when the straight between them is two track widths or more', () => {
    // 8 m wide track: 15 m is under two widths; 40 m leaves room to get back to the outside.
    const kinds = (gap: number) => run({ elements: [straight('a'), corner('b'), straight('s', { lengthM: gap }), corner('c', { direction: 'right' }), straight('d')] }).line.handles.map((h) => h.kind)
    expect(kinds(15)).toEqual(['entry', 'apex', 'apex', 'exit'])
    expect(kinds(40)).toEqual(['entry', 'apex', 'exit', 'entry', 'apex', 'exit'])
  })

  it('makes a chicane and the corner right after it one complex', () => {
    const { line } = run({ elements: [straight('a'), chicane('b'), corner('c'), straight('d')] })
    expect(line.handles.map((h) => h.kind)).toEqual(['entry', 'apex', 'apex', 'apex', 'exit'])
  })

  it('drives the centreline when there are no corners', () => {
    const { line } = run({ elements: [straight('a'), straight('b')] })
    expect(line.handles).toEqual([])
    expect(Math.max(...line.points.map((p) => Math.abs(p.offsetM)))).toBeLessThan(1e-9)
  })

  it('is shorter than the centreline through a corner (it cuts the inside)', () => {
    const { geometry, line } = run({ elements: [straight('a'), corner('b', { tightness: 1, turnDeg: 180 }), straight('c')] })
    expect(line.lengthM).toBeLessThan(geometry.totalLengthM)
  })
})

describe('widestArcLead', () => {
  it('is zero for no turn or no usable width', () => {
    expect(widestArcLead(0, 20, 3)).toBe(0)
    expect(widestArcLead(1, 20, 0)).toBe(0)
  })

  it('grows with usable width', () => {
    expect(widestArcLead(Math.PI / 2, 25, 4)).toBeGreaterThan(widestArcLead(Math.PI / 2, 25, 2))
  })

  it('stays finite for a 180° hairpin', () => {
    expect(Number.isFinite(widestArcLead(Math.PI, 10, 3))).toBe(true)
  })
})

describe('evaluateBSpline (LINE-2)', () => {
  it('passes through the first and last values', () => {
    const values = [3, 7, -2, 5]
    expect(evaluateBSpline(values, 0).v).toBeCloseTo(3, 12)
    expect(evaluateBSpline(values, 3).v).toBeCloseTo(5, 12)
  })

  it('reproduces a straight line exactly', () => {
    const values = [0, 2, 4, 6, 8]
    for (const u of [0, 0.3, 1.7, 2.5, 4]) {
      expect(evaluateBSpline(values, u).v).toBeCloseTo(2 * u, 12)
      expect(evaluateBSpline(values, u).d1).toBeCloseTo(2, 12)
      expect(evaluateBSpline(values, u).d2).toBeCloseTo(0, 12)
    }
  })

  it('has continuous slope and curvature across segment boundaries', () => {
    const values = [0, 5, -3, 8, 1, 4]
    for (const k of [1, 2, 3, 4]) {
      const before = evaluateBSpline(values, k - 1e-9)
      const after = evaluateBSpline(values, k + 1e-9)
      expect(after.d1).toBeCloseTo(before.d1, 6)
      expect(after.d2).toBeCloseTo(before.d2, 5)
    }
  })
})

describe('added and removed points (LINE-3; Matt, Dec 13)', () => {
  const spec: TrackSpec = { elements: [straight('a'), corner('b'), straight('c')] }
  const geometry = arcIntegratorGeometry.compute(spec)

  it('drops a removed default point, so the line no longer passes through it', () => {
    const base = widestArcLine.compute({ geometry, edgeMarginM: 0.8 })
    const apex = base.handles.find((h) => h.kind === 'apex')!
    const line = widestArcLine.compute({ geometry, edgeMarginM: 0.8, edits: { [apex.id]: { alongM: 0, offsetM: 0, removed: true } } })
    expect(line.handles.map((h) => h.kind)).toEqual(['entry', 'exit'])
    expect(line.handles.every((h) => !h.added)).toBe(true)
  })

  it('keeps the kind a point was added as, and marks it added', () => {
    const base = widestArcLine.compute({ geometry, edgeMarginM: 0.8 })
    const s = (base.handles[0]!.trackS + base.handles[1]!.trackS) / 2
    const line = widestArcLine.compute({ geometry, edgeMarginM: 0.8, added: [{ id: 'u1', trackS: s, offsetM: 0, kind: 'apex' }, { id: 'u2', trackS: s + 1, offsetM: 0 }] })
    const added = line.handles.filter((h) => h.added)
    expect(added.map((h) => [h.id, h.kind, h.edited])).toEqual([['u1', 'apex', true], ['u2', 'point', true]])
  })
})
