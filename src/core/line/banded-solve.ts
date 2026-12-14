/**
 * Solves a symmetric banded linear system, as used by the path solver (LINE-2).
 *
 * @module core/line/banded-solve
 */

/**
 * A symmetric matrix with nonzeros only near its diagonal. `bands[k][i]` is entry
 * (i, i + k); entries below the diagonal mirror it. Entries past the matrix's edge are unused.
 */
export interface Banded {
  /** The main diagonal and the diagonals above it, nearest first. */
  readonly bands: readonly Float64Array[]
}

/**
 * Makes an all-zero banded matrix.
 *
 * @param n - Number of rows.
 * @param width - Number of diagonals above the main one.
 * @returns The zero matrix.
 */
export const zeroBanded = (n: number, width: number): Banded => ({ bands: Array.from({ length: width + 1 }, () => new Float64Array(n)) })

/**
 * Entry (i, k) of a banded matrix.
 *
 * @param a - The matrix.
 * @param i - Row.
 * @param k - Column.
 * @returns The entry, 0 outside the bands.
 */
export function bandedEntry(a: Banded, i: number, k: number): number {
  // The matrix is symmetric, so read the upper triangle.
  return a.bands[Math.abs(i - k)]?.[Math.min(i, k)] ?? 0
}

/**
 * Adds to entry (i, k) and its mirror (one stored entry).
 *
 * @param a - The matrix, changed in place.
 * @param i - Row.
 * @param k - Column, within the band of i.
 * @param v - Amount to add.
 */
export function bandedAdd(a: Banded, i: number, k: number, v: number): void {
  // Only the upper triangle is stored.
  a.bands[Math.abs(i - k)]![Math.min(i, k)]! += v
}

/**
 * Solves A x = b for a symmetric positive definite banded A, by LDLᵀ factorisation.
 *
 * Runs in time linear in the number of rows, so it is cheap enough to call many times per frame.
 *
 * @param a - The matrix.
 * @param b - Right-hand side.
 * @returns The solution x.
 */
export function solveBanded(a: Banded, b: Float64Array): Float64Array {
  // Step 1: factor. L[i][i−k] is held flat at l[i·w + k − 1]; D on the diagonal.
  const n = b.length
  const w = a.bands.length - 1
  const d = new Float64Array(n)
  const l = new Float64Array(n * Math.max(1, w))
  const at = (i: number, k: number) => (k === 0 ? 1 : l[i * w + k - 1]!)
  for (let i = 0; i < n; i++) {
    for (let k = Math.min(w, i); k >= 1; k--) {
      // L[i][j] = (A[i][j] − Σ_m L[i][m] D[m] L[j][m]) / D[j], over m < j within the band.
      const j = i - k
      let sum = a.bands[k]![j]!
      for (let m = Math.max(0, i - w); m < j; m++) sum -= at(i, i - m) * d[m]! * at(j, j - m)
      l[i * w + k - 1] = sum / d[j]!
    }
    let diag = a.bands[0]![i]!
    for (let m = Math.max(0, i - w); m < i; m++) diag -= at(i, i - m) ** 2 * d[m]!
    d[i] = diag
  }
  // Step 2: forward substitution through L.
  const z = new Float64Array(n)
  for (let i = 0; i < n; i++) {
    let sum = b[i]!
    for (let m = Math.max(0, i - w); m < i; m++) sum -= at(i, i - m) * z[m]!
    z[i] = sum
  }
  // Step 3: divide by D, then back substitution through Lᵀ.
  const x = new Float64Array(n)
  for (let i = n - 1; i >= 0; i--) {
    let sum = z[i]! / d[i]!
    for (let m = i + 1; m <= Math.min(n - 1, i + w); m++) sum -= at(m, m - i) * x[m]!
    x[i] = sum
  }
  return x
}
