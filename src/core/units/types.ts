/**
 * Unit aliases for the physics core. Everything inside `src/core` is SI.
 *
 * These are plain `number` aliases: they cost nothing at runtime and exist so
 * that every signature says which unit it expects. Only the rendering and UI
 * layers convert to display units (km/h, mph, ft).
 *
 * @module core/units/types
 */

/** A distance or length in metres. */
export type Meters = number

/** An angle in radians. Positive is counter-clockwise (a left turn). */
export type Radians = number

/** Curvature in 1/metres. Positive curves left, negative curves right, zero is straight. */
export type PerMeter = number

/** A speed in metres per second. */
export type MetersPerSecond = number

/** A duration in seconds. */
export type Seconds = number

/** A mass in kilograms. */
export type Kilograms = number

/** A power in watts. */
export type Watts = number

/** A point in the track plane, in metres. +x is east, +y is north. */
export interface Vec2 {
  /** East coordinate in metres. */
  readonly x: Meters
  /** North coordinate in metres. */
  readonly y: Meters
}
