/**
 * Highlights the element open in the editor and marks the joins between elements.
 *
 * @module render/SelectionLayer
 */
import type { TrackGeometry } from '@core/geometry'
import type { LayerProps } from './contract'
import { crossLine, surfacePath } from './paths'

/** Data for the selection layer. */
export interface SelectionData {
  /** The track. */
  readonly geometry: TrackGeometry
  /** Index of the selected element, or -1 for none. */
  readonly selectedIndex: number
}

/**
 * The selection layer.
 *
 * @param props - Layer props.
 * @param props.data - Geometry and the selected element's index.
 * @param props.pxPerMeter - Current zoom, used to keep join ticks a constant screen width.
 * @returns A glow over the selected element and a faint tick at every join.
 */
export function SelectionLayer({ data, pxPerMeter }: LayerProps<SelectionData>) {
  // Step 1: the selected element's outline, if any.
  const { geometry, selectedIndex } = data
  const selected = geometry.elements[selectedIndex]
  // Step 2: a thin tick across the track where each element begins (except the first).
  const joins = geometry.elements.slice(1).map((e) => crossLine(geometry, e.startS))
  return (
    <g>
      {selected && (
        <path data-testid="selected-element" className="selected-element" d={surfacePath(geometry, selected.startS, selected.startS + selected.lengthM)} />
      )}
      {joins.map(([a, b], i) => (
        <line key={i} className="join-tick" x1={a.x} y1={a.y} x2={b.x} y2={b.y} strokeWidth={1.5 / pxPerMeter} />
      ))}
    </g>
  )
}
