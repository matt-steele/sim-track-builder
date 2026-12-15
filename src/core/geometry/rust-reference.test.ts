/**
 * Keeps the Rust layout port's reference geometry in step with this builder
 * (crates/stb-core/tests/fixtures/layout-reference.json, read by
 * crates/stb-core/tests/layout_reference.rs). The fixture is a file snapshot:
 * after a deliberate geometry change, refresh it with
 *   npx vitest run src/core/geometry/rust-reference.test.ts -u
 */
import { describe, expect, it } from 'vitest'
import { arcIntegratorGeometry } from './builder'
import type { TrackSpec } from './spec'

/** The bundled presets, as raw text, loaded by Vite. */
const PRESETS = import.meta.glob<string>('/presets/tracks/*.stbtrack', { eager: true, query: '?raw', import: 'default' })

/** Every 40th sample (10 m apart) plus the last one is enough to catch any drift. */
const STRIDE = 40

/** An open track using every element kind and option. */
const OPTIONS: TrackSpec = {
  closed: true,
  rotationRad: 0.3,
  elements: [
    { id: 'a', kind: 'straight', widthM: 12, lengthM: 200 },
    { id: 'b', kind: 'corner', widthM: 12, direction: 'right', tightness: 0.3, turnDeg: 90, radiusChange: -0.5, widthChange: 0.5, apexType: 'single' },
    { id: 'c', kind: 'chicane', widthM: 12, direction: 'left-right', restriction: 0.7 },
    { id: 'd', kind: 'straight', widthM: 10, lengthM: 150 },
    { id: 'e', kind: 'corner', widthM: 10, direction: 'right', tightness: 0.6, turnDeg: 180, radiusChange: 0.4, widthChange: 0, apexType: 'multi' },
  ],
}

/** A square circuit whose last straight is 0.5 m long, so closing spreads a small gap over the lap. */
const square = (lastM: number): TrackSpec => ({
  closed: true,
  elements: [100, 100, 100, lastM].flatMap((lengthM, i) => [
    { id: `s${i}`, kind: 'straight' as const, widthM: 10, lengthM },
    { id: `c${i}`, kind: 'corner' as const, widthM: 10, direction: 'right' as const, tightness: 0.5, turnDeg: 90, radiusChange: 0, widthChange: 0, apexType: 'single' as const },
  ]),
})

describe('Rust layout reference', () => {
  it('matches the fixture the Rust port is tested against', async () => {
    const tracks: Record<string, TrackSpec> = { options: OPTIONS, square: square(100), squareGap: square(100.5) }
    for (const [path, text] of Object.entries(PRESETS)) {
      tracks[path.split('/').pop()!] = JSON.parse(text).scenario.track
    }
    const out = Object.entries(tracks).map(([name, track]) => {
      const g = arcIntegratorGeometry.compute(track)
      const picked = g.samples.filter((_, i) => i % STRIDE === 0 || i === g.samples.length - 1)
      return {
        name,
        track,
        lengthM: g.totalLengthM,
        closed: g.closed === true,
        samples: picked.map((p) => [p.s, p.x, p.y, p.heading, p.halfWidthM]),
      }
    })
    expect(out.length).toBeGreaterThan(3)
    await expect(JSON.stringify(out)).toMatchFileSnapshot('../../../crates/stb-core/tests/fixtures/layout-reference.json')
  })
})
