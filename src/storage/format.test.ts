// The versioned save format reads every released version and rejects anything else (TRK-9).
import { describe, expect, it } from 'vitest'
import { decodeScenario, encodeScenario, SAVE_FORMAT, SAVE_FORMAT_VERSION, SIMULATOR_SAVE_FORMAT } from '@storage'
import { SAMPLE } from './storage.suite'
import v1 from './__fixtures__/scenario-v1.json'
import v2 from './__fixtures__/scenario-v2.json'
import simulatorV1 from './__fixtures__/simulator-scenario-v1.json'

describe('save format (TRK-9)', () => {
  it('writes the format name and current version', () => {
    const file = encodeScenario(SAMPLE)
    expect(file.format).toBe(SAVE_FORMAT)
    expect(file.version).toBe(SAVE_FORMAT_VERSION)
    expect(decodeScenario(JSON.parse(JSON.stringify(file)))).toEqual(SAMPLE)
  })

  it('still opens a save written by version 1', () => {
    // This file is frozen: never edit it. Add a new fixture for each new version.
    const data = decodeScenario(v1)
    expect(data?.track.elements.map((e) => e.kind)).toEqual(['straight', 'corner', 'chicane'])
    expect(data?.track.rotationRad).toBe(0.25)
  })

  it('opens a version 1 save with the default line', () => {
    const data = decodeScenario(v1)
    expect(data).not.toHaveProperty('lineEdits')
    expect(data).not.toHaveProperty('addedPoints')
  })

  it('still opens a save written by version 2, with its racing line changes (LINE-3)', () => {
    // Frozen too.
    const data = decodeScenario(v2)
    expect(data?.track).toEqual(decodeScenario(v1)?.track)
    expect(data?.lineEdits).toEqual({ 'c0-apex-0': { alongM: 1.5, offsetM: -2 }, 'c0-exit': { alongM: 0, offsetM: 0, removed: true } })
    expect(data?.addedPoints?.map((p) => p.id)).toEqual(['u1', 'u2'])
  })

  it('drops damaged line entries and keeps the rest', () => {
    const data = decodeScenario({ ...v2, lineEdits: { a: { alongM: 'x', offsetM: 0 }, b: { alongM: 1, offsetM: 2 } }, addedPoints: [{ id: 'u1', trackS: 1, offsetM: 0, kind: 'corner' }, { id: 'u2', trackS: 2, offsetM: 0 }] })
    expect(data?.lineEdits).toEqual({ b: { alongM: 1, offsetM: 2 } })
    expect(data?.addedPoints).toEqual([{ id: 'u2', trackS: 2, offsetM: 0 }])
    expect(decodeScenario({ ...v2, lineEdits: [], addedPoints: {} })).not.toHaveProperty('lineEdits')
  })

  it('writes line changes only when there are any', () => {
    expect(encodeScenario({ ...SAMPLE, lineEdits: {}, addedPoints: [] })).not.toHaveProperty('lineEdits')
    expect(encodeScenario({ ...SAMPLE, lineEdits: {}, addedPoints: [] })).not.toHaveProperty('addedPoints')
  })

  it('opens a Racing Line Simulator version 1 save for its track and line', () => {
    // Also frozen: a save from the simulator this project was spun off from.
    expect(simulatorV1.format).toBe(SIMULATOR_SAVE_FORMAT)
    const data = decodeScenario(simulatorV1)
    expect(data?.track).toEqual(decodeScenario(v1)?.track)
    expect(data?.lineEdits).toEqual({ 'c0-apex-0': { alongM: 30, offsetM: -1 } })
    expect(decodeScenario({ ...simulatorV1, version: 2 })).toBeNull()
    expect(decodeScenario({ ...simulatorV1, track: { elements: [] } })).toBeNull()
  })

  it('rejects other JSON, newer versions and damaged tracks', () => {
    const good = encodeScenario(SAMPLE)
    expect(decodeScenario(null)).toBeNull()
    expect(decodeScenario({ ...good, format: 'other' })).toBeNull()
    expect(decodeScenario({ ...good, version: SAVE_FORMAT_VERSION + 1 })).toBeNull()
    expect(decodeScenario({ ...good, version: 0 })).toBeNull()
    expect(decodeScenario({ ...good, version: 1.5 })).toBeNull()
    expect(decodeScenario({ ...good, track: { elements: [good.track.elements[0]] } })).toBeNull()
    expect(decodeScenario({ ...good, track: { elements: [{ id: 'a', kind: 'loop', widthM: 8 }, { id: 'b', kind: 'straight', widthM: 8 }] } })).toBeNull()
    expect(decodeScenario({ ...good, track: { elements: [{ id: 'a', kind: 'straight', widthM: Number.NaN }, { id: 'b', kind: 'straight', widthM: 8 }] } })).toBeNull()
  })
})

describe('closed circuits (TRK-12)', () => {
  it('keeps a closed track closed through a save', () => {
    const closed = { ...SAMPLE, track: { ...SAMPLE.track, closed: true } }
    expect(decodeScenario(JSON.parse(JSON.stringify(encodeScenario(closed))))?.track.closed).toBe(true)
  })
})

describe('background image (TRK-13)', () => {
  const background = { assetId: 'img-1', centreX: 1, centreY: 2, rotationRad: 0.5, widthM: 80, aspect: 0.5, opacity: 0.7, locked: false, hidden: true }

  it('writes only when there is one, and reads it back', () => {
    expect(encodeScenario(SAMPLE)).not.toHaveProperty('background')
    expect(decodeScenario(encodeScenario({ ...SAMPLE, background }))?.background).toEqual(background)
  })

  it('drops a damaged background but keeps the save, and holds opacity to 0 to 1', () => {
    const file = encodeScenario(SAMPLE)
    expect(decodeScenario({ ...file, background: { ...background, widthM: -3 } })).not.toHaveProperty('background')
    expect(decodeScenario({ ...file, background: { ...background, assetId: 7 } })).not.toHaveProperty('background')
    expect(decodeScenario({ ...file, background: { ...background, opacity: 4, locked: 'yes' } })?.background).toMatchObject({ opacity: 1, locked: false })
  })
})
