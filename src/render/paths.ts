/**
 * Builds SVG path strings from points in world metres.
 *
 * @module render/paths
 */
import { edgePoint, offsetPoint, trackAt, type TrackGeometry, type TrackSample } from '@core/geometry'
import type { Meters, Vec2 } from '@core/units'

/** A stretch of track by centreline distance. */
export interface SRange {
  /** Start distance, metres. */
  readonly fromS: Meters
  /** End distance, metres. */
  readonly toS: Meters
}

/**
 * SVG path through a list of points.
 *
 * @param points - Points in metres.
 * @param closed - True to close the shape.
 * @returns An SVG `d` attribute.
 */
export function polylinePath(points: readonly Vec2[], closed = false): string {
  // Two decimals (1 cm) is plenty and keeps the DOM small.
  const parts = points.map((p, i) => `${i === 0 ? 'M' : 'L'}${p.x.toFixed(2)} ${p.y.toFixed(2)}`)
  return parts.join('') + (closed ? 'Z' : '')
}

/**
 * Samples whose centreline distance lies in a range.
 *
 * @param geometry - The track.
 * @param fromS - Start distance, metres.
 * @param toS - End distance, metres.
 * @returns Samples in the range, plus exact samples at both ends.
 */
export function samplesBetween(geometry: TrackGeometry, fromS: Meters, toS: Meters): TrackSample[] {
  // Exact ends, with the evenly spaced samples in between.
  const inside = geometry.samples.filter((p) => p.s > fromS && p.s < toS)
  return [trackAt(geometry, fromS), ...inside, trackAt(geometry, toS)]
}

/**
 * Closed outline of the track surface between two distances.
 *
 * @param geometry - The track.
 * @param fromS - Start distance, metres.
 * @param toS - End distance, metres.
 * @returns An SVG path: up the left edge and back down the right edge.
 */
export function surfacePath(geometry: TrackGeometry, fromS: Meters, toS: Meters): string {
  // Left edge forwards, right edge backwards, then close.
  const samples = samplesBetween(geometry, fromS, toS)
  const left = samples.map((p) => edgePoint(p, 1))
  const right = samples.map((p) => edgePoint(p, -1)).reverse()
  return polylinePath([...left, ...right], true)
}

/**
 * One track edge between two distances, pulled in from the edge by an inset.
 *
 * @param geometry - The track.
 * @param side - +1 for the left edge, -1 for the right edge.
 * @param range - Start and end distances, metres.
 * @param insetM - Distance inside the edge, metres; negative values move outside it (kerbs sit just outside).
 * @returns An SVG path.
 */
export function edgePath(geometry: TrackGeometry, side: 1 | -1, range: SRange, insetM = 0): string {
  // Offset each sample to the edge, less the inset.
  const points = samplesBetween(geometry, range.fromS, range.toS).map((p) => offsetPoint(p, side * (p.halfWidthM - insetM)))
  return polylinePath(points)
}

/**
 * A straight line across the track at a distance, from edge to edge.
 *
 * @param geometry - The track.
 * @param s - Distance, metres.
 * @returns Its two end points.
 */
export function crossLine(geometry: TrackGeometry, s: Meters): [Vec2, Vec2] {
  // Left and right edge points at the same distance.
  const p = trackAt(geometry, s)
  return [edgePoint(p, 1), edgePoint(p, -1)]
}
