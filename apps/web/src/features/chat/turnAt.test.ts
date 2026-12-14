import { describe, expect, it } from 'vitest'
import { findTurnAt, pickTurn } from './turnAt'
import type { ChatTarget } from './feed'

const target: ChatTarget = { key: 'p1', agent: 'claude', session: 's1', cwd: '/w' }
const me = (seq: number, at?: number) => ({ id: `u:${seq}`, seq, rev: 0, k: 'me' as const, text: 'q', ...(at === undefined ? {} : { at }) })
const ai = (seq: number, at: number) => ({ id: `a:${seq}`, seq, rev: 0, k: 'ai' as const, text: 'x', at })

describe('pickTurn', () => {
  it('takes the latest prompt at or before the time', () => {
    expect(pickTurn([me(10, 100), me(50, 200), me(90, 300)], 250)).toBe(50)
    expect(pickTurn([me(10, 100), me(50, 200)], 200)).toBe(50)
  })

  it('ignores assistant items, later prompts and prompts without a time', () => {
    expect(pickTurn([ai(5, 90), me(10, 500), me(20)], 400)).toBeNull()
    expect(pickTurn([], 1)).toBeNull()
  })
})

function fake(pages: Record<string, unknown>) {
  const calls: Record<string, unknown>[] = []
  const call = async (req: Record<string, unknown>) => {
    calls.push(req)
    if (req.op === 'unwatch') return { ok: true }
    return pages[String(req.before ?? 'live')]
  }
  return { call, calls }
}

describe('findTurnAt', () => {
  it('pages back until a prompt at or before the time, then drops the watch', async () => {
    const { call, calls } = fake({
      live: { ok: true, gen: 'g', agent: 'claude', items: [me(300, 900), ai(301, 910)], older: 300 },
      '300': { ok: true, gen: 'g', agent: 'claude', items: [me(100, 100), me(200, 500)], older: null },
    })
    expect(await findTurnAt(target, 600, call)).toBe(200)
    expect(calls.map((c) => c.op)).toEqual(['page', 'page', 'unwatch'])
    expect(calls[1]).toMatchObject({ before: 300, key: 'tl:p1' })
  })

  it('returns null when the time is before every prompt or the reply fails', async () => {
    const early = fake({ live: { ok: true, gen: 'g', agent: 'claude', items: [me(10, 900)], older: null } })
    expect(await findTurnAt(target, 100, early.call)).toBeNull()
    const bad = fake({ live: { ok: false, code: 'empty' } })
    expect(await findTurnAt(target, 100, bad.call)).toBeNull()
    expect(await findTurnAt({ ...target, session: '' }, 100, bad.call)).toBeNull()
  })

  it('stops at the page cap', async () => {
    let n = 0
    const call = async (req: Record<string, unknown>) => (req.op === 'unwatch' ? { ok: true } : { ok: true, gen: 'g', agent: 'claude', items: [], older: 1000 - n++ })
    expect(await findTurnAt(target, 100, call, 3)).toBeNull()
    expect(n).toBe(3)
  })
})
