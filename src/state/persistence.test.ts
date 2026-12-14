// Autosave and restore of the working scenario through the storage interface (PREF-2, PREF-8).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createKeyValueStorage, memoryBackend, type ScenarioStorage } from '@storage'
import { corner, straight } from '@test/track-arbitraries'
import { activeStorage, AUTOSAVE_DELAY_MS, INITIAL_STATE, nextIdFor, startPersistence, useScenarioStore } from '@state'

const TRACK = { elements: [straight('e7'), corner('e12'), straight('x')] }
let storage: ScenarioStorage
let stop: (() => void) | undefined

beforeEach(() => {
  useScenarioStore.setState(INITIAL_STATE)
  storage = createKeyValueStorage(memoryBackend(), { id: 'storage/memory' })
})
afterEach(() => {
  stop?.()
  vi.useRealTimers()
})

describe('persistence (PREF-2)', () => {
  it('starts with the default track when nothing was kept', async () => {
    stop = await startPersistence(storage)
    expect(activeStorage()).toBe(storage)
    expect(useScenarioStore.getState().track).toBe(INITIAL_STATE.track)
  })

  it('puts back the working copy and its save name, with nothing to undo', async () => {
    const saved = await storage.save('Indoor', { track: TRACK })
    await storage.saveWorking({ data: { track: TRACK }, openId: saved.id })
    stop = await startPersistence(storage)
    const state = useScenarioStore.getState()
    expect(state.track).toEqual(TRACK)
    expect(state.openSave).toEqual({ id: saved.id, name: 'Indoor' })
    expect(state.nextId).toBe(13)
    expect(state.history.past).toHaveLength(0)
  })

  it('forgets the save name if that save was deleted', async () => {
    await storage.saveWorking({ data: { track: TRACK }, openId: 'gone' })
    stop = await startPersistence(storage)
    expect(useScenarioStore.getState().openSave).toBeNull()
  })

  it('autosaves once after a burst of edits', async () => {
    stop = await startPersistence(storage)
    vi.useFakeTimers()
    const spy = vi.spyOn(storage, 'saveWorking')
    useScenarioStore.getState().setAllWidths(10)
    useScenarioStore.getState().setAllWidths(11)
    useScenarioStore.getState().select(null)
    vi.advanceTimersByTime(AUTOSAVE_DELAY_MS + 1)
    expect(spy).toHaveBeenCalledTimes(1)
    vi.useRealTimers()
    expect((await storage.loadWorking())?.data.track.elements.every((e) => e.widthM === 11)).toBe(true)
  })
})

describe('loading a save (PREF-2)', () => {
  it('replaces the track, clears the selection and can be undone', () => {
    useScenarioStore.getState().loadScenario({ track: TRACK }, { id: 's1', name: 'Indoor' })
    expect(useScenarioStore.getState()).toMatchObject({ track: TRACK, selectedId: null, openSave: { id: 's1', name: 'Indoor' } })
    useScenarioStore.getState().undo()
    expect(useScenarioStore.getState().track).toBe(INITIAL_STATE.track)
    expect(useScenarioStore.getState().openSave).toBeNull()
  })

  it('never reuses an element id after a load', () => {
    expect(nextIdFor(TRACK)).toBe(13)
    expect(nextIdFor({ elements: [straight('a'), straight('b')] })).toBe(1)
  })
})
