import { describe, expect, it } from 'vitest'
import {
  cleanAgentStatus,
  cleanStatusText,
  isAgentFinished,
  isQuiet,
  isStatusStale,
  parseStatusEvent,
  progressPct,
  mainAgentStatus,
  mapRegistryStatus,
  mapTaskNotificationStatus,
  normalizeAgentStatus,
  normalizeTerminalStatus,
  parseAgentStatus,
  parseRemoteInbox,
  sortInbox,
  statusMeta,
  waitReason,
} from './shared'

describe('shared status', () => {
  it('reads the wait reason from the registry text', () => {
    expect(waitReason('permission prompt')).toBe('permission')
    expect(waitReason('  Sandbox Request ')).toBe('permission')
    expect(waitReason('worker request')).toBe('permission')
    expect(waitReason('input needed')).toBe('question')
    expect(waitReason('Dialog Open')).toBe('question')
    expect(waitReason('something else')).toBe('other')
    expect(waitReason(null)).toBe('other')
    expect(waitReason(undefined)).toBe('other')
  })

  it('maps registry and task statuses', () => {
    expect(mapRegistryStatus('busy')).toEqual({ status: 'working', backgroundShell: false })
    expect(mapRegistryStatus('waiting')).toEqual({ status: 'waiting', backgroundShell: false })
    expect(mapRegistryStatus('shell')).toEqual({ status: 'idle', backgroundShell: true })
    expect(mapRegistryStatus('idle')).toEqual({ status: 'idle', backgroundShell: false })
    expect(mapRegistryStatus(undefined)).toEqual({ status: 'unknown', backgroundShell: false })
    expect(mapTaskNotificationStatus('completed')).toBe('completed')
    expect(mapTaskNotificationStatus('failed')).toBe('error')
    expect(mapTaskNotificationStatus('stopped')).toBe('cancelled')
    expect(mapTaskNotificationStatus('later')).toBe('unknown')
  })

  it('maps the main agent from its terminal', () => {
    expect(mainAgentStatus('working')).toBe('working')
    expect(mainAgentStatus('waiting')).toBe('waiting')
    expect(mainAgentStatus('idle')).toBe('idle')
    expect(mainAgentStatus('stale')).toBe('completed')
    expect(mainAgentStatus('error')).toBe('error')
    expect(mainAgentStatus('unknown')).toBe('unknown')
  })

  it('normalizes unknown statuses and tells finished agents', () => {
    expect(normalizeTerminalStatus('stale')).toBe('stale')
    expect(normalizeTerminalStatus('completed')).toBe('unknown')
    expect(normalizeTerminalStatus(3)).toBe('unknown')
    expect(normalizeTerminalStatus(null)).toBe('unknown')
    expect(normalizeAgentStatus('cancelled')).toBe('cancelled')
    expect(normalizeAgentStatus('stale')).toBe('unknown')
    expect(normalizeAgentStatus({})).toBe('unknown')
    expect(isAgentFinished('completed')).toBe(true)
    expect(isAgentFinished('error')).toBe(true)
    expect(isAgentFinished('cancelled')).toBe(true)
    expect(isAgentFinished('working')).toBe(false)
    expect(isAgentFinished('unknown')).toBe(false)
  })

  it('gives each status a glyph, a label and a tone', () => {
    expect(statusMeta('working')).toEqual({ glyph: 'spinner', labelKey: 'status.working', tone: 'working' })
    expect(statusMeta('waiting')).toEqual({ glyph: 'half', labelKey: 'status.waiting', tone: 'waiting' })
    expect(statusMeta('idle')).toEqual({ glyph: 'ring', labelKey: 'status.idle', tone: 'idle' })
    expect(statusMeta('completed')).toEqual({ glyph: 'check', labelKey: 'status.completed', tone: 'done' })
    expect(statusMeta('error')).toEqual({ glyph: 'alert', labelKey: 'status.error', tone: 'error' })
    expect(statusMeta('cancelled')).toEqual({ glyph: 'cross', labelKey: 'status.cancelled', tone: 'stale' })
    expect(statusMeta('stale')).toEqual({ glyph: 'dash', labelKey: 'status.stale', tone: 'stale' })
    expect(statusMeta(undefined)).toEqual({ glyph: 'question', labelKey: 'status.unknown', tone: 'idle' })
    expect(statusMeta('later')).toEqual({ glyph: 'question', labelKey: 'status.unknown', tone: 'idle' })
    expect(isQuiet('stale')).toBe(true)
    expect(isQuiet('cancelled')).toBe(true)
    expect(isQuiet('working')).toBe(false)
  })
})

