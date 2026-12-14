/**
 * Picks a round length for the track view's scale bar.
 *
 * @module render/scale
 */
import { fromDisplayLength, type DisplayUnits } from './units'

/** Target on-screen length of the bar, in pixels. */
const TARGET_PX = 100

/**
 * Picks a round bar length (1, 2 or 5 times a power of ten) close to the target width.
 *
 * @param pxPerMeter - Current zoom.
 * @param units - Display units.
 * @returns The bar's length in display units and in pixels.
 */
export function niceScaleLength(pxPerMeter: number, units: DisplayUnits): { value: number; px: number } {
  // Step 1: how many display units the target width covers.
  const pxPerUnit = pxPerMeter * fromDisplayLength(1, units)
  const raw = TARGET_PX / pxPerUnit
  // Step 2: round down to 1, 2 or 5 × 10^k.
  const power = 10 ** Math.floor(Math.log10(raw))
  const step = [5, 2, 1].find((m) => m * power <= raw) ?? 1
  const value = step * power
  return { value, px: value * pxPerUnit }
}
