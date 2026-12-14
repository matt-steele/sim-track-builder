/**
 * The line category's contract: builds a racing line through track geometry (LINE-1, LINE-2).
 *
 * @module core/line/contract
 */
import type { CoreComponent } from '@core/contract'
import type { TrackGeometry } from '@core/geometry'
import type { Meters, PerMeter, Radians, Vec2 } from '@core/units'

/** Input to a line generator. */
export interface LineInput {
  /** The track to drive. */
  readonly geometry: TrackGeometry
  /** Closest the line's centre may come to a track edge, in metres: half the car width plus a safety gap. */
  readonly edgeMarginM: Meters
  /**
   * The user's moves of entry, apex and exit handles (LINE-3, LINE-4). Absent or empty
   * gives the default line exactly (LINE-5 reset). Edits for handles that no longer exist are ignored.
   */
  readonly edits?: Readonly<Record<string, HandleEdit>>
  /** Points the user added by tapping the line (LINE-3). The line passes through each one, like any other point. */
  readonly added?: readonly AddedPoint[]
}

/** A placement point the user added by tapping the line (LINE-3). */
export interface AddedPoint {
  /** Stable id, unique within the line, for example "u3". */
  readonly id: string
  /** Centreline distance, metres. */
  readonly trackS: Meters
  /** Offset from the centreline, metres; positive is left. Clamped to the usable width. */
  readonly offsetM: Meters
  /** What the user added it as, from the Entry / Apex / Exit chooser; absent for points added before the chooser, shown as plain added points (Matt, Dec 13). */
  readonly kind?: CornerHandleKind
}

/**
 * Where the user has moved one handle (LINE-3). Stored relative to the handle's default
 * place along the track, so the edit survives track changes before the corner.
 */
export interface HandleEdit {
  /** Distance moved along the track from the handle's default place, in metres. Positive is later. */
  readonly alongM: Meters
  /** Offset from the centreline, in metres. Positive is left. Clamped to the usable width. */
  readonly offsetM: Meters
  /** True when the user removed this default point; the line then no longer passes through it, until reset or undo (Matt, Dec 13). */
  readonly removed?: boolean
}

/** One sample along the racing line. */
export interface LinePoint extends Vec2 {
  /** Distance along the line itself from its start, in metres. */
  readonly s: Meters
  /** Centreline distance of the matching track point, in metres. */
  readonly trackS: Meters
  /** Signed offset from the centreline, in metres. Positive is left of the direction of travel. */
  readonly offsetM: Meters
  /** Direction of travel, in radians. */
  readonly heading: Radians
  /** Signed curvature of the line, 1/m. Positive turns left. */
  readonly curvature: PerMeter
}

/** The kinds of point a corner has, and the kinds the user can add (LINE-3, LINE-4). */
export type CornerHandleKind = 'entry' | 'apex' | 'exit'

/** What a handle marks on a corner (LINE-3, LINE-4); 'point' is one the user added before points had a kind. */
export type HandleKind = CornerHandleKind | 'point'

/** A draggable point that shapes the line. Placed on the track by centreline distance and offset. */
export interface LineHandle {
  /** Stable id, unique within the line, for example "c0-apex-1". */
  readonly id: string
  /** What the handle marks. */
  readonly kind: HandleKind
  /** Index of the corner feature this handle belongs to. */
  readonly cornerIndex: number
  /** Index of the complex it belongs to: corners joined by a straight shorter than two track widths share one entry and exit (LINE-3). */
  readonly complexIndex: number
  /**
   * Centreline distance of the handle, in metres. The first entry and last exit
   * may lie before 0 or past the track's end when the track starts or ends
   * mid-transition; such handles are not drawn.
   */
  readonly trackS: Meters
  /** Signed offset from the centreline, in metres. Positive is left. */
  readonly offsetM: Meters
  /** Where the default line puts this handle along the track, in metres. Edits are measured from here. */
  readonly defaultTrackS: Meters
  /** Earliest the handle may sit along the track, in metres: halfway back to the previous handle, or the track start. */
  readonly minTrackS: Meters
  /** Latest the handle may sit along the track, in metres: halfway on to the next handle, or the track end. */
  readonly maxTrackS: Meters
  /** True when the user has moved this handle. */
  readonly edited: boolean
  /** True for a point the user added, of any kind; false for the line's own entry, apex and exit points. */
  readonly added: boolean
}

/** A complete racing line. */
export interface RacingLine {
  /** Evenly spaced samples along the line, start to finish. */
  readonly points: readonly LinePoint[]
  /** Total line length, in metres. */
  readonly lengthM: Meters
  /** The handles that define the line's shape. */
  readonly handles: readonly LineHandle[]
}

/** A line implementation: track geometry in, racing line out. */
export type LineGenerator = CoreComponent<LineInput, RacingLine>
