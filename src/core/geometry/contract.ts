/**
 * The geometry category's contract: turns a {@link TrackSpec} into drawable,
 * measurable track geometry (TRK-1 to TRK-5).
 *
 * @module core/geometry/contract
 */
import type { CoreComponent } from '@core/contract'
import type { Meters, PerMeter, Radians, Vec2 } from '@core/units'
import type { TrackElementKind, TrackSpec } from './spec'
import { FLAT_CROSS_SLOPE, type CrossSlopeProfile } from './cross-slope'

/** Position and heading at a point on the centreline. */
export interface Pose extends Vec2 {
  /** Direction of travel in radians, 0 = +x, counter-clockwise positive. */
  readonly heading: Radians
}

/** One sample along the centreline. Samples are evenly spaced in `s`. */
export interface TrackSample extends Pose {
  /** Distance from the start of the track along the centreline, in metres. */
  readonly s: Meters
  /** Signed centreline curvature, 1/m. Positive turns left. */
  readonly curvature: PerMeter
  /** Half the track width at this point, in metres. */
  readonly halfWidthM: Meters
  /** Uphill angle along the direction of travel, radians. Always 0 until 3D surfaces arrive. */
  readonly slopeRad: Radians
  /**
   * Cross-slope at every position across the width, for camber, banking and crowned
   * surfaces. Flat until 3D surfaces arrive. Read it with `crossSlopeAt` at an offset across the track.
   */
  readonly crossSlope: CrossSlopeProfile
  /** Vertical curvature, 1/m; positive is a dip (compression), negative a crest. Always 0 until 3D surfaces arrive. */
  readonly verticalCurvature: PerMeter
  /** Surface grip relative to normal, dimensionless; 1 is normal. Always 1 until surface attributes arrive. */
  readonly gripFactor: number
  /**
   * Index of the element this sample came from: an optional label for the editor (NFR-14).
   * Absent for tracks made from raw samples, such as imported tracks.
   */
  readonly elementIndex?: number
}

/** The track conditions every v1 sample carries: level, flat across, normal grip, until 3D surfaces arrive. */
export const NEUTRAL_SURFACE = { slopeRad: 0, crossSlope: FLAT_CROSS_SLOPE, verticalCurvature: 0, gripFactor: 1 } as const

/** One corner of the track. A chicane contributes two. */
export interface CornerFeature {
  /** Index of the element the corner belongs to: an optional label (NFR-14). Two corners with the same index form a chicane. */
  readonly elementIndex?: number
  /** Centreline distance where the corner starts turning, in metres. */
  readonly startS: Meters
  /** Centreline distance where the corner stops turning, in metres. */
  readonly endS: Meters
  /** Centreline distances of each apex, in metres: one for a single apex, two for a double apex. */
  readonly apexS: readonly Meters[]
  /** +1 for a left turn, -1 for a right turn. */
  readonly side: 1 | -1
}

/** Summary of one element after it is placed on the track. */
export interface ElementGeometry {
  /** Index in the track's element list. */
  readonly index: number
  /** The element's id from the spec. */
  readonly id: string
  /** The element's kind. */
  readonly kind: TrackElementKind
  /** Centreline distance where the element starts, in metres. */
  readonly startS: Meters
  /** Element length along the centreline, in metres. */
  readonly lengthM: Meters
  /** Pose at the element's start. */
  readonly start: Pose
  /** Pose at the element's end. */
  readonly end: Pose
}

/** Axis-aligned box around the whole track, edges included, in metres. */
export interface Bounds {
  /** Smallest x. */
  readonly minX: Meters
  /** Smallest y. */
  readonly minY: Meters
  /** Largest x. */
  readonly maxX: Meters
  /** Largest y. */
  readonly maxY: Meters
}

/** Everything downstream code needs to know about the track's shape. */
export interface TrackGeometry {
  /** Evenly spaced centreline samples from start to finish, both ends included. */
  readonly samples: readonly TrackSample[]
  /** Spacing between samples, in metres. */
  readonly sampleStepM: Meters
  /** Per-element summaries, in driving order, for the editor only. Empty for tracks made from raw samples (NFR-14). */
  readonly elements: readonly ElementGeometry[]
  /** Corners in driving order, used by the line generator. */
  readonly corners: readonly CornerFeature[]
  /** Total centreline length, in metres. */
  readonly totalLengthM: Meters
  /** Box around the track including its edges. */
  readonly bounds: Bounds
  /**
   * True for a closed circuit (TRK-12): the last sample is the first one again, and distances
   * wrap around the lap. Absent or false for a point-to-point track.
   */
  readonly closed?: boolean
}

/** A geometry implementation: track spec in, track geometry out. */
export type TrackGeometryBuilder = CoreComponent<TrackSpec, TrackGeometry>
