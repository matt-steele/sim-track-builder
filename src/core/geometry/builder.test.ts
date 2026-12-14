// Geometry tests for the default builder (TRK-1 to TRK-5, T-022).
import { describe, expect, it } from 'vitest'
import { chicane, corner, straight } from '@test/track-arbitraries'
import { arcIntegratorGeometry } from './builder'
import { CHICANE_RESTRICTION, defaultCornerRadius, defaultLengthM, HAIRPIN_INSIDE_RADIUS_M, MIN_STRAIGHT_LENGTH_M } from './defaults'
import { lengthRangeM, minimumLengthM } from './limits'
import { startBefore, startForRotation, TRACK_ORIGIN } from './prepend'
import { describeGeometryContract } from './geometry-contract.suite'
import type { CornerSpec, TrackGeometry, TrackSpec } from '.'

describeGeometryContract(arcIntegratorGeometry)

const build = (spec: TrackSpec): TrackGeometry => arcIntegratorGeometry.compute(spec)
const endOf = (g: TrackGeometry) => g.samples[g.samples.length - 1]!

/** Geometry of a straight followed by a corner with the given overrides. */
const withCorner = (extra: Partial<CornerSpec>) => build({ elements: [straight('s'), corner('c', extra)] })

describe('corner attributes visibly change the geometry (TRK-4)', () => {
  const base = withCorner({})
  const cases: [string, Partial<CornerSpec>][] = [
    ['direction', { direction: 'right' }],
    ['corner speed', { tightness: 0 }],
    ['degrees of turn', { turnDeg: 45 }],
    ['radius progression', { radiusChange: -1 }],
    ['apex type', { apexType: 'multi' }],
  ]
  for (const [name, extra] of cases) {
    it(`changing ${name} moves the corner's centreline`, () => {
      const changed = withCorner(extra)
      // Compare positions at the same fraction of the way along the track; the largest gap must be visible.
      const at = (g: TrackGeometry, f: number) => g.samples[Math.floor((g.samples.length - 1) * f)]!
      const gaps = [0.6, 0.7, 0.8, 0.9, 1].map((f) => Math.hypot(at(changed, f).x - at(base, f).x, at(changed, f).y - at(base, f).y))
      expect(Math.max(...gaps)).toBeGreaterThan(0.3)
    })
  }

  it('changing width profile changes the width at the exit', () => {
    expect(endOf(withCorner({ widthChange: -1 })).halfWidthM).toBeCloseTo(0.7 * 4, 6)
    expect(endOf(withCorner({ widthChange: 1 })).halfWidthM).toBeCloseTo(1.3 * 4, 6)
    expect(endOf(base).halfWidthM).toBeCloseTo(4, 6)
  })

  it('the width slider blends smoothly: halfway gives half the change', () => {
    expect(endOf(withCorner({ widthChange: -0.5 })).halfWidthM).toBeCloseTo(0.85 * 4, 6)
    expect(endOf(withCorner({ widthChange: 0.5 })).halfWidthM).toBeCloseTo(1.15 * 4, 6)
  })

  it('the radius slider blends smoothly: a half setting tightens less than a full one', () => {
    const ratio = (radiusChange: number) => {
      const inCorner = withCorner({ radiusChange }).samples.filter((p) => p.elementIndex === 1)
      return Math.abs(inCorner[inCorner.length - 1]!.curvature) / Math.abs(inCorner[1]!.curvature)
    }
    expect(ratio(-0.5)).toBeGreaterThan(1.2)
    expect(ratio(-0.5)).toBeLessThan(ratio(-1))
    expect(ratio(0)).toBeCloseTo(1, 6)
  })

  it('a decreasing-radius corner tightens: curvature is higher at the exit than the entry', () => {
    const g = withCorner({ radiusChange: -1 })
    const inCorner = g.samples.filter((p) => p.elementIndex === 1)
    expect(Math.abs(inCorner[inCorner.length - 1]!.curvature)).toBeGreaterThan(Math.abs(inCorner[1]!.curvature) * 2)
  })

  it('a double-apex corner has two apexes; a single-apex corner has one (LINE-4)', () => {
    expect(withCorner({ apexType: 'multi' }).corners[0]!.apexS).toHaveLength(2)
    expect(withCorner({}).corners[0]!.apexS).toHaveLength(1)
  })

  it('a constant-radius corner has its apex in the middle', () => {
    const g = withCorner({})
    const c = g.corners[0]!
    expect(c.apexS[0]).toBeCloseTo((c.startS + c.endS) / 2, 6)
  })

  it('a 0° corner is not a corner for the racing line', () => {
    expect(withCorner({ turnDeg: 0 }).corners).toHaveLength(0)
  })
})

