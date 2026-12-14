import { describe, expect, it } from 'vitest'
import type { JinLibModule } from '../../../core/lib/jinKit'
import { matchModules, parseLibQuery, showCommand } from './jinLib'

const mod = (id: string, platform: string, summary: string, tags: string[] = []): JinLibModule => ({ id, platform, summary, tags })

const MODULES = [
  mod('android/ads-aoa', 'android', 'App Open ad manager với cache TTL', ['ads', 'aoa']),
  mod('flutter/ads-banner', 'flutter', 'Banner ad có thích ứng', ['ads', 'banner']),
  mod('shared/consent-ump', 'shared', 'UMP consent form', ['consent']),
]

describe('parseLibQuery', () => {
  it('needs the lib word and a keyword', () => {
    expect(parseLibQuery('lib ads')).toBe('ads')
    expect(parseLibQuery('  LIB   app open ')).toBe('app open')
    expect(parseLibQuery('lib')).toBeNull()
    expect(parseLibQuery('lib   ')).toBeNull()
    expect(parseLibQuery('library ads')).toBeNull()
    expect(parseLibQuery('ads lib')).toBeNull()
  })
})

describe('showCommand', () => {
  it('builds the show line and rejects unsafe ids', () => {
    expect(showCommand('android/ads-aoa')).toBe('node ~/.claude/jin/scripts/lib.mjs show android/ads-aoa')
    expect(showCommand('a; rm -rf /')).toBeNull()
    expect(showCommand('a b')).toBeNull()
    expect(showCommand('$(x)')).toBeNull()
    expect(showCommand('')).toBeNull()
  })
})

describe('matchModules', () => {
  it('requires every token and ranks name hits first', () => {
    expect(matchModules(MODULES, 'ads').map((m) => m.id)).toEqual(['android/ads-aoa', 'flutter/ads-banner'])
    expect(matchModules(MODULES, 'ads banner').map((m) => m.id)).toEqual(['flutter/ads-banner'])
    expect(matchModules(MODULES, 'zzz')).toEqual([])
  })

  it('ignores accents and case, and searches the summary', () => {
    expect(matchModules(MODULES, 'THÍCH ỨNG').map((m) => m.id)).toEqual(['flutter/ads-banner'])
    expect(matchModules(MODULES, 'ump').map((m) => m.id)).toEqual(['shared/consent-ump'])
  })

  it('respects the limit and empty text', () => {
    expect(matchModules(MODULES, 'ads', 1)).toHaveLength(1)
    expect(matchModules(MODULES, '  ')).toEqual([])
  })
})
