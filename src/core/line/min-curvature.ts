/**
 * Minimum-curvature line over a stretch of track, kept inside the usable width (LINE-1, TRK-5).
 *
 * Each row j sits on the centreline at C_j with left normal n_j, and the line passes
 * through P_j = C_j + o_j n_j. The line's bend at row j is close to its second
 * difference P_(j-1) − 2 P_j + P_(j+1), which is linear in the offsets o. Summing its
 * square gives a quadratic with a five-band matrix, solved with the usable width as
 * bounds by a primal-dual active-set loop.
 *
 * @module core/line/min-curvature
 */
import { bandedAdd, bandedEntry, solveBanded, zeroBanded, type Banded } from './banded-solve'

/** The stretch to optimise, in flat arrays, one entry per row. */
export interface CurvatureProblem {
  /** Centreline east positions, metres. */
  readonly cx: Float64Array
  /** Centreline north positions, metres. */
  readonly cy: Float64Array
  /** Left normal, east part. */
  readonly nx: Float64Array
  /** Left normal, north part. */
  readonly ny: Float64Array
  /** Largest allowed offset either way, metres. */
  readonly bound: Float64Array
  /** Starting offsets, metres. The first two and last two rows stay exactly as given. */
  readonly start: Float64Array
  /**
   * Weight of the bend at each row, or leave out for 1 everywhere. The path solver
   * passes 1 / (row spacing along the line)², which turns the second difference into
   * true curvature where rows bunch up on the inside of a tight corner.
   */
  readonly weight?: Float64Array
  /** Rows to start on a bound: +1 on the left bound, −1 on the right, 0 free. A good guess, such as the last solve's answer, saves most of the work. */
  readonly warm?: Int8Array
  /** Most active-set rounds; leave out for the default. A rough first pass that a later pass refines can use fewer. */
  readonly maxRounds?: number
  /** Rows the line must pass through: the offset to hold, or NaN for a free row (LINE-2, LINE-3). Leave out for none. */
  readonly pins?: Float64Array
}

/** Most active-set rounds before settling for the current answer. */
const MAX_ROUNDS = 15

/** Times a row may switch between free and bound before it stays bound, which stops the active-set loop from cycling. */
const MAX_FLIPS = 6

/** Tiny diagonal weight that keeps the system strictly positive definite. */
const RIDGE = 1e-9

/**
 * Adds one squared vector term |c + Σ w_k o_(rows_k)|² to the quadratic.
 *
 * @param q - H and g, changed in place.
 * @param q.h - The matrix H.
 * @param q.g - The vector g.
 * @param rows - Rows the term depends on.
 * @param w - Vector weight per row, as [east, north] pairs.
 * @param c - Constant part [east, north].
 */
function addTerm(q: { h: Banded; g: Float64Array }, rows: readonly number[], w: readonly (readonly [number, number])[], c: readonly [number, number]): void {
  // Every pairwise dot product goes into H, and every dot with c into g.
  for (let a = 0; a < rows.length; a++) {
    q.g[rows[a]!]! += w[a]![0] * c[0] + w[a]![1] * c[1]
    for (let b = a; b < rows.length; b++) bandedAdd(q.h, rows[a]!, rows[b]!, (w[a]![0] * w[b]![0] + w[a]![1] * w[b]![1]))
  }
}

/**
 * The bend at row j as a constant plus vector weights on the offsets of rows j−1, j and j+1.
 *
 * @param p - The problem.
 * @param j - Row, 1 to n − 2.
 * @returns The weights and the constant, both scaled by the row's bend weight.
 */
function bendAt(p: CurvatureProblem, j: number): { w: [number, number][]; c: [number, number] } {
  // P_(j−1) − 2 P_j + P_(j+1), with P = C + o n, scaled by the row weight.
  const s = p.weight?.[j] ?? 1
  const c: [number, number] = [s * (p.cx[j - 1]! - 2 * p.cx[j]! + p.cx[j + 1]!), s * (p.cy[j - 1]! - 2 * p.cy[j]! + p.cy[j + 1]!)]
  const w: [number, number][] = [[s * p.nx[j - 1]!, s * p.ny[j - 1]!], [-2 * s * p.nx[j]!, -2 * s * p.ny[j]!], [s * p.nx[j + 1]!, s * p.ny[j + 1]!]]
  return { w, c }
}

/**
 * Builds the banded matrix H and vector g of the quadratic ½ oᵀ H o + gᵀ o: the total bend squared.
 *
 * @param p - The problem.
 * @returns H and g.
 */
function assemble(p: CurvatureProblem): { h: Banded; g: Float64Array } {
  // The bend at every inner row.
  const n = p.cx.length
  const q = { h: zeroBanded(n, 2), g: new Float64Array(n) }
  for (let j = 1; j < n - 1; j++) {
    const { w, c } = bendAt(p, j)
    addTerm(q, [j - 1, j, j + 1], w, c)
  }
  return q
}

/**
 * Solves the quadratic with some rows held at fixed values.
 *
 * @param h - The matrix H.
 * @param g - The vector g.
 * @param fixed - Fixed value per row, or NaN for a free row.
 * @returns The offsets.
 */
