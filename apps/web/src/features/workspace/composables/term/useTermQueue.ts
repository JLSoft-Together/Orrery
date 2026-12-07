import { computed, watch, type ComputedRef } from 'vue'
import { useI18n } from 'vue-i18n'
import type { TerminalSession } from '@ccm/shared'
import { shouldAutoFill } from '../../../agent-tools/lib/promptQueue'
import { usePromptQueueStore } from '../../../agent-tools/stores/promptQueue'
import { useResumeScheduleStore } from '../../../agent-tools/stores/resumeSchedule'
import type { TermHandles, TermPaneProps } from './types'

export interface TermQueueInputs {
  isShell: ComputedRef<boolean>
  session: ComputedRef<TerminalSession | undefined>
  idle: () => Promise<void>
  notice: (text: string) => void
}

export function useTermQueue(props: TermPaneProps, h: TermHandles, o: TermQueueInputs) {
  const { t } = useI18n()
  const queues = usePromptQueueStore()
  const queueCount = computed(() => queues.queues[props.pane.key]?.items.length ?? 0)
  const canFillQueue = computed(() => props.pane.state === 'running')

  /** Prefills the next queued prompt (never Enter); pasted here so a background pane does not take focus. */
  async function fillQueued(): Promise<void> {
    if (props.pane.state !== 'running' || !h.term) return
    await o.idle()
    if (props.pane.state !== 'running' || !h.term || !h.conn?.isOpen) return
    const item = queues.take(props.pane.key)
    if (!item) return
    h.term.paste(item.text)
    const left = queues.get(props.pane.key).items.length
    o.notice(left ? t('workspace.promptQueue.filledLeft', { n: left }, left) : t('workspace.promptQueue.filled'))
  }

  watch(
    () => o.session.value?.status,
    (now, prev) => {
      if (o.isShell.value || props.pane.state !== 'running') return
      if (shouldAutoFill(queues.get(props.pane.key), prev, now)) void fillQueued()
    },
  )

  const resume = useResumeScheduleStore()
  const limitHit = computed(() => (o.isShell.value ? undefined : o.session.value?.limitHit))
  // A real reply clears the hit (Claude Code continued by itself, or the owner typed): the prefill would only get in the way.
  watch(limitHit, (hit) => {
    if (hit || !o.session.value || !resume.get(props.pane.key)) return
    resume.cancel(props.pane.key)
    o.notice(t('limitResume.cancelledResumed'))
  })
  watch(
    () => resume.fired,
    (f) => f?.keys.includes(props.pane.key) && o.notice(t('limitResume.filled')),
  )

  return { queueCount, canFillQueue, fillQueued, limitHit }
}
