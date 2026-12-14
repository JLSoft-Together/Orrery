import { computed, onScopeDispose, watch } from 'vue'
import { DEFAULT_QUIET, type QuietHours } from '@ccm/shared'
import { hasTelegram, useTelegramStore } from '@features/telegram'
import { useConnectionStore } from '../../../app/stores/connection'
import { useExtrasStore } from '../../../core/stores/extras'
import { markQuietMigrated, planQuietMerge, quietMigrated, sameQuiet } from '../lib/quietSync'

let mirrorOwner: object | null = null

export function useQuietSync() {
  const extras = useExtrasStore()
  const connection = useConnectionStore()
  const telegram = useTelegramStore()
  if (hasTelegram) telegram.start()

  const quiet = computed<QuietHours>(() => extras.notify?.quiet ?? DEFAULT_QUIET)
  const shared = computed(() => hasTelegram && !!telegram.state)
  const ready = computed(() => !!extras.notify && (!hasTelegram || !!telegram.state))
  const telegramQuiet = computed(() => telegram.state?.quiet ?? null)

  function setQuiet(patch: Partial<QuietHours>): void {
    connection.updateNotify({ quiet: { ...quiet.value, ...patch } })
  }

  function pushTelegram(q: QuietHours): void {
    if (hasTelegram && telegramQuiet.value && !sameQuiet(telegramQuiet.value, q)) void telegram.set({ quiet: { ...q } })
  }

  if (mirrorOwner) return { quiet, setQuiet, shared }
  const me = {}
  mirrorOwner = me
  onScopeDispose(() => {
    if (mirrorOwner === me) mirrorOwner = null
  })

  let settled = false
  watch(
    ready,
    (ok) => {
      if (!ok || settled) return
      settled = true
      if (!quietMigrated()) {
        const plan = planQuietMerge(quiet.value, telegramQuiet.value)
        if (plan.pushToast) connection.updateNotify({ quiet: plan.quiet })
        if (plan.pushTelegram) pushTelegram(plan.quiet)
        markQuietMigrated()
        return
      }
      pushTelegram(quiet.value)
    },
    { immediate: true },
  )

  watch(quiet, (q) => {
    if (settled) pushTelegram(q)
  })
  watch(telegramQuiet, (tq) => {
    if (settled && tq && !sameQuiet(tq, quiet.value)) connection.updateNotify({ quiet: { ...tq } })
  })

  return { quiet, setQuiet, shared }
}
