/**
 * Converts between world points and track positions: distance along the centreline and offset across it (VIZ-9, LINE-3).
 *
 * @module core/geometry/track-position
 */
import type { Meters, Vec2 } from '@core/units'
import type { TrackGeometry } from './contract'
import { offsetPoint } from './edges'
import { trackAt } from './lookup'

/** A place on the track, in track coordinates. */
export interface TrackPosition {
  /** Distance along the centreline from the start, in metres. */
  readonly s: Meters
  /** Signed offset from the centreline, in metres. Positive is left of the direction of travel. */
  readonly offsetM: Meters
}

/** A stretch of the track to search, by centreline distance in metres. */
export interface TrackRange {
  /** Start of the stretch, metres. */
  readonly fromS: Meters
  /** End of the stretch, metres. */
  readonly toS: Meters
}

/**
 * Index of the centreline sample nearest a world point.
 *
 * @param geometry - The track.
 * @param point - World point, metres.
 * @param range - Only search this stretch; the whole track when absent.
 * @returns The sample index.
 */
function nearestSampleIndex(geometry: TrackGeometry, point: Vec2, range?: TrackRange): number {
  // Step 1: the samples to look at; a range keeps a drag on its own leg of a hairpin.
  const step = geometry.sampleStepM
  const last = geometry.samples.length - 1
  const from = range ? Math.max(0, Math.floor(range.fromS / step)) : 0
  const to = range ? Math.min(last, Math.ceil(range.toS / step)) : last
  // Step 2: a straight scan: tracks have a few thousand samples, and this runs once per pointer move.
  let best = Math.min(from, last)
  let bestD = Infinity
  for (let i = from; i <= to; i++) {
    const p = geometry.samples[i]!
    const d = (point.x - p.x) ** 2 + (point.y - p.y) ** 2
    if (d < bestD) {
      bestD = d
      best = i
    }
  }
  return best
}

/**
 * Track position of a world point: the nearest centreline distance and the signed offset from it.
 *
 * @param geometry - The track.
 * @param point - World point, metres.
 * @param range - Only consider this stretch of the track; the whole track when absent.
 * @returns Distance along the track (clamped to the track) and offset across it, metres.
 */
export function trackPositionOf(geometry: TrackGeometry, point: Vec2, range?: TrackRange): TrackPosition {
  // Step 1: start from the nearest sample.
  const near = geometry.samples[nearestSampleIndex(geometry, point, range)]!
  // Step 2: slide along the tangent by the point's forward distance, staying within one sample step either way.
  const dx = point.x - near.x
  const dy = point.y - near.y
  const along = dx * Math.cos(near.heading) + dy * Math.sin(near.heading)
  const step = geometry.sampleStepM
  const s = Math.min(geometry.totalLengthM, Math.max(0, near.s + Math.min(step, Math.max(-step, along))))
  // Step 3: measure the sideways offset from the refined centreline point along its left normal.
  const pose = trackAt(geometry, s)
  const offsetM = -(point.x - pose.x) * Math.sin(pose.heading) + (point.y - pose.y) * Math.cos(pose.heading)
  return { s, offsetM }
}

/**
 * World point of a track position, the inverse of {@link trackPositionOf} on the track.
 *
 * @param geometry - The track.
 * @param position - Distance along and offset across the track, metres.
 * @returns The world point, metres.
 */
export function worldPointOf(geometry: TrackGeometry, position: TrackPosition): Vec2 {
  // Offset the interpolated centreline pose sideways.
  return offsetPoint(trackAt(geometry, position.s), position.offsetM)
}
