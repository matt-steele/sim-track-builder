/**
 * Named scenario saves on any key-value store with the Web Storage methods (PREF-2, PREF-8).
 *
 * Each kind keeps one key with its list of saves; each save sits under its own key as a
 * versioned save file (TRK-9). Listing never parses the saves themselves, so
 * it stays quick with many saves.
 *
 * @module storage/key-value-storage
 */
import type { ScenarioStorage, WorkingCopy } from './contract'
import { createAssetStore } from './asset-store'
import { decodeScenario, encodeScenario } from './format'
import { createNamedStore, writeJson, type KeyValueBackend } from './named-store'

export { cleanName, DEFAULT_NAME, MAX_NAME_LENGTH, type KeyValueBackend } from './named-store'

/** Options for {@link createKeyValueStorage}. */
export interface KeyValueStorageOptions {
  /** Id reported by the storage, such as `storage/local`. */
  readonly id: string
  /** Start of every key this storage writes, so it never clashes with other app data. */
  readonly prefix?: string
  /** Clock in milliseconds since 1970; tests pass a fake one. */
  readonly now?: () => number
}

/**
 * Builds a scenario storage on a key-value backend.
 *
 * @param backend - Where to keep the data, such as `localStorage`.
 * @param options - Id, key prefix and clock.
 * @returns The storage.
 */
export function createKeyValueStorage(backend: KeyValueBackend, options: KeyValueStorageOptions): ScenarioStorage {
  // Step 1: key names and the clock.
  const prefix = options.prefix ?? 'stb-saves'
  const now = options.now ?? Date.now
  // Step 2: scenarios are a named store under their own key, plus images and the working copy.
  return {
    id: options.id,
    ...createNamedStore(backend, prefix, now, { encode: encodeScenario, decode: decodeScenario }),
    assets: createAssetStore(backend, `${prefix}-assets`),
    saveWorking: async (copy: WorkingCopy) => writeJson(backend, `${prefix}-working`, { openId: copy.openId, file: encodeScenario(copy.data) }),
    loadWorking: async () => loadWorking(backend, `${prefix}-working`),
  }
}

/**
 * Reads the autosaved working copy (PREF-2).
 *
 * @param backend - The key-value store.
 * @param key - The key it sits under.
 * @returns The working copy, or null if there is none or it cannot be read.
 */
function loadWorking(backend: KeyValueBackend, key: string): WorkingCopy | null {
  // Damaged JSON or an unreadable file reads as no working copy, so the app starts fresh.
  try {
    const raw = JSON.parse(backend.getItem(key) ?? 'null') as { openId?: unknown; file?: unknown } | null
    const data = decodeScenario(raw?.file)
    return data ? { data, openId: typeof raw?.openId === 'string' ? raw.openId : null } : null
  } catch {
    return null
  }
}

/**
 * A key-value backend held in memory, for tests and for browsers that block storage.
 *
 * @returns An empty backend.
 */
export function memoryBackend(): KeyValueBackend {
  // A Map gives the three methods directly.
  const map = new Map<string, string>()
  return {
    getItem: (key) => map.get(key) ?? null,
    setItem: (key, value) => void map.set(key, String(value)),
    removeItem: (key) => void map.delete(key),
  }
}
