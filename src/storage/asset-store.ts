/**
 * Images kept beside the saves on a key-value store (TRK-13, PREF-8). One key lists
 * the stored ids; each image sits under its own key as its data URL. Ids come from
 * the image's content, so the same photo used by many saves is stored once.
 *
 * @module storage/asset-store
 */
import { StorageError, type AssetStore } from './contract'
import type { KeyValueBackend } from './named-store'

/** Start of every asset id, so ids are easy to spot in saved files. */
const ID_PREFIX = 'img-'

/**
 * A 32-bit FNV-1a hash of a string, with a chosen starting value.
 *
 * @param text - The string.
 * @param seed - Starting value; two seeds give two independent hashes.
 * @returns The hash as eight hex digits.
 */
function fnv1a(text: string, seed: number): string {
  // Mix in each UTF-16 unit, multiplying by the FNV prime with 32-bit integer maths.
  let h = seed >>> 0
  for (let i = 0; i < text.length; i++) {
    h ^= text.charCodeAt(i)
    h = Math.imul(h, 0x01000193) >>> 0
  }
  return h.toString(16).padStart(8, '0')
}

/**
 * The id an image gets: two hashes and its length, so different images practically never share one.
 *
 * @param dataUrl - The image as a data URL.
 * @returns The asset id, such as `img-1a2b3c4d5e6f7a8b-52431`.
 */
export function assetIdOf(dataUrl: string): string {
  // Two seeds give 64 bits of hash; the length rules out most remaining clashes.
  return `${ID_PREFIX}${fnv1a(dataUrl, 0x811c9dc5)}${fnv1a(dataUrl, 0x050c5d1f)}-${dataUrl.length}`
}

/**
 * Builds an asset store on a key-value backend.
 *
 * @param backend - Where to keep the images, such as `localStorage`.
 * @param prefix - Start of every key it writes.
 * @returns The store.
 */
export function createAssetStore(backend: KeyValueBackend, prefix: string): AssetStore {
  // Step 1: key names, and the id list read defensively.
  const indexKey = `${prefix}:index`
  const keyOf = (id: string) => `${prefix}:${id}`
  const readIndex = (): string[] => {
    try {
      const parsed: unknown = JSON.parse(backend.getItem(indexKey) ?? '[]')
      return Array.isArray(parsed) ? parsed.filter((id): id is string => typeof id === 'string') : []
    } catch {
      return []
    }
  }
  // Step 2: a refused write (a full device) becomes words the user can read.
  const write = (key: string, value: string) => {
    try {
      backend.setItem(key, value)
    } catch {
      throw new StorageError('This device has no room for the image. Try a smaller image, or delete an old save.')
    }
  }
  // Step 3: the operations.
  return {
    put: async (dataUrl) => {
      const id = assetIdOf(dataUrl)
      const index = readIndex()
      if (index.includes(id) && backend.getItem(keyOf(id)) !== null) return id
      write(keyOf(id), dataUrl)
      write(indexKey, JSON.stringify([...index.filter((i) => i !== id), id]))
      return id
    },
    load: async (id) => (readIndex().includes(id) ? backend.getItem(keyOf(id)) : null),
    prune: async (keep) => {
      const index = readIndex()
      index.filter((id) => !keep.has(id)).forEach((id) => backend.removeItem(keyOf(id)))
      write(indexKey, JSON.stringify(index.filter((id) => keep.has(id))))
    },
  }
}
