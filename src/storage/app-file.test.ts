// The app file format (TRK-19): export and import round trips, damaged files, and the shipped presets (TRK-6).
import { describe, expect, it } from 'vitest'
import { arcIntegratorGeometry } from '@core/geometry'
import { APP_FILE_FORMAT, APP_FILE_VERSION, appFileName, BUILT_IN_PRESETS, decodeAppFile, encodeAppFile, encodeScenario, parseAppFile, readPresets, SAVE_FORMAT_VERSION, SIMULATOR_APP_FILE_FORMAT, withoutAssets } from '@storage'
import { PRESET_FILES } from './presets'
import { SAMPLE } from './storage.suite'
import fixtureV1 from './__fixtures__/app-file-v1.stbtrack?raw'
import simulatorFixtureV1 from './__fixtures__/simulator-app-file-v1.rlsim?raw'

const WHEN = new Date('2026-12-14T00:00:00Z')
const IMAGE = { dataUrl: 'data:image/jpeg;base64,AAAA' }

/** Writes a file to JSON and reads it back, as a download and an import would. */
const roundTrip = (file: unknown) => parseAppFile(JSON.stringify(file))

describe('app file (TRK-19)', () => {
  it('round-trips a whole scenario with its name, description and images', () => {
    const file = encodeAppFile({ kind: 'scenario', name: '  Kart   hairpin ', description: 'Late apex', scenario: SAMPLE, assets: { a1: IMAGE } }, WHEN)
    expect(file).toMatchObject({ format: APP_FILE_FORMAT, version: APP_FILE_VERSION, kind: 'scenario', name: 'Kart hairpin', createdAt: '2026-12-14T00:00:00.000Z' })
    expect(roundTrip(file)).toEqual({ kind: 'scenario', name: 'Kart hairpin', description: 'Late apex', assets: { a1: IMAGE }, scenario: SAMPLE })
  })

  it('writes a track file with only the track, and reads it as a track', () => {
    const file = encodeAppFile({ kind: 'track', name: 'T', track: SAMPLE.track }, WHEN)
    expect(file.scenario).toEqual({ format: 'stb-track', version: SAVE_FORMAT_VERSION, track: SAMPLE.track })
    expect(roundTrip(file)).toMatchObject({ kind: 'track', track: SAMPLE.track })
  })

  it('carries the racing line with a track (LINE-3)', () => {
    const lineEdits = { 'c0-apex-0': { alongM: 1, offsetM: -2 } }
    const addedPoints = [{ id: 'u1', trackS: 3, offsetM: 0.5, kind: 'apex' as const }]
    const file = encodeAppFile({ kind: 'track', name: 'T', track: SAMPLE.track, lineEdits, addedPoints }, WHEN)
    expect(roundTrip(file)).toMatchObject({ kind: 'track', lineEdits, addedPoints })
    expect(roundTrip(encodeAppFile({ kind: 'track', name: 'T', track: SAMPLE.track, lineEdits: {}, addedPoints: [] }, WHEN))).not.toHaveProperty('lineEdits')
  })

  it('carries the background photo with a track', () => {
    const background = { assetId: 'a1', centreX: 1, centreY: 2, rotationRad: 0.1, widthM: 120, aspect: 0.75, opacity: 0.5, locked: false, hidden: false }
    const file = encodeAppFile({ kind: 'track', name: 'T', track: SAMPLE.track, background, assets: { a1: IMAGE } }, WHEN)
    expect(roundTrip(file)).toEqual({ kind: 'track', name: 'T', description: '', track: SAMPLE.track, background, assets: { a1: IMAGE } })
  })

  it('drops embedded images for share links and cloud saves, keeping the rest', () => {
    const file = encodeAppFile({ kind: 'scenario', name: 'S', scenario: SAMPLE, assets: { a1: IMAGE } }, WHEN)
    const slim = withoutAssets(file)
    expect(slim).not.toHaveProperty('assets')
    expect(decodeAppFile(slim)).toMatchObject({ kind: 'scenario', scenario: SAMPLE, assets: {} })
  })

  it('drops damaged images but still opens the scenario', () => {
    const file = { ...encodeAppFile({ kind: 'scenario', name: 'S', scenario: SAMPLE }, WHEN), assets: { bad: { dataUrl: 'javascript:alert(1)' }, worse: null, ok: IMAGE } }
    expect(decodeAppFile(file)?.assets).toEqual({ ok: IMAGE })
  })

  it('opens a bare scenario save as the device storage writes it', () => {
    expect(decodeAppFile(encodeScenario(SAMPLE))).toMatchObject({ kind: 'scenario', scenario: SAMPLE, name: '' })
  })

  it('rejects files from a newer app, unknown kinds, damaged bodies and text that is not JSON', () => {
    const good = encodeAppFile({ kind: 'scenario', name: 'S', scenario: SAMPLE }, WHEN)
    expect(decodeAppFile({ ...good, version: APP_FILE_VERSION + 1 })).toBeNull()
    expect(decodeAppFile({ ...good, version: 0 })).toBeNull()
    expect(decodeAppFile({ ...good, kind: 'lap' })).toBeNull()
    expect(decodeAppFile({ ...good, scenario: { format: 'stb-track', version: 1, track: { elements: [] } } })).toBeNull()
    expect(decodeAppFile({ ...good, kind: 'car' })).toBeNull()
    expect(decodeAppFile({ hello: 'world' })).toBeNull()
    expect(parseAppFile('not json')).toBeNull()
  })

  it('reads the frozen version 1 file', () => {
    const contents = parseAppFile(fixtureV1)
    expect(contents).toMatchObject({ kind: 'track', name: 'Fixture hairpin', track: { rotationRad: 0.25 }, background: { assetId: 'a1' }, assets: { a1: { dataUrl: 'data:image/png;base64,iVBORw0KGgo=' } } })
  })

  it('opens a Racing Line Simulator file for its track, line and images, leaving its inputs and car behind', () => {
    // Frozen too: a file from the simulator this project was spun off from.
    const contents = parseAppFile(simulatorFixtureV1)
    expect(contents).toMatchObject({ kind: 'scenario', name: 'Fixture hairpin', assets: { a1: { dataUrl: 'data:image/png;base64,iVBORw0KGgo=' } } })
    expect(contents?.kind === 'scenario' && contents.scenario).toEqual({ track: expect.objectContaining({ rotationRad: 0.25 }), lineEdits: { 'c0-apex-0': { alongM: 2, offsetM: -1 } } })
    const raw = JSON.parse(simulatorFixtureV1) as Record<string, unknown>
    expect(raw.format).toBe(SIMULATOR_APP_FILE_FORMAT)
    expect(decodeAppFile({ ...raw, kind: 'car' })).toBeNull()
    expect(decodeAppFile({ ...raw, version: 2 })).toBeNull()
  })

  it('makes safe file names with the extension', () => {
    expect(appFileName('Kart: hairpin / wet?', 'scenario')).toBe('Kart hairpin wet.stbtrack')
    expect(appFileName('  ', 'track')).toBe('track.stbtrack')
  })
})

