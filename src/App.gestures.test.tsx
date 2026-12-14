// Map gestures recover on their own (VIZ-1): a finger that lifts where the map never hears it
// must not haunt the next pan or pinch.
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

/**
 * Pans the map 50 px right with one finger and returns the view's transform.
 *
 * @param pointerId - The finger's pointer id.
 * @returns The world group's transform after the pan.
 */
function panRight(pointerId: number): string | null {
  // Down, move and up on the map itself.
  const svg = screen.getByTestId('track-svg')
  fireEvent.pointerDown(svg, { pointerId, isPrimary: true, clientX: 100, clientY: 100, buttons: 1 })
  fireEvent.pointerMove(svg, { pointerId, isPrimary: true, clientX: 150, clientY: 100, buttons: 1 })
  fireEvent.pointerUp(svg, { pointerId, isPrimary: true, clientX: 150, clientY: 100 })
  return screen.getByTestId('world').getAttribute('transform')
}

describe('map gestures', () => {
  it('pans 1:1 after a finger lifted off the map while on a control', () => {
    // Step 1: the pan a fresh map gives.
    const { unmount } = render(<App />)
    const clean = panRight(1)
    unmount()
    useScenarioStore.setState(INITIAL_STATE)
    // Step 2: a finger lands on a map control, slides off the map and lifts out there.
    render(<App />)
    const control = screen.getByRole('button', { name: 'Add element' })
    fireEvent.pointerDown(control, { pointerId: 7, isPrimary: true, clientX: 300, clientY: 300, buttons: 1 })
    fireEvent.pointerUp(document.body, { pointerId: 7, isPrimary: true })
    // Step 3: the next pan is the same as on a fresh map.
    expect(panRight(2)).toBe(clean)
  })

  it('a new first finger drops any finger the map never heard lift', () => {
    const { unmount } = render(<App />)
    const clean = panRight(1)
    unmount()
    useScenarioStore.setState(INITIAL_STATE)
    render(<App />)
    // A second finger whose "up" was lost entirely (no event at all).
    const svg = screen.getByTestId('track-svg')
    fireEvent.pointerDown(svg, { pointerId: 8, isPrimary: true, clientX: 40, clientY: 40, buttons: 1 })
    expect(panRight(3)).toBe(clean)
  })
})
