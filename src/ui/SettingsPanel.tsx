/**
 * Settings (PREF-1; Matt, Dec 13, option 2B): app-wide preferences, opened from the header menu.
 * Units come first; the panel leaves room for later preferences, and shows the build stamp.
 * A bottom sheet on a phone, a card under the menu on desktop.
 *
 * @module ui/SettingsPanel
 */
import { useUiStore } from '@state'
import { UnitsToggle } from './UnitsToggle'

/**
 * The Settings panel.
 *
 * @returns A dialog with the units switch and the build stamp.
 */
export function SettingsPanel() {
  // Escape or the close button puts it away.
  const close = () => useUiStore.getState().setSettingsOpen(false)
  return (
    <section className="saves-panel settings-panel" role="dialog" aria-label="Settings" onKeyDown={(e) => e.key === 'Escape' && close()}>
      <header className="saves-head">
        <h2>Settings</h2>
        <button type="button" className="save-icon" aria-label="Close settings" onClick={close}>✕</button>
      </header>
      <UnitsToggle />
      <small className="settings-note">Changes what you see. Tracks are always built and saved in SI units.</small>
      <small className="build">
        Version {__BUILD_BRANCH__} @ {__BUILD_COMMIT__}
      </small>
    </section>
  )
}
