/**
 * Integrates one element into a fine table of poses, curvature and width.
 *
 * Heading is the integral of curvature, and position is the integral of
 * heading. Corners are normalized so their heading change is exact (a 90°
 * corner turns exactly 90°), and right turns use exactly negated angles, so a
 * mirrored corner is an exact mirror image (TRK-4).
 *
 * @module core/geometry/element-table
 */
import type { Meters } from '@core/units'
import type { Pose } from './contract'
import { effectiveLengthM } from './limits'
import { curvatureShape, widthMultiplier, type CurvatureShape } from './shapes'
import type { TrackElementSpec } from './spec'
import { clampWidth } from './width'

/** Fine-grained samples through one element, at evenly spaced u. */
export interface ElementTable {
  /** Element length along the centreline, in metres. */
  readonly lengthM: Meters
  /** Number of intervals; arrays below have `steps + 1` entries. */
  readonly steps: number
  /** East positions, metres. */
  readonly x: Float64Array
  /** North positions, metres. */
  readonly y: Float64Array
  /** Headings, radians (not wrapped, so they stay continuous). */
  readonly heading: Float64Array
  /** Signed curvature, 1/m. */
  readonly curvature: Float64Array
  /** Half track width, metres. */
  readonly halfWidth: Float64Array
}

/** A narrowing or widening profile never completes in less than this distance, in metres. */
const PROFILE_MIN_M = 10

/** Target spacing of the fine table, in metres. */
const FINE_STEP_M = 0.02

/**
 * Fills headings and curvature for a corner or straight, normalized to the exact total turn.
 *
 * @param shape - The element's curvature shape (unsigned).
 * @param table - Table to fill; `heading[0]` must already hold the start heading.
 */
function fillNormalizedTurn(shape: CurvatureShape, table: ElementTable): void {
  // Step 1: cumulative weight using the midpoint of each interval.
  const { steps, lengthM, heading, curvature } = table
  const cumulative = new Float64Array(steps + 1)
  for (let i = 0; i < steps; i++) cumulative[i + 1] = cumulative[i]! + shape.weight((i + 0.5) / steps)
  const total = cumulative[steps]!
  // Step 2: scale so the final heading change equals totalTurn exactly.
  const start = heading[0]!
  for (let i = 0; i <= steps; i++) {
    const fraction = total > 0 ? cumulative[i]! / total : 0
    heading[i] = start + shape.totalTurn * fraction
    curvature[i] = total > 0 ? (shape.totalTurn * shape.weight(i / steps) * steps) / (lengthM * total) : 0
  }
}

/**
 * Fills headings and curvature for a chicane: two equal, opposite arcs with an
 * optional straight link between them, net turn exactly zero.
 *
 * @param shape - The chicane's signed shape.
 * @param table - Table to fill; `heading[0]` must already hold the start heading.
 */
function fillChicaneTurn(shape: CurvatureShape, table: ElementTable): void {
  // Step 1: each arc turns lobeTurn over lobeFraction of the length.
  const { steps, lengthM, heading, curvature } = table
  const start = heading[0]!
  const first = shape.weight(0)
  const a = shape.lobeFraction
  const lobeCurvature = shape.lobeTurn / (a * lengthM)
  for (let i = 0; i <= steps; i++) {
    const u = i / steps
    // Step 2: heading rises through the first arc, holds through the link, then falls back to the start heading at u = 1.
    const progress = Math.min(u / a, 1, (1 - u) / a)
    heading[i] = start + first * shape.lobeTurn * progress
    curvature[i] = shape.weight(u) * lobeCurvature
  }
}

/**
 * Integrates heading into positions with the midpoint heading of each interval.
 *
 * @param table - Table whose headings are filled and whose first position is set.
 */
function fillPositions(table: ElementTable): void {
  // Each interval moves ds along the average of its two headings (exact for arcs up to a tiny chord error).
  const { steps, lengthM, x, y, heading } = table
  const ds = lengthM / steps
  for (let i = 0; i < steps; i++) {
    const mid = 0.5 * (heading[i]! + heading[i + 1]!)
    x[i + 1] = x[i]! + ds * Math.cos(mid)
    y[i + 1] = y[i]! + ds * Math.sin(mid)
  }
}

/**
 * Fills the element's own half widths (its set width and width profile).
 * Joins between elements of different widths are blended afterwards across
 * the whole track by `blendWidthJoins`.
 *
 * @param spec - The element.
 * @param table - Table to fill.
 */
function fillWidths(spec: TrackElementSpec, table: ElementTable): void {
  // Step 1: only corners have a width profile; everything else keeps its set width.
  const { steps, lengthM, halfWidth } = table
  const change = spec.kind === 'corner' ? spec.widthChange : 0
  // Step 2: the profile runs over at least PROFILE_MIN_M, so a very short corner cannot
  // pinch the track abruptly; any unfinished change is faded by the join blend.
  const span = Math.max(lengthM, PROFILE_MIN_M)
  for (let i = 0; i <= steps; i++) {
    const u = ((i / steps) * lengthM) / span
    halfWidth[i] = clampWidth(spec.widthM * widthMultiplier(change, u)) / 2
  }
}

/**
 * Builds the fine table for one element.
 *
 * @param spec - The element.
 * @param start - Pose where the element starts (the previous element's end).
 * @returns The filled table.
 */
export function buildElementTable(spec: TrackElementSpec, start: Pose): ElementTable {
  // Step 1: size the table from the element's length.
  const lengthM = effectiveLengthM(spec)
  const steps = Math.max(200, Math.ceil(lengthM / FINE_STEP_M))
  const make = () => new Float64Array(steps + 1)
  const table: ElementTable = { lengthM, steps, x: make(), y: make(), heading: make(), curvature: make(), halfWidth: make() }
  // Step 2: seed the start pose.
  table.x[0] = start.x
  table.y[0] = start.y
  table.heading[0] = start.heading
  // Step 3: headings and curvature, then positions, then widths.
  const shape = curvatureShape(spec)
  if (shape.signed) fillChicaneTurn(shape, table)
  else fillNormalizedTurn(shape, table)
  fillPositions(table)
  fillWidths(spec, table)
  return table
}
