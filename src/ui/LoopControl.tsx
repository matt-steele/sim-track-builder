/**
 * Closing the track into a circuit, in track editor mode (TRK-12). When the last element
 * ends within about a metre of the first one's start, heading the same way, a Close loop
 * button appears beside the start line. A closed track shows Open loop there instead; if an
 * edit pulls the ends apart, it says how far apart they are until they line up again.
 *
 * @module ui/LoopControl
 */
import { loopGap, canClose, type TrackGeometry } from '@core/geometry'
import type { Projection } from '@render'
import { useScenarioStore } from '@state'
import { gapText, LOOP_EDGE_PX, loopAnchor } from './map-anchors'

/**
 * The loop button: Close loop, Open loop, or a note that the closed loop no longer meets.
 *
 * @param props - The track and projection.
 * @param props.geometry - The track.
 * @param props.projection - The view's projection.
 * @returns The button, or nothing when the ends are too far apart to close.
 */
export function LoopControl({ geometry, projection }: { geometry: TrackGeometry; projection: Projection }) {
  // Step 1: whether the user closed it, and whether the ends meet.
  const wanted = useScenarioStore((s) => s.track.closed === true)
  const setClosed = useScenarioStore((s) => s.setClosed)
  const units = useScenarioStore((s) => s.units)
  const gap = loopGap(geometry.elements)
  if (!wanted && !canClose(gap)) return null
  // Step 2: one button beside the start line; its words say what a tap does.
  const at = loopAnchor(geometry, projection)
  const clamp = (px: number) => `clamp(${LOOP_EDGE_PX}px, ${px}px, calc(100% - ${LOOP_EDGE_PX}px))`
  const broken = wanted && !geometry.closed && gap
  const label = !wanted ? 'Close loop' : broken ? `Open loop (ends ${gapText(gap, units)})` : 'Open loop'
  return (
    <button type="button" className={broken ? 'map-loop map-loop-broken' : 'map-loop'} style={{ left: clamp(at.x), top: clamp(at.y) }} aria-pressed={wanted} onClick={() => setClosed(!wanted)}>
      <span aria-hidden="true">{wanted ? '⤳' : '⟲'}</span> {label}
    </button>
  )
}
