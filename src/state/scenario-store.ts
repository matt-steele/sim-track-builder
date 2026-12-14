/**
 * The single scenario store: the track being built, the selected element and preferences.
 *
 * Everything in it is plain, serializable data. Every change to the track goes
 * through {@link commit}, which records an undo step (NFR-5); selection
 * and display units are not undoable, because they are not edits.
 *
 * @module state/scenario-store
 */
import { create } from 'zustand'
import { exitWidthM, startBefore, startForRotation, TRACK_ORIGIN, type TrackElementKind, type TrackElementSpec, type TrackSpec } from '@core/geometry'
import { createElement, switchKind, type KindMemory } from './element-factory'
import { DEFAULT_LINE, lineActions, type LineActions, type LineFields } from './line-edits'
import { EMPTY_HISTORY, record, redo, undo, type History } from './history'
import { nextIdFor, type OpenSave } from './scenario-io'
import type { SavedBackground, ScenarioData } from '@storage'

/** Display units (PREF-1). The track itself is always SI. */
export type UnitSystem = 'metric' | 'imperial'

/** Fewest elements a track may have (TRK-1). */
export const MIN_ELEMENTS = 2

/** The store's data. */
export interface ScenarioState extends LineFields {
  /** The track being built. */
  readonly track: TrackSpec
  /** Id of the element open in the editor, or null. */
  readonly selectedId: string | null
  /** Display units. */
  readonly units: UnitSystem
  /** Counter used to make unique element ids. */
  readonly nextId: number
  /** Per element id, the last settings of each type it has been, so a type change can be undone by changing back (TRK-1). */
  readonly kindMemory: Readonly<Record<string, KindMemory>>
  /** The photo or plan behind the track, or null for none (TRK-13). */
  readonly background: SavedBackground | null
  /** The named save this scenario came from or was last saved as, or null (PREF-2). */
  readonly openSave: OpenSave | null
  /** Undo and redo stacks of {@link UndoSnapshot}s (NFR-5). */
  readonly history: History<UndoSnapshot>
}

/** The part of the state that undo and redo restore: everything the user edits. */
export type UndoSnapshot = Pick<ScenarioState, 'track' | 'kindMemory' | 'nextId' | 'lineEdits' | 'addedPoints' | 'background' | 'openSave'>

/** The store's actions. */
export interface ScenarioActions extends LineActions {
  /** Appends a new element at the open end of the track and selects it. */
  addElement(kind: TrackElementKind): void
  /** Adds a new element in front of the first one, building backwards without moving the rest, and selects it (PREF-6). */
  prependElement(kind: TrackElementKind): void
  /** Inserts a new element in front of the element at an index (1 to length - 1), at the seam with the one before it, and selects it (TRK-1). */
  insertElement(kind: TrackElementKind, index: number): void
  /** Removes an element, unless the track would drop below the minimum. */
  removeElement(id: string): void
  /** Changes an element's type in place, restoring that type's last settings if it had any (TRK-1). */
  changeKind(id: string, kind: TrackElementKind): void
  /** Sets every element to the same width (TRK-2). */
  setAllWidths(widthM: number): void
  /** Changes some fields of an element. The kind cannot change here; use changeKind. */
  updateElement(id: string, patch: Partial<TrackElementSpec>): void
  /** Opens an element in the editor, or closes the editor with null. */
  select(id: string | null): void
  /** Switches display units. */
  setUnits(units: UnitSystem): void
  /** Turns the whole track to a rotation, radians, about a world pivot that stays put (TRK-18). One drag is one undo step. */
  rotateTrack(rotationRad: number, pivot: { x: number; y: number }): void
  /** Closes the track into a circuit, or opens it again (TRK-12). Undoable. */
  setClosed(closed: boolean): void
  /** Puts an image behind the track, replacing any other, or removes it with null (TRK-13). Undoable. */
  setBackground(background: SavedBackground | null): void
  /** Changes the background's place, size, opacity, lock or visibility (TRK-13). Edits with the same key in quick succession (one drag) make one undo step. */
  editBackground(patch: Partial<Omit<SavedBackground, 'assetId' | 'aspect'>>, key?: string): void
  /** Opens a saved scenario in place of the current one (PREF-2). Undoable, so a mistaken load costs nothing. */
  loadScenario(data: ScenarioData, openSave: OpenSave | null): void
  /** Puts back the autosaved scenario at startup (PREF-2), with no undo step. */
  restoreScenario(data: ScenarioData, openSave: OpenSave | null): void
  /** Records which named save the scenario now belongs to, after Save, rename or delete. */
  setOpenSave(openSave: OpenSave | null): void
  /** Steps back one edit, if there is one (NFR-5). */
  undo(): void
  /** Steps forward one undone edit, if there is one (NFR-5). */
  redo(): void
}

