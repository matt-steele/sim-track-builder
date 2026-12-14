// fast-check generators and small builders for track specs, shared by geometry and line tests.
import fc from 'fast-check'
import type { ChicaneSpec, CornerSpec, StraightSpec, TrackElementSpec, TrackSpec } from '@core/geometry'

/** A straight with sensible defaults. */
export const straight = (id: string, extra: Partial<StraightSpec> = {}): StraightSpec => ({ id, kind: 'straight', widthM: 8, ...extra })

/** A corner with sensible defaults (90° medium left). */
export const corner = (id: string, extra: Partial<CornerSpec> = {}): CornerSpec => ({
  id,
  kind: 'corner',
  widthM: 8,
  direction: 'left',
  tightness: 0.5,
  turnDeg: 90,
  radiusChange: 0,
  widthChange: 0,
  apexType: 'single',
  ...extra,
})

/** A chicane with sensible defaults. */
export const chicane = (id: string, extra: Partial<ChicaneSpec> = {}): ChicaneSpec => ({
  id,
  kind: 'chicane',
  widthM: 8,
  direction: 'left-right',
  restriction: 0.5,
  ...extra,
})

/** Mirrors one element left to right. */
export const mirrorElement = (e: TrackElementSpec): TrackElementSpec => {
  if (e.kind === 'corner') return { ...e, direction: e.direction === 'left' ? 'right' : 'left' }
  if (e.kind === 'chicane') return { ...e, direction: e.direction === 'left-right' ? 'right-left' : 'left-right' }
  return e
}

/** Mirrors a whole track. */
export const mirrorTrack = (t: TrackSpec): TrackSpec => ({ elements: t.elements.map(mirrorElement) })

const width = fc.double({ min: 5, max: 20, noNaN: true })

/** Any straight. */
const straightArb = fc.record({ widthM: width, len: fc.option(fc.double({ min: 10, max: 150, noNaN: true }), { nil: undefined }) })
  .map(({ widthM, len }): StraightSpec => ({ id: '', kind: 'straight', widthM, lengthM: len }))

/** Any corner. */
const cornerArb = fc
  .record({
    widthM: width,
    direction: fc.constantFrom('left', 'right'),
    tightness: fc.double({ min: 0, max: 1, noNaN: true }),
    turnDeg: fc.double({ min: 0, max: 270, noNaN: true }),
    radiusChange: fc.double({ min: -1, max: 1, noNaN: true }),
    widthChange: fc.double({ min: -1, max: 1, noNaN: true }),
    apexType: fc.constantFrom('single', 'multi'),
  })
  .map((rest): CornerSpec => ({ id: '', kind: 'corner', ...rest }))

/** Any chicane. */
const chicaneArb = fc
  .record({ widthM: width, direction: fc.constantFrom('left-right', 'right-left'), restriction: fc.double({ min: 0, max: 1, noNaN: true }) })
  .map((r): ChicaneSpec => ({ id: '', kind: 'chicane', ...r }))

/** Any track of 2 to 6 elements, with unique ids. */
export const trackArb: fc.Arbitrary<TrackSpec> = fc
  .array(fc.oneof(straightArb, cornerArb, chicaneArb), { minLength: 2, maxLength: 6 })
  .map((elements) => ({ elements: elements.map((e, i) => ({ ...e, id: `e${i}` })) }))