function solveWithFixed(h: Banded, g: Float64Array, fixed: Float64Array): Float64Array {
  // Fixed rows become identity rows; their known values move to the right-hand side of free rows.
  const n = g.length
  const width = h.bands.length - 1
  const m = zeroBanded(n, width)
  const rhs = new Float64Array(n)
  for (let i = 0; i < n; i++) {
    if (!Number.isNaN(fixed[i]!)) {
      m.bands[0]![i] = 1
      rhs[i] = fixed[i]!
      continue
    }
    m.bands[0]![i] = h.bands[0]![i]! + RIDGE
    rhs[i] = -g[i]!
    // Below the diagonal only fixed neighbours matter; above it, free ones fill the band.
    for (let k = Math.max(0, i - width); k < i; k++) if (!Number.isNaN(fixed[k]!)) rhs[i]! -= h.bands[i - k]![k]! * fixed[k]!
    for (let k = i + 1; k <= Math.min(n - 1, i + width); k++) {
      if (!Number.isNaN(fixed[k]!)) rhs[i]! -= h.bands[k - i]![i]! * fixed[k]!
      else m.bands[k - i]![i] = h.bands[k - i]![i]!
    }
  }
  return solveBanded(m, rhs)
}

/**
 * One primal-dual active-set round (Hintermüller, Ito and Kunisch 2002): every free row
 * past its bound is pinned there, and at the same time every bound row whose gradient
 * pushes back inward is freed. A row that has flipped too often stays pinned, so the loop
 * cannot cycle.
 *
 * @param p - The problem.
 * @param set - The active set, updated in place.
 * @param set.fixed - Fixed value per row (NaN = free).
 * @param set.flips - How many times each row has changed.
 * @param x - Current solution.
 * @param gradAt - Gradient of the quadratic at the solution, for one row.
 * @returns True when nothing changed (the answer is optimal).
 */
function updateActiveSet(p: CurvatureProblem, set: { fixed: Float64Array; flips: Uint8Array }, x: Float64Array, gradAt: (i: number) => number): boolean {
  const { fixed, flips } = set
  const n = x.length
  const locked = (i: number) => p.pins !== undefined && !Number.isNaN(p.pins[i]!)
  let changed = false
  for (let i = 2; i < n - 2; i++) {
    if (locked(i)) continue
    if (Number.isNaN(fixed[i]!)) {
      // Step 1: a free row past its bound is pinned at it.
      if (Math.abs(x[i]!) <= p.bound[i]! + 1e-6) continue
      fixed[i] = Math.sign(x[i]!) * p.bound[i]!
    } else {
      // Step 2: a bound row that wants to move inward is freed, unless it keeps flipping.
      const push = fixed[i]! > 0 ? gradAt(i) : -gradAt(i)
      if (push <= 1e-7 || flips[i]! >= MAX_FLIPS) continue
      fixed[i] = Number.NaN
    }
    flips[i]!++
    changed = true
  }
  return !changed
}

/** A solved line: its offsets and which rows ended on a bound. */
export interface CurvatureSolution {
  /** Optimal offsets, metres. */
  readonly offsets: Float64Array
  /** Per row: +1 on the left bound, −1 on the right, 0 free or pinned. Pass it back as `warm` to re-solve a similar problem quickly. */
  readonly onBound: Int8Array
}

/**
 * One row of the gradient H x + g of the quadratic. Only rows on a bound need it, so it is worked out row by row.
 *
 * @param h - The matrix H.
 * @param g - The vector g.
 * @param x - Current offsets.
 * @param i - Row.
 * @returns The gradient at that row.
 */
function gradientAt(h: Banded, g: Float64Array, x: Float64Array, i: number): number {
  // Sum the row's band entries times the neighbouring offsets.
  const width = h.bands.length - 1
  let sum = g[i]!
  for (let k = Math.max(0, i - width); k <= Math.min(x.length - 1, i + width); k++) sum += bandedEntry(h, i, k) * x[k]!
  return sum
}

/**
 * Finds the offsets with the least total bend, inside the bounds, with both ends held.
 *
 * Pinned rows are held where they are and never treated as bounds, so the line
 * always passes through them, even off the usable width's edge.
 *
 * @param p - The problem (at least five rows).
 * @returns The offsets and the rows that ended on a bound.
 */
export function minimumCurvature(p: CurvatureProblem): CurvatureSolution {
  // Step 1: build the quadratic; hold the two end rows at each side, the pins, and any warm-start bounds.
  const n = p.cx.length
  const { h, g } = assemble(p)
  const fixed = new Float64Array(n).fill(Number.NaN)
  p.warm?.forEach((side, i) => side !== 0 && (fixed[i] = side * p.bound[i]!))
  for (const i of [0, 1, n - 2, n - 1]) fixed[i] = p.start[i]!
  p.pins?.forEach((pin, i) => !Number.isNaN(pin) && (fixed[i] = pin))
  // Step 2: solve, adjust which rows sit on a bound, and repeat until stable.
  const flips = new Uint8Array(n)
  let x = solveWithFixed(h, g, fixed)
  for (let round = 0; round < (p.maxRounds ?? MAX_ROUNDS); round++) {
    if (updateActiveSet(p, { fixed, flips }, x, (i) => gradientAt(h, g, x, i))) break
    x = solveWithFixed(h, g, fixed)
  }
  // Step 3: clip any last tiny overshoot so the line never breaks its margin; pins stay exact.
  const locked = (i: number) => i < 2 || i >= n - 2 || (p.pins !== undefined && !Number.isNaN(p.pins[i]!))
  const offsets = x.map((o, i) => (Number.isNaN(fixed[i]!) ? Math.max(-p.bound[i]!, Math.min(p.bound[i]!, o)) : fixed[i]!))
  const onBound = Int8Array.from(fixed, (f, i) => (Number.isNaN(f) || locked(i) ? 0 : Math.sign(f)))
  return { offsets, onBound }
}

/**
 * Finds the offsets with the least total bend, inside the bounds, with both ends held.
 *
 * @param p - The problem (at least five rows).
 * @returns Optimal offsets, metres.
 */
export function minimumCurvatureOffsets(p: CurvatureProblem): Float64Array {
  // The offsets alone, for callers that solve once.
  return minimumCurvature(p).offsets
}
