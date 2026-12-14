<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Asterisk, Check, CircleAlert, Hexagon, LoaderCircle, Play, RefreshCw, Square, X } from 'lucide-vue-next'
import { presetOf } from '../../workspace/stores/workspace'
import { useCompareSides, type CompareSide } from '../composables/useCompareSides'
import { useCompareTests } from '../composables/useCompareTests'
import { buildRows, MAX_SIDES, MIN_SIDES, pickWinner, readTestPref, TEST_STORE_KEY, TIMEOUT_CHOICES, writeTestPref } from '../lib/agentCompare'
import AgentCompareTable from './AgentCompareTable.vue'
import AgentKeepDialog from './AgentKeepDialog.vue'

const props = defineProps<{ keys: string[] }>()
const emit = defineEmits<{ close: [] }>()
const { t } = useI18n()

const picked = ref<string[]>(props.keys.slice(0, MAX_SIDES))
const { worktrees, candidates, outside, sides, listError, loading, refresh, loadStats, facts } = useCompareSides(picked)
const tests = useCompareTests()
const card = ref<HTMLElement | null>(null)
const keeping = ref<CompareSide | null>(null)

const repoKey = computed(() => worktrees.value.find((w) => w.main)?.path ?? '')
const cmd = ref('')
const timeoutMin = ref<number>(10)

const readRaw = (): string | null => {
  try {
    return localStorage.getItem(TEST_STORE_KEY)
  } catch {
    return null
  }
}

function saveRaw(raw: string): void {
  try {
    localStorage.setItem(TEST_STORE_KEY, raw)
  } catch {
    return
  }
}

watch(
  repoKey,
  (repo) => {
    if (!repo) return
    const pref = readTestPref(readRaw(), repo)
    cmd.value = pref.cmd
    timeoutMin.value = pref.timeoutMin
  },
  { immediate: true },
)

const factsNow = computed(() => facts(tests.results.value))
const rows = computed(() => buildRows(factsNow.value))
const winner = computed(() => (sides.value.length >= MIN_SIDES ? pickWinner(factsNow.value) : null))
const winnerSide = computed(() => sides.value.find((s) => s.key === winner.value?.key) ?? null)
const ready = computed(() => sides.value.length >= MIN_SIDES)
const timeoutOptions = TIMEOUT_CHOICES

const agentLook = (preset: string) => (preset === 'codex' ? { icon: Hexagon, tone: 'text-agent-codex' } : { icon: Asterisk, tone: 'text-agent-claude' })

function toggle(key: string): void {
  if (picked.value.includes(key)) picked.value = picked.value.filter((k) => k !== key)
  else if (picked.value.length < MAX_SIDES) picked.value = [...picked.value, key]
}

watch(
  () => sides.value.map((s) => s.wt.path).join('|'),
  () => void loadStats(),
)

function runTests(): void {
  if (!ready.value || tests.running.value || !cmd.value.trim()) return
  saveRaw(writeTestPref(readRaw(), repoKey.value, { cmd: cmd.value, timeoutMin: timeoutMin.value }, Date.now()))
  tests.run(sides.value.map((s) => ({ key: s.key, dir: s.wt.path })), cmd.value, timeoutMin.value)
}

function startKeep(key: string): void {
  keeping.value = sides.value.find((s) => s.key === key) ?? null
}

async function keepDone(merged: boolean): Promise<void> {
  keeping.value = null
  if (merged) await refresh()
}

function onKey(e: KeyboardEvent): void {
  if (e.key !== 'Escape' || keeping.value) return
  e.preventDefault()
  e.stopPropagation()
  emit('close')
}

onMounted(async () => {
  await nextTick()
  card.value?.focus()
  await refresh()
})
</script>

