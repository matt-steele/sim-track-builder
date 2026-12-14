/**
 * Smooths the usable half width the line may use, so the line does not
 * follow every quick change in track width (LINE-1, LINE-2).
 *
 * The envelope is a running minimum followed by a running mean of the same
 * window. Every value of the result is at most the original value at the same
 * point, so a line inside the envelope is always inside the track.
 *
 * @module core/line/usable-envelope
 */

/**
 * Running minimum over a window of ±radius entries.
 *
 * @param values - Input row.
 * @param radius - Half window, in entries.
 * @returns Minimum of each window.
 */
function runningMin(values: Float64Array, radius: number): Float64Array {
  // For each entry, take the smallest value within ±radius (rows are short, so a direct scan is fine).
  const out = new Float64Array(values.length)
  for (let j = 0; j < values.length; j++) {
    let m = Infinity
    for (let k = Math.max(0, j - radius); k <= Math.min(values.length - 1, j + radius); k++) m = Math.min(m, values[k]!)
    out[j] = m
  }
  return out
}

/**
 * Running mean over a window of ±radius entries, shrinking the window at the ends.
 *
 * @param values - Input row.
 * @param radius - Half window, in entries.
 * @returns Mean of each window.
 */
function runningMean(values: Float64Array, radius: number): Float64Array {
  // Average each window; near the ends the window is clipped to the row.
  const out = new Float64Array(values.length)
  for (let j = 0; j < values.length; j++) {
    let sum = 0
    let count = 0
    for (let k = Math.max(0, j - radius); k <= Math.min(values.length - 1, j + radius); k++) {
      sum += values[k]!
      count++
    }
    out[j] = sum / count
  }
  return out
}

/**
 * Smooth envelope that never exceeds the input at any entry.
 *
 * Why it never exceeds: each averaged window entry t lies within `radius` of
 * j, so the minimum around t already includes entry j.
 *
 * @param usable - Usable half width per entry, metres.
 * @param radius - Half window, in entries.
 * @returns The smoothed envelope, metres.
 */
export function usableEnvelope(usable: Float64Array, radius: number): Float64Array {
  // Minimum first (stays under the input), then mean (removes the corners of the minimum).
  return runningMean(runningMin(usable, radius), radius)
}
