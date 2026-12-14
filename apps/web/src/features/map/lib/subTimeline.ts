import type { Agent, AgentStatus, ToolSpan } from '@ccm/shared'

export const FILES_SHOWN = 5
export const TOOLS_SHOWN = 4
export const CULL_ABOVE = 200
export const MIN_BAR_MS = 1000

export interface BarFile {
  path: string
  access: 'edit' | 'read'
}

export interface BarTool {
  tool: string
  count: number
}

export interface TimelineBar {
  id: string
  label: string
  detail?: string
  status: AgentStatus
  startMs: number
  endMs: number
  running: boolean
  calls: number
  tools: BarTool[]
  files: BarFile[]
  filesMore: number
  depth: number
  row: number
}

export interface TimelineLane {
  agentId: string
  terminalId: string
  label: string
  status: AgentStatus
  startMs: number
  endMs: number
  running: boolean
  bars: TimelineBar[]
  rows: number
}

export interface Timeline {
  lanes: TimelineLane[]
  fromMs: number
  toMs: number
  bars: number
}

const ts = (iso: string | undefined): number | null => {
  if (!iso) return null
  const ms = Date.parse(iso)
  return Number.isNaN(ms) ? null : ms
}

function spansByAgent(spans: readonly ToolSpan[]): Map<string, ToolSpan[]> {
  const out = new Map<string, ToolSpan[]>()
  for (const s of spans) {
    const list = out.get(s.agentId)
    if (list) list.push(s)
    else out.set(s.agentId, [s])
  }
  return out
}

export function summarizeSpans(spans: readonly ToolSpan[]): { calls: number; tools: BarTool[]; files: BarFile[]; filesMore: number } {
  const byTool = new Map<string, number>()
  const byPath = new Map<string, 'edit' | 'read'>()
  for (const s of spans) {
    byTool.set(s.tool, (byTool.get(s.tool) ?? 0) + 1)
    if (s.path && (s.access === 'edit' || s.access === 'read')) {
      if (byPath.get(s.path) !== 'edit') byPath.set(s.path, s.access)
    }
  }
  const tools = [...byTool].map(([tool, count]) => ({ tool, count })).sort((a, b) => b.count - a.count || a.tool.localeCompare(b.tool))
  const all = [...byPath].map(([path, access]) => ({ path, access }) as BarFile).sort((a, b) => Number(b.access === 'edit') - Number(a.access === 'edit') || a.path.localeCompare(b.path))
  return { calls: spans.length, tools: tools.slice(0, TOOLS_SHOWN), files: all.slice(0, FILES_SHOWN), filesMore: Math.max(0, all.length - FILES_SHOWN) }
}

export function packRows<T extends { startMs: number; endMs: number }>(items: T[], gapMs: number): number[] {
  const order = items.map((_, i) => i).sort((a, b) => items[a]!.startMs - items[b]!.startMs || items[a]!.endMs - items[b]!.endMs)
  const rowEnd: number[] = []
  const rows = new Array<number>(items.length).fill(0)
  for (const i of order) {
    const it = items[i]!
    let r = rowEnd.findIndex((end) => end + gapMs <= it.startMs)
    if (r < 0) {
      r = rowEnd.length
      rowEnd.push(it.endMs)
    } else {
      rowEnd[r] = it.endMs
    }
    rows[i] = r
  }
  return rows
}

function depthOf(agent: Agent, byId: ReadonlyMap<string, Agent>): number {
  let depth = 0
  let cur: Agent | undefined = agent
  const seen = new Set<string>()
  while (cur?.parentId && !seen.has(cur.id)) {
    seen.add(cur.id)
    cur = byId.get(cur.parentId)
    if (cur && cur.role !== 'main') depth++
  }
  return depth
}

function laneOf(agent: Agent, byId: ReadonlyMap<string, Agent>, mains: ReadonlyMap<string, Agent>): Agent | undefined {
  let cur: Agent | undefined = agent
  const seen = new Set<string>()
  while (cur && cur.role !== 'main' && !seen.has(cur.id)) {
    seen.add(cur.id)
    cur = cur.parentId ? byId.get(cur.parentId) : undefined
  }
  return cur?.role === 'main' ? cur : mains.get(agent.terminalId)
}

const isLive = (a: Agent): boolean => a.status === 'working' || a.status === 'waiting'

