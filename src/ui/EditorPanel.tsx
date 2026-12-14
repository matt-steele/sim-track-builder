/**
 * The editor panel shown in track editor mode: the selected element's
 * attributes, then the track saves (PREF-5, PREF-2). Elements are added, selected and deleted on the map (PREF-6).
 *
 * @module ui/EditorPanel
 */
import { ElementEditor } from './ElementEditor'
import { SavesPanel } from './SavesPanel'

/**
 * The editor panel.
 *
 * @returns The scrolling attributes pane.
 */
export function EditorPanel() {
  // One scrolling area; the saves sit under the selected element; everything else lives on the map.
  return (
    <aside className="panel" aria-label="Track editor">
      <div className="pane-scroll">
        <ElementEditor />
        <SavesPanel />
      </div>
    </aside>
  )
}
