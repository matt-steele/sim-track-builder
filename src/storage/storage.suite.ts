/**
 * The contract every scenario storage must pass (PREF-8): saves come back exactly
 * as written, the list stays in step with them, and missing ids are harmless.
 * A cloud storage in v2 runs the same suite.
 *
 * @module storage/storage.suite
 */
import { describe, expect, it } from 'vitest'
import fc from 'fast-check'
import { corner, straight, trackArb } from '@test/track-arbitraries'
import type { ScenarioData, ScenarioStorage } from './contract'

/** A small scenario with a start pose. */
export const SAMPLE: ScenarioData = {
  track: { elements: [straight('e1'), corner('e2', { direction: 'left' }), straight('e3')], start: { x: 3, y: -2, heading: 0.1 } },
}

/**
 * Registers the storage contract tests.
 *
 * @param name - Name of the implementation, shown in test output.
 * @param make - Builds an empty storage that reads time from the given clock.
 */
export function describeStorageContract(name: string, make: (now: () => number) => ScenarioStorage): void {
  describe(`${name} meets the storage contract (PREF-8)`, () => {
    // Each test gets a fresh storage and a clock that ticks one second per read.
    const fresh = () => {
      let t = 1_000_000
      return make(() => (t += 1000))
    }

    it('has an id and starts empty', async () => {
      const storage = fresh()
      expect(storage.id).toMatch(/^storage\//)
      expect(await storage.list()).toEqual([])
    })

    it('loads a save exactly as it was written', async () => {
      const storage = fresh()
      const saved = await storage.save('Kart hairpin', SAMPLE)
      expect(await storage.load(saved.id)).toEqual({ ...saved, data: SAMPLE })
    })

    it('lists saves newest first', async () => {
      const storage = fresh()
      await storage.save('First', SAMPLE)
      await storage.save('Second', SAMPLE)
      expect((await storage.list()).map((s) => s.name)).toEqual(['Second', 'First'])
    })

    it('saving over an id replaces that save', async () => {
      const storage = fresh()
      const first = await storage.save('Mine', SAMPLE)
      const changed: ScenarioData = { track: { elements: [straight('e1'), straight('e2')] } }
      await storage.save('Mine v2', changed, first.id)
      expect(await storage.list()).toHaveLength(1)
      expect((await storage.load(first.id))?.data).toEqual(changed)
      expect((await storage.load(first.id))?.name).toBe('Mine v2')
    })

    it('renames and deletes, and ignores ids it does not have', async () => {
      const storage = fresh()
      const saved = await storage.save('Old name', SAMPLE)
      await storage.rename(saved.id, '  New   name ')
      expect((await storage.list())[0]?.name).toBe('New name')
      await storage.rename('nope', 'x')
      await storage.remove('nope')
      await storage.remove(saved.id)
      expect(await storage.list()).toEqual([])
      expect(await storage.load(saved.id)).toBeNull()
    })

    it('keeps one working copy apart from the named saves (PREF-2 autosave)', async () => {
      const storage = fresh()
      expect(await storage.loadWorking()).toBeNull()
      await storage.saveWorking({ data: SAMPLE, openId: null })
      const plain: ScenarioData = { track: { elements: [straight('e1'), straight('e2')] } }
      await storage.saveWorking({ data: plain, openId: 'abc' })
      expect(await storage.loadWorking()).toEqual({ data: plain, openId: 'abc' })
      expect(await storage.list()).toEqual([])
    })

    it('keeps a background image reference with the scenario (TRK-13)', async () => {
      const storage = fresh()
      const background = { assetId: 'img-1', centreX: 4, centreY: -3, rotationRad: 0.2, widthM: 150, aspect: 0.75, opacity: 0.6, locked: true, hidden: false }
      const saved = await storage.save('Traced', { ...SAMPLE, background })
      expect((await storage.load(saved.id))?.data.background).toEqual(background)
    })

    it('stores images once by content, loads them by id, and prunes unused ones (TRK-13)', async () => {
      const storage = fresh()
      const a = await storage.assets.put('data:image/jpeg;base64,AAAA')
      const again = await storage.assets.put('data:image/jpeg;base64,AAAA')
      const b = await storage.assets.put('data:image/jpeg;base64,BBBB')
      expect(again).toBe(a)
      expect(b).not.toBe(a)
      expect(await storage.assets.load(a)).toBe('data:image/jpeg;base64,AAAA')
      expect(await storage.assets.load('img-missing')).toBeNull()
      await storage.assets.prune(new Set([b]))
      expect(await storage.assets.load(a)).toBeNull()
      expect(await storage.assets.load(b)).toBe('data:image/jpeg;base64,BBBB')
    })

    it('names a blank save Untitled', async () => {
      const storage = fresh()
      expect((await storage.save('   ', SAMPLE)).name).toBe('Untitled')
    })

    it('round-trips any valid track, as JSON would (undefined fields dropped, -0 read as 0)', async () => {
      await fc.assert(
        fc.asyncProperty(trackArb, async (track) => {
          const storage = fresh()
          const saved = await storage.save('t', { track })
          expect((await storage.load(saved.id))?.data).toEqual(JSON.parse(JSON.stringify({ track })))
        }),
        { numRuns: 30 },
      )
    })
  })
}
