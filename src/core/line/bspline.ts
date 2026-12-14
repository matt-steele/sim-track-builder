/**
 * Uniform cubic B-spline through a row of control values (LINE-2).
 *
 * A uniform cubic B-spline has continuous position, slope and curvature
 * everywhere, so a line built from it has no kinks at handles or element
 * joins. It stays inside the convex hull of each run of four control points.
 *
 * @module core/line/bspline
 */

/** Value and first two derivatives of a spline at one parameter. */
export interface SplineValue {
  /** Value. */
  readonly v: number
  /** First derivative with respect to the parameter. */
  readonly d1: number
  /** Second derivative with respect to the parameter. */
  readonly d2: number
}

/**
 * Reads a control value, reflecting past either end (p[-1] = 2·p[0] - p[1]).
 *
 * Reflection makes the spline pass exactly through the first and last values
 * with zero curvature there.
 *
 * @param values - Control values, at least two.
 * @param i - Index, possibly one past either end.
 * @returns The control value or its reflection.
 */
function reflected(values: ArrayLike<number>, i: number): number {
  // Inside the row: read directly.
  const last = values.length - 1
  if (i >= 0 && i <= last) return values[i]!
  // Before the start or after the end: mirror through the end value.
  return i < 0 ? 2 * values[0]! - values[-i]! : 2 * values[last]! - values[2 * last - i]!
}

/**
 * Evaluates a uniform cubic B-spline that starts at the first value and ends at the last.
 *
 * @param values - Control values, at least two.
 * @param u - Parameter from 0 (first value) to `values.length - 1` (last value).
 * @returns Value, slope and curvature at u.
 */
export function evaluateBSpline(values: ArrayLike<number>, u: number): SplineValue {
  // Step 1: clamp u and find the segment and the local parameter t within it.
  const n = values.length
  const clamped = Math.min(n - 1, Math.max(0, u))
  const segment = Math.min(n - 2, Math.floor(clamped))
  const t = clamped - Math.max(0, segment)
  // Step 2: pick four control values around the segment, reflecting past the ends.
  const base = Math.max(0, segment)
  const p0 = reflected(values, base - 1)
  const p1 = reflected(values, base)
  const p2 = reflected(values, base + 1)
  const p3 = reflected(values, base + 2)
  // Step 3: apply the uniform cubic B-spline basis and its derivatives.
  const t2 = t * t
  const t3 = t2 * t
  const v = ((1 - t) ** 3 * p0 + (3 * t3 - 6 * t2 + 4) * p1 + (-3 * t3 + 3 * t2 + 3 * t + 1) * p2 + t3 * p3) / 6
  const d1 = (-((1 - t) ** 2) * p0 + (3 * t2 - 4 * t) * p1 + (-3 * t2 + 2 * t + 1) * p2 + t2 * p3) / 2
  const d2 = (1 - t) * p0 + (3 * t - 2) * p1 + (-3 * t + 1) * p2 + t * p3
  return { v, d1, d2 }
}
