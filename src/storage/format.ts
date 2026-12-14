/**
 * The versioned save format (TRK-9).
 *
 * Every saved scenario is wrapped in a small envelope that names the format
 * and its version. Loading an older version runs each upgrade step in turn,
 * filling new fields with neutral defaults, so a save made today still opens
 * after the format changes.
 *
 * @module storage/format
 */
import type { ScenarioData } from './contract'
import { encodeLine, lineOf } from './line-format'

/** Name written into every save, so other JSON is never mistaken for one. */
export const SAVE_FORMAT = 'stb-track'

/**
 * The Racing Line Simulator's save format, which this project was spun off from. Its version 1
 * saves hold the same track, racing line changes and background, so they open here; their input and car fields are dropped.
 */
export const SIMULATOR_SAVE_FORMAT = 'rls-scenario'

/** Current format version. Raise it, and add an upgrade step, whenever the saved shape changes. */
export const SAVE_FORMAT_VERSION = 2

/** A save as written: the envelope plus the scenario fields. */
export interface SaveFile extends ScenarioData {
  /** Always {@link SAVE_FORMAT}. */
  readonly format: typeof SAVE_FORMAT
  /** Format version the save was written in. */
  readonly version: number
}

/**
 * Upgrade steps by the version they upgrade from: step n turns a version n save
 * into version n + 1.
 */
const UPGRADES: Readonly<Record<number, (old: Record<string, unknown>) => Record<string, unknown>>> = {
  // Version 2 added the optional racing line fields (LINE-3); a version 1 save has the default line, so nothing changes.
  1: (old) => old,
}

/** Element kinds a saved track may hold. */
const KINDS = new Set(['straight', 'corner', 'chicane'])

/**
 * Wraps a scenario in the current format, ready to store as JSON.
 *
 * @param data - The scenario.
 * @returns The save file.
 */
export function encodeScenario(data: ScenarioData): SaveFile {
  // Only known fields are written, so nothing stray from the app state leaks in.
  const file: SaveFile = { format: SAVE_FORMAT, version: SAVE_FORMAT_VERSION, track: data.track }
  const background = data.background ? { background: data.background } : {}
  return { ...file, ...encodeLine(data), ...background }
}

/**
 * Checks that a value looks like a saved track: at least two elements, each with an id, a known kind and a width.
 *
 * @param track - Whatever the save holds under `track`.
 * @returns True if it can be handed to the track builder.
 */
function isTrack(track: unknown): track is ScenarioData['track'] {
  // Step 1: it needs an element list of at least two (TRK-1).
  const elements = (track as { elements?: unknown } | null)?.elements
  if (!Array.isArray(elements) || elements.length < 2) return false
  // Step 2: every element needs the fields every kind shares.
  return elements.every((e: { id?: unknown; kind?: unknown; widthM?: unknown } | null) => typeof e?.id === 'string' && KINDS.has(String(e.kind)) && typeof e.widthM === 'number' && Number.isFinite(e.widthM))
}

/**
 * The background image of a save, checked field by field (TRK-13).
 *
 * @param raw - Whatever the save holds under `background`.
 * @returns The background, or nothing when there is none or it is damaged.
 */
function backgroundOf(raw: unknown): Pick<ScenarioData, 'background'> {
  // Step 1: it needs an asset id and finite numbers, with a positive size.
  const b = raw as Record<string, unknown> | null
  if (!b || typeof b !== 'object' || typeof b.assetId !== 'string') return {}
  const numbers = ['centreX', 'centreY', 'rotationRad', 'widthM', 'aspect', 'opacity'].map((k) => b[k])
  if (!numbers.every((v) => typeof v === 'number' && Number.isFinite(v))) return {}
  const [centreX, centreY, rotationRad, widthM, aspect, opacity] = numbers as number[]
  if (widthM! <= 0 || aspect! <= 0) return {}
  // Step 2: opacity is held to 0 to 1; missing flags read as unlocked and shown.
  const background = { assetId: b.assetId, centreX: centreX!, centreY: centreY!, rotationRad: rotationRad!, widthM: widthM!, aspect: aspect!, opacity: Math.min(1, Math.max(0, opacity!)), locked: b.locked === true, hidden: b.hidden === true }
  return { background }
}

/**
 * Runs the upgrade steps from a save's version up to the current one.
 *
 * @param raw - The parsed save, at its own version.
 * @param version - Its version, 1 or more and not above the current one.
 * @returns The save at the current version, or null if a step is missing.
 */
function upgrade(raw: Record<string, unknown>, version: number): Record<string, unknown> | null {
  // Apply each step in order; a gap means a save this app cannot read.
  let current = raw
  for (let v = version; v < SAVE_FORMAT_VERSION; v++) {
    const step = UPGRADES[v]
    if (!step) return null
    current = step(current)
  }
  return current
}

/**
 * Reads a save file of any released version into the current scenario shape (TRK-9).
 *
 * @param raw - Parsed JSON from storage.
 * @returns The scenario, or null if it is not a save, is from a newer app, or is damaged.
 */
export function decodeScenario(raw: unknown): ScenarioData | null {
  // Step 1: a simulator save is read for its track; anything else must carry our format name and a version this app knows.
  const file = raw as { format?: unknown; version?: unknown } | null
  if (file?.format === SIMULATOR_SAVE_FORMAT && file.version === 1) return simulatorSaveOf(raw as Record<string, unknown>)
  if (file?.format !== SAVE_FORMAT || !Number.isInteger(file.version)) return null
  const version = file.version as number
  if (version < 1 || version > SAVE_FORMAT_VERSION) return null
  // Step 2: bring it up to date, then check the fields the app relies on.
  const current = upgrade(raw as Record<string, unknown>, version)
  if (!current || !isTrack(current.track)) return null
  // Step 3: hand back only the scenario fields; optional ones only when present and well formed.
  return { track: current.track, ...lineOf(current), ...backgroundOf(current.background) }
}

/**
 * Reads a Racing Line Simulator version 1 save: its track, racing line changes and background, which share this
 * project's shapes. The inputs and car it may also hold are left behind.
 *
 * @param raw - The parsed simulator save.
 * @returns The track, line changes and background, or null if the track is damaged.
 */
function simulatorSaveOf(raw: Record<string, unknown>): ScenarioData | null {
  // Only the shared fields are checked and kept.
  if (!isTrack(raw.track)) return null
  return { track: raw.track, ...lineOf(raw), ...backgroundOf(raw.background) }
}
