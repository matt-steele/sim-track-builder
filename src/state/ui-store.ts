/**
 * View state that is not part of the track: the editing mode, which panels are open, and the
 * racing line point being worked on. Kept apart from the scenario store so none of it is ever
 * an undo step or saved with a track.
 *
 * @module state/ui-store
 */
import { create } from 'zustand'

/** What the map edits: the track's elements, or the racing line's placement points (LINE-3). */
export type EditMode = 'track' | 'line'

/** A tap on the track in Line mode: where on the track, and where on the map. */
export interface LineSpot {
  /** Centreline distance, metres. */
  readonly trackS: number
  /** Offset from the centreline, metres; positive is left. */
  readonly offsetM: number
  /** Where on the map, pixels from its left. */
  readonly x: number
  /** Where on the map, pixels from its top. */
  readonly y: number
}

/** How far the user has dragged the point card from its usual place, pixels. */
export interface CardOffset {
  /** Pixels to the right. */
  readonly x: number
  /** Pixels down. */
  readonly y: number
}

/** The view state. */
export interface UiState {
  /** True while the Settings sheet is open. */
  readonly settingsOpen: boolean
  /** What the map edits. */
  readonly mode: EditMode
  /** Id of the racing line point whose card is open, or null. */
  readonly selectedPoint: string | null
  /** Where the Entry / Apex / Exit chooser is open, or null. */
  readonly lineSpot: LineSpot | null
  /** Where the user left the point card, so the next one opens there too. */
  readonly cardOffset: CardOffset
}

/** The view state's actions. */
export interface UiActions {
  /** Opens or closes the Settings sheet. */
  setSettingsOpen(open: boolean): void
  /** Switches what the map edits, closing any open point card or chooser. */
  setMode(mode: EditMode): void
  /** Opens a point's card, or closes it with null; closes the chooser. */
  setSelectedPoint(id: string | null): void
  /** Opens the Entry / Apex / Exit chooser at a spot, closing any point card, or closes it with null. */
  setLineSpot(spot: LineSpot | null): void
  /** Keeps where the user dragged the point card. */
  setCardOffset(offset: CardOffset): void
}

/** The view state at startup: building the track, every panel closed. */
export const INITIAL_UI: UiState = { settingsOpen: false, mode: 'track', selectedPoint: null, lineSpot: null, cardOffset: { x: 0, y: 0 } }

/** The view state hook. */
export const useUiStore = create<UiState & UiActions>()((set) => ({
  ...INITIAL_UI,
  setSettingsOpen: (settingsOpen) => set({ settingsOpen }),
  setMode: (mode) => set({ mode, selectedPoint: null, lineSpot: null }),
  setSelectedPoint: (selectedPoint) => set({ selectedPoint, lineSpot: null }),
  setLineSpot: (lineSpot) => set(lineSpot ? { lineSpot, selectedPoint: null } : { lineSpot }),
  setCardOffset: (cardOffset) => set({ cardOffset }),
}))
