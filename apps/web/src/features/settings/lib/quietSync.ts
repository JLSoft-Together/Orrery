import { DEFAULT_QUIET, type QuietHours } from '@ccm/shared'
import type { TelegramQuiet } from '@ccm/shared'

export const QUIET_MIGRATED_KEY = 'ccm.quiet.v2'

type Store = Pick<Storage, 'getItem' | 'setItem'>

export const sameQuiet = (a: QuietHours | TelegramQuiet, b: QuietHours | TelegramQuiet): boolean => a.enabled === b.enabled && a.from === b.from && a.to === b.to

export interface QuietPlan {
  quiet: QuietHours
  pushToast: boolean
  pushTelegram: boolean
}

export function planQuietMerge(toast: QuietHours, telegram: TelegramQuiet | null): QuietPlan {
  let quiet = toast
  if (telegram) {
    if (toast.enabled) quiet = toast
    else if (telegram.enabled) quiet = { ...telegram }
    else if (sameQuiet(toast, DEFAULT_QUIET) && !sameQuiet(telegram, DEFAULT_QUIET)) quiet = { ...telegram }
  }
  return { quiet, pushToast: !sameQuiet(toast, quiet), pushTelegram: telegram !== null && !sameQuiet(telegram, quiet) }
}

const storage = (): Store | null => {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage
  } catch {
    return null
  }
}

export function quietMigrated(store: Store | null = storage()): boolean {
  try {
    return store?.getItem(QUIET_MIGRATED_KEY) === '1'
  } catch {
    return false
  }
}

export function markQuietMigrated(store: Store | null = storage()): void {
  try {
    store?.setItem(QUIET_MIGRATED_KEY, '1')
  } catch {
    return
  }
}

export const TELEGRAM_KIND_KEYS = ['waiting', 'alerts', 'digest', 'summary'] as const
export type TelegramKindKey = (typeof TELEGRAM_KIND_KEYS)[number]

export interface TelegramKindSource {
  waiting: boolean
  alerts: boolean
  digest: boolean
  summary: { enabled: boolean }
}

export function telegramKinds(state: TelegramKindSource | null): TelegramKindKey[] {
  if (!state) return []
  return TELEGRAM_KIND_KEYS.filter((k) => (k === 'summary' ? state.summary.enabled : state[k]))
}
