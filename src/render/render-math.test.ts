// Pure rendering maths: view transform, gestures, hit testing, units and scale bar (VIZ-1, PREF-1).
import { describe, expect, it } from 'vitest'
import { arcIntegratorGeometry } from '@core/geometry'
import { corner, straight } from '@test/track-arbitraries'
import { applyPointerMove } from './gesture'
import { elementAtPoint } from './hit-test'
import { topDownProjection } from './projection'
import { niceScaleLength } from './scale'
import { formatLength, formatSpeed, fromDisplayLength, toDisplayLength } from './units'
import { fitView, panBy, SCALE_LIMITS, svgTransform, TOP_INSET_PX, topInsetFor, WIDE_TOP_INSET_PX, zoomAt } from './view-transform'

const bounds = { minX: 0, minY: -10, maxX: 100, maxY: 10 }

describe('view transform', () => {
  it('fits the track centred in the viewport', () => {
    const v = fitView(bounds, { width: 548, height: 400 }, 24, 0)
    expect(v.scale).toBeCloseTo(5, 9)
    // The track's centre (50, 0) lands in the middle of the viewport.
    expect(50 * v.scale + v.tx).toBeCloseTo(274, 9)
    expect(-0 * v.scale + v.ty).toBeCloseTo(200, 9)
  })

  it('keeps the top free for the outcomes strip (SCORE-1)', () => {
    const tall = { minX: 0, minY: -100, maxX: 20, maxY: 100 }
    const v = fitView(tall, { width: 400, height: 400 }, 20, 48)
    // The track's top edge sits below the inset and padding; its bottom edge above the padding.
    expect(-100 * v.scale + v.ty).toBeGreaterThanOrEqual(48 + 20 - 1e-9)
    expect(100 * v.scale + v.ty).toBeLessThanOrEqual(400 - 20 + 1e-9)
  })

  it('keeps room for the car line too, except on a wide map where it sits beside the track (SCORE-1)', () => {
    expect(topInsetFor({ width: 390, height: 340 })).toBe(TOP_INSET_PX)
    expect(topInsetFor({ width: 860, height: 300 })).toBe(WIDE_TOP_INSET_PX)
    expect(WIDE_TOP_INSET_PX).toBeLessThan(TOP_INSET_PX)
  })

  it('zooms about a fixed screen point', () => {
    const v = { scale: 2, tx: 10, ty: 20 }
    const z = zoomAt(v, 3, 100, 50)
    const before = topDownProjection(v).toWorld({ x: 100, y: 50 })!
    const after = topDownProjection(z).toWorld({ x: 100, y: 50 })!
    expect(after.x).toBeCloseTo(before.x, 9)
    expect(after.y).toBeCloseTo(before.y, 9)
    expect(z.scale).toBe(6)
  })

  it('clamps zoom', () => {
    expect(zoomAt({ scale: 100, tx: 0, ty: 0 }, 100, 0, 0).scale).toBe(SCALE_LIMITS.max)
    expect(zoomAt({ scale: 1, tx: 0, ty: 0 }, 0.0001, 0, 0).scale).toBe(SCALE_LIMITS.min)
  })

  it('pans and writes an SVG matrix with y flipped', () => {
    expect(panBy({ scale: 2, tx: 1, ty: 1 }, 5, -3)).toEqual({ scale: 2, tx: 6, ty: -2 })
    expect(svgTransform({ scale: 2, tx: 3, ty: 4 })).toBe('matrix(2 0 0 -2 3 4)')
  })
})

describe('gestures', () => {
  const v = { scale: 1, tx: 0, ty: 0 }

  it('one pointer pans', () => {
    expect(applyPointerMove(v, [{ x: 10, y: 10 }], [{ x: 25, y: 5 }])).toEqual({ scale: 1, tx: 15, ty: -5 })
  })

  it('two pointers spreading apart zoom in about their midpoint', () => {
    const next = applyPointerMove(v, [{ x: 90, y: 50 }, { x: 110, y: 50 }], [{ x: 80, y: 50 }, { x: 120, y: 50 }])
    expect(next.scale).toBeCloseTo(2, 9)
    expect(topDownProjection(next).toWorld({ x: 100, y: 50 })!.x).toBeCloseTo(100, 9)
  })

  it('two pointers twisting turn the view about their midpoint (VIZ-1)', () => {
    const next = applyPointerMove(v, [{ x: 90, y: 50 }, { x: 110, y: 50 }], [{ x: 100, y: 40 }, { x: 100, y: 60 }])
    expect(next.rotation).toBeCloseTo(Math.PI / 2, 9)
    expect(next.scale).toBeCloseTo(1, 9)
    const mid = topDownProjection(v).toWorld({ x: 100, y: 50 })!
    const back = topDownProjection(next).toScreen(mid)
    expect(back.x).toBeCloseTo(100, 9)
    expect(back.y).toBeCloseTo(50, 9)
  })

  it('no pointers changes nothing', () => {
    expect(applyPointerMove(v, [], [])).toEqual(v)
  })
})

describe('hit testing', () => {
  const g = arcIntegratorGeometry.compute({ elements: [straight('a'), corner('b'), straight('c')] })

  it('finds the element under a point and misses off-track points', () => {
    expect(elementAtPoint(g, { x: 10, y: 1 })).toBe(0)
    expect(elementAtPoint(g, { x: 10, y: 30 })).toBe(-1)
    const mid = g.samples.find((p) => p.elementIndex === 1)!
    expect(elementAtPoint(g, mid)).toBe(1)
  })
})

describe('display units', () => {
  it('converts and formats lengths and speeds', () => {
    expect(toDisplayLength(10, 'imperial')).toBeCloseTo(32.8084, 4)
    expect(fromDisplayLength(toDisplayLength(7, 'imperial'), 'imperial')).toBeCloseTo(7, 12)
    expect(toDisplayLength(10, 'metric')).toBe(10)
    expect(formatLength(8, 'metric')).toBe('8.0 m')
    expect(formatLength(8, 'imperial')).toBe('26 ft')
    expect(formatSpeed(10, 'metric')).toBe('36 km/h')
    expect(formatSpeed(10, 'imperial')).toBe('22 mph')
  })

  it('picks round scale-bar lengths near 100 px', () => {
    expect(niceScaleLength(10, 'metric')).toEqual({ value: 10, px: 100 })
    expect(niceScaleLength(3, 'metric').value).toBe(20)
    expect(niceScaleLength(10, 'imperial').value).toBe(20)
  })
})

describe('wheel zoom sensitivity (VIZ-1)', () => {
  it('zooms about 1.57x for a typical 100 px wheel notch, three times the old sensitivity', async () => {
    const { WHEEL_ZOOM } = await import('./use-pan-zoom')
    expect(WHEEL_ZOOM ** 100).toBeCloseTo(1.0015 ** 300, 9)
    expect(WHEEL_ZOOM ** 100).toBeGreaterThan(1.5)
  })
})
