import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, nextTick, reactive } from 'vue'
import { mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'

const tg = reactive({ state: null as { quiet: { enabled: boolean; from: string; to: string } } | null, start: vi.fn(), set: vi.fn(async () => ({ ok: true })) })
const update = vi.fn()

vi.mock('@features/telegram', () => ({ hasTelegram: true, useTelegramStore: () => tg }))
vi.mock('../../../app/stores/connection', () => ({ useConnectionStore: () => ({ updateNotify: update }) }))

import { useExtrasStore } from '../../../core/stores/extras'
import { QUIET_MIGRATED_KEY } from '../lib/quietSync'
import { useQuietSync } from './useQuietSync'

let mounted: VueWrapper | null = null
const Host = defineComponent({ setup: () => useQuietSync(), template: '<i />' })

function setup(toast: { enabled: boolean; from: string; to: string }, telegram: { enabled: boolean; from: string; to: string } | null) {
  const pinia = createPinia()
  setActivePinia(pinia)
  useExtrasStore().notify = { toast: 'on', kinds: {}, quiet: toast, idleMinutes: 0, health: 'ok' } as never
  tg.state = telegram ? { quiet: telegram } : null
  mounted = mount(Host, { global: { plugins: [pinia] } })
  return mounted
}

describe('useQuietSync', () => {
  afterEach(() => {
    mounted?.unmount()
    mounted = null
  })

  beforeEach(() => {
    localStorage.clear()
    update.mockClear()
    tg.set.mockClear()
  })

  it('adopts Telegram hours once when only Telegram had them, then marks the migration', async () => {
    setup({ enabled: false, from: '22:00', to: '08:00' }, { enabled: true, from: '23:30', to: '06:30' })
    await nextTick()
    expect(update).toHaveBeenCalledWith({ quiet: { enabled: true, from: '23:30', to: '06:30' } })
    expect(tg.set).not.toHaveBeenCalled()
    expect(localStorage.getItem(QUIET_MIGRATED_KEY)).toBe('1')
  })

  it('keeps the toast hours and pushes them to Telegram when both are on', async () => {
    setup({ enabled: true, from: '22:00', to: '07:00' }, { enabled: true, from: '23:00', to: '06:00' })
    await nextTick()
    expect(update).not.toHaveBeenCalled()
    expect(tg.set).toHaveBeenCalledWith({ quiet: { enabled: true, from: '22:00', to: '07:00' } })
  })

  it('mirrors once when Settings and the Alerts page both use it', async () => {
    setup({ enabled: true, from: '22:00', to: '07:00' }, { enabled: true, from: '23:00', to: '06:00' })
    const second = mount(Host)
    await nextTick()
    expect(tg.set).toHaveBeenCalledTimes(1)
    second.unmount()
  })

  it('waits until Telegram state is loaded before migrating', async () => {
    setup({ enabled: false, from: '22:00', to: '08:00' }, null)
    await nextTick()
    expect(localStorage.getItem(QUIET_MIGRATED_KEY)).toBeNull()
    tg.state = { quiet: { enabled: true, from: '21:00', to: '05:00' } }
    await nextTick()
    expect(update).toHaveBeenCalledWith({ quiet: { enabled: true, from: '21:00', to: '05:00' } })
    expect(localStorage.getItem(QUIET_MIGRATED_KEY)).toBe('1')
  })
})
