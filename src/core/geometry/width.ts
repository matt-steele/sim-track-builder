/**
 * Track width limits and one-tap presets (TRK-2).
 *
 * @module core/geometry/width
 */
import type { Meters } from '@core/units'
import { exitWidthMultiplier } from './shapes'
import type { TrackElementSpec } from './spec'

/** Narrowest and widest track the builder allows, in metres. */
export const WIDTH_LIMITS = { min: 5, max: 20 } as const

/** A named one-tap width. */
export interface WidthPreset {
  /** Stable id. */
  readonly id: string
  /** Display name. */
  readonly label: string
  /** Width in metres. */
  readonly widthM: Meters
}

/**
 * The width presets from TRK-2, in one list. Each title ends in "auto" or
 * "kart" so the kind of circuit is clear without splitting the list into groups.
 */
export const WIDTH_PRESETS: readonly WidthPreset[] = [
  { id: 'fia-grade-1', label: 'FIA Grade 1 (auto)', widthM: 12 },
  { id: 'club-road', label: 'Club road (auto)', widthM: 10 },
  { id: 'cik-grade-1', label: 'CIK Grade 1 (kart)', widthM: 8 },
  { id: 'outdoor-kart-club', label: 'Outdoor club (kart)', widthM: 6.5 },
  { id: 'indoor-kart', label: 'Indoor circuit (kart)', widthM: 5 },
]

/**
 * Clamps a width into the allowed range.
 *
 * @param widthM - Requested width, in metres.
 * @returns The width limited to 5 to 20 m.
 */
export function clampWidth(widthM: Meters): Meters {
  // Keep the width inside the builder's limits.
  return Math.min(WIDTH_LIMITS.max, Math.max(WIDTH_LIMITS.min, widthM))
}

/**
 * Width at the end of an element, including a corner's narrowing or widening (TRK-8).
 * A new element added after this one starts at this width.
 *
 * @param spec - The element.
 * @returns Exit width in metres, inside the 5 to 20 m limits.
 */
export function exitWidthM(spec: TrackElementSpec): Meters {
  // Only corners change width along their length; everything else ends at its set width.
  const multiplier = spec.kind === 'corner' ? exitWidthMultiplier(spec.widthChange) : 1
  return clampWidth(spec.widthM * multiplier)
}
