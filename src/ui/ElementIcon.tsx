/**
 * Small line icons for each element kind, mirrored for right-hand corners.
 *
 * @module ui/ElementIcon
 */
import type { TrackElementSpec } from '@core/geometry'

/** SVG path for each kind, drawn left-handed in a 24×24 box. */
const PATHS: Readonly<Record<TrackElementSpec['kind'], string>> = {
  straight: 'M12 21V3',
  corner: 'M8 21V12a6 6 0 0 1 6-6h7',
  chicane: 'M7 21v-5c0-3 10-5 10-8V3',
}

/**
 * An element icon.
 *
 * @param props - The element.
 * @param props.spec - The element to draw an icon for.
 * @returns A 24×24 SVG icon.
 */
export function ElementIcon({ spec }: { spec: TrackElementSpec }) {
  // Right-hand corners and right-left chicanes are mirror images of the left-handed icon.
  const mirrored = (spec.kind === 'corner' && spec.direction === 'right') || (spec.kind === 'chicane' && spec.direction === 'right-left')
  return (
    <svg className="element-icon" viewBox="0 0 24 24" aria-hidden="true">
      <path d={PATHS[spec.kind]} transform={mirrored ? 'translate(24 0) scale(-1 1)' : undefined} />
    </svg>
  )
}
