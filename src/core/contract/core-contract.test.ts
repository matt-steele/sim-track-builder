// Proves the shared core contract suite runs, using a tiny toy component.
import { describe, expect, it } from 'vitest'
import type { CoreComponent } from './core-component'
import { describeCoreContract } from './core-contract.suite'

/** Doubles every number in a list. */
const doubler: CoreComponent<{ values: number[] }, { values: number[] }> = {
  id: 'test/doubler',
  description: 'Doubles each value.',
  compute: (input) => ({ values: input.values.map((v) => v * 2) }),
}

describeCoreContract(doubler, () => [{ values: [] }, { values: [1, 2, 3] }])

describe('toy component', () => {
  it('computes', () => {
    expect(doubler.compute({ values: [2] })).toEqual({ values: [4] })
  })
})
