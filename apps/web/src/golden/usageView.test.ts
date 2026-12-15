import { describe, expect, it } from 'vitest'
import type { UsageBucket } from '@ccm/shared'
import { usageView } from './usageView'

const today = '2026-12-09'
const yesterday = '2026-12-08'
const old = '2020-01-01'

const bucket = (day: string, model: string, project: string, over: Partial<UsageBucket> = {}): UsageBucket => ({
  key: `${day}|${model}|${project}|s`,
  day,
  model,
  project,
  messages: 1,
  input: 10,
  output: 100,
  cacheWrite5m: 1000,
  cacheWrite1h: 0,
  cacheRead: 10_000,
  ...over,
})

const sum = (rows: { total: number }[]) => rows.reduce((s, r) => s + r.total, 0)

const seed = [
  bucket(today, 'claude-opus-5-5', 'D:/a', { key: 't1', input: 1_000, output: 2_000 }),
  bucket(today, 'claude-haiku-4-5', 'D:/b', { key: 't2' }),
  bucket(yesterday, 'claude-opus-5-5', 'D:/c', { key: 'y1', output: 50_000 }),
  bucket(yesterday, 'claude-opus-5-5', 'D:/a', { key: 'y2' }),
  bucket(old, 'claude-opus-5-5', 'D:/z', { key: 'o1' }),
]

