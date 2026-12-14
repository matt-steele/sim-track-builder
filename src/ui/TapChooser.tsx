/**
 * The small chooser a tap on the map opens (LINE-3; Matt, Dec 13): a row of options and a
 * cancel button beside the tap. Line mode offers Entry, Apex and Exit.
 *
 * @module ui/TapChooser
 */

/**
 * How close to the map's side, pixels, the chooser's middle may come so it stays on screen: half its width, which grows with its options.
 *
 * @param count - How many options it has.
 * @returns The inset, pixels; 110 for two options.
 */
const edgePx = (count: number): number => 40 * count + 30

/** A tap closer to the map's top than this, pixels, opens the chooser below it instead of above. */
const BELOW_PX = 70

/** One option. */
export interface TapOption<K extends string> {
  /** What it picks. */
  readonly key: K
  /** Its button text. */
  readonly label: string
  /** True when it cannot be picked here. */
  readonly disabled?: boolean
}

/** Props for {@link TapChooser}. */
export interface TapChooserProps<K extends string> {
  /** Where the tap landed, pixels from the map's top-left corner. */
  readonly at: { readonly x: number; readonly y: number }
  /** The options, in order. Each button gets the class `tap-chooser-<key>` for its colour. */
  readonly options: readonly TapOption<K>[]
  /** Called with the option picked. */
  readonly onPick: (key: K) => void
  /** Called when the user cancels. */
  readonly onCancel: () => void
}

/**
 * The chooser, just above the tap (below it near the map's top).
 *
 * @param props - See {@link TapChooserProps}.
 * @param props.at - Where the tap landed.
 * @param props.options - The options.
 * @param props.onPick - Called with the option picked.
 * @param props.onCancel - Called on cancel.
 * @returns A row of buttons and a close button.
 */
export function TapChooser<K extends string>({ at, options, onPick, onCancel }: TapChooserProps<K>) {
  // Held in from the map's sides so every button stays on screen.
  const edge = edgePx(options.length)
  return (
    <div className={at.y < BELOW_PX ? 'tap-chooser tap-chooser-below' : 'tap-chooser'} role="group" aria-label="Add a point here" style={{ left: `clamp(${edge}px, ${at.x}px, calc(100% - ${edge}px))`, top: `${at.y}px` }}>
      {options.map(({ key, label, disabled }) => (
        <button key={key} type="button" className={`tap-chooser-option tap-chooser-${key}`} disabled={disabled} onClick={() => onPick(key)}>
          {label}
        </button>
      ))}
      <button type="button" className="tap-chooser-close" aria-label="Cancel" onClick={onCancel}>
        ×
      </button>
    </div>
  )
}