describe('chicanes (TRK-5)', () => {
  /** Sideways offset and forward distance of a chicane with default length, in track widths (8 m). */
  const measure = (name: keyof typeof CHICANE_RESTRICTION) => {
    const g = build({ elements: [straight('s'), chicane('c', { restriction: CHICANE_RESTRICTION[name] })] })
    const startX = g.elements[1]!.start.x
    return { offset: Math.abs(endOf(g).y) / 8, forward: (endOf(g).x - startX) / 8, g }
  }

  it('restriction is set by the sideways offset between entry and exit sections', () => {
    // Open: the sections overlap, a small jog. Tight: about 2.3 widths across.
    expect(measure('open').offset).toBeCloseTo(0.85, 1)
    expect(measure('medium').offset).toBeCloseTo(1.41, 1)
    expect(measure('tight').offset).toBeCloseTo(2.3, 1)
  })

  it('a tighter chicane swings across in a shorter forward distance', () => {
    const open = measure('open')
    const medium = measure('medium')
    const tight = measure('tight')
    expect(medium.forward).toBeLessThan(open.forward)
    expect(tight.forward).toBeLessThan(medium.forward)
  })

  it('a tight chicane has a straight sideways link between its two arcs', () => {
    const { g } = measure('tight')
    const inChicane = g.samples.filter((p) => p.elementIndex === 1)
    const middle = inChicane[Math.floor(inChicane.length / 2)]!
    expect(middle.curvature).toBe(0)
    expect(Math.abs(middle.heading)).toBeCloseTo((65 * Math.PI) / 180, 6)
  })

  it('exits on the same heading it entered, with two opposite corners', () => {
    const { g } = measure('medium')
    expect(endOf(g).heading).toBeCloseTo(0, 12)
    expect(g.corners.map((c) => c.side)).toEqual([1, -1])
  })

  it('right-left starts by turning right', () => {
    const g = build({ elements: [straight('s'), chicane('c', { direction: 'right-left' })] })
    expect(g.corners.map((c) => c.side)).toEqual([-1, 1])
    expect(endOf(g).y).toBeLessThan(0)
  })
})

describe('dynamic length (TRK-3)', () => {
  it('a wider track gives longer elements', () => {
    for (const make of [straight, corner, chicane]) {
      expect(defaultLengthM(make('x', { widthM: 12 }))).toBeGreaterThan(defaultLengthM(make('x', { widthM: 6 })))
    }
  })

  it('the corner speed slider gives a radius that shrinks steadily from fast to hairpin', () => {
    let previous = Infinity
    for (let t = 0; t <= 1.0001; t += 0.05) {
      const r = defaultCornerRadius({ tightness: t, widthM: 8 })
      expect(r).toBeLessThan(previous)
      previous = r
    }
    // The three anchor points keep the radii the old speed classes had.
    expect(defaultCornerRadius({ tightness: 0, widthM: 8 })).toBeCloseTo(50, 9)
    expect(defaultCornerRadius({ tightness: 0.5, widthM: 8 })).toBeCloseTo(25, 9)
    expect(defaultCornerRadius({ tightness: 1, widthM: 8 })).toBeCloseTo(5, 9)
    // The hairpin end leaves a 1 m inside edge radius on any width (TRK-4).
    for (const widthM of [5, 8, 12, 20]) expect(defaultCornerRadius({ tightness: 1, widthM }) - widthM / 2).toBeCloseTo(HAIRPIN_INSIDE_RADIUS_M, 9)
  })

  it('a faster corner is longer', () => {
    const hairpin = defaultLengthM(corner('x', { tightness: 1 }))
    const medium = defaultLengthM(corner('x', { tightness: 0.5 }))
    const fast = defaultLengthM(corner('x', { tightness: 0 }))
    expect(hairpin).toBeLessThan(medium)
    expect(medium).toBeLessThan(fast)
  })

  it('the slider range contains the default length', () => {
    for (const element of [straight('a'), corner('b'), chicane('c'), corner('d', { turnDeg: 0 })]) {
      const range = lengthRangeM(element)
      expect(range.min).toBeLessThanOrEqual(defaultLengthM(element))
      expect(range.max).toBeGreaterThanOrEqual(defaultLengthM(element))
    }
  })
})

describe('straight length (TRK-3)', () => {
  it('a straight\'s slider goes down to 1 m, and a 1 m straight is drawn 1 m long', () => {
    expect(lengthRangeM(straight('s')).min).toBe(MIN_STRAIGHT_LENGTH_M)
    expect(MIN_STRAIGHT_LENGTH_M).toBe(1)
    const g = build({ elements: [corner('a'), straight('s', { lengthM: 1 }), corner('b')] })
    expect(g.elements[1]!.lengthM).toBeCloseTo(1, 9)
  })
})

