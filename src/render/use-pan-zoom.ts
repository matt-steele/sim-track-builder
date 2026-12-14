/**
 * React hook that owns the track view's pan and zoom (VIZ-1).
 *
 * @module render/use-pan-zoom
 */
import { useCallback, useEffect, useMemo, useRef, useState, type PointerEvent as ReactPointerEvent, type RefObject } from 'react'
import type { Bounds } from '@core/geometry'
import { applyPointerMove, type PointerPoint } from './gesture'
import { fitView, zoomAt, type ViewTransform, type ViewportSize } from './view-transform'

/** What the hook gives the view. */
export interface PanZoom {
  /** Current view. */
  readonly view: ViewTransform
  /** Viewport size in pixels. */
  readonly size: ViewportSize
  /** Fits the whole track on screen and resumes auto-fitting. */
  readonly fit: () => void
  /** Stops auto-fitting and holds the view where it is, for gestures that change the track's bounds (TRK-18). */
  readonly pin: () => void
  /**
   * Capture-phase handlers for the element around the SVG and its on-map controls: a finger
   * that lands on a control (a line handle, say) still joins a pinch or twist with a finger on the map.
   */
  readonly outerHandlers: {
    /** Starts tracking a pointer that went down on a control. */
    readonly onPointerDownCapture: (e: ReactPointerEvent<HTMLElement>) => void
    /** Pinches or twists with a control's pointer once two pointers are down. */
    readonly onPointerMoveCapture: (e: ReactPointerEvent<HTMLElement>) => void
    /** Stops tracking a control's pointer. */
    readonly onPointerUpCapture: (e: ReactPointerEvent<HTMLElement>) => void
    /** Stops tracking a control's pointer when the browser cancels it. */
    readonly onPointerCancelCapture: (e: ReactPointerEvent<HTMLElement>) => void
  }
  /** Pointer handlers to spread onto the SVG element. */
  readonly handlers: {
    /** Starts tracking a pointer. */
    readonly onPointerDown: (e: ReactPointerEvent<SVGSVGElement>) => void
    /** Pans or pinches. */
    readonly onPointerMove: (e: ReactPointerEvent<SVGSVGElement>) => void
    /** Stops tracking a pointer. */
    readonly onPointerUp: (e: ReactPointerEvent<SVGSVGElement>) => void
  }
}

/**
 * Zoom factor per pixel of wheel or trackpad scroll: the view zooms by WHEEL_ZOOM ** -deltaY.
 * Tripled in sensitivity on Matt's request (Dec 13): 1.0015³ ≈ 1.0045, so a typical
 * 100 px wheel notch zooms by about 1.57× instead of 1.16×. Pinch stays 1:1 with the fingers.
 */
export const WHEEL_ZOOM = 1.0015 ** 3

/**
 * Tracks the element's size with a ResizeObserver.
 *
 * @param ref - The element to measure.
 * @returns Its current size in pixels.
 */
function useViewportSize(ref: RefObject<SVGSVGElement | null>): ViewportSize {
  // Start with a nominal size, then follow the real one.
  const [size, setSize] = useState<ViewportSize>({ width: 800, height: 600 })
  useEffect(() => {
    const el = ref.current
    if (!el) return
    const observer = new ResizeObserver(([entry]) => {
      if (entry) setSize({ width: entry.contentRect.width, height: entry.contentRect.height })
    })
    observer.observe(el)
    return () => observer.disconnect()
  }, [ref])
  return size
}

/**
 * Pointer position relative to the SVG's top-left corner.
 *
 * @param e - A pointer or wheel event.
 * @param el - The SVG element.
 * @returns The local point.
 */
function localPoint(e: { clientX: number; clientY: number }, el: Element): PointerPoint {
  // Subtract the element's on-screen offset.
  const rect = el.getBoundingClientRect()
  return { x: e.clientX - rect.left, y: e.clientY - rect.top }
}

