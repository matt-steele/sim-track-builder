/**
 * Public entry point for saving and loading (PREF-8): the storage interface, the
 * versioned save formats (TRK-9) and the on-device implementation. Import from
 * `@storage` only (NFR-12).
 *
 * @module storage
 */
import { createKeyValueStorage, memoryBackend } from './key-value-storage'
import type { ScenarioStorage } from './contract'

export { StorageError, type AssetStore, type NamedSave, type NamedStore, type SavedBackground, type SavedScenario, type SaveSummary, type ScenarioData, type ScenarioStorage, type WorkingCopy } from './contract'
export { APP_FILE_EXTENSION, APP_FILE_FORMAT, APP_FILE_MIME, APP_FILE_VERSION, appFileName, SIMULATOR_APP_FILE_FORMAT, SIMULATOR_FILE_EXTENSION, decodeAppFile, encodeAppFile, parseAppFile, withoutAssets, type AppFile, type AppFileAsset, type AppFileContents, type AppFileInput, type AppFileKind } from './app-file'
export { BUILT_IN_PRESETS, readPresets, type Preset } from './presets'
export { assetIdOf } from './asset-store'
export { pruneUnusedAssets } from './asset-usage'
export { decodeScenario, encodeScenario, SAVE_FORMAT, SAVE_FORMAT_VERSION, SIMULATOR_SAVE_FORMAT, type SaveFile } from './format'
export { rawWorkingCopy, setWorkingAside, workingCopyFile, WORKING_BACKUP_PREFIX, WORKING_KEY } from './working-recovery'
export { cleanName, createKeyValueStorage, DEFAULT_NAME, MAX_NAME_LENGTH, memoryBackend, type KeyValueBackend } from './key-value-storage'

/**
 * Checks whether the browser lets this page use local storage. Private modes and strict settings can block it.
 *
 * @returns True if a test write succeeds.
 */
function localStorageWorks(): boolean {
  // Writing and removing a probe key is the only reliable check.
  try {
    localStorage.setItem('stb-probe', '1')
    localStorage.removeItem('stb-probe')
    return true
  } catch {
    return false
  }
}

/**
 * The v1 storage: saves stay on this device in local storage (PREF-2). Falls back to memory, lost on reload, when the browser blocks storage.
 *
 * @returns The device storage.
 */
export function createDeviceStorage(): ScenarioStorage {
  // Prefer local storage; memory keeps the app working when it is blocked.
  return localStorageWorks() ? createKeyValueStorage(localStorage, { id: 'storage/local' }) : createKeyValueStorage(memoryBackend(), { id: 'storage/memory' })
}
