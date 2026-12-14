/**
 * Lets the user drag a marker or point card by its header to anywhere on the map, where it stays
 * (LINE-3; Matt, Dec 13). The card's shift from its usual place is kept in the view store,
 * so the next card opens where the user left the last one.
 *
 * @module ui/card-drag
 */
import { useLayoutEffect, useRef, type CSSProperties, type PointerEvent as ReactPointerEvent, type RefObject } from 'react'
import { useUiStore, type CardOffset } from '@state'

/** A box on screen, pixels. */
export interface ScreenBox {
  /** Left edge. */
  readonly left: number
  /** Top edge. */
  readonly top: number
  /** Width. */
  readonly width: number
  /** Height. */
  readonly height: number
}

/**
 * Keeps a shifted card wholly inside its bounds; a card bigger than its bounds keeps its top-left corner in.
 *
 * @param want - The shift the user is asking for, pixels.
 * @param card - Where the card is on screen now.
 * @param now - The shift it has now, pixels.
 * @param bounds - Where it must stay.
 * @returns The nearest shift that keeps it inside.
 */
export function clampOffset(want: CardOffset, card: ScreenBox, now: CardOffset, bounds: ScreenBox): CardOffset {
  // Step 1: where the card would sit with no shift at all.
  const homeX = card.left - now.x
  const homeY = card.top - now.y
  // Step 2: clamp each axis, the far edge first so the near edge wins on a small screen.
  const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v))
  return {
    x: clamp(want.x, bounds.left - homeX, Math.max(bounds.left - homeX, bounds.left + bounds.width - card.width - homeX)),
    y: clamp(want.y, bounds.top - homeY, Math.max(bounds.top - homeY, bounds.top + bounds.height - card.height - homeY)),
  }
}

/** What a draggable card spreads onto itself and its header. */
export interface CardDrag {
  /** Goes on the card. */
  readonly ref: RefObject<HTMLDivElement | null>
  /** The card's shift, for its style. */
  readonly style: CSSProperties
  /** Pointer handlers for the header the user drags it by. */
  readonly handle: {
    /** Starts a drag unless the pointer is on a button. */
    readonly onPointerDown: (e: ReactPointerEvent<HTMLElement>) => void
    /** Moves the card. */
    readonly onPointerMove: (e: ReactPointerEvent<HTMLElement>) => void
    /** Ends the drag. */
    readonly onPointerUp: () => void
    /** Ends the drag when the browser cancels it. */
    readonly onPointerCancel: () => void
  }
}

/**
 * Where the card is and where it must stay: inside the element it is drawn over.
 *
 * @param card - The card element.
 * @returns Both boxes, or null before the card is on screen.
 */
function boxes(card: HTMLElement | null): { card: ScreenBox; bounds: ScreenBox } | null {
  // The map's overlay is the card's offset parent; without one, the window bounds it.
  if (!card) return null
  const parent = card.offsetParent?.getBoundingClientRect() ?? { left: 0, top: 0, width: window.innerWidth, height: window.innerHeight }
  return { card: card.getBoundingClientRect(), bounds: parent }
}

/**
 * Makes a card draggable by its header.
 *
 * @returns The card's ref and style, and the header's handlers.
 */
export function useCardDrag(): CardDrag {
  // Step 1: the kept shift, and the drag under way: where the pointer and the card started.
  const offset = useUiStore((s) => s.cardOffset)
  const setOffset = useUiStore((s) => s.setCardOffset)
  const ref = useRef<HTMLDivElement>(null)
  const drag = useRef<{ id: number; x: number; y: number; from: CardOffset } | null>(null)
  // Step 2: a card opened on a smaller screen than it was left on is pulled back inside.
  useLayoutEffect(() => {
    const b = boxes(ref.current)
    const kept = useUiStore.getState().cardOffset
    if (!b) return
    const fit = clampOffset(kept, b.card, kept, b.bounds)
    if (fit.x !== kept.x || fit.y !== kept.y) setOffset(fit)
  }, [setOffset])
  // Step 3: the header's handlers; a press on its buttons stays a press.
  const onPointerDown = (e: ReactPointerEvent<HTMLElement>) => {
    if ((e.target as HTMLElement).closest('button')) return
    e.preventDefault()
    try {
      e.currentTarget.setPointerCapture(e.pointerId)
    } catch {
      // Synthetic pointers cannot be captured; the drag still works while the pointer stays on the header.
    }
    drag.current = { id: e.pointerId, x: e.clientX, y: e.clientY, from: offset }
  }
  const onPointerMove = (e: ReactPointerEvent<HTMLElement>) => {
    const d = drag.current
    const b = boxes(ref.current)
    if (!d || d.id !== e.pointerId || !b) return
    const want = { x: d.from.x + e.clientX - d.x, y: d.from.y + e.clientY - d.y }
    setOffset(clampOffset(want, b.card, useUiStore.getState().cardOffset, b.bounds))
  }
  const end = () => void (drag.current = null)
  const style = { transform: `translate(${offset.x}px, ${offset.y}px)` }
  return { ref, style, handle: { onPointerDown, onPointerMove, onPointerUp: end, onPointerCancel: end } }
}
