/**
 * Contract test suite that every {@link PhysicsComponent} must pass (NFR-12).
 *
 * Each implementation's own test file calls {@link describePhysicsContract}
 * with a few sample inputs. Swapping in a new implementation is safe once it
 * passes this suite plus its category's suite.
 *
 * @module core/contract/physics-contract.suite
 */
import { describe, expect, it } from 'vitest'
import type { PhysicsComponent } from './physics-component'

/**
 * Registers the shared physics contract tests for one implementation.
 *
 * @param component - The implementation under test.
 * @param makeInputs - Builds fresh sample inputs; called once per test so tests cannot leak state.
 */
export function describePhysicsContract<I, O>(component: PhysicsComponent<I, O>, makeInputs: () => I[]): void {
  describe(`physics contract: ${component.id}`, () => {
    it('has a non-empty id and description', () => {
      // Ids show up in logs and golden files, so they must be readable.
      expect(component.id.trim()).not.toBe('')
      expect(component.description.trim()).not.toBe('')
    })

    it('is deterministic (NFR-6)', () => {
      // Run every sample twice and compare the full outputs.
      for (const input of makeInputs()) {
        expect(component.compute(input)).toEqual(component.compute(input))
      }
    })

    it('never mutates its input', () => {
      // Snapshot each input, run the component, then compare with the snapshot.
      for (const input of makeInputs()) {
        const before = structuredClone(input)
        component.compute(input)
        expect(input).toEqual(before)
      }
    })
  })
}
