/**
 * Draws a photo or plan behind the track for tracing (TRK-13). The image has its own
 * place in the world, so it pans and zooms with the map but never turns with the track.
 *
 * @module render/BackgroundLayer
 */
import { backgroundTransform, type BackgroundLayerData } from './background-math'
import type { LayerProps } from './contract'

/**
 * The background layer.
 *
 * @param props - Layer props; `data` is the image and its placement.
 * @param props.data - The image and its placement.
 * @returns The image, centred on its place.
 */
export function BackgroundLayer({ data }: LayerProps<BackgroundLayerData>) {
  // The image box is centred on the origin, then moved and turned into place.
  const h = data.widthM * data.aspect
  return (
    <g data-testid="background-image" transform={backgroundTransform(data)} opacity={data.opacity} pointerEvents="none">
      <image href={data.href} x={-data.widthM / 2} y={-h / 2} width={data.widthM} height={h} preserveAspectRatio="none" />
    </g>
  )
}
