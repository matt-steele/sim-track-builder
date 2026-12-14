/**
 * The card for a selected placement point (LINE-3, NFR-2, NFR-5): an Earlier/Later slider moves
 * it along the line, a Left/Right slider moves it across the track, and Remove takes it off the line (Matt, Dec 13).
 *
 * @module ui/PointEditor
 */
import { useState } from 'react'
import type { TrackGeometry } from '@core/geometry'
import type { LineHandle, RacingLine } from '@core/line'
import { fromDisplayLength, lengthUnit, toDisplayLength } from '@render'
import { useScenarioStore } from '@state'
import { pointRoom, storeMove } from './point-move'
import { useCardDrag } from './card-drag'
import { SliderControl } from './SliderControl'

/** Props for the point editor. */
export interface PointEditorProps {
  /** The track. */
  readonly geometry: TrackGeometry
  /** The racing line, with every handle. */
  readonly line: RacingLine
  /** The selected point. */
  readonly handle: LineHandle
  /** Its name, for the card's title. */
  readonly title: string
  /** Closes the card and deselects the point. */
  readonly onClose: () => void
}

/**
 * The selected point's card.
 *
 * @param props - See {@link PointEditorProps}.
 * @param props.geometry - The track.
 * @param props.line - The racing line.
 * @param props.handle - The selected point.
 * @param props.title - Its name.
 * @param props.onClose - Closes the card.
 * @returns A small card with two sliders and Remove.
 */
export function PointEditor({ geometry, line, handle, title, onClose }: PointEditorProps) {
  // Step 1: units, the point's room, and where the along slider counts from: the default place, or where an added point was when selected.
  const units = useScenarioStore((s) => s.units)
  const removePoint = useScenarioStore((s) => s.removePoint)
  const removeHandle = useScenarioStore((s) => s.removeHandle)
  const [openedAt] = useState(handle.added ? handle.trackS : handle.defaultTrackS)
  const room = pointRoom(geometry, line, handle)
  const show = (m: number) => toDisplayLength(m, units)
  const decimals = units === 'imperial' ? 1 : 2
  const step = units === 'imperial' ? 0.1 : 0.05
  // Slider ends on whole steps, so 0 (unmoved, or the centreline) is always a stop.
  const lo = (m: number) => Math.ceil(show(m) / step - 1e-9) * step
  const hi = (m: number) => Math.floor(show(m) / step + 1e-9) * step
  // Step 2: earlier is negative and right is positive, so each slider reads the way it moves.
  const moveAlong = (v: number) => storeMove(handle, { trackS: openedAt + fromDisplayLength(v, units), offsetM: handle.offsetM })
  const moveAcross = (v: number) => storeMove(handle, { trackS: handle.trackS, offsetM: -fromDisplayLength(v, units) })
  // Step 3: the card, which the user can drag by its header to anywhere on the map.
  const card = useCardDrag()
  return (
    <div className="point-editor" role="group" aria-label={`${title} position`} ref={card.ref} style={card.style}>
      <div className="point-editor-head" {...card.handle}>
        <span className="point-editor-grip" aria-hidden="true">⠿</span>
        <span className="point-editor-title">{title}</span>
        <button type="button" className="point-editor-remove" onClick={() => ((handle.added ? removePoint : removeHandle)(handle.id), onClose())}>
          Remove
        </button>
        <button type="button" className="point-editor-close" aria-label="Close point" onClick={onClose}>
          ×
        </button>
      </div>
      <SliderControl label="Earlier ← → Later" value={show(handle.trackS - openedAt)} onChange={moveAlong} min={lo(room.fromS - openedAt)} max={hi(room.toS - openedAt)} step={step} decimals={decimals} unit={lengthUnit(units)} />
      <SliderControl label="Left ← → Right" value={show(-handle.offsetM)} onChange={moveAcross} min={lo(-room.usableM)} max={hi(room.usableM)} step={step} decimals={decimals} unit={lengthUnit(units)} />
    </div>
  )
}
