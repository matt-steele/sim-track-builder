/**
 * The racing line as the AI line of an AC1 track wants it, for Formula Libre: points spaced along the line, each with
 * its distance along the line and its distance to the left and right track edges. This is what
 * `ai/fast_lane.ai` holds per point (see notes/ac1-format-notes.md in the project files), so the
 * AC1 export can write the file straight from it.
 *
 * Coordinates stay in the track's own 2D frame here (x, y in metres, flat). The exporter maps
 * them into the AC1 format's Y-up world when it writes the file.
 *
 * @module core/line/ai-line
 */
import { trackAt, type TrackGeometry } from '@core/geometry'
import type { Meters } from '@core/units'
import type { RacingLine } from './contract'

/** Spacing of AI line points, in metres. Mugello's fast lane averages about 1.54 m (5,196 m over 3,374 points). */
export const AI_POINT_STEP_M = 1.5

/** One point of the AI line. */
export interface AiLinePoint {
  /** World x, metres. */
  readonly x: Meters
  /** World y (z once exported to AC1), metres. */
  readonly y: Meters
  /** Distance along the racing line from its start, metres. */
  readonly s: Meters
  /** Distance from the point to the left track edge, metres; never negative. */
  readonly leftEdgeM: Meters
  /** Distance from the point to the right track edge, metres; never negative. */
  readonly rightEdgeM: Meters
}

/** The AI line for one track. */
export interface AiLine {
  /** Points in driving order, about {@link AI_POINT_STEP_M} apart. A circuit's last point is not repeated. */
  readonly points: readonly AiLinePoint[]
  /** Length of the racing line, metres. */
  readonly lengthM: Meters
}

/**
 * Picks the racing line's samples at roughly even spacing, always keeping the first and (on an open track) the last.
 *
 * @param line - The racing line, sampled finely.
 * @param stepM - Wanted spacing, metres.
 * @param closed - True for a circuit, whose last sample repeats its first and is dropped.
 * @returns Indices into the line's points, in order.
 */
function pickIndices(line: RacingLine, stepM: Meters, closed: boolean): number[] {
  // Step 1: walk the samples and keep one each time the distance passes the next step.
  const picked: number[] = []
  let next = 0
  line.points.forEach((p, i) => {
    if (p.s + 1e-9 < next) return
    picked.push(i)
    next = p.s + stepM
  })
  // Step 2: an open line keeps its very end; a circuit drops a pick that sits on the start again.
  const last = line.points.length - 1
  if (closed) return picked.filter((i) => i === 0 || line.lengthM - line.points[i]!.s > stepM / 2)
  if (picked.at(-1) !== last && last > 0) picked.push(last)
  return picked
}

/**
 * Builds the AI line from a racing line.
 *
 * @param geometry - The track the line runs on, for its widths.
 * @param line - The racing line.
 * @param stepM - Spacing of the points, metres; defaults to {@link AI_POINT_STEP_M}.
 * @returns The AI line's points and length.
 */
export function aiLineOf(geometry: TrackGeometry, line: RacingLine, stepM: Meters = AI_POINT_STEP_M): AiLine {
  // Step 1: choose which line samples become AI points.
  const indices = pickIndices(line, stepM, geometry.closed === true)
  // Step 2: the edges sit half a track width either side of the centreline; the line's offset is positive to the left.
  const points = indices.map((i) => {
    const p = line.points[i]!
    const half = trackAt(geometry, p.trackS).halfWidthM
    return { x: p.x, y: p.y, s: p.s, leftEdgeM: Math.max(0, half - p.offsetM), rightEdgeM: Math.max(0, half + p.offsetM) }
  })
  return { points, lengthM: line.lengthM }
}
