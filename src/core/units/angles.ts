/**
 * Angle helpers shared by the physics core. All angles are radians.
 *
 * @module core/units/angles
 */

/**
 * Wraps an angle into the half-open range (-π, π].
 *
 * @param angle - Any angle in radians.
 * @returns The same direction expressed in (-π, π] radians.
 */
export function wrapAngle(angle: number): number {
  // Shift into [0, 2π) using a true modulo, so negative inputs wrap correctly.
  const twoPi = 2 * Math.PI
  const shifted = (((angle + Math.PI) % twoPi) + twoPi) % twoPi
  // Shift back so the result is centred on zero.
  const wrapped = shifted - Math.PI
  // Map -π to +π so the range is half-open at the bottom.
  return wrapped === -Math.PI ? Math.PI : wrapped
}

/**
 * Converts degrees to radians.
 *
 * @param degrees - Angle in degrees.
 * @returns Angle in radians.
 */
export function degToRad(degrees: number): number {
  // One full turn is 360 degrees or 2π radians.
  return (degrees * Math.PI) / 180
}
