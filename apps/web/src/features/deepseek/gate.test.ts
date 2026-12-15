import { describe, expect, it } from 'vitest'
import type { DeepSeekStatus } from '../../core/lib/desktop'
import { autoSyncAfterLogin, deepseekBlocker, setupSteps } from './gate'

const status = (over: Partial<DeepSeekStatus> = {}): DeepSeekStatus => ({
  installed: true,
  needsDownload: false,
  version: '0.10.2',
  loggedIn: true,
  telemetry: false,
  installRoute: 'winget',
  origin: 'npm',
  sync: 'current',
  syncedAt: 1,
  busy: null,
  ...over,
})

describe('deepseek gate blocker', () => {
  it('names what blocks a pane, an unknown status lets it through', () => {
    expect(deepseekBlocker(null)).toBeNull()
    expect(deepseekBlocker(status())).toBeNull()
    expect(deepseekBlocker(status({ installed: false }))).toBe('install')
    expect(deepseekBlocker(status({ installed: false, needsDownload: true }))).toBe('download')
    expect(deepseekBlocker(status({ needsDownload: true }))).toBe('download')
    expect(deepseekBlocker(status({ loggedIn: false }))).toBe('login')
    expect(deepseekBlocker(status({ loggedIn: null }))).toBeNull()
    expect(deepseekBlocker(status({ installed: false, loggedIn: false }))).toBe('install')
  })
})

describe('deepseek setup steps', () => {
  it('marks the first unfinished step next and the rest todo', () => {
    expect(setupSteps(null)).toEqual([{ id: 'install', state: 'next' }, { id: 'login', state: 'todo' }, { id: 'sync', state: 'todo' }])
    expect(setupSteps(status({ installed: false, loggedIn: null, sync: 'never' })).map((s) => s.state)).toEqual(['next', 'todo', 'todo'])
    expect(setupSteps(status({ loggedIn: false, sync: 'never' })).map((s) => s.state)).toEqual(['done', 'next', 'todo'])
    expect(setupSteps(status({ loggedIn: null, sync: 'current' })).map((s) => s.state)).toEqual(['done', 'next', 'done'])
    expect(setupSteps(status({ sync: 'never' })).map((s) => s.state)).toEqual(['done', 'done', 'next'])
    expect(setupSteps(status({ sync: 'stale' })).map((s) => s.state)).toEqual(['done', 'done', 'next'])
    expect(setupSteps(status()).every((s) => s.state === 'done')).toBe(true)
  })
  it('offers the first copy from Claude right after login only when it never ran', () => {
    expect(autoSyncAfterLogin(status({ sync: 'never' }))).toBe(true)
    expect(autoSyncAfterLogin(status({ sync: 'stale' }))).toBe(false)
    expect(autoSyncAfterLogin(status({ sync: 'never', loggedIn: false }))).toBe(false)
    expect(autoSyncAfterLogin(status({ sync: 'never', installed: false }))).toBe(false)
    expect(autoSyncAfterLogin(null)).toBe(false)
  })
})
