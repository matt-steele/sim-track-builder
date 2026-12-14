/**
 * Public entry point for track geometry. Import from `@core/geometry` only (NFR-12).
 *
 * @module core/geometry
 */
export type * from './spec'
export type * from './contract'
export { NEUTRAL_SURFACE } from './contract'
export { crossSlopeAt, crossSlopeUnder, FLAT_CROSS_SLOPE, isFlatCrossSlope, uniformCrossSlope, type CrossSlopeProfile } from './cross-slope'
export type { WidthPreset } from './width'
export { WIDTH_LIMITS, WIDTH_PRESETS, clampWidth, exitWidthM } from './width'
export { CHICANE_RESTRICTION, DEFAULT_TIGHTNESS, defaultCornerRadius, HAIRPIN_INSIDE_RADIUS_M, defaultLengthM, MIN_ELEMENT_LENGTH_M, MIN_STRAIGHT_LENGTH_M } from './defaults'
export { effectiveLengthM, lengthRangeM, minimumLengthM } from './limits'
export { edgePoint, offsetPoint } from './edges'
export { trackAt } from './lookup'
export { trackPositionOf, worldPointOf, type TrackPosition, type TrackRange } from './track-position'
export { clampChange, exitWidthMultiplier, MAX_TURN_DEG, MAX_WIDTH_CHANGE, smootherstep } from './shapes'
export { arcIntegratorGeometry } from './builder'
export { canClose, closeSamples, gapBetween, LOOP_TOLERANCE, loopGap, type LoopGap } from './loop'
export { rotatePose, startBefore, startForRotation, TRACK_ORIGIN } from './prepend'
export { cornersFromSamples, sampledGeometry, type RawTrack } from './from-samples'
