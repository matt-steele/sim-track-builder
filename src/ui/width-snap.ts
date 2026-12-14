/**
 * Width snapping (TRK-2): a width slider lands exactly on a circuit preset when a drag comes close to one.
 *
 * @module ui/width-snap
 */
import { WIDTH_PRESETS } from '@core/geometry'
import { fromDisplayLength, toDisplayLength, type DisplayUnits } from '@render'

/** How close, in display units, a drag must come to a preset for the width to land on it exactly. */
const SNAP: Readonly<Record<DisplayUnits, number>> = { metric: 0.25, imperial: 0.6 }

/**
 * Turns a slider value into metres, landing exactly on a preset when the value is close to one.
 *
 * @param value - Slider value in display units.
 * @param units - Display units.
 * @returns Width in metres.
 */
export function snapWidth(value: number, units: DisplayUnits): number {
  // Imperial steps never hit a metric preset, so a near miss counts as a hit.
  const near = WIDTH_PRESETS.find((p) => Math.abs(toDisplayLength(p.widthM, units) - value) <= SNAP[units])
  return near ? near.widthM : fromDisplayLength(value, units)
}
