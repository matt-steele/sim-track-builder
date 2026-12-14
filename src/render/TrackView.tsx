/**
 * The top-down track view: track surface, direction, selection and the racing line, with pan, pinch-zoom,
 * wheel-zoom, tap-to-select and fit-to-track (VIZ-1).
 *
 * @module render/TrackView
 */
import { useMemo, useRef, type PointerEvent as ReactPointerEvent, type ReactNode } from 'react'
import type { TrackGeometry } from '@core/geometry'
import type { RacingLine } from '@core/line'
import { BackgroundLayer } from './BackgroundLayer'
import type { BackgroundLayerData } from './background-math'
import type { Projection } from './contract'
import { DirectionLayer } from './DirectionLayer'
import { elementAtPoint } from './hit-test'
import { RacingLineLayer } from './RacingLineLayer'
import { ScaleBar } from './ScaleBar'
import { SelectionLayer } from './SelectionLayer'
import { TrackSurfaceLayer } from './TrackSurfaceLayer'
import type { DisplayUnits } from './units'
import { topDownProjection } from './projection'
import { usePanZoom } from './use-pan-zoom'
import { svgTransform } from './view-transform'

/** Props for the track view. */
export interface TrackViewProps {
  /** The track to draw. */
  readonly geometry: TrackGeometry
  /** The racing line to draw over the track, or nothing (LINE-1). */
  readonly line?: RacingLine
  /** A photo or plan drawn under the track, for tracing (TRK-13). */
  readonly background?: BackgroundLayerData
  /** Index of the selected element, or -1. */
  readonly selectedIndex: number
  /** Display units for the scale bar. */
  readonly units: DisplayUnits
  /** Called with an element index when the user taps it, or -1 when they tap off the track. */
  readonly onSelect: (index: number) => void
  /** Called with every tap's map position and the view's projection, for tools that place things on the map. */
  readonly onTap?: (screen: { x: number; y: number }, projection: Projection) => void
  /**
   * Extra controls drawn over the map, given the view's projection so they can follow the track (VIZ-9),
   * and a function that holds the view still while a gesture changes the track's bounds.
   */
  readonly overlay?: (projection: Projection, pinView: () => void) => ReactNode
}

/** A pointer that moves less than this between down and up counts as a tap, in pixels. */
const TAP_SLOP_PX = 8

/**
 * Wraps pan-zoom pointer handlers so a short tap also selects the element under it.
 *
 * @param base - The pan-zoom handlers.
 * @param onTap - Called with the tap's viewport position.
 * @returns Handlers with tap detection added.
 */
function useTapDetection(base: ReturnType<typeof usePanZoom>['handlers'], onTap: (x: number, y: number) => void) {
  // Remember where each pointer went down; a pointer that comes up nearby was a tap.
  const downAt = useRef(new Map<number, { x: number; y: number }>())
  return {
    onPointerDown: (e: ReactPointerEvent<SVGSVGElement>) => {
      downAt.current.set(e.pointerId, { x: e.clientX, y: e.clientY })
      base.onPointerDown(e)
    },
    onPointerMove: base.onPointerMove,
    onPointerUp: (e: ReactPointerEvent<SVGSVGElement>) => {
      const start = downAt.current.get(e.pointerId)
      const single = downAt.current.size === 1
      downAt.current.delete(e.pointerId)
      base.onPointerUp(e)
      if (start && single && Math.hypot(e.clientX - start.x, e.clientY - start.y) < TAP_SLOP_PX) {
        const rect = e.currentTarget.getBoundingClientRect()
        onTap(e.clientX - rect.left, e.clientY - rect.top)
      }
    },
  }
}

/**
 * The track view.
 *
 * @param props - See {@link TrackViewProps}.
 * @param props.geometry - The track to draw.
 * @param props.selectedIndex - Index of the selected element, or -1.
 * @param props.units - Display units for the scale bar.
 * @param props.onSelect - Called when the user taps an element or empty space.
 * @param props.onTap - Called with every tap's map position and the projection.
 * @param props.overlay - Extra controls drawn over the map.
 * @param props.background - A photo or plan drawn under the track.
 * @param props.line - The racing line to draw, if any.
 * @returns The interactive SVG view with its fit button, scale bar and any overlay.
 */
export function TrackView({ geometry, selectedIndex, units, onSelect, onTap, overlay, background, line }: TrackViewProps) {
  // Step 1: pan and zoom, fitted to the track until the user takes over.
  const svgRef = useRef<SVGSVGElement>(null)
  const { view, fit, pin, handlers, outerHandlers } = usePanZoom(svgRef, geometry.bounds)
  // Step 2: every screen-to-world conversion goes through one projection (VIZ-9); a tap selects the element under the finger.
  const projection = useMemo(() => topDownProjection(view), [view])
  const tap = useTapDetection(handlers, (x, y) => {
    const world = projection.toWorld({ x, y })
    onSelect(world ? elementAtPoint(geometry, world) : -1)
    onTap?.({ x, y }, projection)
  })
  const px = view.scale
  return (
    <div className="track-view" {...outerHandlers}>
      <svg ref={svgRef} className="track-svg" role="img" aria-label="Track map" data-testid="track-svg" {...tap} onPointerCancel={handlers.onPointerUp}>
        <g data-testid="world" transform={svgTransform(view)}>
          {background && <BackgroundLayer data={background} pxPerMeter={px} />}
          <TrackSurfaceLayer data={geometry} pxPerMeter={px} />
          <DirectionLayer data={geometry} pxPerMeter={px} />
          <SelectionLayer data={{ geometry, selectedIndex }} pxPerMeter={px} />
          {line && <RacingLineLayer data={line} pxPerMeter={px} />}
        </g>
      </svg>
      <button type="button" className="fit-button" onClick={fit} aria-label="Fit track to screen">
        ⤢
      </button>
      <ScaleBar pxPerMeter={px} units={units} />
      {overlay?.(projection, pin)}
    </div>
  )
}
