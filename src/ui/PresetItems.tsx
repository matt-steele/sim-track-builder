/**
 * The Presets entry in the header menu (TRK-6): tap it to list the built-in
 * scenarios, then tap one to open it in one go. Opening is one undo step.
 *
 * @module ui/PresetItems
 */
import { useState } from 'react'
import { BUILT_IN_PRESETS } from '@storage'
import { openContents } from './use-app-files'

/** Props for {@link PresetItems}. */
export interface PresetItemsProps {
  /** Called once a preset has opened, to close the menu. */
  readonly onOpened: () => void
}

/**
 * The Presets menu item and, while expanded, one item per preset.
 *
 * @param props - See {@link PresetItemsProps}.
 * @param props.onOpened - Closes the menu.
 * @returns Menu list items.
 */
export function PresetItems({ onOpened }: PresetItemsProps) {
  // Step 1: the list stays folded until asked for, so the menu stays short.
  const [expanded, setExpanded] = useState(false)
  // Step 2: the toggle, then each preset with its description.
  return (
    <>
      <li role="none">
        <button type="button" role="menuitem" aria-expanded={expanded} onClick={() => setExpanded(!expanded)}>
          Presets <span aria-hidden="true">{expanded ? '▾' : '▸'}</span>
        </button>
      </li>
      {expanded &&
        BUILT_IN_PRESETS.map((p) => (
          <li role="none" key={p.id} className="preset-item">
            <button type="button" role="menuitem" onClick={() => { void openContents(p.contents); onOpened() }}>
              <span className="preset-name">{p.contents.name}</span>
              {p.contents.description && <small>{p.contents.description}</small>}
            </button>
          </li>
        ))}
    </>
  )
}