export function buildTimeline(agents: readonly Agent[], spans: readonly ToolSpan[], nowMs: number): Timeline {
  const byId = new Map(agents.map((a) => [a.id, a]))
  const mains = new Map<string, Agent>()
  for (const a of agents) if (a.role === 'main' && !mains.has(a.terminalId)) mains.set(a.terminalId, a)
  const own = spansByAgent(spans)
  const laneBars = new Map<string, TimelineBar[]>()
  for (const a of agents) {
    if (a.role === 'main') continue
    const lane = laneOf(a, byId, mains)
    if (!lane) continue
    const mine = own.get(a.id) ?? []
    const firstSpan = mine.reduce<number | null>((m, s) => Math.min(m ?? Infinity, ts(s.start) ?? Infinity), null)
    const startMs = ts(a.startedAt) ?? (firstSpan !== null && Number.isFinite(firstSpan) ? firstSpan : null)
    if (startMs === null) continue
    const running = isLive(a) && !a.completedAt
    const lastSpan = mine.reduce<number>((m, s) => Math.max(m, ts(s.end) ?? ts(s.start) ?? 0), 0)
    const rawEnd = running ? nowMs : (ts(a.completedAt) ?? (lastSpan > startMs ? lastSpan : (ts(a.updatedAt) ?? startMs)))
    const sum = summarizeSpans(mine)
    const bar: TimelineBar = {
      id: a.id,
      label: a.type ?? a.name ?? '',
      ...(a.description ? { detail: a.description } : {}),
      status: a.status,
      startMs,
      endMs: Math.max(rawEnd, startMs + MIN_BAR_MS),
      running,
      calls: sum.calls,
      tools: sum.tools,
      files: sum.files,
      filesMore: sum.filesMore,
      depth: depthOf(a, byId),
      row: 0,
    }
    const list = laneBars.get(lane.id)
    if (list) list.push(bar)
    else laneBars.set(lane.id, [bar])
  }
  const lanes: TimelineLane[] = []
  let from = Infinity
  let to = -Infinity
  let total = 0
  for (const main of [...mains.values()].sort((a, b) => (a.startedAt ?? '').localeCompare(b.startedAt ?? '') || a.id.localeCompare(b.id))) {
    const bars = laneBars.get(main.id) ?? []
    const rows = packRows(bars, 0)
    bars.forEach((b, i) => (b.row = rows[i]!))
    const mainStart = ts(main.startedAt) ?? (bars.length ? Math.min(...bars.map((b) => b.startMs)) : nowMs)
    const running = isLive(main) && !main.completedAt
    const mainEnd = Math.max(running ? nowMs : (ts(main.completedAt) ?? ts(main.updatedAt) ?? mainStart), ...bars.map((b) => b.endMs))
    const startMs = Math.min(mainStart, ...bars.map((b) => b.startMs))
    lanes.push({
      agentId: main.id,
      terminalId: main.terminalId,
      label: main.name ?? main.type ?? '',
      status: main.status,
      startMs,
      endMs: mainEnd,
      running,
      bars: bars.sort((a, b) => a.startMs - b.startMs || a.id.localeCompare(b.id)),
      rows: bars.length ? Math.max(...bars.map((b) => b.row)) + 1 : 0,
    })
    from = Math.min(from, startMs)
    to = Math.max(to, mainEnd)
    total += bars.length
  }
  if (!lanes.length) return { lanes, fromMs: nowMs, toMs: nowMs, bars: 0 }
  return { lanes, fromMs: from, toMs: Math.max(to, from + 1000), bars: total }
}

export interface Tick {
  ms: number
  x: number
}

const STEPS_S = [1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600, 7200, 14400, 28800, 86400]

export function axisStep(rangeMs: number, widthPx: number, minGapPx = 90): number {
  const want = (rangeMs / Math.max(1, widthPx)) * minGapPx
  return (STEPS_S.find((s) => s * 1000 >= want) ?? STEPS_S[STEPS_S.length - 1]!) * 1000
}

export function axisTicks(fromMs: number, toMs: number, widthPx: number): Tick[] {
  const range = Math.max(1, toMs - fromMs)
  const step = axisStep(range, widthPx)
  const out: Tick[] = []
  for (let ms = fromMs; ms <= toMs && out.length < 400; ms += step) out.push({ ms, x: ((ms - fromMs) / range) * widthPx })
  return out
}

export interface Placed {
  bar: TimelineBar
  x: number
  w: number
}

export function placeBars(bars: readonly TimelineBar[], fromMs: number, toMs: number, widthPx: number): Placed[] {
  const range = Math.max(1, toMs - fromMs)
  return bars.map((bar) => ({ bar, x: ((bar.startMs - fromMs) / range) * widthPx, w: Math.max(6, ((bar.endMs - bar.startMs) / range) * widthPx) }))
}

export function cullBars(placed: readonly Placed[], viewFrom: number, viewTo: number, limit = CULL_ABOVE): Placed[] {
  if (placed.length <= limit) return [...placed]
  return placed.filter((p) => p.x + p.w >= viewFrom && p.x <= viewTo)
}

export const ZOOMS = [1, 2, 4, 8, 16] as const

export function contentWidth(viewPx: number, zoom: number, maxPx = 24000): number {
  return Math.min(maxPx, Math.round(Math.max(240, viewPx) * Math.max(1, zoom)))
}
