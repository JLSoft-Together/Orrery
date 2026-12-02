import { describe, expect, it } from 'vitest'
import { fileLabel, gitPill, isSecretPath, lineWindow, placePopover, unavailableOf, windowStart } from './hoverPreview'
import type { ChangeKind, ChangesFile, FileView } from '../../../core/lib/preview'

const body = (n: number): string => Array.from({ length: n }, (_, i) => `row ${i + 1}`).join('\n')

describe('windowStart', () => {
  it('centres the target and clamps to both ends', () => {
    expect(windowStart(100, 50)).toBe(47)
    expect(windowStart(100, 1)).toBe(1)
    expect(windowStart(100, 100)).toBe(93)
    expect(windowStart(5, 3)).toBe(1)
    expect(windowStart(100, undefined)).toBe(1)
    expect(windowStart(100, 500)).toBe(93)
  })
})

describe('lineWindow', () => {
  it('returns 8 rows with the target marked', () => {
    const rows = lineWindow(body(100), 50)
    expect(rows).toHaveLength(8)
    expect(rows.map((r) => r.n)).toEqual([47, 48, 49, 50, 51, 52, 53, 54])
    expect(rows.filter((r) => r.hit).map((r) => r.n)).toEqual([50])
    expect(rows[3]!.text).toBe('row 50')
  })
  it('starts at the top without a line and marks nothing', () => {
    const rows = lineWindow(body(20), undefined)
    expect(rows[0]!.n).toBe(1)
    expect(rows.some((r) => r.hit)).toBe(false)
  })
  it('handles short files, CRLF and a trailing newline', () => {
    expect(lineWindow('a\r\nb\r\n', 2).map((r) => r.text)).toEqual(['a', 'b'])
    expect(lineWindow('', 1)).toHaveLength(1)
  })
  it('cuts long lines and expands tabs', () => {
    const rows = lineWindow(`\t${'x'.repeat(500)}`, 1)
    expect(rows[0]!.text.length).toBeLessThan(170)
    expect(rows[0]!.text.endsWith('...')).toBe(true)
    expect(rows[0]!.text.startsWith('  x')).toBe(true)
  })
})

describe('isSecretPath', () => {
  it('blocks env files, keys and secret folders', () => {
    for (const p of ['/p/.env', 'C:\\p\\.env.local', '/p/a/server.pem', '/p/key.properties', '/p/google-services.json', '/home/u/.ssh/config', '/p/id_rsa', '/p/secrets.yml', '/p/x.keystore']) {
      expect(isSecretPath(p), p).toBe(true)
    }
  })
  it('allows ordinary files and env templates', () => {
    for (const p of ['/p/src/main.rs', '/p/.env.example', '/p/README.md', '/p/keyboard.ts']) {
      expect(isSecretPath(p), p).toBe(false)
    }
  })
})

describe('gitPill', () => {
  const ok = (kind: ChangeKind | null): ChangesFile => ({ ok: true, root: '/r', rel: 'a', kind, staged: false, text: '', binary: false, tooLarge: false, untracked: false })
  it('maps change kinds', () => {
    expect(gitPill(ok(null))).toBe('clean')
    expect(gitPill(ok('modified'))).toBe('modified')
    expect(gitPill(ok('untracked'))).toBe('new')
    expect(gitPill(ok('added'))).toBe('new')
    expect(gitPill({ ok: false, error: 'not-repo' })).toBeNull()
  })
})

describe('unavailableOf', () => {
  const view = (kind: FileView['kind']): FileView => ({ kind, path: '/a', size: 1, mtimeMs: 0 })
  it('accepts text only', () => {
    expect(unavailableOf(view('text'))).toBeNull()
    expect(unavailableOf(view('too-large'))).toBe('tooLarge')
    expect(unavailableOf(view('binary'))).toBe('other')
    expect(unavailableOf(view('denied'))).toBe('other')
    expect(unavailableOf(null)).toBe('other')
  })
})

describe('misc', () => {
  it('labels and places', () => {
    expect(fileLabel('C:\\a\\b\\c.ts')).toBe('c.ts')
    expect(placePopover(100, 100, 1000, 800)).toEqual({ left: 100, top: 116 })
    expect(placePopover(990, 700, 1000, 800)).toEqual({ left: 572, bottom: 114 })
  })
})
