/**
 * Short, local wording of when a save was made (PREF-2).
 *
 * @module ui/saved-when
 */

/**
 * When a save was made, short and in the user's own locale.
 *
 * @param savedAt - Milliseconds since 1970 (UTC).
 * @returns For example "Dec 13, 2:34 PM".
 */
export function savedWhen(savedAt: number): string {
  // The browser's locale picks the order and the 12 or 24 hour clock.
  return new Date(savedAt).toLocaleString([], { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' })
}