describe('usage view', () => {
  it('compares a window with the one before under the same filters', () => {
    const buckets = [bucket(today, 'm1', 'p'), bucket(yesterday, 'm1', 'p', { input: 30, key: 'y1' }), bucket(yesterday, 'm2', 'p', { key: 'y2' })]
    expect(usageView({ buckets, today, range: 'today' }).previous?.totals.input).toBe(40)
    expect(usageView({ buckets, today, range: 'today', model: 'm1' }).previous?.totals.input).toBe(30)
    expect(usageView({ buckets, today, range: 'all' }).previous).toBeNull()
  })

  it('filters by range, model and project and splits by model', () => {
    const buckets = [bucket(today, 'claude-opus-5-5', 'D:/a'), bucket(yesterday, 'claude-haiku-4-5', 'D:/b'), bucket(old, 'claude-opus-5-5', 'D:/a')]
    expect(usageView({ buckets, today, range: 'today' }).totals.messages).toBe(1)
    const week = usageView({ buckets, today, range: '7d' })
    expect(week.totals.messages).toBe(2)
    expect(week.daily).toHaveLength(7)
    expect(week.byModel.map((r) => r.id)).toEqual(['claude-haiku-4-5', 'claude-opus-5-5'])
    expect(usageView({ buckets, today, range: 'all' }).totals.messages).toBe(3)
    expect(usageView({ buckets, today, range: 'all', model: 'claude-haiku-4-5' }).totals).toMatchObject({ messages: 1, cacheWrite: 1000 })
    expect(usageView({ buckets, today, range: 'all', project: 'D:/a' }).byProject.map((r) => r.id)).toEqual(['D:/a'])
  })

  it('keeps model slots stable and hides cache read by default', () => {
    const buckets = [bucket(today, 'b-model', 'p'), bucket(today, 'a-model', 'p')]
    const all = usageView({ buckets, today })
    expect(usageView({ buckets, today, model: 'b-model' }).modelSlot).toEqual(all.modelSlot)
    expect(all.modelSlot['a-model']).toBe(1)
    expect(all.visibleSeries).toEqual(['input', 'output', 'cacheWrite'])
    expect(all.daily.at(-1)!.total).toBe(2 * (10 + 100 + 1000))
    expect(usageView({ buckets, today, hidden: [] }).daily.at(-1)!.total).toBe(2 * (10 + 100 + 1000 + 10_000))
  })

  it('prices known models and counts unpriced messages', () => {
    const v = usageView({ buckets: [bucket(today, 'claude-opus-5-5', 'p', { input: 1_000_000, output: 0, cacheWrite5m: 0, cacheRead: 0 }), bucket(today, 'mystery', 'p')], today })
    expect(v.totals.cost).toBeCloseTo(4, 9)
    expect(v.totals.unpriced).toBe(1)
    expect(v.todayCost).toBeCloseTo(4, 9)
  })

  it('keeps the hero total equal to the visible bars in tokens and cost', () => {
    const v = usageView({ buckets: seed, today })
    expect(v.heroTotal).toBe(sum(v.daily))
    expect(v.heroTotal).toBe(v.totals.input + v.totals.output + v.totals.cacheWrite)
    const cost = usageView({ buckets: seed, today, metric: 'cost', hidden: ['output'] })
    expect(cost.heroTotal).toBeCloseTo(sum(cost.daily), 9)
    const all = usageView({ buckets: seed, today, metric: 'cost', hidden: [] })
    expect(all.heroTotal).toBeCloseTo(all.totals.cost, 9)
    for (const r of all.byModel) expect(r.value).toBeCloseTo(r.cost, 9)
  })

  it('reports series totals and a daily average', () => {
    const v = usageView({ buckets: seed, today })
    expect(v.seriesTotals.cacheRead).toBe(4 * 10_000)
    expect(v.dailyAverage).toBeCloseTo(sum(v.daily) / 7, 9)
    expect(usageView({ buckets: seed, today, range: 'today' }).dailyAverage).toBeNull()
  })

  it('narrows to a picked day and ignores a day out of range', () => {
    const v = usageView({ buckets: seed, today, selectDay: yesterday })
    expect(v.selectedDay).toBe(yesterday)
    expect(v.daily).toHaveLength(7)
    expect(v.totals).toMatchObject({ messages: 2, output: 50_100 })
    expect(v.byModel.map((r) => r.id)).toEqual(['claude-opus-5-5'])
    expect(v.byProject.map((r) => [r.id, r.value])).toEqual([
      ['D:/c', 51_010],
      ['D:/a', 1_110],
    ])
    expect(usageView({ buckets: seed, today, selectDay: old }).selectedDay).toBeNull()
    expect(usageView({ buckets: seed, today, range: 'all', selectDay: old }).totals.messages).toBe(1)
  })

  it('orders top projects by the current measure, at most six', () => {
    const buckets = Array.from({ length: 9 }, (_, i) => bucket(today, 'claude-opus-5-5', `D:/p${i}`, { key: `p${i}`, output: (i + 1) * 100 }))
    const v = usageView({ buckets, today })
    expect(v.topProjects.map((r) => r.id)).toEqual(['D:/p8', 'D:/p7', 'D:/p6', 'D:/p5', 'D:/p4', 'D:/p3'])
    expect(v.projectRows).toHaveLength(9)
  })

  it('lists every project with drive, days and models, ignoring the project filter', () => {
    const buckets = [bucket(today, 'claude-opus-5-5', String.raw`C:\a`), bucket(yesterday, 'claude-haiku-4-5', String.raw`C:\a`), bucket(today, 'claude-opus-5-5', String.raw`F:\work\b`)]
    const v = usageView({ buckets, today, project: String.raw`F:\work\b` })
    expect(v.projectRows.map((r) => [r.id, r.drive, r.models, r.activeDays, r.lastDay, r.messages, r.tokens])).toEqual([
      [String.raw`C:\a`, 'C:', 2, 2, today, 2, 2 * 11_110],
      [String.raw`F:\work\b`, 'F:', 1, 1, today, 1, 11_110],
    ])
  })

  it('groups sub folders under their repo root', () => {
    const repo = 'F:/work/app'
    const buckets = [bucket(today, 'claude-opus-5-5', repo), bucket(today, 'claude-opus-5-5', `${repo}/src/main`), bucket(today, 'claude-opus-5-5', 'C:/other')]
    const roots = { [`${repo}/src/main`]: repo, [repo]: repo }
    expect(usageView({ buckets, roots, today }).projectRows.map((r) => [r.id, r.folders, r.messages])).toEqual([
      [repo, 2, 2],
      ['C:/other', 1, 1],
    ])
    expect(usageView({ buckets, roots, today, project: repo }).filtered).toHaveLength(2)
    expect(usageView({ buckets, roots, today, groupRepos: false }).projectRows).toHaveLength(3)
  })

  it('filters machine folders by origin and sums today without cache reads', () => {
    const buckets = [bucket(today, 'm1', '/tmp/run'), bucket(today, 'm2', 'D:/q', { key: 't2' }), bucket(yesterday, 'm1', 'p', { key: 'y1' })]
    expect(usageView({ buckets, today, origin: 'mine' }).projects).toEqual(['D:/q', 'p'])
    expect(usageView({ buckets, today, origin: 'machine' }).filtered).toEqual([`${today}|m1|/tmp/run|s`])
    expect(usageView({ buckets, today, model: 'other' }).todayTokens).toBe(2 * (10 + 100 + 1000))
  })
})
