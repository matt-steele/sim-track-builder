/**
 * Public entry point for rendering. Import from `@render` only (NFR-12).
 *
 * @module render
 */
export type { Layer, LayerProps, Projection } from './contract'
export { BackgroundLayer } from './BackgroundLayer'
export { backgroundTransform, type BackgroundLayerData, type BackgroundPlacement } from './background-math'
export { RacingLineLayer } from './RacingLineLayer'
export { TrackView, type TrackViewProps } from './TrackView'
export { isMultiPointer } from './use-pan-zoom'
export { formatLength, fromDisplayLength, lengthUnit, toDisplayLength, type DisplayUnits } from './units'
export { screenDirection, screenToTrack, topDownProjection, trackToScreen } from './projection'
