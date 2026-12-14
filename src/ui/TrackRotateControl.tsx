/**
 * The dashed box around the track with a rotate handle on its corner, shown in
 * track editor mode (TRK-18). Dragging the handle turns the whole track about the
 * box's centre; the map itself does not turn.
 *
 * @module ui/TrackRotateControl
 */
import { useRef, useState, type PointerEvent as ReactPointerEvent } from 'react'
import type { TrackGeometry } from '@core/geometry'
import type { Vec2 } from '@core/units'
import type { Projection } from '@render'
import { useScenarioStore } from '@state'
import { handleAnchor, rotationLabel, snapRotation, trackFrame } from './track-frame'

/** Distance from the box corner out to the handle's centre, pixels. */
const HANDLE_GAP_PX = 20

/** Closest the handle's centre comes to the map's edge, pixels, so it can always be grabbed. */
const EDGE_PX = 28

/** Props for the rotate control. */
export interface TrackRotateControlProps {
  /** The track. */
  readonly geometry: TrackGeometry
  /** The view's projection (VIZ-9). */
  readonly projection: Projection
  /** Holds the view still while the track turns, so the zoom does not pump. */
  readonly pinView: () => void
}

/** What a rotate drag remembers from its start. */
interface DragStart {
  /** World point the track turns about. */
  readonly pivot: Vec2
  /** Rotation when the drag began, radians. */
  readonly rotation: number
  /** Angle of the pointer about the pivot when the drag began, radians. */
  readonly angle: number
}

/**
 * Pointer position on the map, in pixels from its top-left corner.
 *
 * @param e - The pointer event on the handle.
 * @returns The local point.
 */
function mapPoint(e: ReactPointerEvent<HTMLElement>): Vec2 {
  // The handle is absolutely positioned inside the map.
  const rect = (e.currentTarget.offsetParent as HTMLElement).getBoundingClientRect()
  return { x: e.clientX - rect.left, y: e.clientY - rect.top }
}

/**
 * Angle of a screen point about a world pivot, measured in the world through the projection.
 *
 * @param projection - The projection.
 * @param pivot - World pivot, metres.
 * @param screen - Screen point, pixels.
 * @returns Radians, or null when the point shows no ground.
 */
function worldAngle(projection: Projection, pivot: Vec2, screen: Vec2): number | null {
  // Screen to world first, so the angle is right in any projection.
  const w = projection.toWorld(screen)
  return w ? Math.atan2(w.y - pivot.y, w.x - pivot.x) : null
}

/**
 * The rotate control.
 *
 * @param props - See {@link TrackRotateControlProps}.
 * @param props.geometry - The track.
 * @param props.projection - The view's projection.
 * @param props.pinView - Holds the view still while turning.
 * @returns The box outline, the handle and, while dragging, the angle.
 */
export function TrackRotateControl({ geometry, projection, pinView }: TrackRotateControlProps) {
  // Step 1: the box in screen space, and the handle just outside its top-right corner.
  const rotation = useScenarioStore((s) => s.track.rotationRad ?? 0)
  const rotateTrack = useScenarioStore((s) => s.rotateTrack)
  const drag = useRef<DragStart | null>(null)
  const [dragging, setDragging] = useState(false)
  const frame = trackFrame(geometry, rotation)
  const screen = frame.corners.map((c) => projection.toScreen(c))
  const at = handleAnchor(screen[2]!, projection.toScreen(frame.centre), HANDLE_GAP_PX)
  // Step 2: a drag turns the track by how far the pointer has swung about the centre.
  const onPointerDown = (e: ReactPointerEvent<HTMLButtonElement>) => {
    const angle = worldAngle(projection, frame.centre, mapPoint(e))
    if (angle === null) return
    try {
      e.currentTarget.setPointerCapture(e.pointerId)
    } catch {
      // Synthetic pointers (tests) cannot be captured.
    }
    pinView()
    drag.current = { pivot: frame.centre, rotation, angle }
    setDragging(true)
  }
  const onPointerMove = (e: ReactPointerEvent<HTMLButtonElement>) => {
    const start = drag.current
    const angle = start && worldAngle(projection, start.pivot, mapPoint(e))
    if (!start || angle === null || angle === undefined) return
    rotateTrack(snapRotation(start.rotation + angle - start.angle), start.pivot)
  }
  const end = () => {
    drag.current = null
    setDragging(false)
  }
  return (
    <>
      <svg className="track-frame" aria-hidden="true">
        <polygon points={screen.map((p) => `${p.x},${p.y}`).join(' ')} />
      </svg>
      <button
        type="button"
        className="map-button track-rotate"
        aria-label={`Rotate track, now ${rotationLabel(rotation)}`}
        style={{ left: `clamp(${EDGE_PX}px, ${at.x}px, calc(100% - ${EDGE_PX}px))`, top: `clamp(${EDGE_PX}px, ${at.y}px, calc(100% - ${EDGE_PX}px))` }}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={end}
        onPointerCancel={end}
      >
        <span aria-hidden="true">⟳</span>
        {dragging && <output className="track-rotate-readout">{rotationLabel(rotation)}</output>}
      </button>
    </>
  )
}
