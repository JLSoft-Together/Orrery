import { describe, expect, it } from 'vitest'
import type { CmdEntry } from './cmdHistory'
import { FREQ_HIDDEN_MAX, FREQ_KEY, FREQ_LEGACY_KEY, FREQ_PINS_MAX, clearHidden, emptyPrefs, hideCmd, isChipCommand, isSecretCommand, parseStore, pickStoreRaw, rankCommands, stripVisible, togglePin, withPrefs } from './freqCommands'

describe('storage key', () => {
  it('is versioned and falls back to the legacy value once', () => {
    expect(FREQ_KEY).not.toBe(FREQ_LEGACY_KEY)
    expect(pickStoreRaw('{"a":1}', '{"b":2}')).toBe('{"a":1}')
    expect(pickStoreRaw(null, '{"b":2}')).toBe('{"b":2}')
    expect(pickStoreRaw(null, null)).toBeNull()
  })
})

const h = (cmd: string, n = 1, at = 1): CmdEntry[] => Array.from({ length: n }, (_, i) => ({ cmd, code: 0, ms: 1, at: at + i }))

describe('secret filter', () => {
  it.each([
    'curl -H "Authorization: Bearer abc123def" x',
    'export API_KEY=abc',
    'MY_TOKEN=1 npm run x',
    'mysql --password hunter2',
    'echo $SECRET',
    'git clone https://ghp_abcdefghijklmnopqrstuvwxyz0123456789@github.com/a/b',
    'run aGVsbG93b3JsZGhlbGxvd29ybGRoZWxsb3dvcmxkMTIzNDU2',
  ])('flags %s', (c) => expect(isSecretCommand(c)).toBe(true))

  it('keeps ordinary commands', () => {
    expect(isSecretCommand('npm run qa -- --no-e2e')).toBe(false)
    expect(isChipCommand('git status')).toBe(true)
  })

  it('drops long, multiline, empty and trivial lines', () => {
    expect(isChipCommand('a'.repeat(201))).toBe(false)
    expect(isChipCommand('a\nb')).toBe(false)
    expect(isChipCommand('   ')).toBe(false)
    expect(isChipCommand('ls')).toBe(false)
    expect(isChipCommand('cd src')).toBe(false)
    expect(isChipCommand('ls -la src extra')).toBe(true)
  })
})

describe('rankCommands', () => {
  it('ranks by count then recency, needs 2 runs, caps at 8', () => {
    const many = ['a1', 'a2', 'a3', 'a4', 'a5', 'a6', 'a7', 'a8'].flatMap((c) => h(c, 2))
    const hist = [...h('npm test', 3), ...h('npm run qa', 5), ...h('git pull', 1), ...many]
    const out = rankCommands(hist, emptyPrefs())
    expect(out.map((c) => c.cmd).slice(0, 2)).toEqual(['npm run qa', 'npm test'])
    expect(out).toHaveLength(8)
    expect(out.find((c) => c.cmd === 'git pull')).toBeUndefined()
  })

  it('skips secrets and hidden, puts pins first even with no history', () => {
    const hist = [...h('npm test', 3), ...h('export TOKEN=x', 9), ...h('cargo test', 4)]
    let p = hideCmd(emptyPrefs(), 'cargo test')
    p = togglePin(p, 'git log --oneline')
    const out = rankCommands(hist, p)
    expect(out.map((c) => c.cmd)).toEqual(['git log --oneline', 'npm test'])
    expect(out[0]).toMatchObject({ pinned: true, count: 0 })
  })
})

describe('prefs', () => {
  it('toggles pin, hide removes pin, clearHidden restores', () => {
    let p = togglePin(emptyPrefs(), 'npm test')
    expect(p.pins).toEqual(['npm test'])
    p = hideCmd(p, 'npm test')
    expect(p).toEqual({ pins: [], hidden: ['npm test'] })
    expect(clearHidden(p).hidden).toEqual([])
    expect(togglePin(togglePin(emptyPrefs(), 'a b'), 'a b').pins).toEqual([])
  })

  it('caps pins and hidden', () => {
    let p = emptyPrefs()
    for (let i = 0; i < 80; i++) p = hideCmd(p, `cmd ${i}`)
    expect(p.hidden).toHaveLength(FREQ_HIDDEN_MAX)
    let q = emptyPrefs()
    for (let i = 0; i < 20; i++) q = togglePin(q, `cmd ${i}`)
    expect(q.pins).toHaveLength(FREQ_PINS_MAX)
  })

  it('parses damaged storage and drops secret pins', () => {
    expect(parseStore('nope')).toEqual({})
    expect(parseStore(null)).toEqual({})
    expect(parseStore(JSON.stringify({ p: { pins: ['export TOKEN=1', 'git pull', 5], hidden: ['x'] } }))).toEqual({ p: { pins: ['git pull'], hidden: ['x'] } })
  })

  it('removes empty projects and caps project count', () => {
    expect(withPrefs({ p: { pins: ['a b'], hidden: [] } }, 'p', emptyPrefs())).toEqual({})
    let s = {}
    for (let i = 0; i < 60; i++) s = withPrefs(s, `p${i}`, { pins: ['git pull'], hidden: [] })
    expect(Object.keys(s)).toHaveLength(40)
  })
})

describe('stripVisible', () => {
  it('shows with chips, or with only hidden ones to restore, never when both are empty', () => {
    expect(stripVisible(3, 0)).toBe(true)
    expect(stripVisible(0, 2)).toBe(true)
    expect(stripVisible(2, 2)).toBe(true)
    expect(stripVisible(0, 0)).toBe(false)
  })
})
