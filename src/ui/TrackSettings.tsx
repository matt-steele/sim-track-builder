/**
 * The background image button on the track map, in track editor mode only (TRK-13). It opens
 * the background image's settings and, while an image shows, sits above a lock button that
 * fixes its place, turn and scale. Units moved to Settings and width presets onto the Width
 * slider (PREF-1, TRK-2; Matt, Dec 13).
 *
 * @module ui/TrackSettings
 */
import { useRef, useState, type FocusEvent } from 'react'
import type { Bounds } from '@core/geometry'
import { useScenarioStore } from '@state'
import { BackgroundSettings } from './BackgroundSettings'
import { useImagePicker } from './use-image-picker'

/** Props for {@link TrackSettings}. */
export interface TrackSettingsProps {
  /** The track's bounds, so a new background image starts under the track (TRK-13). */
  readonly bounds: Bounds
}

/**
 * One tap locks or unlocks the background image's place, turn and scale together (TRK-13).
 *
 * @returns The lock button, or nothing without an image.
 */
function BackgroundLock() {
  // Hidden images have nothing to line up, so the button goes with them.
  const background = useScenarioStore((s) => s.background)
  const edit = useScenarioStore((s) => s.editBackground)
  if (!background || background.hidden) return null
  return (
    <button type="button" className="map-button background-lock" aria-pressed={background.locked} aria-label={background.locked ? 'Unlock background image' : 'Lock background image'} onClick={() => edit({ locked: !background.locked })}>
      <span aria-hidden="true">{background.locked ? '🔒' : '🔓'}</span>
    </button>
  )
}

/**
 * The background image button and its card.
 *
 * @param props - See {@link TrackSettingsProps}.
 * @param props.bounds - The track's bounds.
 * @returns The button, the lock, and the card while it is open.
 */
export function TrackSettings({ bounds }: TrackSettingsProps) {
  // Step 1: the card stays open until the button is tapped again or focus moves elsewhere on the page.
  const [open, setOpen] = useState(false)
  // Step 2: the file input lives outside the card. Opening the device's picker takes focus from the page,
  // which can close the card; an input inside it would then be gone before the picked file arrived.
  const input = useRef<HTMLInputElement>(null)
  const { onPick, status } = useImagePicker(bounds)
  const onBlur = (e: FocusEvent<HTMLDivElement>) => {
    if (e.currentTarget.contains(e.relatedTarget) || !document.hasFocus()) return
    setOpen(false)
  }
  return (
    <div className="track-settings" onBlur={onBlur}>
      <input ref={input} type="file" accept="image/*" hidden data-testid="background-file" onChange={(e) => void onPick(e)} />
      <button type="button" className="map-button" aria-label="Background image" aria-expanded={open} aria-controls="track-settings-card" onClick={() => setOpen(!open)}>
        <span aria-hidden="true">🖼</span>
      </button>
      <BackgroundLock />
      {open && (
        // tabIndex lets taps on the card's background keep focus inside it.
        <section id="track-settings-card" className="track-settings-card" aria-label="Background image settings" tabIndex={-1}>
          <BackgroundSettings onAdd={() => input.current?.click()} status={status} />
        </section>
      )}
    </div>
  )
}
