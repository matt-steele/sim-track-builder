/**
 * Keeps the scenario on the device (PREF-2): puts the last working copy back at
 * startup and saves it again shortly after every edit. All of it goes through
 * the storage interface (PREF-8).
 *
 * @module state/persistence
 */
import { createKeyValueStorage, memoryBackend, pruneUnusedAssets, type ScenarioStorage } from '@storage'
import { useScenarioStore, type ScenarioState } from './scenario-store'
import { scenarioOf } from './scenario-io'

/** How long after the last edit the working copy is saved, in milliseconds. One slider drag makes one write. */
export const AUTOSAVE_DELAY_MS = 400

/** The storage the app saves through. Memory until {@link startPersistence} picks the device storage, so tests never touch the device. */
let active: ScenarioStorage = createKeyValueStorage(memoryBackend(), { id: 'storage/memory' })

/**
 * The storage the saves panel and autosave use.
 *
 * @returns The active storage.
 */
export function activeStorage(): ScenarioStorage {
  // A plain getter: the storage is picked once at startup.
  return active
}

/**
 * Puts back the working copy from the last visit, if there is one, naming the save it belongs to.
 *
 * @param storage - Where it was kept.
 */
async function restoreWorking(storage: ScenarioStorage): Promise<void> {
  // Step 1: nothing kept, or unreadable, leaves the starting track.
  const working = await storage.loadWorking()
  if (!working) return
  // Step 2: the named save may have been deleted since; then the copy has no name.
  const summary = working.openId ? (await storage.list()).find((s) => s.id === working.openId) : undefined
  useScenarioStore.getState().restoreScenario(working.data, summary ? { id: summary.id, name: summary.name } : null)
}

/**
 * True when an edit changed something the working copy holds.
 *
 * @param next - State after the change.
 * @param prev - State before it.
 * @returns Whether to schedule a save.
 */
const changed = (next: ScenarioState, prev: ScenarioState): boolean =>
  next.track !== prev.track || next.lineEdits !== prev.lineEdits || next.addedPoints !== prev.addedPoints || next.background !== prev.background || next.openSave !== prev.openSave

/**
 * Starts keeping the scenario on the device: restores the last working copy, then autosaves after each edit.
 *
 * @param storage - The storage to use from now on, normally the device storage.
 * @returns A function that stops autosaving.
 */
export async function startPersistence(storage: ScenarioStorage): Promise<() => void> {
  // Step 1: use this storage from now on, and put back the last visit's work.
  active = storage
  await restoreWorking(storage).catch(() => undefined)
  // No undo history exists yet, so images no save uses can go safely (TRK-13).
  await pruneUnusedAssets(storage).catch(() => undefined)
  // Step 2: after each edit, wait for a pause, then save the working copy. A failed autosave is retried on the next edit.
  let timer: ReturnType<typeof setTimeout> | undefined
  const unsubscribe = useScenarioStore.subscribe((next, prev) => {
    if (!changed(next, prev)) return
    clearTimeout(timer)
    timer = setTimeout(() => {
      const state = useScenarioStore.getState()
      storage.saveWorking({ data: scenarioOf(state), openId: state.openSave?.id ?? null }).catch(() => undefined)
    }, AUTOSAVE_DELAY_MS)
  })
  // Step 3: stopping cancels any save still waiting.
  return () => {
    clearTimeout(timer)
    unsubscribe()
  }
}
