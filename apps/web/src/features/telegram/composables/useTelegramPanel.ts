import { inject, onBeforeUnmount, provide, ref, watch, type InjectionKey, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { TelegramPatch, TelegramSetResult } from '@ccm/shared'
import { relativeTime } from '../../../core/lib/format'
import { useTelegramStore } from '../stores/telegram'

export interface TelegramNote {
  text: string
  error: boolean
}

export interface TelegramPanel {
  note: Ref<TelegramNote | null>
  testing: Ref<string | null>
  healthNow: Ref<number>
  say: (text: string, error?: boolean) => void
  setFail: (res: TelegramSetResult) => res is Extract<TelegramSetResult, { ok: false }>
  patch: (p: TelegramPatch) => Promise<void>
  test: (project?: string, session?: string) => Promise<void>
  ago: (ms: number | null | undefined) => string
}

const KEY: InjectionKey<TelegramPanel> = Symbol('telegram-panel')
const HEALTH_TICK_MS = 30_000

export function provideTelegramPanel(open: () => boolean): TelegramPanel {
  const { t, locale } = useI18n()
  const tg = useTelegramStore()
  const note = ref<TelegramNote | null>(null)
  const testing = ref<string | null>(null)
  const say = (text: string, error = false): void => {
    note.value = { text, error }
  }
  const setFail = (res: TelegramSetResult): res is Extract<TelegramSetResult, { ok: false }> => {
    if (res.ok) return false
    say(t(`telegram.setError.${res.error}`), true)
    return true
  }
  async function patch(p: TelegramPatch): Promise<void> {
    if (!setFail(await tg.set(p))) note.value = null
  }
  async function test(project?: string, session?: string): Promise<void> {
    testing.value = session ?? project ?? ''
    const res = await tg.test(project, session)
    testing.value = null
    say(res.ok ? t('telegram.testOk', { bot: res.bot }) : t(`telegram.error.${res.error}`), !res.ok)
  }

  const healthNow = ref(Date.now())
  let healthTimer: ReturnType<typeof setInterval> | null = null
  function syncHealthTimer(): void {
    const run = open() && document.visibilityState === 'visible'
    if (run && !healthTimer) {
      healthNow.value = Date.now()
      healthTimer = setInterval(() => (healthNow.value = Date.now()), HEALTH_TICK_MS)
    } else if (!run && healthTimer) {
      clearInterval(healthTimer)
      healthTimer = null
    }
  }
  watch(open, syncHealthTimer, { immediate: true })
  document.addEventListener('visibilitychange', syncHealthTimer)
  onBeforeUnmount(() => {
    document.removeEventListener('visibilitychange', syncHealthTimer)
    if (healthTimer) clearInterval(healthTimer)
    healthTimer = null
  })
  watch(
    () => tg.state?.health,
    () => (healthNow.value = Date.now()),
  )
  const ago = (ms: number | null | undefined): string => (ms ? (relativeTime(Math.min(ms, healthNow.value), locale.value, healthNow.value) ?? t('telegram.health.never')) : t('telegram.health.never'))

  const panel: TelegramPanel = { note, testing, healthNow, say, setFail, patch, test, ago }
  provide(KEY, panel)
  return panel
}

export function useTelegramPanel(): TelegramPanel {
  const panel = inject(KEY, null)
  if (!panel) throw new Error('telegram panel missing')
  return panel
}
