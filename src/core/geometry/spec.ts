/**
 * Serializable description of a track: the sequence of elements the user builds (TRK-1 to TRK-5).
 *
 * This is the input to the geometry component and part of the saved scenario,
 * so it holds only plain data: no functions, classes or derived values.
 *
 * @module core/geometry/spec
 */
import type { Meters } from '@core/units'
import type { Pose } from './contract'

/** Which way a corner turns. */
export type TurnDirection = 'left' | 'right'

/** Single-apex or double-apex corner (TRK-4, LINE-4). */
export type ApexType = 'single' | 'multi'

/** Order of the two corners in a chicane (TRK-5). */
export type ChicaneDirection = 'left-right' | 'right-left'

/**
 * How tight a chicane is, on a smooth slider (TRK-5): 0 is open, 0.5 medium and 1 tight.
 * Tighter means more sideways offset in less distance.
 */
export type ChicaneRestriction = number

/** Fields shared by every element. */
interface ElementSpecBase {
  /** Stable id, unique within the track, used for React keys, handles and undo. */
  readonly id: string
  /** Track width in metres, 5 to 20 (TRK-2). */
  readonly widthM: Meters
}

/** A length the user can set. Corners have none: their length follows radius and degrees (TRK-3). */
export interface SettableLength {
  /**
   * Length along the centreline in metres, set by the length slider (TRK-3).
   * Leave undefined to use the dynamic default from width and attributes.
   */
  readonly lengthM?: Meters
}

/** A straight piece of track. */
export interface StraightSpec extends ElementSpecBase, SettableLength {
  /** Discriminator. */
  readonly kind: 'straight'
}

/** A single corner (TRK-4). */
export interface CornerSpec extends ElementSpecBase {
  /** Discriminator. */
  readonly kind: 'corner'
  /** Which way it turns. */
  readonly direction: TurnDirection
  /**
   * Corner speed on a smooth scale that sets the default radius:
   * 0 is a fast sweeper, 0.5 a medium corner and 1 a hairpin.
   */
  readonly tightness: number
  /** Degrees of turn, 0 to 270. */
  readonly turnDeg: number
  /**
   * How the radius changes from entry to exit, from -1 to 1.
   * -1 is fully decreasing (tightens toward the exit), 0 constant, 1 fully increasing (opens up).
   */
  readonly radiusChange: number
  /**
   * How the width changes from entry to exit, from -1 to 1.
   * -1 narrows to 70% of the set width, 0 stays constant, 1 widens to 130%.
   */
  readonly widthChange: number
  /** One apex or two. */
  readonly apexType: ApexType
}

/** Two short corners in opposite directions with two apexes (TRK-5). */
export interface ChicaneSpec extends ElementSpecBase, SettableLength {
  /** Discriminator. */
  readonly kind: 'chicane'
  /** Order of the two corners. */
  readonly direction: ChicaneDirection
  /** How tight it is, 0 open to 1 tight (0.5 medium). */
  readonly restriction: ChicaneRestriction
}

/** Any track element. */
export type TrackElementSpec = StraightSpec | CornerSpec | ChicaneSpec

/** The kind of a track element. */
export type TrackElementKind = TrackElementSpec['kind']

/** A whole track: two or more elements joined end to end (TRK-1). */
export interface TrackSpec {
  /** Elements in driving order. */
  readonly elements: readonly TrackElementSpec[]
  /**
   * Where the first element starts. Leave out for the origin, heading east. Building
   * backwards moves it so the existing elements stay where they are (PREF-6).
   * Given before {@link TrackSpec.rotationRad} is applied.
   */
  readonly start?: Pose
  /**
   * Rotation of the whole track about the world origin, radians, counter-clockwise (TRK-18).
   * It turns the track within the world, not the view, so a background photo stays put.
   * Leave out for no rotation.
   */
  readonly rotationRad?: number
  /**
   * True when the user has closed the track into a circuit (TRK-12). The geometry closes it
   * only while the last element ends within the loop tolerance (`LOOP_TOLERANCE`) of the first one's start;
   * otherwise it stays open until the ends line up again. Leave out for an open track.
   */
  readonly closed?: boolean
}
