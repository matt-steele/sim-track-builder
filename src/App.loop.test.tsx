// Closing the track into a circuit from the map (TRK-12).
import { act, fireEvent, render, screen } from '@testing-library/react'
import { beforeAll, beforeEach, describe, expect, it } from 'vitest'
import { INITIAL_STATE, INITIAL_UI, useScenarioStore, useUiStore } from '@state'
import { corner, straight } from '@test/track-arbitraries'
import App from './App'

beforeAll(() => {
  // jsdom has no ResizeObserver; the track view only needs it to exist.
  globalThis.ResizeObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
  } as unknown as typeof ResizeObserver
})

/** An oval whose ends meet exactly. */
const OVAL = { elements: [straight('e1', { lengthM: 60 }), corner('e2', { turnDeg: 180 }), straight('e3', { lengthM: 60 }), corner('e4', { turnDeg: 180 })] }

beforeEach(() => {
  useScenarioStore.setState({ ...INITIAL_STATE, track: OVAL, selectedId: null, nextId: 5 })
  useUiStore.setState(INITIAL_UI)
})

describe('closing the loop (TRK-12)', () => {
  it('offers Close loop only when the ends line up', () => {
    useScenarioStore.setState({ track: { elements: OVAL.elements.slice(0, 3) } })
    render(<App />)
    expect(screen.queryByRole('button', { name: /Close loop/ })).not.toBeInTheDocument()
    act(() => useScenarioStore.setState({ track: OVAL }))
    expect(screen.getByRole('button', { name: /Close loop/ })).toBeInTheDocument()
  })

  it('closes the track, hides the end + buttons, and opens again; both undoable', () => {
    render(<App />)
    fireEvent.click(screen.getByRole('button', { name: /Close loop/ }))
    expect(useScenarioStore.getState().track.closed).toBe(true)
    expect(screen.queryByTestId('add-end')).not.toBeInTheDocument()
    expect(screen.queryByTestId('add-start')).not.toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Open loop' }))
    expect(useScenarioStore.getState().track).not.toHaveProperty('closed')
    expect(screen.getByTestId('add-end')).toBeInTheDocument()
    act(() => useScenarioStore.getState().undo())
    expect(useScenarioStore.getState().track.closed).toBe(true)
    act(() => useScenarioStore.getState().undo())
    expect(useScenarioStore.getState().track.closed).toBeUndefined()
  })

  it('says how far apart the ends are when an edit breaks a closed loop', () => {
    useScenarioStore.setState({ track: { ...OVAL, closed: true } })
    render(<App />)
    act(() => useScenarioStore.getState().updateElement('e3', { lengthM: 65 }))
    expect(screen.getByRole('button', { name: /Open loop \(ends 5\.0 m, 0° apart\)/ })).toBeInTheDocument()
    expect(screen.getByTestId('add-end')).toBeInTheDocument()
  })

})
