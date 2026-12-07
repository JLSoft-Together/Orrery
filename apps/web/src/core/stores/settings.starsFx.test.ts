import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { nextTick } from 'vue'
import { useSettingsStore } from './settings'

describe('starsFx setting', () => {
  beforeEach(() => {
    localStorage.clear()
    document.documentElement.removeAttribute('data-stars-fx')
    setActivePinia(createPinia())
  })

  it('defaults to off when nothing is saved and does not write the default', async () => {
    const s = useSettingsStore()
    expect(s.starsFx).toBe('off')
    expect(document.documentElement.getAttribute('data-stars-fx')).toBe('off')
    await nextTick()
    expect(localStorage.getItem('ccm.starsFx')).toBeNull()
  })

  it.each(['twinkle', 'meteors', 'off'] as const)('keeps a saved %s choice', (value) => {
    localStorage.setItem('ccm.starsFx', value)
    const s = useSettingsStore()
    expect(s.starsFx).toBe(value)
    expect(document.documentElement.getAttribute('data-stars-fx')).toBe(value)
  })

  it('falls back to off for an unknown saved value', () => {
    localStorage.setItem('ccm.starsFx', 'sparkle')
    expect(useSettingsStore().starsFx).toBe('off')
  })

  it('saves a new choice', async () => {
    const s = useSettingsStore()
    s.starsFx = 'twinkle'
    await nextTick()
    expect(localStorage.getItem('ccm.starsFx')).toBe('twinkle')
  })
})
