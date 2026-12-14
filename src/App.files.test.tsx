// App files (TRK-19) and built-in presets (TRK-6): export, import and one-tap presets from the app.
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { activeStorage, INITIAL_STATE, INITIAL_UI, startPersistence, storeBackgroundImage, useScenarioStore, useUiStore } from '@state'
import { BUILT_IN_PRESETS, createKeyValueStorage, encodeAppFile, memoryBackend } from '@storage'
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

afterEach(() => vi.restoreAllMocks())

/** Picks a file in the first Import file picker, as the user would. */
function pick(text: string, name = 'x.stbtrack') {
  const input = screen.getAllByLabelText('Import file')[0] as HTMLInputElement
  fireEvent.change(input, { target: { files: [new File([text], name)] } })
}

describe('app files (TRK-19)', () => {
  it('exports the track as a named .stbtrack download', async () => {
    // jsdom has no blob URLs; capture the blob and the link's file name instead.
    let blob: Blob | undefined
    URL.createObjectURL = vi.fn<(b: Blob) => string>((b) => ((blob = b), 'blob:x'))
    URL.revokeObjectURL = vi.fn<(url: string) => void>()
    const clicked = vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (this: HTMLAnchorElement) {
      expect(this.download).toBe('Track.stbtrack')
    })
    render(<App />)
    fireEvent.click(screen.getByRole('button', { name: 'Export track' }))
    await waitFor(() => expect(clicked).toHaveBeenCalledOnce())
    const file = JSON.parse(await blob!.text())
    expect(file).toMatchObject({ format: 'stb-file', kind: 'track', scenario: { track: { elements: [{ id: 'e1' }, { id: 'e2' }, { id: 'e3' }] } } })
    expect(screen.getByText('Exported track “Track”')).toBeInTheDocument()
  })

  it('imports a track file as one undo step', async () => {
    const track = { elements: [{ id: 'e1', kind: 'straight', widthM: 12 }, { id: 'e2', kind: 'straight', widthM: 12 }] } as const
    render(<App />)
    pick(JSON.stringify(encodeAppFile({ kind: 'track', name: 'Two straights', track })))
    expect(await screen.findByText('Opened “Two straights”')).toBeInTheDocument()
    expect(useScenarioStore.getState().track).toEqual(track)
    act(() => useScenarioStore.getState().undo())
    expect(useScenarioStore.getState().track.elements).toHaveLength(3)
  })

  it('embeds the background photo on export and stores it again on import (TRK-13)', async () => {
    // Step 1: a scenario with a photo behind it.
    const photo = 'data:image/jpeg;base64,/9j/AAAA'
    const assetId = await storeBackgroundImage(photo)
    const background = { assetId, centreX: 0, centreY: 0, rotationRad: 0, widthM: 100, aspect: 0.5, opacity: 0.6, locked: false, hidden: false }
    act(() => useScenarioStore.getState().setBackground(background))
    let blob: Blob | undefined
    URL.createObjectURL = vi.fn<(b: Blob) => string>((b) => ((blob = b), 'blob:x'))
    URL.revokeObjectURL = vi.fn<(url: string) => void>()
    vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => {})
    render(<App />)
    // Step 2: the export carries the pixels under the background's id.
    fireEvent.click(screen.getByRole('button', { name: 'Export track' }))
    await waitFor(() => expect(blob).toBeDefined())
    const text = await blob!.text()
    expect(JSON.parse(text)).toMatchObject({ kind: 'track', scenario: { background: { assetId } }, assets: { [assetId]: { dataUrl: photo } } })
    // Step 3: on a device without the photo, import stores it and points the background at it.
    await activeStorage().assets.prune(new Set())
    act(() => useScenarioStore.getState().setBackground(null))
    pick(text.replaceAll(assetId, 'from-elsewhere'))
    await waitFor(() => expect(useScenarioStore.getState().background).toMatchObject({ assetId, widthM: 100 }))
    expect(await activeStorage().assets.load(assetId)).toBe(photo)
  })

  it('says so when a file cannot be opened', async () => {
    render(<App />)
    pick('{"nope":1}', 'notes.json')
    expect(await screen.findByText('notes.json is not a file this app can open.')).toBeInTheDocument()
  })
})

describe('built-in presets (TRK-6)', () => {
  it('lists the presets in the menu and opens one in one tap', async () => {
    render(<App />)
    fireEvent.click(screen.getByRole('button', { name: 'Menu' }))
    fireEvent.click(screen.getByRole('menuitem', { name: /Presets/ }))
    const first = BUILT_IN_PRESETS[0]!
    fireEvent.click(screen.getByRole('menuitem', { name: new RegExp(first.contents.name) }))
    await waitFor(() => expect(useScenarioStore.getState().track).toEqual(first.contents.kind === 'track' && first.contents.track))
    expect(screen.queryByRole('menu')).not.toBeInTheDocument()
  })
})
