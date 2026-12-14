// Racing line authoring in Line mode: the switch, tap-to-select points, sliders, the add-point chooser, reset, undo and saving (LINE-3, LINE-5, NFR-5).
import { act, fireEvent, render, screen } from '@testing-library/react'
import { beforeAll, beforeEach, describe, expect, it } from 'vitest'
import { INITIAL_STATE, INITIAL_UI, scenarioOf, useScenarioStore, useUiStore } from '@state'
import App from './App'

beforeAll(() => {
  // jsdom has no ResizeObserver; the track view only needs it to exist.
  globalThis.ResizeObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
  } as unknown as typeof ResizeObserver
})

beforeEach(() => {
  useScenarioStore.setState(INITIAL_STATE)
  useUiStore.setState(INITIAL_UI)
})

/** Switches the header to Line mode. */
const toLineMode = () => fireEvent.click(screen.getByRole('radio', { name: 'Line' }))

describe('Line mode', () => {
  it('shows the line and its points only in Line mode, with the line panel in place of the element editor', () => {
    render(<App />)
    expect(screen.queryByTestId('racing-line')).not.toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Apex point, corner 1' })).not.toBeInTheDocument()
    toLineMode()
    expect(screen.getByTestId('racing-line')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Apex point, corner 1' })).toBeInTheDocument()
    expect(screen.getByRole('complementary', { name: 'Racing line' })).toBeInTheDocument()
    expect(screen.queryByRole('region', { name: 'Edit element 2' })).not.toBeInTheDocument()
    fireEvent.click(screen.getByRole('radio', { name: 'Track' }))
    expect(screen.queryByTestId('racing-line')).not.toBeInTheDocument()
  })

  it('taps the apex, slides it later and to the right, then resets the line and undoes the reset', () => {
    render(<App />)
    toLineMode()
    const apex = screen.getByRole('button', { name: 'Apex point, corner 1' })
    fireEvent.click(apex)
    expect(apex).toHaveAttribute('aria-pressed', 'true')
    fireEvent.change(screen.getByRole('slider', { name: /Earlier/ }), { target: { value: '1.5' } })
    fireEvent.change(screen.getByRole('slider', { name: /Left/ }), { target: { value: '0.5' } })
    const edit = useScenarioStore.getState().lineEdits['c0-apex-0']
    expect(edit?.alongM).toBeCloseTo(1.5, 9)
    // Right is a negative offset: positive offsets are to the left.
    expect(edit?.offsetM).toBeCloseTo(-0.5, 9)
    fireEvent.click(screen.getByRole('button', { name: 'Reset line' }))
    expect(useScenarioStore.getState().lineEdits).toEqual({})
    expect(screen.queryByRole('button', { name: 'Reset line' })).not.toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Undo' }))
    expect(useScenarioStore.getState().lineEdits['c0-apex-0']).toBeDefined()
  })

  it('adds a point from the chooser, moves it, removes it from its card', () => {
    render(<App />)
    toLineMode()
    act(() => useUiStore.getState().setLineSpot({ trackS: 5, offsetM: 0, x: 100, y: 100 }))
    fireEvent.click(screen.getByRole('button', { name: 'Entry' }))
    expect(useScenarioStore.getState().addedPoints).toEqual([{ id: 'u1', trackS: 5, offsetM: 0, kind: 'entry' }])
    // The new point's card opens straight away.
    fireEvent.change(screen.getByRole('slider', { name: /Earlier/ }), { target: { value: '2' } })
    expect(useScenarioStore.getState().addedPoints[0]?.trackS).toBeCloseTo(7, 9)
    fireEvent.click(screen.getByRole('button', { name: 'Remove' }))
    expect(useScenarioStore.getState().addedPoints).toEqual([])
  })

  it('removes one of the line\'s own points until reset brings it back', () => {
    render(<App />)
    toLineMode()
    fireEvent.click(screen.getByRole('button', { name: 'Apex point, corner 1' }))
    fireEvent.click(screen.getByRole('button', { name: 'Remove' }))
    expect(screen.queryByRole('button', { name: 'Apex point, corner 1' })).not.toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Reset line' }))
    expect(screen.getByRole('button', { name: 'Apex point, corner 1' })).toBeInTheDocument()
  })

  it('saves the line with the track', () => {
    act(() => useScenarioStore.getState().moveHandle('c0-apex-0', { alongM: 1, offsetM: 2 }))
    act(() => void useScenarioStore.getState().addPoint(4, 0.5, 'exit'))
    const saved = scenarioOf(useScenarioStore.getState())
    expect(saved.lineEdits).toEqual({ 'c0-apex-0': { alongM: 1, offsetM: 2 } })
    expect(saved.addedPoints).toEqual([{ id: 'u1', trackS: 4, offsetM: 0.5, kind: 'exit' }])
    expect(scenarioOf(INITIAL_STATE)).not.toHaveProperty('lineEdits')
  })
})
