/**
 * Finds where a tap on the map lands on the track, so a tap in Line mode opens the
 * Entry / Apex / Exit chooser there (LINE-3; Matt, Dec 13).
 *
 * @module ui/line-tap
 */
import { trackAt, type TrackGeometry } from '@core/geometry'
import type { RacingLine } from '@core/line'
import { screenToTrack, trackToScreen, type Projection } from '@render'
import { LINE_EDGE_MARGIN_M, useUiStore } from '@state'

/** A tap this close to the line, in pixels, counts as a tap on it. About half a 44 px touch target. */
export const LINE_TAP_PX = 24

/** A tap this close to an existing handle, in pixels, adds nothing: the handle is there already. */
const HANDLE_CLEAR_PX = 30

/** Where on the track a tap on the line lands. */
export interface LineTapSpot {
  /** Centreline distance, metres. */
  readonly trackS: number
  /** Offset from the centreline, metres. */
  readonly offsetM: number
}

/**
 * Where a tap on the track lands: on the line when the tap is near it, otherwise right where the
 * tap is, held inside the usable width.
 *
 * @param geometry - The track.
 * @param line - The racing line, with its handles.
 * @param projection - The view's projection.
 * @param tap - The tap, pixels from the map's top-left corner.
 * @returns The spot to add a point at, or null when the tap is off the track or next to a handle.
 */
export function trackSpotAt(geometry: TrackGeometry, line: RacingLine, projection: Projection, tap: { x: number; y: number }): LineTapSpot | null {
  // Step 1: a tap near the line keeps the point on it.
  const onLine = lineSpotAt(geometry, line, projection, tap)
  if (onLine || nearHandle(geometry, line, projection, tap)) return onLine
  // Step 2: otherwise the track position under the tap, if it is on the track.
  const at = screenToTrack(projection, geometry, tap)
  if (!at || at.s < 0 || at.s > geometry.totalLengthM) return null
  const half = trackAt(geometry, at.s).halfWidthM
  if (Math.abs(at.offsetM) > half) return null
  const usable = Math.max(0, half - LINE_EDGE_MARGIN_M)
  return { trackS: at.s, offsetM: Math.max(-usable, Math.min(usable, at.offsetM)) }
}

/**
 * True when a tap is next to a handle, which already holds the line there.
 *
 * @param geometry - The track.
 * @param line - The racing line, with its handles.
 * @param projection - The view's projection.
 * @param tap - The tap, pixels from the map's top-left corner.
 * @returns Whether a handle is within {@link HANDLE_CLEAR_PX}.
 */
function nearHandle(geometry: TrackGeometry, line: RacingLine, projection: Projection, tap: { x: number; y: number }): boolean {
  // Screen distance to each handle.
  return line.handles.some((h) => {
    const at = trackToScreen(projection, geometry, { s: h.trackS, offsetM: h.offsetM })
    return Math.hypot(at.x - tap.x, at.y - tap.y) < HANDLE_CLEAR_PX
  })
}

/**
 * The track position of the line point nearest a tap, when the tap is on the line.
 *
 * @param geometry - The track.
 * @param line - The racing line, with its handles.
 * @param projection - The view's projection.
 * @param tap - The tap, pixels from the map's top-left corner.
 * @returns The spot to add a point at, or null when the tap is off the line or next to a handle.
 */
export function lineSpotAt(geometry: TrackGeometry, line: RacingLine, projection: Projection, tap: { x: number; y: number }): LineTapSpot | null {
  // Step 1: the nearest drawn line point on screen.
  let best = -1
  let bestPx = Infinity
  line.points.forEach((p, i) => {
    const at = projection.toScreen(p)
    const d = Math.hypot(at.x - tap.x, at.y - tap.y)
    if (d < bestPx) [best, bestPx] = [i, d]
  })
  const p = line.points[best]
  if (!p || bestPx > LINE_TAP_PX) return null
  // Step 2: skip taps next to a handle, which already holds the line there.
  return nearHandle(geometry, line, projection, tap) ? null : { trackS: p.trackS, offsetM: p.offsetM }
}

/**
 * A map-tap handler that opens the Entry / Apex / Exit chooser where the tap lands on the track,
 * or closes it on a tap elsewhere. Taps do nothing in Track mode, where they select elements instead.
 *
 * @param geometry - The track.
 * @param line - The racing line, or null when it is not being edited.
 * @param enabled - False ignores taps, such as in Track mode.
 * @returns The handler for the track view's taps.
 */
export function useLineTap(geometry: TrackGeometry, line: RacingLine | null, enabled: boolean) {
  // Remember the spot; the chooser adds the kind of point the user picks.
  const setLineSpot = useUiStore((s) => s.setLineSpot)
  return (screen: { x: number; y: number }, projection: Projection) => {
    if (!enabled || !line) return
    const spot = trackSpotAt(geometry, line, projection, screen)
    setLineSpot(spot ? { ...spot, x: screen.x, y: screen.y } : null)
  }
}
