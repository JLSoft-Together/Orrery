import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { i18n } from '../../i18n'
import { useOriginFilterStore } from '../stores/originFilter'
import OriginChips from './OriginChips.vue'

let w: VueWrapper | null = null

beforeEach(() => {
  localStorage.clear()
  setActivePinia(createPinia())
  i18n.global.locale.value = 'en'
})
afterEach(() => {
  w?.unmount()
  w = null
})

describe('OriginChips', () => {
  it('defaults History to Mine and Usage to All', () => {
    const s = useOriginFilterStore()
    expect(s.history).toBe('mine')
    expect(s.usage).toBe('all')
  })

  it('purging old Machine needs a confirm and can be undone', async () => {
    const s = useOriginFilterStore()
    w = mount(OriginChips, { props: { modelValue: 'machine', allowPurge: true, counts: { all: 3, mine: 2, machine: 1 } }, global: { plugins: [i18n] } })
    expect(w.text()).toContain('Machine 1')
    const open = w.findAll('button').find((b) => b.text().includes('Hide old Machine'))!
    await open.trigger('click')
    expect(s.purgedBefore).toBeNull()
    expect(w.text()).toContain('No file is deleted')
    await w.findAll('button').find((b) => b.text() === 'Hide')!.trigger('click')
    expect(s.purgedBefore).not.toBeNull()
    await w.findAll('button').find((b) => b.text() === 'Show again')!.trigger('click')
    expect(s.purgedBefore).toBeNull()
  })

  it('cancel keeps everything', async () => {
    const s = useOriginFilterStore()
    w = mount(OriginChips, { props: { modelValue: 'all', allowPurge: true }, global: { plugins: [i18n] } })
    await w.findAll('button').find((b) => b.text().includes('Hide old Machine'))!.trigger('click')
    await w.findAll('button').find((b) => b.text() === 'Cancel')!.trigger('click')
    expect(s.purgedBefore).toBeNull()
  })

  it('persists the filter', async () => {
    const s = useOriginFilterStore()
    s.usage = 'machine'
    await Promise.resolve()
    expect(JSON.parse(localStorage.getItem('ccm.origin')!).usage).toBe('machine')
  })
})
