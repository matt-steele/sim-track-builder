/**
 * The background image section of the track settings card (TRK-13): add or replace a photo
 * or plan, lock or unlock it, show or hide it, set its opacity, or remove it.
 * Moving, turning and scaling happen on the map while it is unlocked.
 *
 * @module ui/BackgroundSettings
 */
import type { SavedBackground } from '@storage'
import { useScenarioStore } from '@state'
import { SegmentedControl } from './SegmentedControl'
import { SliderControl } from './SliderControl'

/**
 * Lock, visibility and opacity for an image that is in place.
 *
 * @param props - The background.
 * @param props.background - The current background.
 * @returns The controls.
 */
function BackgroundFields({ background }: { background: SavedBackground }) {
  // One drag of the opacity slider is one undo step.
  const edit = useScenarioStore((s) => s.editBackground)
  return (
    <>
      <SegmentedControl<'locked' | 'unlocked'>
        label="Move, turn and scale"
        value={background.locked ? 'locked' : 'unlocked'}
        onChange={(v) => edit({ locked: v === 'locked' })}
        options={[
          { value: 'unlocked', label: '🔓 Unlocked' },
          { value: 'locked', label: '🔒 Locked' },
        ]}
      />
      <SegmentedControl<'shown' | 'hidden'>
        label="Image"
        value={background.hidden ? 'hidden' : 'shown'}
        onChange={(v) => edit({ hidden: v === 'hidden' })}
        options={[
          { value: 'shown', label: 'Shown' },
          { value: 'hidden', label: 'Hidden' },
        ]}
      />
      <SliderControl label="Opacity" value={Math.round(background.opacity * 100)} onChange={(v) => edit({ opacity: v / 100 }, 'opacity')} min={10} max={100} step={5} unit="%" />
    </>
  )
}

/** What the section needs from the picker, which lives outside it so a pick survives the card closing. */
export interface BackgroundSettingsProps {
  /** Opens the device's image picker. */
  readonly onAdd: () => void
  /** The last error or progress message, or empty. */
  readonly status: string
}

/**
 * The background image section.
 *
 * @param props - See {@link BackgroundSettingsProps}.
 * @param props.onAdd - Opens the image picker.
 * @param props.status - The picker's last message.
 * @returns The section.
 */
export function BackgroundSettings({ onAdd, status }: BackgroundSettingsProps) {
  // Step 1: the current image.
  const background = useScenarioStore((s) => s.background)
  const setBackground = useScenarioStore((s) => s.setBackground)
  // Step 2: add or replace, then the fields and Remove once there is an image.
  return (
    <section className="background-settings" aria-label="Background image">
      <h3 className="control-label">Background image</h3>
      <div className="background-actions">
        <button type="button" className="background-button" onClick={onAdd}>
          {background ? 'Replace image' : 'Add image'}
        </button>
        {background && (
          <button type="button" className="background-button background-remove" onClick={() => setBackground(null)}>
            Remove
          </button>
        )}
      </div>
      {status && (
        <p className="background-status" role="status">
          {status}
        </p>
      )}
      {background && <BackgroundFields background={background} />}
    </section>
  )
}
