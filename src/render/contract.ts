/**
 * The rendering category's contract (NFR-12).
 *
 * Every drawing layer is a React component that takes {@link LayerProps}.
 * Layers draw in world metres inside the track view's shared SVG transform,
 * so a layer never pans, zooms or converts units itself. Swapping a layer
 * (say, a nicer kerb style) means writing a new component with the same props.
 *
 * @module render/contract
 */
import type { ComponentType } from 'react'
import type { Vec2 } from '@core/units'

/** Props every drawing layer receives. */
export interface LayerProps<Data> {
  /** What to draw, in SI units from the physics core. */
  readonly data: Data
  /**
   * Current zoom, in screen pixels per metre. Layers divide by this to keep
   * strokes and markers a constant on-screen size while zooming.
   */
  readonly pxPerMeter: number
}

/** A drawing layer component. */
export type Layer<Data> = ComponentType<LayerProps<Data>>

/**
 * Converts between screen pixels and world metres (VIZ-9).
 *
 * Every tap, drag, hit test and on-map button goes through a projection, never
 * through a 2D transform directly, so a 3D camera can replace the top-down view in
 * v2 (VIZ-7) without touching the code that uses it. World points are on the track
 * surface; screen points are pixels from the view's top-left corner.
 */
export interface Projection {
  /** Stable name of the implementation, for example "projection/top-down". */
  readonly id: string
  /**
   * Screen position of a world point.
   *
   * @param world - Point on the track surface, metres.
   * @returns Pixels from the view's top-left corner.
   */
  toScreen(world: Vec2): Vec2
  /**
   * World point under a screen position.
   *
   * @param screen - Pixels from the view's top-left corner.
   * @returns The point on the track surface, or null when the pixel shows no ground (a 3D sky, say).
   */
  toWorld(screen: Vec2): Vec2 | null
  /**
   * On-screen size of one metre at a world point, for sizing markers and gaps.
   *
   * @param world - Point on the track surface, metres.
   * @returns Pixels per metre there; constant in the top-down view.
   */
  pxPerMeterAt(world: Vec2): number
}
