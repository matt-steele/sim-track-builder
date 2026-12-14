/**
 * Pure maths for the track view's pan and zoom (VIZ-1).
 *
 * A view maps world metres to screen pixels: screenX = x·scale + tx and
 * screenY = -y·scale + ty (world y points up, screen y points down).
 *
 * @module render/view-transform
 */
import type { Bounds } from '@core/geometry'

/** Current pan and zoom. */
export interface ViewTransform {
  /** Screen pixels per world metre. */
  readonly scale: number
  /** Screen x of the world origin, in pixels. */
  readonly tx: number
  /** Screen y of the world origin, in pixels. */
  readonly ty: number
  /** Turn of the drawing on screen, radians, clockwise as seen; 0 or absent is north up (VIZ-1). */
  readonly rotation?: number
}

/** Size of the drawing area, in pixels. */
export interface ViewportSize {
  /** Width in pixels. */
  readonly width: number
  /** Height in pixels. */
  readonly height: number
}

/** Zoom limits, in pixels per metre. */
export const SCALE_LIMITS = { min: 0.2, max: 200 } as const

/**
 * Keeps a scale within the zoom limits.
 *
 * @param scale - Requested pixels per metre.
 * @returns The clamped scale.
 */
function clampScale(scale: number): number {
  // Stop zooming at sensible extremes.
  return Math.min(SCALE_LIMITS.max, Math.max(SCALE_LIMITS.min, scale))
}

/** Space kept free along the top of the map when fitting, in pixels: the outcomes strip and the car line under it, plus a little air. */
export const TOP_INSET_PX = 88

/** Space kept free along the top of a wide map, in pixels: the strip's height plus a little air; the car line sits beside the track. */
export const WIDE_TOP_INSET_PX = 48

/** Width over height at which a map counts as wide: a phone on its side, where the HUD fits beside a centred track. */
const WIDE_ASPECT = 1.6

/**
 * The space to keep free along the top of a map of this size.
 *
 * @param size - Viewport size in pixels.
 * @returns {@link WIDE_TOP_INSET_PX} on a wide map, otherwise {@link TOP_INSET_PX}.
 */
export function topInsetFor(size: ViewportSize): number {
  // A short, wide map would lose too much height; its track is centred well clear of the HUD's corner.
  return size.width >= WIDE_ASPECT * size.height ? WIDE_TOP_INSET_PX : TOP_INSET_PX
}

/**
 * The view that fits the whole track in the viewport with some padding.
 *
 * @param bounds - Track bounds in metres.
 * @param size - Viewport size in pixels.
 * @param paddingPx - Space to leave around the track, in pixels; wide enough for the on-map + and X buttons.
 * @param topInsetPx - Extra space kept free along the top, in pixels, for the outcomes strip and the gear (SCORE-1).
 * @returns A centred view.
 */
export function fitView(bounds: Bounds, size: ViewportSize, paddingPx = 52, topInsetPx = topInsetFor(size)): ViewTransform {
  // Step 1: the largest scale that fits both width and the height left below the top inset.
  const w = Math.max(1, bounds.maxX - bounds.minX)
  const h = Math.max(1, bounds.maxY - bounds.minY)
  const inset = Math.min(topInsetPx, Math.max(0, size.height - 2 * paddingPx - 1) / 2)
  const scale = clampScale(Math.min((size.width - 2 * paddingPx) / w, (size.height - inset - 2 * paddingPx) / h))
  // Step 2: centre the track's middle in the viewport below the inset.
  const cx = (bounds.minX + bounds.maxX) / 2
  const cy = (bounds.minY + bounds.maxY) / 2
  return { scale, tx: size.width / 2 - cx * scale, ty: (size.height + inset) / 2 + cy * scale }
}

/**
 * Zooms about a screen point, which stays put under the finger or cursor.
 *
 * @param view - Current view.
 * @param factor - Zoom multiplier; above 1 zooms in.
 * @param px - Screen x of the zoom centre.
 * @param py - Screen y of the zoom centre.
 * @returns The new view.
 */
export function zoomAt(view: ViewTransform, factor: number, px: number, py: number): ViewTransform {
  // Scale the offsets about the pivot so the world point under it does not move.
  const scale = clampScale(view.scale * factor)
  const k = scale / view.scale
  return { ...view, scale, tx: px - (px - view.tx) * k, ty: py - (py - view.ty) * k }
}

/**
 * Pans by a screen distance.
 *
 * @param view - Current view.
 * @param dx - Pixels to move right.
 * @param dy - Pixels to move down.
 * @returns The new view.
 */
export function panBy(view: ViewTransform, dx: number, dy: number): ViewTransform {
  // Moving the origin moves the whole drawing.
  return { ...view, tx: view.tx + dx, ty: view.ty + dy }
}

/**
 * SVG transform attribute that draws world metres in this view.
 *
 * @param view - The view.
 * @returns A `matrix(...)` string with the y axis flipped.
 */
export function svgTransform(view: ViewTransform): string {
  // x scales normally and y negatively so north is up, then the whole drawing turns by the view's rotation.
  const c = Math.cos(view.rotation ?? 0) * view.scale
  const n = Math.sin(view.rotation ?? 0) * view.scale
  return `matrix(${c} ${n} ${n} ${-c} ${view.tx} ${view.ty})`
}

/**
 * Turns the view about a screen point, which stays put (two-finger twist, VIZ-1).
 *
 * @param view - Current view.
 * @param angle - Turn, radians, clockwise as seen.
 * @param px - Pivot x in pixels.
 * @param py - Pivot y in pixels.
 * @returns The turned view.
 */
export function rotateAt(view: ViewTransform, angle: number, px: number, py: number): ViewTransform {
  // Turn the origin's offset from the pivot, and add the angle.
  const c = Math.cos(angle)
  const n = Math.sin(angle)
  const dx = view.tx - px
  const dy = view.ty - py
  return { ...view, tx: px + c * dx - n * dy, ty: py + n * dx + c * dy, rotation: (view.rotation ?? 0) + angle }
}
