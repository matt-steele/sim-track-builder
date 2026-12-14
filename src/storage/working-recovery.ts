/**
 * Ways back in when the autosaved working copy stops the app from starting (Matt, Dec 14): read it
 * out for download, take the brake and throttle changes out of it, or set it aside as a backup.
 * None of them deletes the user's data.
 *
 * @module storage/working-recovery
 */
import { appFileName, encodeAppFile } from './app-file'
import { decodeScenario } from './format'
import type { KeyValueBackend } from './named-store'

/** The key the working copy sits under on the device. */
export const WORKING_KEY = 'stb-saves-working'

/** Start of the key a set-aside working copy is kept under; the time it was set aside follows. */
export const WORKING_BACKUP_PREFIX = 'stb-saves-working-backup-'

/**
 * The working copy exactly as stored, for the user to download.
 *
 * @param backend - The device's key-value store.
 * @returns The stored text, or null when there is none.
 */
export function rawWorkingCopy(backend: KeyValueBackend): string | null {
  // As stored, even if it no longer parses, so nothing is lost on the way out.
  return backend.getItem(WORKING_KEY)
}

/**
 * Sets the working copy aside under a backup key, so the app starts with the starting track.
 *
 * @param backend - The device's key-value store.
 * @param now - Milliseconds since 1970, for the backup's key.
 * @returns The backup's key, or null when there was no working copy.
 */
export function setWorkingAside(backend: KeyValueBackend, now: number): string | null {
  // Copy first, then remove, so a failed write never loses it.
  const raw = backend.getItem(WORKING_KEY)
  if (raw === null) return null
  const key = `${WORKING_BACKUP_PREFIX}${now}`
  backend.setItem(key, raw)
  backend.removeItem(WORKING_KEY)
  return key
}

/**
 * The working copy as a file the user can open again with Import: an app file when it still reads,
 * otherwise the stored text as it is.
 *
 * @param backend - Where the working copy is kept.
 * @returns The file's text and name, or null when there is no working copy.
 */
export function workingCopyFile(backend: KeyValueBackend): { text: string; name: string } | null {
  // Step 1: nothing stored, nothing to download.
  const raw = rawWorkingCopy(backend)
  if (raw === null) return null
  // Step 2: a copy that still reads becomes a normal scenario file; anything else goes out untouched.
  try {
    const data = decodeScenario((JSON.parse(raw) as { file?: unknown }).file)
    if (data) return { text: JSON.stringify(encodeAppFile({ kind: 'scenario', name: 'Recovered track', scenario: data }), null, 2), name: appFileName('Recovered track', 'scenario') }
  } catch {
    // Unreadable: fall through to the raw text.
  }
  return { text: raw, name: 'recovered-working-copy.json' }
}
