/**
 * Track saves (PREF-2): name and save the current scenario, and open,
 * rename or delete saved ones, and export or import them as files (TRK-19). Sits in the track editor's attributes pane, under the selected element.
 *
 * @module ui/SavesPanel
 */
import { useScenarioStore } from '@state'
import { cleanName } from '@storage'
import { FileButtons } from './FileButtons'
import { NamedSaves } from './NamedSaves'
import { useSaves } from './use-saves'

/**
 * The track saves section.
 *
 * @returns A section with the save form, a status line and the list of saves.
 */
export function SavesPanel() {
  // Save updates the open save when the name still matches it, otherwise makes a new one.
  const saves = useSaves()
  const openSave = useScenarioStore((s) => s.openSave)
  return (
    <section className="panel-section saves-inline" aria-label="Track saves">
      <h2 className="editor-title">Track saves</h2>
      <NamedSaves noun="track" saves={saves} openId={openSave?.id} initialName={openSave?.name} updates={(name) => openSave !== null && cleanName(name) === openSave.name} />
      <FileButtons kinds={['track']} />
    </section>
  )
}