/** The starting track: a straight into a 90° right-hander and out onto another straight. */
export const INITIAL_STATE: ScenarioState = {
  track: {
    elements: [createElement('straight', 'e1', 8), createElement('corner', 'e2', 8), createElement('straight', 'e3', 8)],
  },
  selectedId: 'e2',
  units: 'metric',
  nextId: 4,
  kindMemory: {},
  ...DEFAULT_LINE,
  background: null,
  openSave: null,
  history: EMPTY_HISTORY,
}

/**
 * The undoable part of a state.
 *
 * @param state - Any scenario state.
 * @returns Its track, type memory, id counter, line edits, background and open save.
 */
const snapshotOf = (state: ScenarioState): UndoSnapshot => ({ track: state.track, kindMemory: state.kindMemory, nextId: state.nextId, lineEdits: state.lineEdits, addedPoints: state.addedPoints, background: state.background, openSave: state.openSave })

/**
 * The state fields a loaded scenario replaces (PREF-2).
 *
 * @param data - The scenario from storage.
 * @param openSave - The named save it came from, or null for the autosaved working copy with no name.
 * @returns The patch: the track, line edits and background, a fresh id counter and type memory, and no selection.
 */
const loaded = (data: ScenarioData, openSave: OpenSave | null): Partial<ScenarioState> => ({ track: data.track, lineEdits: data.lineEdits ?? {}, addedPoints: data.addedPoints ?? [], background: data.background ?? null, nextId: nextIdFor(data.track), kindMemory: {}, selectedId: null, openSave })

/**
 * Applies an edit and records the state before it as an undo step (NFR-5).
 *
 * @param state - State before the edit.
 * @param patch - The edited fields.
 * @param key - Merge key: edits with the same key in quick succession (one slider drag) make one undo step. Null always makes a new step.
 * @returns The patch plus the updated history.
 */
function commit(state: ScenarioState, patch: Partial<ScenarioState>, key: string | null = null): Partial<ScenarioState> {
  // The snapshot is taken from the state before the patch, so undo returns to it.
  return { ...patch, history: record(state.history, snapshotOf(state), key, Date.now()) }
}

/**
 * Restores an undo or redo snapshot, keeping the selection only if its element still exists.
 *
 * @param state - Current state.
 * @param step - The snapshot and history from undo or redo, or null when there was nothing to do.
 * @returns The state patch.
 */
function restore(state: ScenarioState, step: { snapshot: UndoSnapshot; history: History<UndoSnapshot> } | null): Partial<ScenarioState> {
  // Nothing to restore leaves the state alone.
  if (!step) return {}
  const keep = step.snapshot.track.elements.some((e) => e.id === state.selectedId)
  return { ...step.snapshot, history: step.history, selectedId: keep ? state.selectedId : null }
}

/**
 * A track turned to a new rotation about a world pivot that stays put (TRK-18).
 *
 * @param track - The track.
 * @param rotationRad - New rotation, radians.
 * @param pivot - World point that must not move, metres.
 * @returns The track with its rotation and (unrotated) start updated.
 */
function rotated(track: TrackSpec, rotationRad: number, pivot: { x: number; y: number }): TrackSpec {
  // Slide the unrotated start so the pivot lands back in place after the new rotation.
  const start = startForRotation(track.start ?? TRACK_ORIGIN, track.rotationRad ?? 0, rotationRad, pivot)
  return { ...track, start, rotationRad }
}

/**
 * A track closed into a circuit or opened again (TRK-12).
 *
 * @param track - The track.
 * @param closed - True to close it.
 * @returns The track with the flag set; an open track carries no flag at all, so its saves are unchanged.
 */
function withLoop(track: TrackSpec, closed: boolean): TrackSpec {
  // Drop any old flag, then add it back only when closing.
  const { closed: _was, ...rest } = track
  return closed ? { ...rest, closed: true } : rest
}

/**
 * Inserts a new element at a seam and selects it (TRK-1).
 *
 * @param state - Current state.
 * @param kind - Kind of element to insert.
 * @param index - Index the new element takes: 1 to length - 1, so it sits between two existing elements.
 * @returns The state patch, or the state unchanged for an index that is not a seam.
 */
function insertAt(state: ScenarioState, kind: TrackElementKind, index: number): Partial<ScenarioState> {
  // Step 1: only seams between two elements count; the ends have their own actions.
  const elements = state.track.elements
  if (index < 1 || index >= elements.length) return state
  // Step 2: the new element starts at the width the element before it ends at (TRK-8); the start pose is unchanged.
  const id = `e${state.nextId}`
  const element = createElement(kind, id, exitWidthM(elements[index - 1]!))
  const next = [...elements.slice(0, index), element, ...elements.slice(index)]
  return commit(state, { track: { ...state.track, elements: next }, selectedId: id, nextId: state.nextId + 1 })
}

/**
 * Adds a new element in front of the first one, building backwards without moving the rest, and selects it (PREF-6).
 *
 * @param state - Current state.
 * @param kind - Kind of element to add.
 * @returns The state patch.
 */
