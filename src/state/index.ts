/**
 * Public entry point for app state: the serializable scenario store and the editor layout store. Import from `@state` only (NFR-12).
 *
 * @module state
 */
export { INITIAL_STATE, MIN_ELEMENTS, useScenarioStore, type ScenarioActions, type ScenarioState, type UndoSnapshot, type UnitSystem } from './scenario-store'
export { HISTORY_LIMIT } from './history'
export { storeBackgroundImage, useBackgroundImage } from './background-image'
export { activeStorage, AUTOSAVE_DELAY_MS, startPersistence } from './persistence'
export { nextIdFor, scenarioOf, type OpenSave } from './scenario-io'
export { createElement } from './element-factory'
export { useTrackGeometry } from './derived'
export { INITIAL_UI, useUiStore, type UiActions, type UiState } from './ui-store'
