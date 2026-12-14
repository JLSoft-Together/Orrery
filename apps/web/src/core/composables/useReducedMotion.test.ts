import { afterEach, describe, expect, it, vi } from 'vitest'
import { readReducedMotion } from './useReducedMotion'

afterEach(() => {
  delete document.documentElement.dataset.motion
  vi.unstubAllGlobals()
})

describe('readReducedMotion', () => {
  it('app setting reduced or off wins over the media query', () => {
    vi.stubGlobal('matchMedia', () => ({ matches: false }))
    document.documentElement.dataset.motion = 'reduced'
    expect(readReducedMotion()).toBe(true)
    document.documentElement.dataset.motion = 'off'
    expect(readReducedMotion()).toBe(true)
  })
  it('app setting full wins over the media query', () => {
    vi.stubGlobal('matchMedia', () => ({ matches: true }))
    document.documentElement.dataset.motion = 'full'
    expect(readReducedMotion()).toBe(false)
  })
  it('falls back to the media query', () => {
    vi.stubGlobal('matchMedia', () => ({ matches: true }))
    expect(readReducedMotion()).toBe(true)
  })
})
