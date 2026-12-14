/**
 * The one storage interface every save goes through (PREF-8).
 *
 * Callers never touch local storage, files or a server directly: they ask a
 * {@link ScenarioStorage}. v1 stores on the device; a cloud implementation can
 * be added in v2 without changing callers, which is why every method is async.
 *
 * @module storage/contract
 */
import type { TrackSpec } from '@core/geometry'
import type { AddedPoint, HandleEdit } from '@core/line'

/**
 * A photo or plan shown behind the track, as saved (TRK-13). Only a reference to the
 * pixels is saved here; the image itself sits in the storage's {@link AssetStore}.
 * It has its own place in the world, so turning the track never turns the photo (TRK-18).
 */
export interface SavedBackground {
  /** Id of the image in the asset store. */
  readonly assetId: string
  /** World x of the image's centre, metres. */
  readonly centreX: number
  /** World y of the image's centre, metres. */
  readonly centreY: number
  /** Turn of the image, radians, counter-clockwise; independent of the track's rotation. */
  readonly rotationRad: number
  /** Width of the image on the ground, metres; its height follows the image's own shape. */
  readonly widthM: number
  /** Height over width of the image, so it can be drawn before its pixels have loaded. */
  readonly aspect: number
  /** How solid the image is drawn, 0 (invisible) to 1 (solid). */
  readonly opacity: number
  /** True when moving, turning and scaling are all locked. */
  readonly locked: boolean
  /** True while the image is hidden; it keeps its place for when it is shown again. */
  readonly hidden: boolean
}

/**
 * Everything a saved scenario holds: the track, the racing line's changes and the image behind it.
 * Fields added later are optional, so older saves still load (TRK-9).
 */
export interface ScenarioData {
  /** The track as the user built it, including its rotation and start pose. */
  readonly track: TrackSpec
  /** Moves of the racing line's own entry, apex and exit points, by id; missing means none (LINE-3, format version 2). */
  readonly lineEdits?: Readonly<Record<string, HandleEdit>>
  /** Points the user added to the racing line; missing means none (LINE-3, format version 2). */
  readonly addedPoints?: readonly AddedPoint[]
  /** The image behind the track; missing means none (TRK-13). */
  readonly background?: SavedBackground
}

/** One entry in the list of saves: enough to show it without loading it. */
export interface SaveSummary {
  /** Stable id of the save, unique on this storage. */
  readonly id: string
  /** Name the user gave it. */
  readonly name: string
  /** When it was last saved or renamed, in milliseconds since 1970 (UTC). */
  readonly savedAt: number
}

/** A named save with its contents. */
export interface NamedSave<T> extends SaveSummary {
  /** The contents, already upgraded to the current format (TRK-9). */
  readonly data: T
}

/** A saved scenario with its contents. */
export type SavedScenario = NamedSave<ScenarioData>

/** Saves, lists, loads, renames and deletes named items of one kind (PREF-2, PREF-8). */
export interface NamedStore<T> {
  /** Lists every save, newest first. */
  list(): Promise<readonly SaveSummary[]>
  /** Loads one save by id, or null if there is none or it cannot be read. */
  load(id: string): Promise<NamedSave<T> | null>
  /** Saves under a name: a new save, or over an existing one when its id is given. */
  save(name: string, data: T, id?: string): Promise<SaveSummary>
  /** Renames a save; does nothing if it is gone. */
  rename(id: string, name: string): Promise<void>
  /** Deletes a save; does nothing if it is gone. */
  remove(id: string): Promise<void>
}

/** The scenario being worked on, kept automatically so it comes back on reload (PREF-2). */
export interface WorkingCopy {
  /** The scenario as last edited. */
  readonly data: ScenarioData
  /** Id of the named save it was loaded from or last saved as, so Save can update it; null if it has none. */
  readonly openId: string | null
}

/**
 * Images kept beside the saves, such as background photos (TRK-13). Scenarios hold only an
 * asset id, so one photo used by many saves is stored once and saves stay small.
 */
export interface AssetStore {
  /** Stores an image given as a data URL and returns its id. The id comes from the content, so the same image always gets the same id. */
  put(dataUrl: string): Promise<string>
  /** The image's data URL, or null if there is none. */
  load(assetId: string): Promise<string | null>
  /** Deletes every stored image whose id is not in the set. */
  prune(keep: ReadonlySet<string>): Promise<void>
}

/** Thrown when storage refuses a write, for example when the device is out of space. */
export class StorageError extends Error {
  /**
   * Creates the error.
   *
   * @param message - What went wrong, in words the user can read.
   */
  constructor(message: string) {
    super(message)
    this.name = 'StorageError'
  }
}

/** Saves, lists, loads, renames and deletes named scenarios (PREF-2, PREF-8). */
export interface ScenarioStorage extends NamedStore<ScenarioData> {
  /** Short id of the implementation, such as `storage/local`. */
  readonly id: string
  /** Images the scenarios refer to, such as background photos (TRK-13). */
  readonly assets: AssetStore
  /** Keeps the scenario being worked on, replacing the last one (PREF-2 autosave). Not listed as a named save. */
  saveWorking(copy: WorkingCopy): Promise<void>
  /** The scenario being worked on when the app last ran, or null if there is none or it cannot be read. */
  loadWorking(): Promise<WorkingCopy | null>
}
