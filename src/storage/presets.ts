/**
 * Built-in presets (TRK-6): the `.stbtrack` files in `presets/tracks/`, bundled
 * with the app so they load in one tap and work offline (PREF-3).
 *
 * To add one, export a track from the app and drop the file into that
 * folder. The files are read with the same reader as an imported file, and a
 * test fails if any of them cannot be read.
 *
 * @module storage/presets
 */
import { parseAppFile, type AppFileContents } from './app-file'

/** A built-in preset. */
export interface Preset {
  /** Stable id: the file name without its folder or extension. */
  readonly id: string
  /** The file's contents. */
  readonly contents: AppFileContents
}

/** Every preset file's text by path, bundled at build time. */
const FILES = import.meta.glob<string>('/presets/tracks/*.stbtrack', { query: '?raw', import: 'default', eager: true })

/**
 * The id a preset gets from its path.
 *
 * @param path - Such as `/presets/tracks/01-hairpin.stbtrack`.
 * @returns Such as `01-hairpin`.
 */
export function presetId(path: string): string {
  // The last part of the path, without the extension.
  return (path.split('/').pop() ?? path).replace(/\.stbtrack$/, '')
}

/**
 * Reads preset files into presets, in file name order. A file that cannot be read is left out.
 *
 * @param files - File text by path.
 * @returns The presets.
 */
export function readPresets(files: Readonly<Record<string, string>>): readonly Preset[] {
  // Sorting by path lets a number prefix such as 01- set the order shown.
  return Object.keys(files)
    .sort()
    .flatMap((path) => {
      const contents = parseAppFile(files[path]!)
      return contents ? [{ id: presetId(path), contents }] : []
    })
}

/** The presets shipped with this build. */
export const BUILT_IN_PRESETS: readonly Preset[] = readPresets(FILES)

/** Paths and text of the shipped preset files, for the test that checks every one reads. */
export const PRESET_FILES: Readonly<Record<string, string>> = FILES
