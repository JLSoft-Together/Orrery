<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { ArrowRightLeft, CircleCheck, OctagonAlert, TriangleAlert } from 'lucide-vue-next'
import { compactNumber, formatCost, fullNumber } from '../../../../core/lib/format'
import { useAgentsStore } from '../../../../core/stores/agents'
import { useSettingsStore } from '../../../../core/stores/settings'
import { useTerminalsStore } from '../../../../core/stores/terminals'
import { chipState, type ChipLevel } from '../../lib/sessionChip'
import { hasHandoff } from '../../../agent-tools/lib/handoffBridge'
import { useHandoffMoveStore } from '../../../agent-tools/stores/handoffMove'

const props = defineProps<{ terminalId: string }>()

const { t, locale } = useI18n()
const settings = useSettingsStore()
const terminals = useTerminalsStore()
const agents = useAgentsStore()
const handoffMove = useHandoffMoveStore()

const state = computed(() =>
  chipState({
    contextTokens: agents.mainOf(props.terminalId)?.contextTokens,
    contextWarn: settings.contextWarnTokens,
    costUsd: terminals.list.find((x) => x.id === props.terminalId)?.costUsd,
    costWarn: settings.costWarnUsd,
  }),
)

const LOOK: Record<ChipLevel, { icon: typeof CircleCheck; tone: string }> = {
  ok: { icon: CircleCheck, tone: 'bg-st-done-soft text-success' },
  warn: { icon: TriangleAlert, tone: 'bg-warning-soft text-warning' },
  over: { icon: OctagonAlert, tone: 'bg-st-error-soft text-st-error' },
}

const levelText = computed(() => (state.value ? t(`sessionChipV121.${state.value.level}`) : ''))
const parts = computed(() => {
  const s = state.value
  if (!s) return []
  const out: string[] = []
  if (s.context) out.push(t('sessionChipV121.context', { n: compactNumber(s.context.value, locale.value) }))
  if (s.cost) out.push(t('sessionChipV121.cost', { n: formatCost(s.cost.value, locale.value) }))
  return out
})
const title = computed(() => t('sessionChipV121.title', { level: levelText.value, parts: parts.value.join(', ') }))

const open = ref(false)
const button = ref<HTMLButtonElement | null>(null)
const panel = ref<HTMLElement | null>(null)
const at = ref({ top: 0, right: 0 })

function onDoc(e: Event): void {
  const target = e.target as Node
  if (panel.value?.contains(target) || button.value?.contains(target)) return
  close()
}
function onKey(e: KeyboardEvent): void {
  if (e.key === 'Escape') {
    close()
    button.value?.focus()
  }
}
function close(): void {
  open.value = false
  document.removeEventListener('pointerdown', onDoc, true)
  document.removeEventListener('keydown', onKey, true)
}
async function toggle(): Promise<void> {
  if (open.value) return close()
  const r = button.value?.getBoundingClientRect()
  if (r) at.value = { top: r.bottom + 6, right: Math.max(8, window.innerWidth - r.right) }
  open.value = true
  document.addEventListener('pointerdown', onDoc, true)
  document.addEventListener('keydown', onKey, true)
  await nextTick()
  panel.value?.focus()
}
onBeforeUnmount(close)

const cwd = computed(() => terminals.list.find((x) => x.id === props.terminalId)?.cwd)
const canMove = computed(() => hasHandoff() && !!cwd.value)

function moveSession(): void {
  const dir = cwd.value
  close()
  if (dir) handoffMove.open(dir, props.terminalId)
}
</script>

<template>
  <span v-if="state" class="relative inline-flex shrink-0" data-pane-chip>
    <button
      ref="button"
      type="button"
      class="inline-flex h-6 cursor-pointer items-center gap-1 rounded-inner px-1.5 text-xs font-medium tabular-nums"
      :class="LOOK[state.level].tone"
      :title="title"
      :aria-label="title"
      :aria-expanded="open"
      aria-haspopup="dialog"
      :data-session-load="state.level"
      @click="toggle"
    >
      <component :is="LOOK[state.level].icon" :size="12" class="shrink-0" aria-hidden="true" />
      <span class="@max-[600px]:hidden">{{ levelText }}</span>
      <span>{{ parts.join(', ') }}</span>
    </button>
    <Teleport to="body">
      <div
        v-if="open"
        ref="panel"
        tabindex="-1"
        role="dialog"
        :aria-label="t('sessionChipV121.detailTitle')"
        class="fixed z-50 w-72 max-w-[calc(100vw-16px)] rounded-card border border-line bg-surface p-3 text-xs text-ink shadow-card outline-none"
        :style="{ top: `${at.top}px`, right: `${at.right}px` }"
        data-session-load-detail
      >
        <p class="mb-1.5 font-semibold">{{ t('sessionChipV121.detailTitle') }}: {{ levelText }}</p>
        <ul class="space-y-1 text-ink-muted">
          <li v-if="state.context">
            {{ t('sessionChipV121.detailContext', { tokens: fullNumber(state.context.value, locale), limit: state.context.limit > 0 ? compactNumber(state.context.limit, locale) : t('settings.off') }) }}
          </li>
          <li v-if="state.cost">
            {{ t('sessionChipV121.detailCost', { cost: formatCost(state.cost.value, locale), limit: state.cost.limit > 0 ? formatCost(state.cost.limit, locale) : t('settings.off') }) }}
          </li>
          <li v-else>{{ t('sessionChipV121.detailCostNone') }}</li>
          <li v-if="state.level !== 'ok'">{{ t('sessionChipV121.detailHint') }}</li>
        </ul>
        <div class="mt-2 flex flex-wrap items-center gap-1.5">
          <button
            v-if="canMove"
            type="button"
            class="ccm-btn h-6 px-2 text-xs"
            :class="state.level !== 'ok' ? 'ccm-btn-primary' : ''"
            :title="t('handoffMoveV122.chipActionHint')"
            data-session-move
            @click="moveSession"
          >
            <ArrowRightLeft :size="12" aria-hidden="true" />{{ t('handoffMoveV122.chipAction') }}
          </button>
          <button type="button" class="ccm-btn h-6 px-2 text-xs" @click="close">{{ t('sessionChipV121.close') }}</button>
        </div>
      </div>
    </Teleport>
  </span>
</template>
