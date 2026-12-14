// A failure while drawing shows a way back in, never a blank page, and never loses the saved work (Matt, Dec 14).
import { fireEvent, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { encodeScenario, memoryBackend, WORKING_BACKUP_PREFIX, WORKING_KEY, workingCopyFile, type KeyValueBackend } from '@storage'
import { corner, straight } from '@test/track-arbitraries'
import { CrashBoundary } from './CrashScreen'

const TRACK = { elements: [straight('e1'), corner('e2')] }
const WORKING = JSON.stringify({ openId: null, file: encodeScenario({ track: TRACK }) })

/** A child that fails while drawing, as the app did. */
function Broken(): never {
  throw new Error('boom while drawing')
}

let backend: KeyValueBackend
beforeEach(() => {
  backend = memoryBackend()
  backend.setItem(WORKING_KEY, WORKING)
  vi.spyOn(console, 'error').mockImplementation(() => undefined)
})
afterEach(() => vi.restoreAllMocks())

/** Keys of every backup the recovery made. */
describe('crash screen', () => {
  it('shows the error and the recovery steps instead of a blank page', () => {
    render(<CrashBoundary backend={backend} onRestart={() => undefined}><Broken /></CrashBoundary>)
    expect(screen.getByRole('alert')).toHaveTextContent('boom while drawing')
    expect(screen.getByRole('button', { name: 'Download my track' })).toBeInTheDocument()
  })

  it('starts fresh with the work set aside, not deleted', () => {
    render(<CrashBoundary backend={backend} onRestart={() => undefined}><Broken /></CrashBoundary>)
    vi.spyOn(Date, 'now').mockReturnValue(7)
    fireEvent.click(screen.getByRole('button', { name: /Start fresh/ }))
    expect(backend.getItem(WORKING_KEY)).toBeNull()
    expect(backend.getItem(`${WORKING_BACKUP_PREFIX}7`)).toBe(WORKING)
  })

  it('downloads a readable copy as a scenario file, and an unreadable one as it is', () => {
    expect(workingCopyFile(backend)).toMatchObject({ name: 'Recovered track.stbtrack' })
    expect(JSON.parse(workingCopyFile(backend)!.text)).toMatchObject({ kind: 'scenario', scenario: { track: { elements: [{ id: 'e1' }, { id: 'e2' }] } } })
    backend.setItem(WORKING_KEY, '{oops')
    expect(workingCopyFile(backend)).toEqual({ text: '{oops', name: 'recovered-working-copy.json' })
  })
})