describe('shared workflow status', () => {
  it('cleans status text of controls, bidi marks and extra space', () => {
    expect(cleanStatusText('  a​\tb\n  c ', 40)).toBe('a b c')
    expect(cleanStatusText('‮evil﻿', 10)).toBe('evil')
    expect(cleanStatusText('x'.repeat(50), 40)).toBe('x'.repeat(40))
    expect(cleanStatusText('ab\u{1f600}cd', 3)).toBe('ab\u{1f600}')
    expect(cleanStatusText('ab   cd', 3)).toBe('ab')
    expect(cleanStatusText(123, 40)).toBe('')
  })

  it('parses a status file and clamps progress', () => {
    expect(parseAgentStatus('{"phase":"build","progress":1.5,"note":"  n  "}', 5)).toEqual({ phase: 'build', progress: 1, note: 'n', updatedAt: 5 })
    expect(parseAgentStatus('﻿{"phase":"x","progress":-1}', 1)).toEqual({ phase: 'x', progress: 0, updatedAt: 1 })
    expect(parseAgentStatus('{"phase":"p","progress":"0.5","note":""}', 2)).toEqual({ phase: 'p', updatedAt: 2 })
    expect(parseAgentStatus('{"phase":"  "}', 1)).toBeNull()
    expect(parseAgentStatus('[1]', 1)).toBeNull()
    expect(parseAgentStatus('null', 1)).toBeNull()
    expect(parseAgentStatus('nope', 1)).toBeNull()
  })

  it('cleans a pushed status object', () => {
    expect(cleanAgentStatus({ phase: 'a', progress: 0.25, updatedAt: 3 })).toEqual({ phase: 'a', progress: 0.25, updatedAt: 3 })
    expect(cleanAgentStatus({ phase: 'a', note: 'n', extra: true, updatedAt: 4 })).toEqual({ phase: 'a', note: 'n', updatedAt: 4 })
    expect(cleanAgentStatus({ phase: 'a' })).toBeNull()
    expect(cleanAgentStatus({ phase: 'a', updatedAt: '3' })).toBeNull()
    expect(cleanAgentStatus('a')).toBeNull()
    expect(cleanAgentStatus([])).toBeNull()
    expect(cleanAgentStatus(null)).toBeNull()
  })

  it('passes a clean status event and drops malformed pushes', () => {
    expect(parseStatusEvent({ key: 'a', status: { phase: 'x', progress: 0.5, updatedAt: 3 } })).toEqual({ key: 'a', status: { phase: 'x', progress: 0.5, updatedAt: 3 } })
    expect(parseStatusEvent({ key: 'a', status: null })).toEqual({ key: 'a', status: null })
    expect(parseStatusEvent({ key: 'a' })).toEqual({ key: 'a', status: null })
    expect(parseStatusEvent(null)).toBeNull()
    expect(parseStatusEvent({ status: null })).toBeNull()
    expect(parseStatusEvent({ key: '', status: null })).toBeNull()
    expect(parseStatusEvent({ key: 'a', status: { progress: 1, updatedAt: 1 } })).toBeNull()
  })

  it('rounds progress and dims after 30 minutes', () => {
    expect(progressPct({ progress: 0.42 })).toBe(42)
    expect(progressPct({ progress: 0 })).toBe(0)
    expect(progressPct({})).toBeNull()
    expect(isStatusStale({ updatedAt: 0 }, 30 * 60_000)).toBe(true)
    expect(isStatusStale({ updatedAt: 1 }, 30 * 60_000)).toBe(false)
  })
})

describe('shared inbox', () => {
  it('parses a phone inbox row and cuts long text', () => {
    expect(parseRemoteInbox({ reason: 'clash', file: 'a.ts', peer: '', since: '2026-12-01T00:00:00Z' })).toEqual({ reason: 'clash', since: '2026-12-01T00:00:00Z', file: 'a.ts' })
    expect(parseRemoteInbox({ reason: 'note', file: 'y'.repeat(130), peer: 7 })).toEqual({ reason: 'note', file: 'y'.repeat(120) })
    expect(parseRemoteInbox({ reason: 'later' })).toBeNull()
    expect(parseRemoteInbox([])).toBeNull()
    expect(parseRemoteInbox(null)).toBeNull()
  })

  it('sorts phone rows by group, then age', () => {
    const rows = [
      { reason: 'done' as const, since: '2026-01-01T00:00:00Z' },
      { reason: 'loop' as const, since: '2026-01-02T00:00:00Z' },
      { reason: 'failed' as const },
      { reason: 'menu' as const, since: 'bad' },
      { reason: 'checks' as const, since: '2026-01-01T00:00:00Z' },
    ]
    expect(sortInbox(rows).map((r) => r.reason)).toEqual(['menu', 'checks', 'loop', 'failed', 'done'])
  })
})
