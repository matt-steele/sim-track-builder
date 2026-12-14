/**
 * Draws the racing line (VIZ-1, LINE-1): a soft glow under a crisp accent line. Its placement
 * points are drawn as tappable buttons over the map, in the UI's line handles.
 *
 * @module render/RacingLineLayer
 */
import type { RacingLine } from '@core/line'
import type { LayerProps } from './contract'
import { polylinePath } from './paths'

/**
 * The racing line layer.
 *
 * @param props - Layer props.
 * @param props.data - The line.
 * @param props.pxPerMeter - Current zoom, so the line keeps a constant screen width.
 * @returns A soft glow and the line itself.
 */
export function RacingLineLayer({ data, pxPerMeter }: LayerProps<RacingLine>) {
  // The glow is a wide, soft copy under the crisp line.
  const d = polylinePath(data.points)
  return (
    <g data-testid="racing-line" data-handles={data.handles.map((h) => h.id).join(' ')}>
      <path d={d} className="line-glow" strokeWidth={10 / pxPerMeter} />
      <path d={d} className="line-main" strokeWidth={3 / pxPerMeter} />
    </g>
  )
}
