/**
 * Track saves' data and actions (PREF-2): the list of named saves, and
 * save, load, rename and delete through the active storage (PREF-8).
 *
 * @module ui/use-saves
 */
import { useCallback, useEffect, useState } from 'react'
import { activeStorage, scenarioOf, useScenarioStore } from '@state'
import { cleanName, StorageError, type NamedStore, type SaveSummary } from '@storage'

/** Runs one action and shows the note it returns, or its error. */
export type Runner = (action: () => Promise<string>) => Promise<void>

/** What a saves section needs. */
export interface Saves {
  /** Every save, newest first; null while the first read is under way. */
  readonly list: readonly SaveSummary[] | null
  /** A short note on the last action, such as "Saved Kart hairpin", or an error. */
  readonly status: string
  /** Saves the current scenario or car: over the matching save when the name matches it, otherwise as a new save. */
  save(name: string): Promise<void>
  /** Opens a save in place of the current scenario or car (undoable). */
  load(id: string): Promise<void>
  /** Renames a save. */
  rename(id: string, name: string): Promise<void>
  /** Deletes a save. */
  remove(id: string): Promise<void>
}

/**
 * Turns a failed action into words for the status line.
 *
 * @param error - What was thrown.
 * @returns The message to show.
 */
export function messageOf(error: unknown): string {
  // Storage errors are already written for the user; anything else gets a general note.
  return error instanceof StorageError ? error.message : 'Something went wrong. Try again.'
}

/**
 * The list of one kind of named save, a status line, and a runner that refreshes the list after each action.
 *
 * @param storeOf - Gets the named store to read, at the time of each read.
 * @returns The list, the status note and the runner.
 */
export function useSaveList(storeOf: () => NamedStore<unknown>): Pick<Saves, 'list' | 'status'> & { run: Runner } {
  // Step 1: the list and the status line, refreshed after every action.
  const [list, setList] = useState<readonly SaveSummary[] | null>(null)
  const [status, setStatus] = useState('')
  const refresh = useCallback(async () => setList(await storeOf().list()), [storeOf])
  useEffect(() => {
    // The first read; ignored if the section goes before it finishes.
    let live = true
    void storeOf()
      .list()
      .then((saves) => live && setList(saves))
    return () => {
      live = false
    }
  }, [storeOf])
  // Step 2: run an action, then refresh; a failure shows in the status line instead.
  const run = useCallback(
    async (action: () => Promise<string>) => {
      try {
        setStatus(await action())
      } catch (error) {
        setStatus(messageOf(error))
      }
      await refresh()
    },
    [refresh],
  )
  return { list, status, run }
}

/**
 * Reads and changes the named track saves.
 *
 * @returns The list, a status note and the actions.
 */
export function useSaves(): Saves {
  // The scenario store is the active storage itself.
  const { list, status, run } = useSaveList(activeStorage)
  return { list, status, ...actionsFor(run) }
}

/**
 * The save, load, rename and delete actions.
 *
 * @param run - Runs an action, shows its note and refreshes the list.
 * @returns The four actions.
 */
function actionsFor(run: Runner): Pick<Saves, 'save' | 'load' | 'rename' | 'remove'> {
  // Each action keeps the store's open save in step with storage and returns its status note.
  const store = useScenarioStore
  return {
    save: (name) =>
      run(async () => {
        const state = store.getState()
        const sameName = state.openSave && cleanName(name) === state.openSave.name
        const saved = await activeStorage().save(name, scenarioOf(state), sameName ? state.openSave!.id : undefined)
        store.getState().setOpenSave({ id: saved.id, name: saved.name })
        return `Saved “${saved.name}”`
      }),
    load: (id) =>
      run(async () => {
        const saved = await activeStorage().load(id)
        if (!saved) return 'That save could not be opened.'
        store.getState().loadScenario(saved.data, { id: saved.id, name: saved.name })
        return `Opened “${saved.name}”`
      }),
    rename: (id, name) =>
      run(async () => {
        await activeStorage().rename(id, name)
        const open = store.getState().openSave
        if (open?.id === id) store.getState().setOpenSave({ id, name: cleanName(name) })
        return `Renamed to “${cleanName(name)}”`
      }),
    remove: (id) =>
      run(async () => {
        await activeStorage().remove(id)
        if (store.getState().openSave?.id === id) store.getState().setOpenSave(null)
        return 'Deleted'
      }),
  }
}