describe('building backwards (PREF-6)', () => {
  it('an element placed in front with startBefore leaves the existing track exactly where it was', () => {
    const old = [straight('a'), corner('b', { turnDeg: 75 }), chicane('c')]
    const before = build({ elements: old })
    for (const front of [straight('n'), corner('n', { direction: 'left', turnDeg: 140 }), chicane('n')]) {
      const after = build({ elements: [front, ...old], start: startBefore(front, TRACK_ORIGIN) })
      // Every old element starts and ends at the same pose as before.
      old.forEach((_, i) => {
        const was = before.elements[i]!
        const now = after.elements[i + 1]!
        expect(now.start.x).toBeCloseTo(was.start.x, 6)
        expect(now.start.y).toBeCloseTo(was.start.y, 6)
        expect(now.end.heading).toBeCloseTo(was.end.heading, 9)
      })
    }
  })
})

describe('fold limit', () => {
  it('a corner whose default would fold is built at the minimum', () => {
    const spec = corner('x', { tightness: 1, turnDeg: 180, widthM: 20, apexType: 'multi', radiusChange: 1 })
    expect(defaultLengthM(spec)).toBeLessThan(minimumLengthM(spec))
    const g = build({ elements: [spec] })
    expect(g.elements[0]!.lengthM).toBeCloseTo(minimumLengthM(spec), 9)
  })

  it('a corner\'s length always follows radius and degrees, ignoring any length saved by an older version (TRK-3)', () => {
    const spec = corner('x', { turnDeg: 90 })
    const stale = { ...spec, lengthM: 3 * defaultLengthM(spec) }
    expect(build({ elements: [stale] }).elements[0]!.lengthM).toBeCloseTo(build({ elements: [spec] }).elements[0]!.lengthM, 9)
  })

  it('the inside edge never folds: radius stays above the half width everywhere', () => {
    const spec = corner('x', { tightness: 1, turnDeg: 180, widthM: 20, apexType: 'multi', radiusChange: 1, widthChange: 1 })
    for (const p of build({ elements: [spec, straight('y')] }).samples) {
      expect(Math.abs(p.curvature) * p.halfWidthM).toBeLessThan(1 / 1.5 + 1e-6)
    }
  })
})

describe('track width (TRK-2)', () => {
  it('widths outside 5 to 20 m are clamped', () => {
    expect(build({ elements: [straight('a', { widthM: 2 }), straight('b', { widthM: 30 })] }).samples[0]!.halfWidthM).toBe(2.5)
    expect(endOf(build({ elements: [straight('a', { widthM: 2 }), straight('b', { widthM: 30 })] })).halfWidthM).toBe(10)
  })

  it('bounds contain both edges', () => {
    const g = build({ elements: [straight('a'), corner('b')] })
    expect(g.bounds.minY).toBeCloseTo(-4, 6)
    expect(g.bounds.minX).toBeCloseTo(0, 6)
    expect(g.bounds.maxY).toBeGreaterThan(20)
  })
})

describe('whole-track rotation (TRK-18)', () => {
  const base = { elements: [straight('a'), corner('b', { turnDeg: 120 }), straight('c')] }

  it('turns the whole track rigidly about the origin', () => {
    const plain = arcIntegratorGeometry.compute(base)
    const turned = arcIntegratorGeometry.compute({ ...base, rotationRad: Math.PI / 2 })
    plain.samples.forEach((p, i) => {
      const q = turned.samples[i]!
      expect(q.x).toBeCloseTo(-p.y, 6)
      expect(q.y).toBeCloseTo(p.x, 6)
      expect(q.heading).toBeCloseTo(p.heading + Math.PI / 2, 9)
      expect(q.curvature).toBeCloseTo(p.curvature, 9)
    })
  })

  it('turns about the pivot when the start is moved to match, so the pivot stays put', () => {
    const plain = arcIntegratorGeometry.compute(base)
    const pivot = { x: (plain.bounds.minX + plain.bounds.maxX) / 2, y: (plain.bounds.minY + plain.bounds.maxY) / 2 }
    const angle = 0.7
    const turned = arcIntegratorGeometry.compute({ ...base, start: startForRotation(TRACK_ORIGIN, 0, angle, pivot), rotationRad: angle })
    // Every point lands where rotating it about the pivot would put it.
    const cos = Math.cos(angle)
    const sin = Math.sin(angle)
    plain.samples.forEach((p, i) => {
      const dx = p.x - pivot.x
      const dy = p.y - pivot.y
      expect(turned.samples[i]!.x).toBeCloseTo(pivot.x + dx * cos - dy * sin, 6)
      expect(turned.samples[i]!.y).toBeCloseTo(pivot.y + dx * sin + dy * cos, 6)
    })
  })
})
