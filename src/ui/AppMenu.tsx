/**
 * The header menu in the upper-right corner: opens the Vehicle editor and Settings
 * (CAR-1, PREF-1) and lists the built-in presets (TRK-6). The mode switch lives in the header itself (PREF-5).
 *
 * @module ui/AppMenu
 */
import { useState } from 'react'
import { useUiStore } from '@state'
import { PresetItems } from './PresetItems'

/**
 * The header menu.
 *
 * @returns A menu button that drops down the Vehicle editor, Settings and the presets.
 */
export function AppMenu() {
  // Step 1: the list is open only while the user is choosing.
  const [open, setOpen] = useState(false)
  const setSettingsOpen = useUiStore((s) => s.setSettingsOpen)
  // Step 2: close when focus leaves the menu, for example a tap elsewhere.
  return (
    <div className="app-menu" onBlur={(e) => !e.currentTarget.contains(e.relatedTarget) && setOpen(false)}>
      <button type="button" className="app-menu-button" aria-label="Menu" aria-haspopup="menu" aria-expanded={open} onClick={() => setOpen(!open)}>
        <span aria-hidden="true">☰</span>
      </button>
      {open && (
        <ul className="app-menu-list" role="menu">
          <li role="none">
            <button type="button" role="menuitem" onClick={() => { setOpen(false); setSettingsOpen(true) }}>
              Settings <span aria-hidden="true">⚙</span>
            </button>
          </li>
          <PresetItems onOpened={() => setOpen(false)} />
        </ul>
      )}
    </div>
  )
}