<template>
  <Teleport to="body">
    <div class="ccm-scrim fixed inset-0 z-50 grid place-items-center p-4" data-agent-compare-layer @pointerdown.self="emit('close')" @keydown="onKey">
      <div ref="card" tabindex="-1" class="ccm-sheet flex max-h-[min(88vh,900px)] w-[min(94vw,980px)] flex-col overflow-hidden outline-none" role="dialog" aria-modal="true" :aria-label="t('compareF7.title')" data-agent-compare>
        <header class="flex h-10 shrink-0 items-center gap-2 border-b border-line pr-1.5 pl-3">
          <span class="min-w-0 flex-1 truncate text-xs font-medium text-ink">{{ t('compareF7.title') }}</span>
          <span v-if="loading" class="flex shrink-0 items-center gap-1 text-2xs text-ink-faint" role="status"><LoaderCircle :size="13" class="ccm-spin" aria-hidden="true" />{{ t('compareF7.loading') }}</span>
          <button type="button" class="ccm-btn-plain shrink-0" :disabled="loading" :title="t('compareF7.refresh')" :aria-label="t('compareF7.refresh')" @click="refresh()">
            <RefreshCw :size="13" aria-hidden="true" />
          </button>
          <button type="button" class="ccm-btn-plain shrink-0" :title="t('compareF7.close')" :aria-label="t('compareF7.close')" @click="emit('close')">
            <X :size="14" aria-hidden="true" />
          </button>
        </header>

        <div class="ccm-scroll flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto overflow-x-hidden p-3">
          <p v-if="listError" class="flex items-center gap-1.5 text-xs text-st-error" role="alert"><CircleAlert :size="13" aria-hidden="true" />{{ t('compareF7.listError') }}</p>

          <section v-else :aria-label="t('compareF7.pickLabel')" class="flex flex-col gap-1.5">
            <p class="text-2xs text-ink-faint">{{ t('compareF7.pickHint') }} {{ t('compareF7.pickMax', { n: MAX_SIDES }) }}</p>
            <div class="flex flex-wrap gap-1.5" data-compare-pick>
              <button
                v-for="c in candidates"
                :key="c.pane.key"
                type="button"
                class="ccm-chip h-7 max-w-full cursor-pointer gap-1.5 px-2 text-xs"
                :class="picked.includes(c.pane.key) ? 'text-ink' : 'text-ink-muted'"
                :aria-pressed="picked.includes(c.pane.key)"
                :disabled="!picked.includes(c.pane.key) && picked.length >= MAX_SIDES"
                :data-compare-candidate="c.pane.key"
                @click="toggle(c.pane.key)"
              >
                <Check v-if="picked.includes(c.pane.key)" :size="12" class="shrink-0 text-accent" aria-hidden="true" />
                <component :is="agentLook(presetOf(c.pane)).icon" :size="12" class="shrink-0" :class="agentLook(presetOf(c.pane)).tone" aria-hidden="true" />
                <span class="min-w-0 truncate">{{ c.wt.branch }}</span>
              </button>
              <p v-if="!loading && !candidates.length" class="text-xs text-ink-muted">{{ t('compareF7.noCandidates') }}</p>
            </div>
            <p v-for="p in outside" :key="p.key" class="text-2xs text-st-waiting">{{ t('compareF7.notWorktree', { name: p.job || p.branch || presetOf(p) }) }}</p>
          </section>

          <template v-if="ready">
            <p class="flex items-center gap-1.5 text-xs" :class="winnerSide ? 'text-ink' : 'text-ink-faint'" role="status" data-compare-suggest>
              <template v-if="winnerSide && winner">{{ t('compareF7.winner.label', { side: `${winnerSide.letter} ${winnerSide.wt.branch}` }) }}: {{ t(`compareF7.winner.${winner.reason}`) }}</template>
              <template v-else>{{ t('compareF7.winner.none') }}</template>
            </p>

            <AgentCompareTable :sides="sides" :rows="rows" :tests="tests.results.value" :winner="winner?.key ?? null" :busy="tests.running.value || !!keeping" @keep="startKeep" />

            <form class="flex flex-wrap items-end gap-2 border-t border-line pt-3" @submit.prevent="runTests()">
              <label class="flex min-w-[180px] flex-1 flex-col gap-1 text-2xs text-ink-muted">
                {{ t('compareF7.test.cmd') }}
                <input v-model="cmd" class="ccm-field h-8 text-xs font-mono" :placeholder="t('compareF7.test.placeholder')" :disabled="tests.running.value" spellcheck="false" data-compare-cmd />
              </label>
              <label class="flex flex-col gap-1 text-2xs text-ink-muted">
                {{ t('compareF7.test.timeout') }}
                <select v-model.number="timeoutMin" class="ccm-field h-8 text-xs" :disabled="tests.running.value" data-compare-timeout>
                  <option v-for="n in timeoutOptions" :key="n" :value="n">{{ t('compareF7.test.minutes', { n }) }}</option>
                </select>
              </label>
              <button v-if="!tests.running.value" type="submit" class="ccm-btn ccm-btn-primary h-8 gap-1 text-xs" :disabled="!cmd.trim() || !!keeping" data-compare-run>
                <Play :size="13" aria-hidden="true" />{{ t('compareF7.test.run') }}
              </button>
              <button v-else type="button" class="ccm-btn ccm-btn-danger h-8 gap-1 text-xs" data-compare-stop @click="tests.stop()">
                <Square :size="13" aria-hidden="true" />{{ t('compareF7.test.stop') }}
              </button>
              <p class="w-full text-2xs text-ink-faint">{{ t('compareF7.test.hint') }}</p>
            </form>
          </template>
        </div>
      </div>
    </div>
    <AgentKeepDialog v-if="keeping" :keep="keeping" :others="sides.filter((s) => s.key !== keeping!.key)" @done="keepDone" />
  </Teleport>
</template>
