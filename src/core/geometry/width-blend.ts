/**
 * Blends track width across element joins so the edges stay continuous (TRK-1, TRK-2).
 *
 * Each join where the width changes gets a smooth fade over a fixed distance,
 * which may run on into the following elements when they are short. The
 * result at any point is a weighted mix of the elements' own widths, so it
 * never goes outside the narrowest and widest widths involved.
 *
 * @module core/geometry/width-blend
 */
import type { Meters } from '@core/units'
import type { PlacedTable } from './sampler'
import { smootherstep } from './shapes'

/** Distance over which a width change is faded in, in metres. */
export const WIDTH_BLEND_M = 10

/** A width step at a join between two elements. */
interface WidthJoin {
  /** Centreline distance of the join, in metres. */
  readonly s: Meters
  /** Previous element's own end half width minus the next element's own start half width, in metres. */
  readonly jump: Meters
}

/**
 * Lists the width steps at every join, from the elements' own widths.
 *
 * @param placed - Element tables in driving order, holding their own widths.
 * @returns One entry per join.
 */
function findJoins(placed: readonly PlacedTable[]): WidthJoin[] {
  // Compare each element's own start width with the previous element's own end width.
  return placed.slice(1).map((p, i) => {
    const previous = placed[i]!.table
    return { s: p.startS, jump: previous.halfWidth[previous.steps]! - p.table.halfWidth[0]! }
  })
}

/**
 * Adds every join's fading width step to the elements after it, in place.
 *
 * @param placed - Element tables in driving order; their `halfWidth` arrays are updated.
 */
export function blendWidthJoins(placed: readonly PlacedTable[]): void {
  // Step 1: measure the steps before changing anything.
  const joins = findJoins(placed)
  // Step 2: for every fine sample, add the remaining part of each recent join's step.
  for (const { table, startS } of placed) {
    const active = joins.filter((j) => j.s <= startS && j.s + WIDTH_BLEND_M > startS && j.jump !== 0)
    if (active.length === 0) continue
    for (let i = 0; i <= table.steps; i++) {
      const s = startS + (i / table.steps) * table.lengthM
      let extra = 0
      for (const j of active) extra += j.jump * (1 - smootherstep((s - j.s) / WIDTH_BLEND_M))
      table.halfWidth[i] = table.halfWidth[i]! + extra
    }
  }
}
