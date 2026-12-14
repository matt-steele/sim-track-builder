/**
 * Small pure helpers for slider controls.
 *
 * @module ui/slider-math
 */

/** Fraction of the range around the middle that snaps to it, so "constant" is easy to hit. */
const MIDDLE_SNAP = 0.04

/**
 * Snaps a value to the middle of the range when it lands close to it.
 *
 * @param value - Raw slider value.
 * @param min - Left end.
 * @param max - Right end.
 * @returns The value, or the exact middle when within the snap band.
 */
export function snapToMiddle(value: number, min: number, max: number): number {
  // Within a few percent of the middle counts as the middle.
  const middle = (min + max) / 2
  return Math.abs(value - middle) <= MIDDLE_SNAP * (max - min) ? middle : value
}

/**
 * A value as shown: whole numbers plain, others to at most two decimal places.
 *
 * @param value - The value.
 * @returns For example "90" or "47.5".
 */
export function formatTyped(value: number): string {
  // Rounding to hundredths, then dropping trailing zeros, reads cleanly for both.
  return String(Number(value.toFixed(2)))
}

/**
 * Reads typed text as a number within a range.
 *
 * @param text - What the user typed; a comma decimal separator is accepted.
 * @param min - Smallest value.
 * @param max - Largest value.
 * @returns The value, or null when the text is not a number.
 */
export function parseTyped(text: string, min: number, max: number): number | null {
  // Accept "47,5" as well as "47.5", then clamp.
  const n = Number(text.trim().replace(',', '.'))
  if (text.trim() === '' || !Number.isFinite(n)) return null
  return Math.min(max, Math.max(min, n))
}