function prependTo(state: ScenarioState, kind: TrackElementKind): Partial<ScenarioState> {
  // Step 1: the new element takes the first element's width, so the join matches.
  const first = state.track.elements[0]
  const id = `e${state.nextId}`
  const element = createElement(kind, id, first?.widthM ?? 8)
  // Step 2: move the track's start back so the new element ends where the track used to begin.
  const start = startBefore(element, state.track.start ?? TRACK_ORIGIN)
  return commit(state, { track: { ...state.track, elements: [element, ...state.track.elements], start }, selectedId: id, nextId: state.nextId + 1 })
}

/**
 * Adds an element at the open end of the track (the map's + button) and selects it.
 *
 * @param state - Current state.
 * @param kind - The new element's type.
 * @returns The new state, with an undo step.
 */
function appendTo(state: ScenarioState, kind: TrackElementKind): Partial<ScenarioState> {
  // It starts at the width the last element ends at (TRK-8).
  const elements = state.track.elements
  const before = elements.at(-1)
  const id = `e${state.nextId}`
  const next = [...elements, createElement(kind, id, before ? exitWidthM(before) : 8)]
  return commit(state, { track: { ...state.track, elements: next }, selectedId: id, nextId: state.nextId + 1 })
}

/**
 * Removes an element, unless the track would drop below the minimum, and forgets its type memory.
 *
 * @param state - Current state.
 * @param id - The element's id.
 * @returns The state patch, or the state unchanged at the minimum.
 */
function removeFrom(state: ScenarioState, id: string): Partial<ScenarioState> {
  // Enforce the minimum, then clear the selection if it was the removed element.
  if (state.track.elements.length <= MIN_ELEMENTS) return state
  const elements = state.track.elements.filter((e) => e.id !== id)
  const { [id]: _forgotten, ...kindMemory } = state.kindMemory
  return commit(state, { track: { ...state.track, elements }, selectedId: state.selectedId === id ? null : state.selectedId, kindMemory })
}

/**
 * Changes an element's type in place, remembering the old type's settings.
 *
 * @param state - Current state.
 * @param id - The element's id.
 * @param kind - The new type.
 * @returns The new state; unchanged for a missing element or the same type.
 */
function kindChanged(state: ScenarioState, id: string, kind: TrackElementKind): Partial<ScenarioState> {
  // Step 1: nothing to do for a missing element or the same type.
  const current = state.track.elements.find((e) => e.id === id)
  if (!current || current.kind === kind) return state
  // Step 2: swap it in place, remembering the old type's settings.
  const { element, memory } = switchKind(current, kind, state.kindMemory[id])
  const elements = state.track.elements.map((e) => (e.id === id ? element : e))
  return commit(state, { track: { ...state.track, elements }, kindMemory: { ...state.kindMemory, [id]: memory } })
}

/** The scenario store hook. */
export const useScenarioStore = create<ScenarioState & ScenarioActions>()((set, get) => ({
  ...INITIAL_STATE,
  // The line's actions live in line-edits; each commits through this store's undo history.
  ...lineActions(get, (patch, key) => set((state) => commit(state, patch, key))),
  addElement: (kind) => set((state) => appendTo(state, kind)),
  prependElement: (kind) => set((state) => prependTo(state, kind)),
  insertElement: (kind, index) => set((state) => insertAt(state, kind, index)),
  removeElement: (id) => set((state) => removeFrom(state, id)),
  changeKind: (id, kind) => set((state) => kindChanged(state, id, kind)),
  updateElement: (id, patch) =>
    set((state) => {
      // Merge the patch, but never let it change the id or kind. One slider drag on one field is one undo step.
      const elements = state.track.elements.map((e) => (e.id === id ? ({ ...e, ...patch, id: e.id, kind: e.kind } as TrackElementSpec) : e))
      return commit(state, { track: { ...state.track, elements } }, `update:${id}:${Object.keys(patch).sort().join(',')}`)
    }),
  setAllWidths: (widthM) =>
    // One drag of the global width slider is one undo step.
    set((state) => commit(state, { track: { ...state.track, elements: state.track.elements.map((e) => ({ ...e, widthM })) } }, 'all-widths')),
  select: (id) => set({ selectedId: id }),
  setUnits: (units) => set({ units }),
  rotateTrack: (rotationRad, pivot) => set((state) => commit(state, { track: rotated(state.track, rotationRad, pivot) }, 'rotate')),
  setClosed: (closed) => set((state) => commit(state, { track: withLoop(state.track, closed) })),
  setBackground: (background) => set((state) => commit(state, { background })),
  editBackground: (patch, key) => set((state) => (state.background ? commit(state, { background: { ...state.background, ...patch } }, key ? `background:${key}` : null) : state)),
  loadScenario: (data, openSave) => set((state) => commit(state, loaded(data, openSave))),
  restoreScenario: (data, openSave) => set({ ...loaded(data, openSave), history: EMPTY_HISTORY }),
  setOpenSave: (openSave) => set({ openSave }),
  undo: () => set((state) => restore(state, undo(state.history, snapshotOf(state)))),
  redo: () => set((state) => restore(state, redo(state.history, snapshotOf(state)))),
}))
