import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import type { MonitorSnapshot, ServerMessage, TerminalSession } from '@ccm/shared'
import { useActivityFeedStore } from '@features/activity'
import { useConnectionStore } from './connection'

const terminal = (id: string, over: Partial<TerminalSession> = {}): TerminalSession => ({ id, title: id, status: 'idle', cwd: `/w/${id}`, ...over })
const snapshot = (terminals: TerminalSession[]): MonitorSnapshot => ({ protocolVersion: 1, collectorStartedAt: '2026-10-07T10:00:00.000Z', supportedClaudeVersion: '2.1.289', terminals, agents: [], activity: [] })
const msg = (seq: number, events: ServerMessage['events']) => JSON.stringify({ seq, events })

describe('activity feed from connection events', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    setActivePinia(createPinia())
  })
  afterEach(() => {
    vi.useRealTimers()
  })

  it('turns status changes, failures and edits into rows without a row for the snapshot', () => {
    const conn = useConnectionStore()
    const feed = useActivityFeedStore()
    conn.receive(msg(1, [{ type: 'snapshot', payload: snapshot([terminal('t1', { status: 'working' })]) }]))
    expect(feed.rows).toHaveLength(0)

    conn.receive(msg(2, [{ type: 'terminal.updated', payload: { id: 't1', status: 'waiting', waitingFor: 'Allow edit?' } }]))
    vi.advanceTimersByTime(60)
    conn.receive(
      msg(3, [
        { type: 'tool.span', payload: { id: 's1', terminalId: 't1', agentId: 'a', tool: 'Edit', start: '2026-10-07T10:00:00.000Z', end: '2026-10-07T10:00:01.000Z', path: '/w/t1/a.ts', access: 'edit' } },
        { type: 'activity', payload: { id: 'e1', at: '2026-10-07T10:00:02.000Z', kind: 'tool.failed', terminalId: 't1', data: { tool: 'Bash', error: 'exit 1' } } },
        { type: 'terminal.updated', payload: { id: 't1', status: 'idle' } },
      ]),
    )
    vi.advanceTimersByTime(60)
    expect(feed.rows.map((r) => r.kind).sort()).toEqual(['asked', 'done', 'edit', 'error'])
    expect(feed.rows.find((r) => r.kind === 'asked')?.label).toBe('Allow edit?')
    expect(feed.rows.find((r) => r.kind === 'edit')?.paths).toEqual(['/w/t1/a.ts'])
  })
})
