import { createPinia, setActivePinia } from 'pinia'
import type { UsageBucket } from '@ccm/shared'
import { useOriginFilterStore } from '../core/stores/originFilter'
import type { OriginFilter } from '../core/lib/sessionOrigin'
import { useUsageStore, type SeriesKey, type UsageMetric, type UsageRange } from '../features/usage/stores/usage'

export interface UsageViewInput {
  buckets: UsageBucket[]
  roots?: Record<string, string>
  today: string
  range?: UsageRange
  metric?: UsageMetric
  hidden?: SeriesKey[]
  project?: string | null
  model?: string | null
  selectDay?: string | null
  groupRepos?: boolean
  origin?: OriginFilter
}

interface Totals {
  messages: number
  input: number
  output: number
  cacheWrite: number
  cacheRead: number
  cost: number
  unpriced: number
}

export interface UsageViewOutput {
  models: string[]
  projects: string[]
  modelSlot: Record<string, number | null>
  startDay: string
  selectedDay: string | null
  filtered: string[]
  visibleSeries: SeriesKey[]
  totals: Totals
  seriesTotals: Record<SeriesKey, number>
  heroTotal: number
  previous: { from: string; to: string; totals: Totals; value: number } | null
  daily: { day: string; values: Record<SeriesKey, number>; total: number }[]
  dailyAverage: number | null
  byModel: ({ id: string; value: number } & Totals)[]
  byProject: ({ id: string; value: number } & Totals)[]
  topProjects: ({ id: string; value: number } & Totals)[]
  projectRows: ({ id: string; folders: number; drive: string; tokens: number; value: number; models: number; activeDays: number; lastDay: string } & Totals)[]
  todayCost: number
  todayTokens: number
}

export function usageView(input: UsageViewInput): UsageViewOutput {
  localStorage.removeItem('ccm.usage')
  localStorage.removeItem('ccm.origin')
  setActivePinia(createPinia())
  if (input.origin) useOriginFilterStore().usage = input.origin
  const u = useUsageStore()
  u.reset({ buckets: input.buckets, scan: { state: 'ready', filesDone: 0, filesTotal: 0 }, roots: input.roots ?? {} })
  u.today = input.today
  if (input.groupRepos !== undefined) u.groupRepos = input.groupRepos
  if (input.range) u.range = input.range
  if (input.metric) u.metric = input.metric
  if (input.hidden) u.hidden = [...input.hidden]
  if (input.project !== undefined) u.project = input.project
  if (input.model !== undefined) u.model = input.model
  if (input.selectDay !== undefined) u.selectDay(input.selectDay)
  return JSON.parse(
    JSON.stringify({
      models: u.models,
      projects: u.projects,
      modelSlot: u.modelSlot,
      startDay: u.startDay,
      selectedDay: u.selectedDay,
      filtered: u.filtered.map((b) => b.key),
      visibleSeries: u.visibleSeries,
      totals: u.totals,
      seriesTotals: u.seriesTotals,
      heroTotal: u.heroTotal,
      previous: u.previous,
      daily: u.daily,
      dailyAverage: u.dailyAverage,
      byModel: u.byModel,
      byProject: u.byProject,
      topProjects: u.topProjects,
      projectRows: u.projectRows,
      todayCost: u.todayCost,
      todayTokens: u.todayTokens,
    }),
  ) as UsageViewOutput
}
