/**
 * View state that is not part of the track: which panels are open. Kept apart from the
 * scenario store so opening a panel is never an undo step and never saved with a track.
 *
 * @module state/ui-store
 */
import { create } from 'zustand'

/** The view state. */
export interface UiState {
  /** True while the Settings sheet is open. */
  readonly settingsOpen: boolean
}

/** The view state's actions. */
export interface UiActions {
  /** Opens or closes the Settings sheet. */
  setSettingsOpen(open: boolean): void
}

/** The view state at startup: every panel closed. */
export const INITIAL_UI: UiState = { settingsOpen: false }

/** The view state hook. */
export const useUiStore = create<UiState & UiActions>()((set) => ({
  ...INITIAL_UI,
  setSettingsOpen: (settingsOpen) => set({ settingsOpen }),
}))
