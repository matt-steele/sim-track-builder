// Proves the shared physics contract suite runs, using a tiny toy component.
import { describe, expect, it } from 'vitest'
import type { PhysicsComponent } from './physics-component'
import { describePhysicsContract } from './physics-contract.suite'

/** Doubles every number in a list. */
const doubler: PhysicsComponent<{ values: number[] }, { values: number[] }> = {
  id: 'test/doubler',
  description: 'Doubles each value.',
  compute: (input) => ({ values: input.values.map((v) => v * 2) }),
}

describePhysicsContract(doubler, () => [{ values: [] }, { values: [1, 2, 3] }])

describe('toy component', () => {
  it('computes', () => {
    expect(doubler.compute({ values: [2] })).toEqual({ values: [4] })
  })
})
