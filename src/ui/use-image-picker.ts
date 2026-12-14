/**
 * Picking a background image from the device (TRK-13): scale it down, store it and place it.
 *
 * @module ui/use-image-picker
 */
import { useState, type ChangeEvent } from 'react'
import type { Bounds } from '@core/geometry'
import { storeBackgroundImage, useScenarioStore } from '@state'
import { startingBackground } from './background-frame'
import { readImageFile } from './image-file'

/**
 * Picks, scales down, stores and places an image; a replaced image keeps the old one's place.
 *
 * @param bounds - The track's bounds, for a first image.
 * @returns The file input's change handler, and the last error or progress message.
 */
export function useImagePicker(bounds: Bounds) {
  // Step 1: the store and a status line.
  const setBackground = useScenarioStore((s) => s.setBackground)
  const [status, setStatus] = useState('')
  // Step 2: read the file, store it, and place it; storage errors are shown in words.
  const onPick = async (e: ChangeEvent<HTMLInputElement>) => {
    const file = e.currentTarget.files?.[0]
    e.currentTarget.value = ''
    if (!file) return
    setStatus('Preparing image…')
    try {
      const picked = await readImageFile(file)
      const assetId = await storeBackgroundImage(picked.dataUrl)
      const old = useScenarioStore.getState().background
      setBackground(old ? { ...old, assetId, aspect: picked.aspect, hidden: false } : startingBackground(assetId, picked, bounds))
      setStatus(old ? '' : 'Drag the handles on the map to line it up, then lock it.')
    } catch (error) {
      setStatus(error instanceof Error ? error.message : 'That image could not be added.')
    }
  }
  return { onPick, status }
}
