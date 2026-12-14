/**
 * Short, friendly descriptions of track elements for the editor.
 *
 * @module ui/describe
 */
import type { TrackElementSpec } from '@core/geometry'

/** Display names for each element kind. */
export const KIND_LABELS: Readonly<Record<TrackElementSpec['kind'], string>> = {
  straight: 'Straight',
  corner: 'Corner',
  chicane: 'Chicane',
}

/**
 * Plain-words name for a point on a -1 to 1 change slider (TRK-4).
 *
 * @param change - -1 to 1; 0 is the middle.
 * @param words - Words for the negative end, the middle and the positive end.
 * @param words.down - Word for the negative end, for example "Decreasing".
 * @param words.middle - Word for the middle, for example "Constant".
 * @param words.up - Word for the positive end, for example "Increasing".
 * @returns For example "Constant", "Slightly decreasing" or "Increasing".
 */
export function changeLabel(change: number, words: { down: string; middle: string; up: string }): string {
  // Middle, then "slightly" for the inner half of each side, then the plain word.
  const size = Math.abs(change)
  if (size < 0.01) return words.middle
  const word = change < 0 ? words.down : words.up
  return size < 0.5 ? `Slightly ${word.toLowerCase()}` : word
}

/**
 * Plain-words name for a point on the chicane restriction slider (TRK-5).
 *
 * @param restriction - 0 open to 1 tight; 0.5 is medium.
 * @returns For example "Open", "Fairly tight" or "Medium".
 */
export function restrictionLabel(restriction: number): string {
  // Five even bands across the slider, with Medium in the middle.
  const names = ['Open', 'Fairly open', 'Medium', 'Fairly tight', 'Tight'] as const
  const band = Math.min(names.length - 1, Math.max(0, Math.floor(restriction * names.length)))
  return names[band]!
}
