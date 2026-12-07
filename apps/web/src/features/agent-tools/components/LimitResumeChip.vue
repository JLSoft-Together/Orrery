<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { AlarmClock, ArrowRightLeft, Hourglass, TriangleAlert } from 'lucide-vue-next'
import type { LimitHit } from '@ccm/shared'
import { usePaneAccount } from '@features/accounts'
import { now } from '../../../core/lib/format'
import { useDismiss } from '../../../core/composables/useDismiss'
import { useWorkspaceStore } from '../../workspace/stores/workspace'
import { cleanText, resetAtOf, RESUME_TEXT_MAX } from '../lib/resumeSchedule'
import { useResumeScheduleStore } from '../stores/resumeSchedule'

const props = defineProps<{ paneKey: string; hit: LimitHit | undefined }>()
const { t } = useI18n()
const store = useResumeScheduleStore()
const workspace = useWorkspaceStore()
const acct = usePaneAccount(() => workspace.panes.find((p) => p.key === props.paneKey))

const entry = computed(() => store.get(props.paneKey))
const resetAt = computed(() => resetAtOf(props.hit, now.value))
const withSwitch = computed(() => !!props.hit && acct.choices.value)
const target = computed(() => acct.target.value)
const shown = computed(() => resetAt.value !== null || !!entry.value || withSwitch.value)
const time = computed(() => {
  const at = resetAt.value ?? entry.value?.at
  return at ? store.label(at) : ''
})
const label = computed(() => {
  if (entry.value) return t('limitResume.scheduled', { time: time.value })
  return time.value ? t('limitResume.waiting', { time: time.value }) : t('accounts.pane.limitHit')
})

const button = ref<HTMLButtonElement | null>(null)
const pop = ref<HTMLElement | null>(null)
const primary = ref<HTMLButtonElement | null>(null)
const field = ref<HTMLInputElement | null>(null)
const anchor = ref<DOMRect | null>(null)
const draft = ref('')

const style = computed(() => {
  const r = anchor.value
  if (!r) return {}
  const w = Math.min(360, window.innerWidth - 24)
  return { left: `${Math.max(12, Math.min(r.right - w, window.innerWidth - w - 12))}px`, top: `${r.bottom + 6}px`, width: `${w}px` }
})

function open(): void {
  const r = button.value?.getBoundingClientRect()
  if (!r) return
  draft.value = entry.value?.text ?? store.defaultText()
  anchor.value = r
  window.addEventListener('resize', close)
  void nextTick(() => (primary.value ? primary.value.focus() : field.value?.select()))
}
function close(): void {
  anchor.value = null
  window.removeEventListener('resize', close)
}
function closeFocus(): void {
  close()
  button.value?.focus()
}
useDismiss({ active: () => !!anchor.value, inside: () => [pop.value, button.value], dismiss: close })
onBeforeUnmount(close)

const FOCUSABLE = 'button:not(:disabled), input:not(:disabled)'
function onTab(e: KeyboardEvent): void {
  const items = [...(pop.value?.querySelectorAll<HTMLElement>(FOCUSABLE) ?? [])]
  if (!items.length) return e.preventDefault()
  const at = items.indexOf(document.activeElement as HTMLElement)
  const edge = e.shiftKey ? at <= 0 : at === items.length - 1
  if (!edge) return
  e.preventDefault()
  items[e.shiftKey ? items.length - 1 : 0]!.focus()
}
function onFocusOut(e: FocusEvent): void {
  const to = e.relatedTarget
  if (to instanceof Node && !pop.value?.contains(to) && !button.value?.contains(to)) close()
}

function continueNow(): void {
  const to = target.value
  if (!to) return
  const ok = acct.continueWith(to.id, { text: text.value || store.defaultText(), onReady: () => store.cancel(props.paneKey) })
  close()
  if (!ok) button.value?.focus()
}

const text = computed(() => cleanText(draft.value))
function confirm(): void {
  if (!text.value || resetAt.value === null) return
  store.schedule(props.paneKey, text.value, resetAt.value)
  close()
  button.value?.focus()
}
function cancel(): void {
  store.cancel(props.paneKey)
  close()
  button.value?.focus()
}
</script>

