/**
 * Clearing away images no save refers to any more (TRK-13), so old background photos
 * do not fill the device.
 *
 * @module storage/asset-usage
 */
import type { ScenarioStorage } from './contract'

/**
 * Every asset id the working copy and the named saves refer to.
 *
 * @param storage - The storage to look through.
 * @returns The ids in use.
 */
async function assetIdsInUse(storage: ScenarioStorage): Promise<Set<string>> {
  // Step 1: the working copy's background, if any.
  const ids = new Set<string>()
  const working = await storage.loadWorking()
  if (working?.data.background) ids.add(working.data.background.assetId)
  // Step 2: each named save's background.
  for (const summary of await storage.list()) {
    const save = await storage.load(summary.id)
    if (save?.data.background) ids.add(save.data.background.assetId)
  }
  return ids
}

/**
 * Deletes every stored image that neither the working copy nor any named save uses.
 * Run it only when nothing else can refer to an image, such as at startup before any
 * undo history exists, or undo could bring back a photo that is gone.
 *
 * @param storage - The storage to tidy.
 * @param alsoKeep - Further ids to keep, such as the image open right now.
 */
export async function pruneUnusedAssets(storage: ScenarioStorage, alsoKeep: readonly string[] = []): Promise<void> {
  // Collect the ids in use, then let the asset store drop the rest.
  const keep = await assetIdsInUse(storage)
  alsoKeep.forEach((id) => keep.add(id))
  await storage.assets.prune(keep)
}