/**
 * Pan, pinch-zoom, wheel-zoom and fit-to-track for an SVG view.
 *
 * @param ref - The SVG element.
 * @param bounds - Track bounds, used for fitting. The view follows them until the user pans or zooms.
 * @returns The view and its handlers.
 */
export function usePanZoom(ref: RefObject<SVGSVGElement | null>, bounds: Bounds): PanZoom {
  // Step 1: until the user pans or zooms, the view is simply "fit the track" (manual is null).
  const size = useViewportSize(ref)
  const [manual, setManual] = useState<ViewTransform | null>(null)
  const fitted = useMemo(() => fitView(bounds, size), [bounds, size])
  const view = manual ?? fitted
  // Step 2: every user move starts from the view currently on screen.
  const update = useCallback((change: (v: ViewTransform) => ViewTransform) => setManual((m) => finiteOr(change(m ?? fitted), m)), [fitted])
  const fit = useCallback(() => setManual(null), [])
  const pin = useCallback(() => setManual((m) => m ?? fitted), [fitted])
  const pointers = useRef(new Map<number, PointerPoint>())
  const foreign = useRef(new Set<number>())
  useLiftAnywhere(pointers, foreign)
  // Step 3: wheel zoom about the cursor (a native listener, so it can stop the page scrolling).
  useEffect(() => {
    const el = ref.current
    if (!el) return
    const onWheel = (e: WheelEvent) => {
      e.preventDefault()
      const p = localPoint(e, el)
      update((v) => zoomAt(v, WHEEL_ZOOM ** -e.deltaY, p.x, p.y))
    }
    el.addEventListener('wheel', onWheel, { passive: false })
    return () => el.removeEventListener('wheel', onWheel)
  }, [ref, update])
  return { view, size, fit, pin, handlers: usePointerHandlers(pointers, update), outerHandlers: useOuterHandlers(ref, { pointers, foreign }, update) }
}

/**
 * A view with every number finite, or the fallback, so a bad step never leaves the map stuck.
 *
 * @param next - The proposed view.
 * @param fallback - The view to keep instead.
 * @returns The proposed view if it is sound.
 */
function finiteOr(next: ViewTransform, fallback: ViewTransform | null): ViewTransform | null {
  // Scale, offsets and rotation must all be real numbers, and the scale above zero.
  const sound = [next.scale, next.tx, next.ty, next.rotation ?? 0].every(Number.isFinite) && next.scale > 0
  return sound ? next : fallback
}

/** Ids of the pointers down anywhere on the map, its controls included: more than one means a pinch or twist. */
const downIds = new Set<number>()

/**
 * True while two or more fingers are on the map, so a control such as a line handle can
 * let go and leave the gesture to the view.
 *
 * @returns Whether a multi-finger gesture is under way.
 */
export const isMultiPointer = (): boolean => downIds.size > 1

/** The pointers a gesture tracks: positions by id, and which of them landed on an on-map control. */
interface Tracked {
  /** Positions of the pointers in the gesture, by id. */
  readonly pointers: RefObject<Map<number, PointerPoint>>
  /** Ids of the pointers that went down on a control rather than the SVG. */
  readonly foreign: RefObject<Set<number>>
}

/**
 * Forgets a pointer wherever it lifts or is cancelled, even off the map or on a control that
 * swallowed the event, so a lost "up" can never leave a ghost finger in the gesture.
 *
 * @param pointers - Shared map of active pointers.
 * @param foreign - Ids of pointers that landed on a control.
 */
function useLiftAnywhere(pointers: Tracked['pointers'], foreign: Tracked['foreign']) {
  // Window listeners in the capture phase run before any handler can stop the event.
  useEffect(() => {
    const forget = (e: PointerEvent) => {
      downIds.delete(e.pointerId)
      pointers.current.delete(e.pointerId)
      foreign.current.delete(e.pointerId)
    }
    window.addEventListener('pointerup', forget, true)
    window.addEventListener('pointercancel', forget, true)
    return () => {
      window.removeEventListener('pointerup', forget, true)
      window.removeEventListener('pointercancel', forget, true)
    }
  }, [pointers, foreign])
}

