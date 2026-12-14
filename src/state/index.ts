/**
 * Public entry point for app state: the serializable scenario store, the derived track and line, and the view store. Import from `@state` only (NFR-12).
 *
 * @module state
 */
export { INITIAL_STATE, MIN_ELEMENTS, useScenarioStore, type ScenarioActions, type ScenarioState, type UndoSnapshot, type UnitSystem } from './scenario-store'
export { HISTORY_LIMIT } from './history'
export { storeBackgroundImage, useBackgroundImage } from './background-image'
export { activeStorage, AUTOSAVE_DELAY_MS, startPersistence } from './persistence'
export { nextIdFor, scenarioOf, type OpenSave } from './scenario-io'
export { createElement } from './element-factory'
export { LINE_EDGE_MARGIN_M, useRacingLine, useTrackGeometry } from './derived'
export { DEFAULT_LINE, isLineEdited, nextPointId, type LineActions, type LineFields } from './line-edits'
export { INITIAL_UI, useUiStore, type CardOffset, type EditMode, type LineSpot, type UiActions, type UiState } from './ui-store'