<template>
  <span v-if="shown" class="inline-flex shrink-0">
    <button
      ref="button"
      type="button"
      class="inline-flex h-5 max-w-full min-w-6 cursor-pointer items-center gap-1 rounded-inner px-1.5 text-2xs font-medium whitespace-nowrap transition-colors duration-(--ccm-dur-fast) ease-out-quint hover:text-ink"
      :class="entry ? 'bg-accent-soft text-accent-ink' : 'bg-warning-soft text-warning'"
      :title="entry ? label : `${label}, ${t('limitResume.schedule')}`"
      :aria-label="entry ? label : `${label}. ${t('limitResume.schedule')}`"
      aria-haspopup="dialog"
      :aria-expanded="!!anchor"
      :data-limit-resume="entry ? 'scheduled' : 'waiting'"
      data-no-drag
      @click.stop="anchor ? close() : open()"
    >
      <AlarmClock v-if="entry" :size="12" class="shrink-0" aria-hidden="true" />
      <Hourglass v-else :size="12" class="shrink-0" aria-hidden="true" />
      <span class="min-w-0 truncate @max-[520px]:sr-only">{{ label }}</span>
      <span v-if="!entry" class="border-l border-line pl-1 @max-[760px]:hidden">{{ t('limitResume.schedule') }}</span>
    </button>
    <Teleport to="body">
      <div
        v-if="anchor"
        ref="pop"
        class="ccm-menu fixed z-50 flex flex-col gap-2 p-3 text-xs text-ink outline-none"
        :style="style"
        role="dialog"
        tabindex="-1"
        :aria-label="t('limitResume.title')"
        data-limit-resume-pop
        @keydown.esc.stop.prevent="closeFocus"
        @keydown.tab="onTab"
        @focusout="onFocusOut"
      >
        <p class="font-semibold">{{ t('limitResume.title') }}</p>
        <p v-if="resetAt !== null" class="text-ink-muted">{{ t('limitResume.hit', { time }) }}</p>
        <template v-if="withSwitch">
          <button
            ref="primary"
            type="button"
            class="ccm-btn ccm-btn-primary h-8 w-full justify-center gap-1.5 text-xs aria-disabled:cursor-default aria-disabled:opacity-50"
            :aria-disabled="target ? undefined : 'true'"
            data-limit-continue
            @click="continueNow"
          >
            <ArrowRightLeft :size="13" class="shrink-0" aria-hidden="true" />
            <span class="min-w-0 truncate">{{ target ? t('accounts.pane.continueWith', { email: target.email ?? t('accounts.footer.noEmail') }) : t('accounts.pane.continueOther') }}</span>
          </button>
          <p v-if="!target" class="flex items-center gap-1 text-2xs text-warning" data-limit-none>
            <TriangleAlert :size="12" class="shrink-0" aria-hidden="true" />{{ t('accounts.pane.noneLeft') }}
          </p>
          <p v-else class="text-2xs text-ink-faint">{{ t('accounts.pane.continueHint') }}</p>
          <div class="flex items-center gap-2 text-2xs text-ink-faint" role="separator">
            <span class="h-px flex-1 bg-line" />{{ t('accounts.pane.or') }}<span class="h-px flex-1 bg-line" />
          </div>
          <p class="text-2xs font-semibold text-ink-muted">{{ t('limitResume.schedule') }}</p>
        </template>
        <p v-if="hit?.autoResume" class="text-2xs text-warning" data-limit-resume-auto>{{ t('limitResume.auto') }}</p>
        <label class="flex flex-col gap-1">
          <span class="text-2xs text-ink-muted">{{ t('limitResume.textLabel') }}</span>
          <input
            ref="field"
            v-model="draft"
            type="text"
            class="ccm-field font-mono text-xs"
            :maxlength="RESUME_TEXT_MAX"
            data-limit-resume-text
            @keydown.enter.prevent="confirm"
          />
        </label>
        <p class="text-2xs text-ink-faint">{{ t('limitResume.hint') }}</p>
        <div class="flex flex-wrap items-center justify-end gap-2">
          <button v-if="entry" type="button" class="ccm-btn h-7 text-2xs" data-limit-resume-cancel @click="cancel">{{ t('limitResume.cancel') }}</button>
          <button v-else type="button" class="ccm-btn h-7 text-2xs" @click="close()">{{ t('limitResume.close') }}</button>
          <button
            type="button"
            class="ccm-btn ccm-btn-primary h-7 text-2xs"
            :disabled="!text || resetAt === null"
            data-limit-resume-confirm
            @click="confirm"
          >
            {{ entry ? t('limitResume.update') : t('limitResume.confirm') }}
          </button>
        </div>
      </div>
    </Teleport>
  </span>
</template>
