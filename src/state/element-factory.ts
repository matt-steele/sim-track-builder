/**
 * Creates new track elements with friendly defaults, and switches an element's type
 * while remembering its other types' settings (TRK-1).
 *
 * @module state/element-factory
 */
import { CHICANE_RESTRICTION, DEFAULT_TIGHTNESS, type TrackElementKind, type TrackElementSpec } from '@core/geometry'

/**
 * Makes a new element of a kind.
 *
 * @param kind - Straight, corner or chicane.
 * @param id - Unique id for the element.
 * @param widthM - Track width in metres, usually the exit width of the element before it (TRK-8).
 * @returns The new element, with its length left dynamic (TRK-3).
 */
export function createElement(kind: TrackElementKind, id: string, widthM: number): TrackElementSpec {
  // Corners start as a medium 120° right-hander; chicanes as a medium left-right.
  if (kind === 'corner') {
    return {
      id,
      kind,
      widthM,
      direction: 'right',
      tightness: DEFAULT_TIGHTNESS,
      turnDeg: 120,
      radiusChange: 0,
      widthChange: 0,
      apexType: 'single',
    }
  }
  if (kind === 'chicane') return { id, kind, widthM, direction: 'left-right', restriction: CHICANE_RESTRICTION.medium }
  return { id, kind, widthM }
}

/** Last settings of each type an element has been, by kind (TRK-1). Plain data, so it can be saved. */
export type KindMemory = Readonly<Partial<Record<TrackElementKind, TrackElementSpec>>>

/** An element after a type change, and its updated memory. */
export interface KindSwitch {
  /** The element as its new type. */
  readonly element: TrackElementSpec
  /** The memory, now holding the old type's settings too. */
  readonly memory: KindMemory
}

/**
 * Changes an element's type. The old type's settings go into memory, and the new type
 * comes back from memory if the element has been that type before, else from defaults.
 * The element keeps its id and its current width either way, so the track around it still joins up.
 *
 * @param current - The element now.
 * @param kind - The type to switch to.
 * @param memory - What this element remembers of its other types.
 * @returns The switched element and the updated memory.
 */
export function switchKind(current: TrackElementSpec, kind: TrackElementKind, memory: KindMemory = {}): KindSwitch {
  // Step 1: remember the settings being left behind.
  const remembered: KindMemory = { ...memory, [current.kind]: current }
  // Step 2: bring back the last settings for the new type, or start from defaults.
  const base = remembered[kind] ?? createElement(kind, current.id, current.widthM)
  return { element: { ...base, id: current.id, widthM: current.widthM }, memory: remembered }
}
