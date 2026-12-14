/**
 * How far before a corner the widest arc starts turning in, and how far after it reaches the outside again (LINE-1).
 *
 * The widest arc through a constant-radius corner is the largest circle that
 * touches the outside edge on the way in, the inside edge at the apex, and the
 * outside edge on the way out. Its tangent points sit some distance before and
 * after the corner itself; that distance is the "lead".
 *
 * @module core/line/widest-arc
 */
import type { CornerFeature } from '@core/geometry'
import type { Meters, Radians } from '@core/units'

/** Turns sharper than this use this angle for the lead, so the tangent stays finite. */
const MAX_LEAD_TURN: Radians = (170 * Math.PI) / 180

/**
 * Distance the widest arc's tangent point lies outside the corner, measured along the centreline.
 *
 * @param turn - Absolute turn of the corner, radians.
 * @param radiusM - Mean centreline radius of the corner, metres.
 * @param usableHalfWidthM - Half width minus the edge margin, metres.
 * @returns The lead distance in metres (0 for a corner that does not turn).
 */
export function widestArcLead(turn: Radians, radiusM: Meters, usableHalfWidthM: Meters): Meters {
  // Step 1: a corner that does not turn needs no lead.
  const theta = Math.min(Math.abs(turn), MAX_LEAD_TURN)
  if (theta <= 0 || usableHalfWidthM <= 0) return 0
  // Step 2: the outside edge lines meet at a vertex; the widest circle tangent to both
  // must also reach the inside edge on the bisector. Solve for its radius rho.
  const c = Math.cos(theta / 2)
  const outer = radiusM + usableHalfWidthM
  const inner = radiusM - usableHalfWidthM
  const rho = (outer / c - inner) / (1 / c - 1)
  // Step 3: tangent points are rho·tan(θ/2) from the vertex; the corner starts outer·tan(θ/2) from it.
  return Math.max(0, (rho - outer) * Math.tan(theta / 2))
}

/**
 * Lead for a corner feature, using its mean radius.
 *
 * @param corner - The corner.
 * @param turn - Its absolute turn, radians.
 * @param usableHalfWidthM - Half width minus margin at the corner, metres.
 * @returns Lead distance in metres.
 */
export function cornerLead(corner: CornerFeature, turn: Radians, usableHalfWidthM: Meters): Meters {
  // Mean radius = length / turn; a non-turning corner has no lead.
  const length = corner.endS - corner.startS
  return turn > 0 ? widestArcLead(turn, length / turn, usableHalfWidthM) : 0
}
