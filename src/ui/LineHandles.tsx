/**
 * Placement points drawn over the map (LINE-3, LINE-4, NFR-2, NFR-5): entry, apex and exit
 * for each corner complex, plus points the user added by tapping the line.
 *
 * Each point is a 44 px touch target. A tap selects it and opens a small card whose sliders
 * move it earlier or later along the line and left or right across the track; points are never
 * dragged, so a finger on the map is always free to pan, pinch or twist (Matt, Dec 13). The
 * solver finds the line through the points live.
 *
 * @module ui/LineHandles
 */
import type { TrackGeometry } from '@core/geometry'
import type { LineHandle, RacingLine } from '@core/line'
import { trackToScreen, type Projection } from '@render'
import { useUiStore } from '@state'
import { PointEditor } from './PointEditor'

/** Names read out for each handle kind. */
const KIND_NAMES: Readonly<Record<LineHandle['kind'], string>> = { entry: 'Entry', apex: 'Apex', exit: 'Exit', point: 'Added' }

/** Props for the line handles. */
export interface LineHandlesProps {
  /** The track. */
  readonly geometry: TrackGeometry
  /** The racing line, with its handles. */
  readonly line: RacingLine
  /** The view's projection (VIZ-9). */
  readonly projection: Projection
}

/**
 * A point's spoken and shown name.
 *
 * @param handle - The point.
 * @returns For example "Apex point, corner 1", or "Added apex point" for one the user added.
 */
const nameOf = (handle: LineHandle): string => {
  // Added points name their kind; the line's own points name their corner.
  if (!handle.added) return `${KIND_NAMES[handle.kind]} point, corner ${handle.cornerIndex + 1}`
  return handle.kind === 'point' ? 'Added point, on the line' : `Added ${KIND_NAMES[handle.kind].toLowerCase()} point`
}

/**
 * One point's button.
 *
 * @param props - The handle plus the shared props.
 * @param props.handle - The handle.
 * @param props.selected - True when this point is selected.
 * @param props.onTap - Selects or deselects it.
 * @returns The point's button.
 */
function Handle(props: LineHandlesProps & { handle: LineHandle; selected: boolean; onTap: () => void }) {
  // Where it sits on screen, and how it reads: edited points glow, the selected one is ringed.
  const { handle } = props
  const at = trackToScreen(props.projection, props.geometry, { s: handle.trackS, offsetM: handle.offsetM })
  const classes = ['line-handle', `line-handle-${handle.kind}`, handle.added && 'line-handle-added', handle.edited && 'line-handle-edited', props.selected && 'line-handle-selected'].filter(Boolean).join(' ')
  return (
    <button type="button" className={classes} data-testid={`drag-${handle.id}`} aria-label={nameOf(handle)} aria-pressed={props.selected} style={{ left: `${at.x}px`, top: `${at.y}px` }} onClick={props.onTap}>
      <span aria-hidden="true" />
    </button>
  )
}

/**
 * The line's points, and the card for the selected one. Points beyond the track's ends are not shown.
 *
 * @param props - See {@link LineHandlesProps}.
 * @param props.geometry - The track.
 * @param props.line - The racing line.
 * @param props.projection - The view's projection.
 * @returns One button per point on the track, and the selected point's card.
 */
export function LineHandles(props: LineHandlesProps) {
  // Step 1: only points on the track can be selected.
  const visible = props.line.handles.filter((h) => h.trackS >= 0 && h.trackS <= props.geometry.totalLengthM)
  // Step 2: a tap selects a point; a second tap on it, or the card's close button, deselects it.
  const selectedId = useUiStore((s) => s.selectedPoint)
  const setSelectedId = useUiStore((s) => s.setSelectedPoint)
  const selected = visible.find((h) => h.id === selectedId)
  return (
    <>
      {visible.map((h) => (
        <Handle key={h.id} {...props} handle={h} selected={h.id === selectedId} onTap={() => setSelectedId(h.id === selectedId ? null : h.id)} />
      ))}
      {selected && <PointEditor key={selected.id} geometry={props.geometry} line={props.line} handle={selected} title={nameOf(selected)} onClose={() => setSelectedId(null)} />}
    </>
  )
}
