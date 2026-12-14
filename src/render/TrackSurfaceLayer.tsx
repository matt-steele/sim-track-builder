/**
 * Draws the asphalt, white edge lines and the start and finish lines (VIZ-1). Kerbs are their own layer (VIZ-6).
 *
 * @module render/TrackSurfaceLayer
 */
import type { TrackGeometry } from '@core/geometry'
import type { LayerProps } from './contract'
import { crossLine, edgePath, surfacePath } from './paths'

/**
 * Start line (solid) and chequered finish line.
 *
 * @param props - Layer props.
 * @param props.data - The track geometry.
 * @returns The two lines.
 */
function StartFinish({ data }: LayerProps<TrackGeometry>) {
  // Start is a plain white bar; finish is a black-and-white dashed bar that reads as a chequer.
  const [a, b] = crossLine(data, 0)
  const [c, d] = crossLine(data, data.totalLengthM)
  return (
    <g>
      {/* On a circuit the finish is the start, so only the chequered line is drawn (TRK-12). */}
      {!data.closed && <line className="start-line" x1={a.x} y1={a.y} x2={b.x} y2={b.y} strokeWidth={0.6} />}
      <line className="finish-line-base" x1={c.x} y1={c.y} x2={d.x} y2={d.y} strokeWidth={1.2} />
      <line className="finish-line" x1={c.x} y1={c.y} x2={d.x} y2={d.y} strokeWidth={1.2} strokeDasharray="0.6 0.6" />
    </g>
  )
}

/**
 * The track surface layer.
 *
 * @param props - Layer props; `data` is the track geometry.
 * @returns The surface, edges and start/finish.
 */
export function TrackSurfaceLayer(props: LayerProps<TrackGeometry>) {
  // Paint order: asphalt, edge lines, start/finish.
  const { data } = props
  return (
    <g data-testid="track-surface">
      <path d={surfacePath(data, 0, data.totalLengthM)} className="asphalt" />
      <path d={edgePath(data, 1, { fromS: 0, toS: data.totalLengthM }, 0.1)} className="edge-line" strokeWidth={0.15} />
      <path d={edgePath(data, -1, { fromS: 0, toS: data.totalLengthM }, 0.1)} className="edge-line" strokeWidth={0.15} />
      <StartFinish {...props} />
    </g>
  )
}
