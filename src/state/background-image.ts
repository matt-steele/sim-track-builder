/**
 * The pixels of the background image (TRK-13). The scenario holds only the image's
 * asset id; this module fetches the image from storage once and keeps it in memory.
 *
 * @module state/background-image
 */
import { useEffect, useState } from 'react'
import { activeStorage } from './persistence'

/** Images already read from storage, by asset id. */
const cache = new Map<string, string>()

/**
 * Stores an image and remembers it in memory, so it shows at once.
 *
 * @param dataUrl - The image as a data URL.
 * @returns Its asset id.
 */
export async function storeBackgroundImage(dataUrl: string): Promise<string> {
  // The storage gives the id; the cache saves reading it straight back.
  const id = await activeStorage().assets.put(dataUrl)
  cache.set(id, dataUrl)
  return id
}

/**
 * The data URL of an image by asset id, read from storage the first time it is asked for.
 *
 * @param assetId - The image's id, or null for none.
 * @returns The data URL, or null while loading, when there is none, or when storage has lost it.
 */
export function useBackgroundImage(assetId: string | null): string | null {
  // Step 1: a cached image needs no loading.
  const [loaded, setLoaded] = useState<{ id: string; url: string | null } | null>(null)
  const cached = assetId ? cache.get(assetId) : undefined
  // Step 2: otherwise read it once; a late answer for an image no longer shown is ignored.
  useEffect(() => {
    if (!assetId || cache.has(assetId)) return
    let live = true
    activeStorage()
      .assets.load(assetId)
      .then((url) => {
        if (url) cache.set(assetId, url)
        if (live) setLoaded({ id: assetId, url })
      })
      .catch(() => live && setLoaded({ id: assetId, url: null }))
    return () => {
      live = false
    }
  }, [assetId])
  if (!assetId) return null
  return cached ?? (loaded?.id === assetId ? loaded.url : null)
}
