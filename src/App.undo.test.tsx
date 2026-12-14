// Undo and redo buttons on the map and the keyboard shortcuts (LINE-5, NFR-5).
import { fireEvent, render, screen } from '@testing-library/react'
import { beforeAll, beforeEach, describe, expect, it } from 'vitest'
import { INITIAL_STATE, INITIAL_UI, useScenarioStore, useUiStore } from '@state'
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

const count = () => useScenarioStore.getState().track.elements.length

describe('undo controls', () => {
  it('starts with nothing to undo or redo', () => {
    render(<App />)
    expect(screen.getByRole('button', { name: 'Undo' })).toBeDisabled()
    expect(screen.getByRole('button', { name: 'Redo' })).toBeDisabled()
  })

  it('undoes and redoes an added element from the map buttons', () => {
    render(<App />)
    fireEvent.click(screen.getByRole('button', { name: 'Add element' }))
    fireEvent.click(screen.getByRole('menuitem', { name: 'Straight' }))
    expect(count()).toBe(4)
    fireEvent.click(screen.getByRole('button', { name: 'Undo' }))
    expect(count()).toBe(3)
    fireEvent.click(screen.getByRole('button', { name: 'Redo' }))
    expect(count()).toBe(4)
  })

  it('undoes with Ctrl+Z and redoes with Ctrl+Shift+Z', () => {
    render(<App />)
    useScenarioStore.getState().addElement('corner')
    fireEvent.keyDown(window, { key: 'z', ctrlKey: true })
    expect(count()).toBe(3)
    fireEvent.keyDown(window, { key: 'Z', ctrlKey: true, shiftKey: true })
    expect(count()).toBe(4)
    fireEvent.keyDown(window, { key: 'z' })
    expect(count()).toBe(4)
  })
})
