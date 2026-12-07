import { describe, expect, it, vi } from 'vitest'
import { fetchLastReply } from './lastReply'

const target = { key: 'p1', agent: 'claude' as const, session: 's1', cwd: 'F:/work/x' }
const page = (items: unknown[]) => ({ ok: true, gen: 'g', agent: 'claude', items, older: null })

describe('fetchLastReply', () => {
  it('returns the newest ai text and releases the watch', async () => {
    const call = vi.fn(async (req: Record<string, unknown>) =>
      req.op === 'page' ? page([{ id: 'a', seq: 1, k: 'ai', text: 'old' }, { id: 'b', seq: 3, k: 'ai', text: 'Fixed it.' }, { id: 'c', seq: 4, k: 'tools', sum: {}, items: [] }]) : { ok: true },
    )
    expect(await fetchLastReply(target, call)).toBe('Fixed it.')
    expect(call).toHaveBeenCalledWith({ op: 'unwatch', key: 'p1' })
  })

  it('returns null without a target, an ai item or on failure', async () => {
    expect(await fetchLastReply(null, vi.fn())).toBeNull()
    expect(await fetchLastReply(target, async () => page([{ id: 'a', seq: 1, k: 'me', text: 'hi' }]))).toBeNull()
    expect(await fetchLastReply(target, async () => Promise.reject(new Error('x')))).toBeNull()
    expect(await fetchLastReply(target, async () => ({ ok: false }))).toBeNull()
  })
})
