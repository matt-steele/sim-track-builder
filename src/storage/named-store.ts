/**
 * A list of named items on a key-value store (PREF-2, PREF-8): one key holds the
 * list, and each item sits under its own key, written by the caller's encoder.
 * Track saves and car saves both use it.
 *
 * @module storage/named-store
 */
import { StorageError, type NamedSave, type NamedStore, type SaveSummary } from './contract'

/** The Web Storage methods this module needs; `localStorage` has them. */
export type KeyValueBackend = Pick<Storage, 'getItem' | 'setItem' | 'removeItem'>

/** How a named store turns its items into JSON and back. */
export interface Codec<T> {
  /** Wraps an item for storage. */
  readonly encode: (item: T) => unknown
  /** Reads a stored item, or null if it is not one or is damaged. */
  readonly decode: (raw: unknown) => T | null
}

/** Longest name kept, in characters. */
export const MAX_NAME_LENGTH = 60

/** Name used when the user leaves it blank. */
export const DEFAULT_NAME = 'Untitled'

/**
 * Tidies a save name: trimmed, never blank and not too long.
 *
 * @param name - The name as typed.
 * @returns The name to store.
 */
export function cleanName(name: string): string {
  // Collapse inner runs of spaces, trim, then cap the length.
  const tidy = name.replace(/\s+/g, ' ').trim().slice(0, MAX_NAME_LENGTH)
  return tidy || DEFAULT_NAME
}

/**
 * Makes a new save id. Uses `crypto.randomUUID` where the browser offers it (it needs a secure page) and a random string otherwise.
 *
 * @returns A new id.
 */
function newId(): string {
  // Plain http pages, such as a phone on the dev server, have no randomUUID.
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') return crypto.randomUUID()
  return `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`
}

/**
 * Checks that a value read from the list key is a save summary.
 *
 * @param s - One entry of the parsed list.
 * @returns True if it has a string id and name and a numeric time.
 */
function isSummary(s: unknown): s is SaveSummary {
  // A damaged entry is dropped rather than breaking the whole list.
  const e = s as Partial<SaveSummary> | null
  return typeof e?.id === 'string' && typeof e.name === 'string' && typeof e.savedAt === 'number'
}

/**
 * Writes one value as JSON, turning a refused write into words the user can read.
 *
 * @param backend - The key-value store.
 * @param key - Where to write.
 * @param value - What to write.
 */
export function writeJson(backend: KeyValueBackend, key: string, value: unknown): void {
  // A full device is the usual reason a write fails.
  try {
    backend.setItem(key, JSON.stringify(value))
  } catch {
    throw new StorageError('This device has no room for the save. Delete an old save and try again.')
  }
}

/**
 * Builds a named store on a key-value backend.
 *
 * @param backend - Where to keep the data, such as `localStorage`.
 * @param prefix - Start of every key it writes.
 * @param now - Clock in milliseconds since 1970.
 * @param codec - How items become JSON and back.
 * @returns The store.
 */
export function createNamedStore<T>(backend: KeyValueBackend, prefix: string, now: () => number, codec: Codec<T>): NamedStore<T> {
  // Step 1: key names, and the list read defensively.
  const indexKey = `${prefix}:index`
  const keyOf = (id: string) => `${prefix}:${id}`
  const readIndex = (): SaveSummary[] => {
    try {
      const parsed: unknown = JSON.parse(backend.getItem(indexKey) ?? '[]')
      return Array.isArray(parsed) ? parsed.filter(isSummary) : []
    } catch {
      return []
    }
  }
  const writeIndex = (index: readonly SaveSummary[]) => writeJson(backend, indexKey, [...index].sort((a, b) => b.savedAt - a.savedAt))
  // Step 2: the operations. Each is async so a cloud storage can share the interface.
  return {
    list: async () => readIndex().sort((a, b) => b.savedAt - a.savedAt),
    load: async (id) => loadOne(backend, readIndex().find((s) => s.id === id), keyOf(id), codec),
    save: async (name, data, id) => {
      const summary: SaveSummary = { id: id ?? newId(), name: cleanName(name), savedAt: now() }
      writeJson(backend, keyOf(summary.id), codec.encode(data))
      writeIndex([summary, ...readIndex().filter((s) => s.id !== summary.id)])
      return summary
    },
    rename: async (id, name) => {
      const index = readIndex()
      if (!index.some((s) => s.id === id)) return
      writeIndex(index.map((s) => (s.id === id ? { ...s, name: cleanName(name), savedAt: now() } : s)))
    },
    remove: async (id) => {
      backend.removeItem(keyOf(id))
      writeIndex(readIndex().filter((s) => s.id !== id))
    },
  }
}

/**
 * Loads one item: its summary from the list and its contents from its own key.
 *
 * @param backend - The key-value store.
 * @param summary - Its entry in the list, or undefined when it is not listed.
 * @param key - The key its contents sit under.
 * @param codec - How to read it.
 * @returns The item, or null if it is missing or cannot be read.
 */
function loadOne<T>(backend: KeyValueBackend, summary: SaveSummary | undefined, key: string, codec: Codec<T>): NamedSave<T> | null {
  // Step 1: it must be listed.
  if (!summary) return null
  // Step 2: parse and decode it; damaged JSON reads as missing.
  try {
    const data = codec.decode(JSON.parse(backend.getItem(key) ?? 'null'))
    return data ? { ...summary, data } : null
  } catch {
    return null
  }
}
