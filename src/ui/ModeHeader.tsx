/**
 * The header: the app's name, the Track / Line switch for what the map edits (LINE-3), and the menu.
 * A 3D mode can join the switch later.
 *
 * @module ui/ModeHeader
 */
import { useUiStore, type EditMode } from '@state'
import { AppMenu } from './AppMenu'
import { SegmentedControl } from './SegmentedControl'

/** The modes, with their labels. */
const MODE_OPTIONS: readonly { value: EditMode; label: string }[] = [
  { value: 'track', label: 'Track' },
  { value: 'line', label: 'Line' },
]

/**
 * The header's contents.
 *
 * @returns The title, the mode switch and the menu.
 */
export function ModeHeader() {
  // The switch sits between the name and the menu.
  const mode = useUiStore((s) => s.mode)
  const setMode = useUiStore((s) => s.setMode)
  return (
    <>
      <img src="/favicon.svg" width="32" height="32" alt="" />
      <h1 className="app-title">Sim Track Builder</h1>
      <div className="mode-switch">
        <SegmentedControl label="Edit" value={mode} onChange={setMode} options={MODE_OPTIONS} />
      </div>
      <AppMenu />
    </>
  )
}