/**
 * Capture-phase handlers that let a pointer on an on-map control join a two-finger gesture.
 * Pointers that land on the SVG itself are left to its own handlers.
 *
 * @param ref - The SVG element.
 * @param tracked - The gesture's pointers and which of them are on controls.
 * @param update - Applies a change to the view on screen.
 * @returns The capture-phase handlers.
 */
function useOuterHandlers(ref: RefObject<SVGSVGElement | null>, tracked: Tracked, update: (change: (v: ViewTransform) => ViewTransform) => void): PanZoom['outerHandlers'] {
  // Step 1: a primary pointer starts a fresh gesture, so anything left over is dropped first.
  const { pointers, foreign } = tracked
  const onPointerDownCapture = (e: ReactPointerEvent<HTMLElement>) => {
    if (e.isPrimary) [downIds, pointers.current, foreign.current].forEach((c) => c.clear())
    downIds.add(e.pointerId)
    // A control's pointer is one whose target is outside the SVG.
    if (!ref.current || ref.current.contains(e.target as Node)) return
    foreign.current.add(e.pointerId)
    pointers.current.set(e.pointerId, localPoint(e, ref.current))
  }
  // Step 2: a control's pointer moves the view only as part of a two-finger gesture.
  const onPointerMoveCapture = (e: ReactPointerEvent<HTMLElement>) => {
    const map = pointers.current
    if (!ref.current || !foreign.current.has(e.pointerId)) return
    const before = [...map.values()]
    map.set(e.pointerId, localPoint(e, ref.current))
    if (map.size >= 2) update((v) => applyPointerMove(v, before, [...map.values()]))
  }
  // Step 3: forget it when it lifts.
  const onPointerUpCapture = (e: ReactPointerEvent<HTMLElement>) => {
    downIds.delete(e.pointerId)
    if (foreign.current.delete(e.pointerId)) pointers.current.delete(e.pointerId)
  }
  return { onPointerDownCapture, onPointerMoveCapture, onPointerUpCapture, onPointerCancelCapture: onPointerUpCapture }
}

/**
 * Pointer handlers for pan (one pointer) and pinch (two pointers).
 *
 * @param pointers - Shared map of active pointers.
 * @param update - Applies a change to the view on screen.
 * @returns The three handlers.
 */
function usePointerHandlers(
  pointers: RefObject<Map<number, PointerPoint>>,
  update: (change: (v: ViewTransform) => ViewTransform) => void,
): PanZoom['handlers'] {
  // Down: remember the pointer and capture it so moves outside the view still count.
  const onPointerDown = useCallback((e: ReactPointerEvent<SVGSVGElement>) => {
    try {
      e.currentTarget.setPointerCapture(e.pointerId)
    } catch {
      // Synthetic pointers (tests, some pens) cannot be captured; panning still works without it.
    }
    pointers.current.set(e.pointerId, localPoint(e, e.currentTarget))
  }, [pointers])
  // Move: compare all active pointers before and after this one moved.
  const onPointerMove = useCallback((e: ReactPointerEvent<SVGSVGElement>) => {
    const map = pointers.current
    if (!map.has(e.pointerId)) return
    const before = [...map.values()]
    map.set(e.pointerId, localPoint(e, e.currentTarget))
    const after = [...map.values()]
    update((v) => applyPointerMove(v, before, after))
  }, [pointers, update])
  // Up or cancel: forget the pointer.
  const onPointerUp = useCallback((e: ReactPointerEvent<SVGSVGElement>) => {
    pointers.current.delete(e.pointerId)
  }, [pointers])
  return { onPointerDown, onPointerMove, onPointerUp }
}
