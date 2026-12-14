/**
 * A scale bar in the corner of the track view, in the chosen units (VIZ-1, PREF-1).
 *
 * @module render/ScaleBar
 */
import { niceScaleLength } from './scale'
import { lengthUnit, type DisplayUnits } from './units'

/**
 * The scale bar.
 *
 * @param props - Zoom and units.
 * @param props.pxPerMeter - Current zoom.
 * @param props.units - Display units.
 * @returns An absolutely positioned bar with a label.
 */
export function ScaleBar({ pxPerMeter, units }: { pxPerMeter: number; units: DisplayUnits }) {
  // Show the round length with its unit under a bar of matching width.
  const { value, px } = niceScaleLength(pxPerMeter, units)
  return (
    <div className="scale-bar" aria-label="Map scale">
      <div className="scale-bar-line" style={{ width: `${px}px` }} />
      <span data-testid="scale-label">
        {value} {lengthUnit(units)}
      </span>
    </div>
  )
}
