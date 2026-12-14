/**
 * Curvature and width shapes along one element, as functions of normalized
 * position u (0 at the element's start, 1 at its end) (TRK-4, TRK-5).
 *
 * A curvature shape only says how curvature is distributed; the element
 * table scales it so the total turn is exact.
 *
 * @module core/geometry/shapes
 */
import { degToRad, type Radians } from '@core/units'
import { chicaneLayout } from './defaults'
import type { ApexType, CornerSpec, TrackElementSpec } from './spec'

/** How curvature is spread over an element, plus the total heading change it must add up to. */
export interface CurvatureShape {
  /** Total signed heading change across the element, in radians. Positive is left. */
  readonly totalTurn: Radians
  /**
   * Relative curvature at u. For corners this is never negative and the table
   * scales it to `totalTurn`. For chicanes it is the absolute signed curvature
   * per radian of `turnScale`.
   */
  readonly weight: (u: number) => number
  /** True when `weight` already carries its own sign and must not be normalized to `totalTurn`. */
  readonly signed: boolean
  /** For signed shapes: the angle each lobe turns, in radians. */
  readonly lobeTurn: Radians
  /** For signed shapes: fraction of the length each lobe takes; the middle remainder is straight. */
  readonly lobeFraction: number
}

/** Most a single corner can turn, in degrees (TRK-4). */
export const MAX_TURN_DEG = 270

/** Largest size of a radius or width change, as a fraction either way of the constant value. */
const MAX_CHANGE = 1

/**
 * Keeps a slider value inside -1..1, treating anything that is not a number as 0 (constant).
 *
 * @param value - Raw slider value.
 * @returns The value clamped to -1..1.
 */
export function clampChange(value: number): number {
  // NaN or undefined from old data means "constant".
  if (!Number.isFinite(value)) return 0
  return Math.min(MAX_CHANGE, Math.max(-MAX_CHANGE, value))
}

/**
 * Curvature weight for a radius change (TRK-4). Averages to 1 over 0..1 for every setting.
 *
 * @param change - -1 fully decreasing (tightening), 0 constant, 1 fully increasing (opening).
 * @param u - Position through the corner, 0 to 1.
 * @returns Relative curvature, between 0.5 and 1.5.
 */
function radiusChangeWeight(change: number, u: number): number {
  // A decreasing radius means curvature grows toward the exit; an increasing one the reverse.
  // At -1 this is 0.5 + u, at 1 it is 1.5 - u, and in between it blends linearly.
  return 1 + clampChange(change) * (0.5 - u)
}

/**
 * Curvature weight for the apex type (TRK-4). A double apex has two peaks with an easing between.
 *
 * @param apexType - Single or multi.
 * @param u - Position through the corner, 0 to 1.
 * @returns Relative curvature, averaging 1 over 0..1.
 */
function apexWeight(apexType: ApexType, u: number): number {
  // Two peaks at u = 0.25 and 0.75, dipping to 0.2 at the start, middle and end.
  return apexType === 'multi' ? 1 - 0.8 * Math.cos(4 * Math.PI * u) : 1
}

/**
 * Curvature shape of a corner.
 *
 * @param spec - The corner.
 * @returns Its shape.
 */
function cornerShape(spec: CornerSpec): CurvatureShape {
  // Right turns are mirror images: the same weights with a negative total turn.
  const sign = spec.direction === 'left' ? 1 : -1
  return {
    totalTurn: sign * degToRad(Math.min(MAX_TURN_DEG, Math.max(0, spec.turnDeg))),
    weight: (u) => radiusChangeWeight(spec.radiusChange, u) * apexWeight(spec.apexType, u),
    signed: false,
    lobeTurn: 0,
    lobeFraction: 0,
  }
}

/**
 * Curvature shape of any element.
 *
 * @param spec - The element.
 * @returns Its shape. Straights have zero turn; chicanes have two opposite lobes.
 */
export function curvatureShape(spec: TrackElementSpec): CurvatureShape {
  // Straights never turn.
  if (spec.kind === 'straight') return { totalTurn: 0, weight: () => 0, signed: false, lobeTurn: 0, lobeFraction: 0 }
  if (spec.kind === 'corner') return cornerShape(spec)
  // Chicanes: the first arc turns one way, an optional straight link, then the second arc turns back. Net turn zero.
  const first = spec.direction === 'left-right' ? 1 : -1
  const { lobeTurn, lobeFraction } = chicaneLayout(spec.restriction)
  const weight = (u: number) => (u < lobeFraction ? first : u > 1 - lobeFraction ? -first : 0)
  return { totalTurn: 0, weight, signed: true, lobeTurn, lobeFraction }
}

/**
 * Smooth 0-to-1 ramp with zero slope and zero curvature at both ends (quintic smootherstep).
 *
 * @param t - Ramp position; values outside 0..1 are clamped.
 * @returns Eased value from 0 to 1.
 */
export function smootherstep(t: number): number {
  // Clamp, then apply 6t^5 - 15t^4 + 10t^3.
  const x = Math.min(1, Math.max(0, t))
  return x * x * x * (x * (x * 6 - 15) + 10)
}

/** Width change at the exit for a full narrows (-1) or widens (1) setting, as a fraction of the set width. */
export const MAX_WIDTH_CHANGE = 0.3

/**
 * Width multiplier through a corner for its width change (TRK-4).
 *
 * @param change - -1 narrows, 0 constant, 1 widens, or anything in between.
 * @param u - Position through the element, 0 to 1.
 * @returns Multiplier on the element's set width: 0.7 to 1.3 at the exit.
 */
export function widthMultiplier(change: number, u: number): number {
  // Ease from the set width at the entry to the changed width at the exit.
  return 1 + MAX_WIDTH_CHANGE * clampChange(change) * smootherstep(u)
}

/**
 * Width multiplier at a corner's exit for its width change (TRK-4, TRK-8).
 *
 * @param change - -1 narrows, 0 constant, 1 widens.
 * @returns The exit width as a multiple of the set width.
 */
export function exitWidthMultiplier(change: number): number {
  // The width profile has fully eased in by the exit.
  return widthMultiplier(change, 1)
}
