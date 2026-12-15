import { describe, expect, it } from 'vitest'
import type { SecretBlock } from '../../core/lib/preview'
import { groupHits, isEmptyBlock, isSecretBlock, kindKey, withoutPath } from './secretGuard'

const hit = (path: string, line: number, kind = 'github') => ({ path, line, kind, masked: 'ghp_••••' })

describe('secretGuard more: block shape and kinds', () => {
  it('accepts only an object with ok false and error secrets', () => {
    expect(isSecretBlock({ ok: false, error: 'secrets', hits: [] })).toBe(true)
    expect(isSecretBlock({ ok: true, error: 'secrets' })).toBe(false)
    expect(isSecretBlock({ ok: false })).toBe(false)
    expect(isSecretBlock('secrets')).toBe(false)
    expect(isSecretBlock(undefined)).toBe(false)
  })
  it('maps every known kind and falls back to other', () => {
    for (const k of ['github', 'aws', 'openai', 'slack', 'cloudflare', 'private-key', 'env', 'assignment']) expect(kindKey(k)).toBe(`secretGuard.kind.${k}`)
    expect(kindKey('')).toBe('secretGuard.kind.other')
    expect(kindKey('GitHub')).toBe('secretGuard.kind.other')
  })
})

describe('secretGuard more: grouping keeps order and never touches the masked text', () => {
  it('keeps first-seen file order, sorts lines inside a file and keeps ties stable', () => {
    const files = groupHits([hit('b.ts', 9), hit('a.ts', 5, 'aws'), hit('b.ts', 2), hit('a.ts', 5, 'slack'), hit('c.ts', 1)])
    expect(files.map((f) => f.path)).toEqual(['b.ts', 'a.ts', 'c.ts'])
    expect(files[0]!.hits.map((h) => h.line)).toEqual([2, 9])
    expect(files[1]!.hits.map((h) => h.kind)).toEqual(['aws', 'slack'])
    expect(groupHits([])).toEqual([])
  })
  it('keeps commit, skipped and truncated when a file is removed', () => {
    const block: SecretBlock = { ok: false, error: 'secrets', hits: [{ ...hit('a.ts', 1), commit: 'abc1234' }, hit('b.ts', 2)], skipped: ['big.bin'], truncated: true }
    const rest = withoutPath(block, 'b.ts')
    expect(rest).toEqual({ ok: false, error: 'secrets', hits: [{ ...hit('a.ts', 1), commit: 'abc1234' }], skipped: ['big.bin'], truncated: true })
    expect(isEmptyBlock(withoutPath(rest, 'a.ts'))).toBe(true)
    expect(isEmptyBlock({ ...rest, scanError: 'timeout' })).toBe(false)
    expect(isEmptyBlock({ ok: false, error: 'secrets', hits: [], scanError: '' })).toBe(true)
  })
})