describe('built-in presets (TRK-6)', () => {
  it('ships at least 6, and every preset file reads, has a name and description, and builds a track', () => {
    expect(BUILT_IN_PRESETS.length).toBeGreaterThanOrEqual(6)
    expect(BUILT_IN_PRESETS).toHaveLength(Object.keys(PRESET_FILES).length)
    for (const { id, contents } of BUILT_IN_PRESETS) {
      expect(`${id}: ${contents.name}`).not.toBe(`${id}: `)
      expect(`${id}: ${contents.description}`).not.toBe(`${id}: `)
      const track = contents.kind === 'track' ? contents.track : contents.scenario.track
      expect({ id, length: arcIntegratorGeometry.compute(track).totalLengthM }).toEqual({ id, length: expect.any(Number) })
    }
  })

  it('orders by file name, uses it as the id, and leaves out unreadable files', () => {
    const file = JSON.stringify(encodeAppFile({ kind: 'track', name: 'B', track: SAMPLE.track }, WHEN))
    const presets = readPresets({ '/presets/tracks/02-b.stbtrack': file, '/presets/tracks/01-a.stbtrack': file.replace('"B"', '"A"'), '/presets/tracks/03-bad.stbtrack': '{' })
    expect(presets.map((p) => [p.id, p.contents.name])).toEqual([['01-a', 'A'], ['02-b', 'B']])
  })
})
