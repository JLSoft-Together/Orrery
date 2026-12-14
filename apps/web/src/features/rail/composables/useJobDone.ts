import { watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { CheckCheck } from 'lucide-vue-next'
import { shownName } from '../../../core/lib/shareMode'
import { useToastsStore } from '../../../core/stores/toasts'
import { allDone, doneMap, newlyDone, stateDone } from '../lib/jobGroups'
import type { RailState } from '../lib/railModel'

export interface JobRow {
  job?: string
  state: RailState
  shell: boolean
}

export function useJobDone(rows: () => readonly JobRow[]): void {
  const { t } = useI18n()
  const toasts = useToastsStore()
  let prev: Map<string, boolean> | null = null
  watch(
    rows,
    (list) => {
      const next = allDone(
        list.filter((r) => !r.shell),
        (r) => stateDone(r.state),
      )
      for (const hit of newlyDone(prev, next)) {
        toasts.push({
          id: `job-done:${hit.label.toLowerCase()}`,
          kind: 'info',
          icon: CheckCheck,
          text: t('jobF6.toastDone', { job: shownName(hit.label), n: hit.total }),
          timeoutMs: 5000,
        })
      }
      prev = doneMap(next)
    },
    { immediate: true },
  )
}
