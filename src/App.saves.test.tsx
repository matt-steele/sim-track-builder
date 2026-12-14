// Track saves: save, open, rename and delete named scenarios from the track editor pane (PREF-2).
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { beforeAll, beforeEach, describe, expect, it } from 'vitest'
import { INITIAL_STATE, INITIAL_UI, startPersistence, useScenarioStore, useUiStore } from '@state'
import { createKeyValueStorage, memoryBackend } from '@storage'
import App from './App'

beforeAll(() => {
  // jsdom has no ResizeObserver; the track view only needs it to exist.
  globalThis.ResizeObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
  } as unknown as typeof ResizeObserver
})

beforeEach(async () => {
  useScenarioStore.setState(INITIAL_STATE)
  useUiStore.setState(INITIAL_UI)
  const stop = await startPersistence(createKeyValueStorage(memoryBackend(), { id: 'storage/memory' }))
  stop()
})

describe('track saves (PREF-2)', () => {
  it('sit in the track editor pane, not the menu', () => {
    render(<App />)
    expect(screen.getByRole('complementary', { name: 'Track editor' })).toContainElement(screen.getByRole('region', { name: 'Track saves' }))
    fireEvent.click(screen.getByRole('button', { name: 'Menu' }))
    expect(screen.queryByRole('menuitem', { name: /Saves/ })).not.toBeInTheDocument()
  })

  it('saves, then opens the save after the track changed', async () => {
    render(<App />)
    expect(await screen.findByText(/No saves yet/)).toBeInTheDocument()
    fireEvent.change(screen.getByRole('textbox', { name: 'Save name' }), { target: { value: 'Indoor hairpin' } })
    fireEvent.click(screen.getByRole('button', { name: 'Save' }))
    expect(await screen.findByRole('button', { name: 'Open Indoor hairpin' })).toBeInTheDocument()
    // Matching the open save's name turns Save into Update.
    expect(screen.getByRole('button', { name: 'Update' })).toBeInTheDocument()
    // Change the track, then open the save: the old track returns.
    act(() => useScenarioStore.getState().setAllWidths(15))
    fireEvent.click(screen.getByRole('button', { name: 'Open Indoor hairpin' }))
    await waitFor(() => expect(useScenarioStore.getState().track.elements[0]?.widthM).toBe(8))
  })

  it('renames and deletes with a confirming tap', async () => {
    render(<App />)
    fireEvent.change(screen.getByRole('textbox', { name: 'Save name' }), { target: { value: 'Old' } })
    fireEvent.click(screen.getByRole('button', { name: 'Save' }))
    fireEvent.click(await screen.findByRole('button', { name: 'Rename Old' }))
    const field = screen.getByRole('textbox', { name: 'New name for Old' })
    fireEvent.change(field, { target: { value: 'New' } })
    fireEvent.keyDown(field, { key: 'Enter' })
    fireEvent.blur(field)
    fireEvent.click(await screen.findByRole('button', { name: 'Delete New' }))
    fireEvent.click(screen.getByRole('button', { name: 'Confirm delete New' }))
    expect(await screen.findByText(/No saves yet/)).toBeInTheDocument()
    expect(useScenarioStore.getState().openSave).toBeNull()
  })
})
