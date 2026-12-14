// Background image: add one from the gear, line it up with the map handles, lock it (TRK-13).
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { INITIAL_STATE, INITIAL_UI, startPersistence, useScenarioStore, useUiStore } from '@state'
import { createKeyValueStorage, memoryBackend } from '@storage'
import App from './App'

// jsdom cannot decode images or draw on a canvas, so the picker's reader is replaced.
vi.mock('./ui/image-file', () => ({ readImageFile: async () => ({ dataUrl: 'data:image/jpeg;base64,QUJD', aspect: 0.5 }), MAX_IMAGE_PX: 2048 }))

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

/** Opens the background image button and picks an image. */
async function addImage() {
  fireEvent.click(screen.getByRole('button', { name: 'Background image' }))
  fireEvent.change(screen.getByTestId('background-file'), { target: { files: [new File(['x'], 'track.png', { type: 'image/png' })] } })
  await waitFor(() => expect(useScenarioStore.getState().background).not.toBeNull())
}

describe('background image (TRK-13)', () => {
  it('adds an image under the track, unlocked, with move, turn and scale handles', async () => {
    render(<App />)
    await addImage()
    expect(await screen.findByTestId('background-image')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Move background image' })).toBeInTheDocument()
    expect(screen.getByRole('button', { name: /Turn background image/ })).toBeInTheDocument()
    expect(screen.getByRole('button', { name: /Scale background image/ })).toBeInTheDocument()
  })

  it('locks and unlocks all three at once from the map', async () => {
    render(<App />)
    await addImage()
    fireEvent.click(screen.getByRole('button', { name: 'Lock background image' }))
    expect(useScenarioStore.getState().background?.locked).toBe(true)
    expect(screen.queryByRole('button', { name: 'Move background image' })).not.toBeInTheDocument()
    expect(screen.queryByRole('button', { name: /Turn background image/ })).not.toBeInTheDocument()
    expect(screen.queryByRole('button', { name: /Scale background image/ })).not.toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Unlock background image' }))
    expect(screen.getByRole('button', { name: 'Move background image' })).toBeInTheDocument()
  })

  it('stays put when the track is rotated, and undo removes it', async () => {
    render(<App />)
    await addImage()
    const before = useScenarioStore.getState().background
    act(() => useScenarioStore.getState().rotateTrack(Math.PI / 4, { x: 0, y: 0 }))
    expect(useScenarioStore.getState().background).toEqual(before)
    act(() => useScenarioStore.getState().undo())
    act(() => useScenarioStore.getState().undo())
    expect(useScenarioStore.getState().background).toBeNull()
  })

  it('hides, sets opacity and removes from the gear', async () => {
    render(<App />)
    await addImage()
    fireEvent.change(screen.getByRole('slider', { name: /Opacity/ }), { target: { value: '40' } })
    expect(useScenarioStore.getState().background?.opacity).toBeCloseTo(0.4)
    fireEvent.click(screen.getByRole('radio', { name: 'Hidden' }))
    expect(screen.queryByTestId('background-image')).not.toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Remove' }))
    expect(useScenarioStore.getState().background).toBeNull()
  })

  it('moves with the move handle, one drag being one undo step', async () => {
    render(<App />)
    await addImage()
    const start = useScenarioStore.getState().background!
    const handle = screen.getByRole('button', { name: 'Move background image' })
    fireEvent.pointerDown(handle, { pointerId: 1, clientX: 100, clientY: 100 })
    fireEvent.pointerMove(handle, { pointerId: 1, clientX: 120, clientY: 100 })
    fireEvent.pointerMove(handle, { pointerId: 1, clientX: 140, clientY: 100 })
    fireEvent.pointerUp(handle, { pointerId: 1 })
    expect(useScenarioStore.getState().background!.centreX).toBeGreaterThan(start.centreX)
    act(() => useScenarioStore.getState().undo())
    expect(useScenarioStore.getState().background!.centreX).toBe(start.centreX)
  })

  it('still takes the picked file after the card closes while the picker is open', async () => {
    render(<App />)
    fireEvent.click(screen.getByRole('button', { name: 'Background image' }))
    fireEvent.click(screen.getByRole('button', { name: 'Add image' }))
    // The device's picker takes focus from the page; the card may close before the file arrives.
    fireEvent.click(screen.getByRole('button', { name: 'Background image' }))
    expect(screen.queryByRole('button', { name: 'Add image' })).not.toBeInTheDocument()
    fireEvent.change(screen.getByTestId('background-file'), { target: { files: [new File(['x'], 'track.png', { type: 'image/png' })] } })
    await waitFor(() => expect(useScenarioStore.getState().background).not.toBeNull())
    expect(await screen.findByTestId('background-image')).toBeInTheDocument()
  })

  it('keeps the card open when focus leaves the page for the picker', () => {
    render(<App />)
    fireEvent.click(screen.getByRole('button', { name: 'Background image' }))
    const add = screen.getByRole('button', { name: 'Add image' })
    const hasFocus = vi.spyOn(document, 'hasFocus').mockReturnValue(false)
    fireEvent.blur(add, { relatedTarget: null })
    expect(screen.getByRole('button', { name: 'Add image' })).toBeInTheDocument()
    hasFocus.mockRestore()
  })
})
