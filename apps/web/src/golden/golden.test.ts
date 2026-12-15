import { describe, expect, it } from 'vitest'
import { captureThrow, deepRaw, leafPaths, normalizePath, recordFns, slugify, toJson, track, unwrap } from './golden'

describe('track', () => {
  it('records the leaf fields an equality check reads', () => {
    const sink = new Set<string>()
    const out = track({ rows: [{ lane: 0, color: 1 }], extra: { a: 1 } }, sink)
    expect(out.rows.map((r) => r.lane)).toEqual([0])
    expect(leafPaths(sink)).toEqual(['rows[0].lane'])
  })

  it('collapses array length and index reads onto the array', () => {
    const sink = new Set<string>()
    expect(track({ ids: ['a', 'b'] }, sink).ids).toEqual(['a', 'b'])
    expect(leafPaths(sink)).toEqual(['ids'])
  })

  it('ignores matcher introspection keys and unwraps back to the raw value', () => {
    const raw = { x: { y: 1 } }
    const sink = new Set<string>()
    const p = track(raw, sink)
    expect(p).toEqual({ x: { y: 1 } })
    expect(leafPaths(sink)).toEqual(['x.y'])
    expect(unwrap(p)).toBe(raw)
    expect(deepRaw([p.x])[0]).toBe(raw.x)
  })
})

describe('recordFns', () => {
  it('records each distinct call of a callback passed in an argument', () => {
    const [opts, top] = recordFns([{ paneOf: (id: string) => (id === 'a' ? 'pa' : undefined), n: 1 }, (x: number) => x * 2]) as [
      { paneOf: (id: string) => string | undefined; n: number },
      (x: number) => number,
    ]
    const snap = toJson(opts) as { paneOf: { $fn: string; calls: unknown[] }; n: number }
    expect(opts.paneOf('a')).toBe('pa')
    expect(opts.paneOf('a')).toBe('pa')
    expect(opts.paneOf('b')).toBeUndefined()
    expect(top(2)).toBe(4)
    expect(snap).toEqual({ n: 1, paneOf: { $fn: 'paneOf', calls: [{ input: ['a'], output: 'pa' }, { input: ['b'], output: null }] } })
    expect(toJson(top)).toEqual({ $fn: '', calls: [{ input: [2], output: 4 }] })
    expect(recordFns([{ a: 1 }])[0]).toEqual({ a: 1 })
  })
})

describe('helpers', () => {
  it('normalizes json values', () => {
    expect(toJson({ b: new Set([2, 1]), a: undefined, d: new Date(0), m: new Map([['k', 1]]), n: NaN })).toEqual({
      b: [1, 2],
      d: '1970-01-01T00:00:00.000Z',
      m: { k: 1 },
      n: { $num: 'NaN' },
    })
  })

  it('slugifies names and normalizes indices', () => {
    expect(slugify('Đ keeps a linear history!')).toBe('d-keeps-a-linear-history')
    expect(normalizePath('rows[3].edges[0].to')).toBe('rows[].edges[].to')
  })

  it('captures a throw as data and keeps the original error', () => {
    const boom = new TypeError('bad input')
    const r = captureThrow(() => {
      throw boom
    })
    expect(r.ok).toBe(false)
    if (!r.ok) {
      expect(r.error).toBe(boom)
      expect(r.snapshot).toEqual({ $throw: 'TypeError: bad input' })
    }
    expect(captureThrow(() => 3)).toEqual({ ok: true, value: 3 })
  })
})
