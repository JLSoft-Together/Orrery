import { describe, expect, it } from 'vitest'
import type { Agent, ToolSpan } from '@ccm/shared'
import { axisStep, axisTicks, buildTimeline, contentWidth, cullBars, packRows, placeBars, summarizeSpans } from './subTimeline'

const T0 = Date.parse('2026-12-15T10:00:00.000Z')
const iso = (s: number) => new Date(T0 + s * 1000).toISOString()

function agent(p: Partial<Agent> & { id: string }): Agent {
  return { terminalId: 't1', role: 'subagent', status: 'completed', ...p } as Agent
}

function span(p: Partial<ToolSpan> & { id: string; agentId: string }): ToolSpan {
  return { terminalId: 't1', tool: 'Read', start: iso(0), ...p }
}

const main = agent({ id: 'm', role: 'main', status: 'working', startedAt: iso(0), name: 'main' })

describe('buildTimeline', () => {
  it('puts sub-agents of a main on its lane with their own duration, calls and files', () => {
    const subs = [
      agent({ id: 's1', parentId: 'm', type: 'Explore', startedAt: iso(10), completedAt: iso(70), description: 'scan' }),
      agent({ id: 's2', parentId: 'm', type: 'Plan', status: 'error', startedAt: iso(30), completedAt: iso(50) }),
    ]
    const spans = [
      span({ id: 'a', agentId: 's1', tool: 'Read', path: '/p/a.ts', access: 'read' }),
      span({ id: 'b', agentId: 's1', tool: 'Edit', path: '/p/a.ts', access: 'edit' }),
      span({ id: 'c', agentId: 's1', tool: 'Grep' }),
      span({ id: 'd', agentId: 'm', tool: 'Bash' }),
    ]
    const tl = buildTimeline([main, ...subs], spans, T0 + 100_000)
    expect(tl.lanes).toHaveLength(1)
    const [s1, s2] = tl.lanes[0]!.bars
    expect(s1).toMatchObject({ id: 's1', label: 'Explore', detail: 'scan', calls: 3, running: false, status: 'completed' })
    expect(s1!.endMs - s1!.startMs).toBe(60_000)
    expect(s1!.files).toEqual([{ path: '/p/a.ts', access: 'edit' }])
    expect(s2).toMatchObject({ id: 's2', status: 'error', calls: 0 })
    expect(s1!.row).not.toBe(s2!.row)
    expect(tl.lanes[0]!.rows).toBe(2)
    expect(tl.bars).toBe(2)
  })

  it('keeps a running sub-agent growing to now and nested ones on the root lane', () => {
    const subs = [
      agent({ id: 's1', parentId: 'm', status: 'working', startedAt: iso(5) }),
      agent({ id: 's2', parentId: 's1', status: 'working', startedAt: iso(8) }),
    ]
    const tl = buildTimeline([main, ...subs], [], T0 + 20_000)
    const bars = tl.lanes[0]!.bars
    expect(bars.map((b) => [b.id, b.running, b.endMs, b.depth])).toEqual([
      ['s1', true, T0 + 20_000, 0],
      ['s2', true, T0 + 20_000, 1],
    ])
    expect(tl.toMs).toBe(T0 + 20_000)
  })

  it('falls back to the first span when a sub-agent has no start, and skips ones with neither', () => {
    const subs = [agent({ id: 's1', parentId: 'm', completedAt: iso(40) }), agent({ id: 's2', parentId: 'm' })]
    const tl = buildTimeline([main, ...subs], [span({ id: 'x', agentId: 's1', start: iso(12) })], T0 + 60_000)
    expect(tl.lanes[0]!.bars.map((b) => b.id)).toEqual(['s1'])
    expect(tl.lanes[0]!.bars[0]!.startMs).toBe(T0 + 12_000)
  })

  it('makes one lane per main agent and orphans join their terminal main', () => {
    const other = agent({ id: 'm2', role: 'main', terminalId: 't2', startedAt: iso(20), status: 'idle' })
    const orphan = agent({ id: 'o', terminalId: 't2', parentId: 'gone', startedAt: iso(25), completedAt: iso(30) })
    const tl = buildTimeline([main, other, orphan], [], T0 + 60_000)
    expect(tl.lanes.map((l) => [l.agentId, l.bars.length])).toEqual([['m', 0], ['m2', 1]])
  })

  it('returns an empty timeline without a main agent', () => {
    expect(buildTimeline([], [], T0)).toMatchObject({ lanes: [], bars: 0 })
  })
})

describe('summarizeSpans', () => {
  it('counts tools, merges file access (edit wins) and caps the lists', () => {
    const spans = Array.from({ length: 8 }, (_, i) => span({ id: `s${i}`, agentId: 'x', tool: i % 2 ? 'Read' : 'Edit', path: `/f${i}.ts`, access: i % 2 ? 'read' : 'edit' }))
    spans.push(span({ id: 'dup', agentId: 'x', tool: 'Read', path: '/f0.ts', access: 'read' }))
    const sum = summarizeSpans(spans)
    expect(sum.calls).toBe(9)
    expect(sum.tools[0]).toEqual({ tool: 'Read', count: 5 })
    expect(sum.files).toHaveLength(5)
    expect(sum.files[0]).toEqual({ path: '/f0.ts', access: 'edit' })
    expect(sum.filesMore).toBe(3)
  })
})

describe('packRows', () => {
  it('reuses a row once the earlier bar has ended', () => {
    expect(packRows([{ startMs: 0, endMs: 10 }, { startMs: 5, endMs: 15 }, { startMs: 10, endMs: 20 }], 0)).toEqual([0, 1, 0])
  })
})

describe('axis and placement', () => {
  it('picks a step that keeps ticks apart and lists them from the start', () => {
    expect(axisStep(600_000, 900)).toBe(60_000)
    expect(axisStep(1000, 900)).toBe(1000)
    const ticks = axisTicks(T0, T0 + 120_000, 900)
    expect(ticks[0]).toEqual({ ms: T0, x: 0 })
    expect(ticks.at(-1)!.x).toBeLessThanOrEqual(900)
  })

  it('places bars proportionally with a minimum width and culls only above the limit', () => {
    const tl = buildTimeline([main, agent({ id: 's', parentId: 'm', startedAt: iso(0), completedAt: iso(50) })], [], T0 + 100_000)
    const [p] = placeBars(tl.lanes[0]!.bars, tl.fromMs, tl.toMs, 1000)
    expect(p).toMatchObject({ x: 0, w: 500 })
    const many = Array.from({ length: 260 }, (_, i) => ({ bar: p!.bar, x: i * 10, w: 8 }))
    expect(cullBars(many, 0, 100)).toHaveLength(11)
    expect(cullBars(many.slice(0, 50), 0, 100)).toHaveLength(50)
  })

  it('scales content width by zoom and caps it', () => {
    expect(contentWidth(800, 1)).toBe(800)
    expect(contentWidth(800, 4)).toBe(3200)
    expect(contentWidth(5000, 16)).toBe(24000)
  })
})
