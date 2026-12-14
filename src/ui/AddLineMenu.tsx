/**
 * The small chooser a tap on the track opens in Line mode (LINE-3; Matt, Dec 13):
 * Entry, Apex or Exit adds a point of that kind where the tap landed and opens its card.
 *
 * @module ui/AddLineMenu
 */
import type { CornerHandleKind } from '@core/line'
import { useScenarioStore, useUiStore } from '@state'
import { TapChooser } from './TapChooser'

/** The three kinds, with their button labels. */
const OPTIONS: readonly { key: CornerHandleKind; label: string }[] = [
  { key: 'entry', label: 'Entry' },
  { key: 'apex', label: 'Apex' },
  { key: 'exit', label: 'Exit' },
]

/**
 * The Entry / Apex / Exit chooser, beside the tap, or nothing while it is closed.
 *
 * @returns The chooser, or null.
 */
export function AddLineMenu() {
  // Step 1: the open spot, and what each choice does.
  const spot = useUiStore((s) => s.lineSpot)
  const setLineSpot = useUiStore((s) => s.setLineSpot)
  const setSelectedPoint = useUiStore((s) => s.setSelectedPoint)
  const addPoint = useScenarioStore((s) => s.addPoint)
  if (!spot) return null
  // Step 2: the new point opens its card, so it can be placed straight away.
  const add = (kind: CornerHandleKind) => setSelectedPoint(addPoint(spot.trackS, spot.offsetM, kind))
  return <TapChooser at={spot} options={OPTIONS} onPick={add} onCancel={() => setLineSpot(null)} />
}
