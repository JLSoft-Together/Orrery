import { describe, expect, it } from 'vitest'
import { parseMcpPageResult } from '@ccm/shared'

describe('who_is_editing crossProject', () => {
  it('is optional and checked', () => {
    const none = parseMcpPageResult({ ok: true, repo: true, editors: [] }, 'who_is_editing')
    expect(none).toEqual({ ok: true, tool: 'who_is_editing', repo: true, editors: [] })
    const some = parseMcpPageResult(
      { ok: true, repo: true, editors: [], crossProject: [{ name: 'b', agent: 'codex', project: 'lib', editedAt: '2026-12-15T10:00:00.000Z' }, { name: 'x', agent: 'nope', project: 'p', editedAt: '2026-12-15T10:00:00.000Z' }, { name: 'y', agent: 'claude', project: 'p', editedAt: 'bad' }] },
      'who_is_editing',
    )
    expect(some).toMatchObject({ crossProject: [{ name: 'b', agent: 'codex', project: 'lib', editedAt: '2026-12-15T10:00:00.000Z' }] })
    expect((some as { crossProject: unknown[] }).crossProject).toHaveLength(1)
  })
})
