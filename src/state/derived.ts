/**
 * Hooks that derive track geometry and the racing line from the store, through the core contracts only (NFR-12).
 *
 * @module state/derived
 */
import { useMemo } from 'react'
import { arcIntegratorGeometry, type TrackGeometry } from '@core/geometry'
import { widestArcLine, type RacingLine } from '@core/line'
import { useScenarioStore } from './scenario-store'

/**
 * Track geometry for the current track, recomputed only when the track changes.
 *
 * @returns The geometry.
 */
export function useTrackGeometry(): TrackGeometry {
  // The builder is pure, so the result only changes with the track.
  const track = useScenarioStore((s) => s.track)
  return useMemo(() => arcIntegratorGeometry.compute(track), [track])
}

/**
 * How far the line's centre stays from each track edge, metres: half a typical GT car's width (about 1.9 m) plus a small gap.
 * The simulator took this from its chosen car; the track builder has no car, so it uses one fixed margin.
 */
export const LINE_EDGE_MARGIN_M = 1.05

/**
 * The racing line for the current track: the default widest-arc line (LINE-1) bent through
 * any points the user has moved or added (LINE-3); the path solver finds the line through them.
 *
 * @param geometry - Geometry from {@link useTrackGeometry}.
 * @param enabled - False skips the work and gives null, such as while building the track in Track mode.
 * @returns The racing line, or null when not enabled.
 */
export function useRacingLine(geometry: TrackGeometry, enabled = true): RacingLine | null {
  // The generator is pure, so the line only changes with the track or the user's points.
  const edits = useScenarioStore((s) => s.lineEdits)
  const added = useScenarioStore((s) => s.addedPoints)
  return useMemo(() => (enabled ? widestArcLine.compute({ geometry, edgeMarginM: LINE_EDGE_MARGIN_M, edits, added }) : null), [geometry, edits, added, enabled])
}
