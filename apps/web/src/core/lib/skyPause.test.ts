import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { installSkyPause, SKY_BLUR_PAUSE_MS, SKY_PAUSED_CLASS } from './skyPause'

const paused = (): boolean => document.documentElement.classList.contains(SKY_PAUSED_CLASS)

describe('installSkyPause', () => {
  let stop: () => void
  let hidden = false

  beforeEach(() => {
    vi.useFakeTimers()
    hidden = false
    vi.spyOn(document, 'hidden', 'get').mockImplementation(() => hidden)
    vi.spyOn(document, 'hasFocus').mockReturnValue(true)
    stop = installSkyPause()
  })

  afterEach(() => {
    stop()
    vi.restoreAllMocks()
    vi.useRealTimers()
  })

  it('runs while visible and focused', () => {
    expect(paused()).toBe(false)
  })

  it('pauses at once when the page is hidden and resumes when it is back', () => {
    hidden = true
    document.dispatchEvent(new Event('visibilitychange'))
    expect(paused()).toBe(true)
    hidden = false
    document.dispatchEvent(new Event('visibilitychange'))
    expect(paused()).toBe(false)
  })

  it('pauses only after the window has been blurred for 60s', () => {
    window.dispatchEvent(new Event('blur'))
    vi.advanceTimersByTime(SKY_BLUR_PAUSE_MS - 1)
    expect(paused()).toBe(false)
    vi.advanceTimersByTime(1)
    expect(paused()).toBe(true)
    window.dispatchEvent(new Event('focus'))
    expect(paused()).toBe(false)
  })

  it('a quick blur and focus never pauses', () => {
    window.dispatchEvent(new Event('blur'))
    vi.advanceTimersByTime(30_000)
    window.dispatchEvent(new Event('focus'))
    vi.advanceTimersByTime(SKY_BLUR_PAUSE_MS)
    expect(paused()).toBe(false)
  })

  it('removes the class on stop', () => {
    hidden = true
    document.dispatchEvent(new Event('visibilitychange'))
    stop()
    expect(paused()).toBe(false)
  })
})
