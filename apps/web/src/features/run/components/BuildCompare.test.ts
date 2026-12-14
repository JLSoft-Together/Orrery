import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { i18n } from '../../../i18n'

const api = vi.hoisted(() => ({ history: vi.fn(), compare: vi.fn() }))

vi.mock('../../../core/lib/desktop', () => ({
  desktop: {
    platform: 'win32',
    buildCheck: vi.fn(),
    buildHistory: (r: { root: string }) => api.history(r),
    buildCompare: (r: { root: string; a: string; b: string }) => api.compare(r),
  },
}))

import BuildCompare from './BuildCompare.vue'

const e = (id: string, at: number) => ({ id, key: id, at, machine: 'mac:x', path: '/p/a.apk', name: 'a.apk', kind: 'apk', versionName: id, versionCode: '1', status: 'ok', checks: [] })
const rowOf = (id: string, trend: string, before: unknown, after: unknown, delta: number | null, unit = 'bytes') => ({ id, unit, before, after, delta, trend })

let w: VueWrapper | null = null

beforeEach(() => {
  i18n.global.locale.value = 'en'
  api.history.mockReset()
  api.compare.mockReset()
})
afterEach(() => {
  w?.unmount()
  w = null
})

describe('BuildCompare', () => {
  it('shows empty text under 2 builds', async () => {
    api.history.mockResolvedValue({ ok: true, machine: 'mac:x', entries: [e('1', 1)] })
    w = mount(BuildCompare, { props: { root: '/p' }, global: { plugins: [i18n] } })
    await flushPromises()
    expect(w.find('[data-build-compare-empty]').exists()).toBe(true)
    expect(api.compare).not.toHaveBeenCalled()
  })

  it('compares the two newest, bolds worse rows with text and opens detail', async () => {
    api.history.mockResolvedValue({ ok: true, machine: 'mac:x', entries: [e('2', 2), e('1', 1)] })
    api.compare.mockResolvedValue({
      ok: true,
      rows: [rowOf('size', 'same', 5, 5, 0), rowOf('fileSize', 'worse', 1024, 3072, 2048), rowOf('dexMethods', 'na', null, 10, null, 'count')],
      manifest: { versionName: ['1', '2'], versionCode: ['1', '1'], applicationId: ['a', 'a'], permissionsAdded: [], permissionsRemoved: [], testAdsBefore: [], testAdsAfter: [] },
      added: [{ name: 'lib/new.so', compressed: 2048, size: 4096 }],
      removed: [],
      addedCount: 1,
      removedCount: 0,
      filesPartial: false,
      before: e('1', 1),
      after: e('2', 2),
    })
    w = mount(BuildCompare, { props: { root: '/p' }, global: { plugins: [i18n] } })
    await flushPromises()
    expect(api.compare).toHaveBeenCalledWith({ root: '/p', a: '1', b: '2' })
    const rows = w.findAll('[data-compare-row]')
    expect(rows[0]!.attributes('data-compare-row')).toBe('fileSize')
    expect(rows[0]!.classes()).toContain('font-semibold')
    expect(rows[0]!.text()).toContain('Worse')
    expect(rows[0]!.text()).toContain('+2 KB')
    expect(w.find('[data-compare-row="dexMethods"]').text()).toContain('no data')
    await rows[0]!.trigger('click')
    expect(w.find('[data-build-compare-detail]').text()).toContain('lib/new.so')
    expect(w.find('[data-build-compare-machine]').text()).toContain('mac:x')
  })

  it('shows the machine error', async () => {
    api.history.mockResolvedValue({ ok: true, machine: 'mac:x', entries: [e('2', 2), e('1', 1)] })
    api.compare.mockResolvedValue({ ok: false, error: 'machine' })
    w = mount(BuildCompare, { props: { root: '/p' }, global: { plugins: [i18n] } })
    await flushPromises()
    expect(w.find('[role="alert"]').text()).toContain('different machines')
  })
})
