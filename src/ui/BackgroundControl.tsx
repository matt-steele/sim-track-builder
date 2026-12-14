/**
 * The background image's frame on the map in track editor mode (TRK-13): while the image is
 * unlocked, a move handle on its right edge, a turn handle and a scale handle on its left corners.
 * The image keeps its own place in the world, so this never moves the track (TRK-18).
 *
 * @module ui/BackgroundControl
 */
import { useRef, useState, type PointerEvent as ReactPointerEvent } from 'react'
import type { Vec2 } from '@core/units'
import { formatLength, type Projection } from '@render'
import type { SavedBackground } from '@storage'
import { useScenarioStore } from '@state'
import { backgroundCorners, movedCentre, scaledWidth, turnedRotation } from './background-frame'
import { handleAnchor } from './track-frame'

/** Distance from a frame corner out to its handle's centre, pixels. */
const HANDLE_GAP_PX = 22

/** Closest a handle's centre comes to the map's edge, pixels. */
const EDGE_PX = 28

/** What each handle does. */
type HandleMode = 'move' | 'turn' | 'scale'

/** What a drag remembers from its start. */
interface DragStart {
  /** Which handle. */
  readonly mode: HandleMode
  /** The image's placement when the drag began. */
  readonly start: SavedBackground
  /** World point under the pointer when the drag began. */
  readonly from: Vec2
}

/**
 * Pointer position on the map, in pixels from its top-left corner.
 *
 * @param e - The pointer event on a handle.
 * @returns The local point.
 */
function mapPoint(e: ReactPointerEvent<HTMLElement>): Vec2 {
  // The handles are absolutely positioned inside the map's view.
  const map = e.currentTarget.closest('.track-view') ?? e.currentTarget.offsetParent
  const rect = map?.getBoundingClientRect() ?? { left: 0, top: 0 }
  return { x: e.clientX - rect.left, y: e.clientY - rect.top }
}

/**
 * The placement change one drag step makes.
 *
 * @param drag - The drag's start.
 * @param to - World point under the pointer now.
 * @returns The fields to change.
 */
function dragPatch(drag: DragStart, to: Vec2): Partial<SavedBackground> {
  // Each handle changes one thing, measured from the drag's start so steps never pile up error.
  if (drag.mode === 'move') return movedCentre(drag.start, drag.from, to)
  if (drag.mode === 'turn') return { rotationRad: turnedRotation(drag.start, drag.from, to) }
  return { widthM: scaledWidth(drag.start, drag.from, to) }
}

/**
 * Pointer handlers shared by the three handles; one drag is one undo step.
 *
 * @param projection - The view's projection.
 * @param background - The image now.
 * @returns A handler factory per mode, and the mode being dragged.
 */
function useFrameDrag(projection: Projection, background: SavedBackground) {
  // Step 1: the drag in progress.
  const edit = useScenarioStore((s) => s.editBackground)
  const drag = useRef<DragStart | null>(null)
  const [active, setActive] = useState<HandleMode | null>(null)
  const end = () => {
    drag.current = null
    setActive(null)
  }
  // Step 2: down remembers the start; move applies the change from there.
  const handlers = (mode: HandleMode) => ({
    onPointerDown: (e: ReactPointerEvent<HTMLButtonElement>) => {
      const from = projection.toWorld(mapPoint(e))
      if (!from) return
      try {
        e.currentTarget.setPointerCapture(e.pointerId)
      } catch {
        // Synthetic pointers (tests) cannot be captured.
      }
      drag.current = { mode, start: background, from }
      setActive(mode)
    },
    onPointerMove: (e: ReactPointerEvent<HTMLButtonElement>) => {
      const to = drag.current && projection.toWorld(mapPoint(e))
      if (drag.current && to) edit(dragPatch(drag.current, to), `${mode}`)
    },
    onPointerUp: end,
    onPointerCancel: end,
  })
  return { handlers, active }
}

/**
 * The point halfway between two screen points.
 *
 * @param a - One point, pixels.
 * @param b - The other, pixels.
 * @returns The midpoint.
 */
function midpoint(a: Vec2, b: Vec2): Vec2 {
  // Average each coordinate.
  return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }
}

/**
 * Inline position for a handle, kept inside the map.
 *
 * @param at - The handle's ideal centre, pixels.
 * @returns Left and top styles.
 */
function clamped(at: Vec2) {
  // CSS clamp() needs no measuring: the map's own size is 100%.
  const c = (px: number) => `clamp(${EDGE_PX}px, ${px}px, calc(100% - ${EDGE_PX}px))`
  return { left: c(at.x), top: c(at.y) }
}

/**
 * The background frame and its handles; nothing while the image is locked, hidden or absent.
 *
 * @param props - The view's projection.
 * @param props.projection - Converts between the map and the world (VIZ-9).
 * @returns The frame and handles.
 */
export function BackgroundControl({ projection }: { projection: Projection }) {
  // Step 1: the image, and nothing to show unless it can be edited.
  const background = useScenarioStore((s) => s.background)
  const units = useScenarioStore((s) => s.units)
  const { handlers, active } = useFrameDrag(projection, background ?? ({} as SavedBackground))
  if (!background || background.locked || background.hidden) return null
  // Step 2: the frame on screen, with the move handle just outside the middle of its right edge, so it never covers the track (Matt, Dec 14), and the turn and scale handles on its top-left and bottom-left corners.
  const screen = backgroundCorners(background).map((c) => projection.toScreen(c))
  const centre = projection.toScreen({ x: background.centreX, y: background.centreY })
  const deg = ((background.rotationRad * 180) / Math.PI).toFixed(1)
  const handles: { mode: HandleMode; at: Vec2; icon: string; label: string; readout: string }[] = [
    { mode: 'move', at: handleAnchor(midpoint(screen[1]!, screen[2]!), centre, HANDLE_GAP_PX), icon: '✥', label: 'Move background image', readout: '' },
    { mode: 'turn', at: handleAnchor(screen[3]!, centre, HANDLE_GAP_PX), icon: '⟲', label: `Turn background image, now ${deg}°`, readout: `${deg}°` },
    { mode: 'scale', at: handleAnchor(screen[0]!, centre, HANDLE_GAP_PX), icon: '⤢', label: `Scale background image, now ${formatLength(background.widthM, units)} wide`, readout: formatLength(background.widthM, units) },
  ]
  return (
    <>
      <svg className="background-frame" aria-hidden="true">
        <polygon points={screen.map((p) => `${p.x},${p.y}`).join(' ')} />
      </svg>
      {handles.map((h) => (
        <button key={h.mode} type="button" className={`map-button background-handle background-${h.mode}`} aria-label={h.label} style={clamped(h.at)} {...handlers(h.mode)}>
          <span aria-hidden="true">{h.icon}</span>
          {active === h.mode && h.readout && <output className="background-readout">{h.readout}</output>}
        </button>
      ))}
    </>
  )
}
