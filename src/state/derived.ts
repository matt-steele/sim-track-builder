/**
 * Hooks that derive track geometry from the store, through the geometry contract only (NFR-12).
 *
 * @module state/derived
 */
import { useMemo } from 'react'
import { arcIntegratorGeometry, type TrackGeometry } from '@core/geometry'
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
