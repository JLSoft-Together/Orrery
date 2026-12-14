import { afterEach, describe, expect, it, vi } from 'vitest'
import { dayMonth, localDay, noteErrorSeen, parseHit, runSeenText, shownHit, textId, toolSeenText } from './errorSeen'

const setBridge = (fn?: (input: unknown) => Promise<unknown>) => {
  Object.defineProperty(window, 'ccmDesktop', { value: fn ? { errorSeen: fn } : undefined, configurable: true, writable: true })
}

afterEach(() => setBridge())

describe('error seen', () => {
  it('builds the same text as the Telegram report', () => {
    expect(runSeenText('build', 'Gradle failed')).toBe('build\nGradle failed')
    expect(runSeenText('build')).toBe('build\n')
    expect(toolSeenText('Bash', null)).toBe('Bash\n')
    expect(textId('Bash\nboom')).toBe(textId('Bash\nboom'))
    expect(textId('Bash\nboom')).not.toBe(textId('Bash\nbang'))
  })

  it('formats local days', () => {
    const d = new Date(2026, 0, 5, 23, 59)
    expect(localDay(d)).toBe('2026-01-05')
    expect(dayMonth(d.getTime())).toBe('05/01')
  })

  it('reads hits and shows only repeats', () => {
    expect(parseHit({ count: 3, prev: 100 })).toEqual({ count: 3, prev: 100 })
    expect(parseHit({ count: 1, prev: null })).toEqual({ count: 1, prev: null })
    expect(parseHit({ count: 0 })).toBeNull()
    expect(parseHit(null)).toBeNull()
    expect(shownHit({ count: 2, prev: 5 })).toBe(true)
    expect(shownHit({ count: 1, prev: null })).toBe(false)
    expect(shownHit({ count: 2, prev: null })).toBe(false)
  })

  it('asks the desk once per event and sends the local day', async () => {
    const call = vi.fn(async () => ({ count: 2, prev: 10 }))
    setBridge(call)
    const input = { project: '/p/app', kind: 'run' as const, text: 'build\nboom', id: 'run-1' }
    const a = await noteErrorSeen(input, new Date(2026, 11, 15))
    const b = await noteErrorSeen(input)
    expect(a).toEqual({ count: 2, prev: 10 })
    expect(b).toEqual(a)
    expect(call).toHaveBeenCalledTimes(1)
    expect(call).toHaveBeenCalledWith({ ...input, day: '2026-12-15' })
    expect(await noteErrorSeen({ ...input, id: 'run-2', text: '  ' })).toBeNull()
  })

  it('returns nothing without the desktop bridge', async () => {
    expect(await noteErrorSeen({ project: '/p', kind: 'tool', text: 'x', id: 'z' })).toBeNull()
  })
})
