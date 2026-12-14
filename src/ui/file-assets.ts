/**
 * The background photo in app files (TRK-13, TRK-19). Saves keep only the photo's
 * asset id; a file embeds the photo itself, so it opens on another device.
 *
 * @module ui/file-assets
 */
import { activeStorage, storeBackgroundImage } from '@state'
import type { AppFileAsset, AppFileInput, SavedBackground } from '@storage'

/**
 * The background an export refers to, if any.
 *
 * @param input - What is being exported.
 * @returns Its background, or undefined when it has none.
 */
function backgroundOf(input: AppFileInput): SavedBackground | undefined {
  // A scenario keeps it in its data; a track carries it alongside.
  return input.kind === 'scenario' ? input.scenario.background : input.background
}

/**
 * Adds the background photo's pixels to an export.
 *
 * @param input - What is being exported.
 * @returns The same input with the photo under `assets`, or unchanged when there is no photo or storage has lost it.
 */
export async function withBackgroundAsset(input: AppFileInput): Promise<AppFileInput> {
  // Step 1: only a track with a background has a photo to embed.
  const background = backgroundOf(input)
  if (!background) return input
  // Step 2: read its pixels from storage; a missing photo still exports the rest.
  const dataUrl = await activeStorage().assets.load(background.assetId)
  return dataUrl ? { ...input, assets: { [background.assetId]: { dataUrl } } } : input
}

/**
 * Stores an imported file's background photo on this device and points the background at it.
 *
 * @param background - The background as the file holds it, if any.
 * @param assets - The file's embedded images by id.
 * @returns The background with the id the photo has here, or unchanged when the file does not embed it.
 */
export async function importBackground(background: SavedBackground | undefined, assets: Readonly<Record<string, AppFileAsset>>): Promise<SavedBackground | undefined> {
  // The store names images by their content, so the id may differ from the file's.
  const asset = background ? assets[background.assetId] : undefined
  if (!background || !asset) return background
  return { ...background, assetId: await storeBackgroundImage(asset.dataUrl) }
}
