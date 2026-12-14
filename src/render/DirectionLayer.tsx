/**
 * Small chevrons along the track showing the direction of travel (VIZ-1, Matt, Dec 13).
 *
 * @module render/DirectionLayer
 */
import { useMemo } from 'react'
import type { TrackGeometry } from '@core/geometry'
import type { LayerProps } from './contract'
import { directionArrows } from './direction'

/**
 * A chevron pointing along +x, one unit long, with its middle at the origin.
 * Drawn in world metres and scaled per arrow.
 */
const CHEVRON = 'M -0.35 -0.5 L 0.35 0 L -0.35 0.5'

/**
 * The direction layer.
 *
 * @param props - Layer props.
 * @param props.data - The track.
 * @returns One faint chevron per arrow, under the kerbs and the line.
 */
export function DirectionLayer({ data }: LayerProps<TrackGeometry>) {
  // Arrows change only with the track; world y points up, so headings are counter-clockwise.
  const arrows = useMemo(() => directionArrows(data), [data])
  return (
    <g className="direction-arrows" data-testid="direction-arrows" aria-hidden="true">
      {arrows.map((a) => (
        <path
          key={a.s.toFixed(2)}
          d={CHEVRON}
          className="direction-arrow"
          strokeWidth={0.16}
          transform={`translate(${a.x} ${a.y}) rotate(${(a.heading * 180) / Math.PI}) scale(${a.sizeM})`}
        />
      ))}
    </g>
  )
}
