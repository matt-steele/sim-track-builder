// The on-device storage and its in-memory twin pass the storage contract (PREF-2, PREF-8).
import { beforeEach, describe, expect, it } from 'vitest'
import { createDeviceStorage, createKeyValueStorage, memoryBackend, StorageError, type KeyValueBackend } from '@storage'
import { describeStorageContract, SAMPLE } from './storage.suite'

beforeEach(() => localStorage.clear())

describeStorageContract('local storage', (now) => createKeyValueStorage(localStorage, { id: 'storage/local', now }))
describeStorageContract('memory storage', (now) => createKeyValueStorage(memoryBackend(), { id: 'storage/memory', now }))

describe('device storage', () => {
  it('uses local storage, so saves outlive the page', async () => {
    const saved = await createDeviceStorage().save('Keep me', SAMPLE)
    // A new storage object, as after a reload, still finds it.
    const again = createDeviceStorage()
    expect(again.id).toBe('storage/local')
    expect((await again.load(saved.id))?.data).toEqual(SAMPLE)
  })

  it('drops damaged list entries and reads damaged saves as missing', async () => {
    const storage = createDeviceStorage()
    const saved = await storage.save('Good', SAMPLE)
    const index = JSON.parse(localStorage.getItem('stb-saves:index')!) as unknown[]
    localStorage.setItem('stb-saves:index', JSON.stringify([...index, { id: 5 }, null]))
    expect((await storage.list()).map((s) => s.name)).toEqual(['Good'])
    localStorage.setItem(`stb-saves:${saved.id}`, '{not json')
    expect(await storage.load(saved.id)).toBeNull()
    localStorage.setItem('stb-saves-working', '{oops')
    expect(await storage.loadWorking()).toBeNull()
    localStorage.setItem('stb-saves:index', 'garbage')
    expect(await storage.list()).toEqual([])
  })

  it('reports a full device as a readable StorageError', async () => {
    const full: KeyValueBackend = { ...memoryBackend(), setItem: () => { throw new Error('QuotaExceededError') } }
    const storage = createKeyValueStorage(full, { id: 'storage/full' })
    await expect(storage.save('Too big', SAMPLE)).rejects.toBeInstanceOf(StorageError)
  })
})
