/**
 * Placement maths for the background image layer (TRK-13).
 *
 * @module render/background-math
 */

/** Where an image sits in the world. */
export interface BackgroundPlacement {
  /** World x of the image's centre, metres. */
  readonly centreX: number
  /** World y of the image's centre, metres. */
  readonly centreY: number
  /** Turn of the image, radians, counter-clockwise. */
  readonly rotationRad: number
  /** Width on the ground, metres. */
  readonly widthM: number
  /** Height over width. */
  readonly aspect: number
  /** How solid it is drawn, 0 to 1. */
  readonly opacity: number
}

/** What the layer draws: the image and its placement. */
export interface BackgroundLayerData extends BackgroundPlacement {
  /** The image, as a data URL or any URL an SVG image accepts. */
  readonly href: string
}

/**
 * The SVG transform that puts an image's centre at its world place, turned, with its rows running downwards on screen.
 *
 * @param p - The placement.
 * @returns The transform attribute.
 */
export function backgroundTransform(p: BackgroundPlacement): string {
  // World y points up inside the view, so flip y back after turning, or the photo draws upside down.
  return `translate(${p.centreX} ${p.centreY}) rotate(${(p.rotationRad * 180) / Math.PI}) scale(1 -1)`
}
