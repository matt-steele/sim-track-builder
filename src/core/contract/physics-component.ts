/**
 * The one shared contract for every physics-core component (NFR-12).
 *
 * Track geometry, line generation, the speed solver and scoring all implement
 * {@link PhysicsComponent}. Callers depend only on this shape, so any
 * implementation can be swapped for a better one without touching them, as
 * long as the new one passes the same contract test suite.
 *
 * @module core/contract/physics-component
 */

/**
 * A pure, deterministic physics step that turns one input into one output.
 *
 * Rules every implementation must follow (checked by `describePhysicsContract`):
 * - Same input always gives the same output (NFR-6).
 * - The input is never mutated.
 * - No DOM, React, timers, randomness or I/O.
 * - All quantities are SI units (metres, seconds, radians, kilograms).
 */
export interface PhysicsComponent<Input, Output> {
  /** Stable, unique name for this implementation, for example "geometry/arc-integrator". */
  readonly id: string
  /** One sentence on what this implementation does and how. */
  readonly description: string
  /**
   * Runs the component.
   *
   * @param input - The input, treated as read-only.
   * @returns A new output object; never a reference into the input.
   */
  compute(input: Input): Output
}
