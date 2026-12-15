/**
 * Keeps the Rust racing line port (crates/stb-core/src/line) in step with this generator.
 * Writes crates/stb-core/tests/fixtures/line-reference.json, read by
 * crates/stb-core/tests/line_reference.rs. The fixture is a file snapshot: after a
 * deliberate line change, refresh it with
 *   npx vitest run src/core/line/rust-reference.test.ts -u
 */
import { describe, expect, it } from 'vitest'
import { arcIntegratorGeometry, type TrackSpec } from '@core/geometry'
import { chicane, corner, straight } from '@test/track-arbitraries'
import type { AddedPoint, HandleEdit } from './contract'
import { widestArcLine } from './generator'

/** The bundled presets, as raw text, loaded by Vite. */
const PRESETS = import.meta.glob<string>('/presets/tracks/*.stbtrack', { eager: true, query: '?raw', import: 'default' })

/** Every 20th line point (5 m apart) plus the last one is enough to catch any drift. */
const STRIDE = 20

/** One case: a track, an edge margin, and optional edits. */
interface Case {
  readonly track: TrackSpec
  readonly edgeMarginM: number
  readonly edits?: Record<string, HandleEdit>
  readonly added?: AddedPoint[]
}

/** Hand-built cases covering every element kind, complexes, circuits and edits. */
const CASES: Record<string, Case> = {
  oneCorner: { track: { elements: [straight('a'), corner('b'), straight('c')] }, edgeMarginM: 0.8 },
  doubleApexRight: { track: { elements: [straight('a'), corner('b', { apexType: 'multi', direction: 'right', turnDeg: 150, widthM: 12 }), straight('c')] }, edgeMarginM: 1.05 },
  chicaneThenCorner: { track: { elements: [straight('a'), chicane('b'), corner('c'), straight('d')] }, edgeMarginM: 0.8 },
  tightChicane: { track: { elements: [straight('a', { lengthM: 100 }), chicane('b', { restriction: 1 }), straight('c', { lengthM: 100 })] }, edgeMarginM: 0.8 },
  complex: { track: { elements: [corner('a', { turnDeg: 45 }), straight('s', { lengthM: 2 }), corner('b', { turnDeg: 45 })] }, edgeMarginM: 0.8 },
  oval: { track: { closed: true, elements: [straight('e1', { lengthM: 60 }), corner('e2', { turnDeg: 180 }), straight('e3', { lengthM: 60 }), corner('e4', { turnDeg: 180 })] }, edgeMarginM: 1.05 },
  splitBend: { track: { closed: true, elements: [corner('e1', { turnDeg: 90 }), straight('e2', { lengthM: 40 }), corner('e3', { turnDeg: 180 }), straight('e4', { lengthM: 40 }), corner('e5', { turnDeg: 90 })] }, edgeMarginM: 0.8 },
  edited: {
    track: { elements: [straight('a'), corner('b', { turnDeg: 120 }), chicane('c'), corner('d', { apexType: 'multi' }), straight('e')] },
    edgeMarginM: 0.8,
    edits: { 'c0-apex-0': { alongM: 3, offsetM: 0.5 }, 'c3-apex-1': { alongM: 0, offsetM: 0, removed: true }, 'c0-entry': { alongM: -500, offsetM: 40 } },
    added: [{ id: 'u1', trackS: 20, offsetM: 1.5, kind: 'apex' }, { id: 'u2', trackS: 30, offsetM: -50 }, { id: 'u3', trackS: -5, offsetM: 0 }],
  },
  everyOption: {
    track: {
      closed: true,
      rotationRad: 0.3,
      elements: [
        straight('a', { widthM: 12, lengthM: 200 }),
        corner('b', { widthM: 12, direction: 'right', tightness: 0.3, radiusChange: -0.5, widthChange: 0.5 }),
        chicane('c', { widthM: 12, restriction: 0.7 }),
        straight('d', { widthM: 10, lengthM: 150 }),
        corner('e', { widthM: 10, direction: 'right', tightness: 0.6, turnDeg: 180, radiusChange: 0.4, apexType: 'multi' }),
      ],
    },
    edgeMarginM: 1.05,
  },
  editedOval: {
    track: { closed: true, elements: [straight('e1', { lengthM: 60 }), corner('e2', { turnDeg: 180 }), straight('e3', { lengthM: 60 }), corner('e4', { turnDeg: 180 })] },
    edgeMarginM: 1.05,
    edits: { 'c0-apex-0': { alongM: -4, offsetM: 1 } },
    added: [{ id: 'u1', trackS: 30, offsetM: 2, kind: 'entry' }],
  },
}

describe('Rust line reference', () => {
  it('matches the fixture the Rust port is tested against', async () => {
    const cases: Record<string, Case> = { ...CASES }
    for (const [path, text] of Object.entries(PRESETS)) cases[path.split('/').pop()!] = { track: JSON.parse(text).scenario.track, edgeMarginM: 1.05 }
    const out = Object.entries(cases).map(([name, c]) => {
      const geometry = arcIntegratorGeometry.compute(c.track)
      const line = widestArcLine.compute({ geometry, edgeMarginM: c.edgeMarginM, edits: c.edits, added: c.added })
      const picked = line.points.filter((_, i) => i % STRIDE === 0 || i === line.points.length - 1)
      return {
        name,
        ...c,
        lengthM: line.lengthM,
        pointCount: line.points.length,
        handles: line.handles.map((h) => ({ ...h, cornerIndex: h.cornerIndex < 0 ? null : h.cornerIndex, complexIndex: h.complexIndex < 0 ? null : h.complexIndex })),
        points: picked.map((p) => [p.s, p.x, p.y, p.trackS, p.offsetM, p.heading, p.curvature]),
      }
    })
    expect(out.length).toBeGreaterThan(9)
    await expect(JSON.stringify(out)).toMatchFileSnapshot('../../../crates/stb-core/tests/fixtures/line-reference.json')
  })
})
