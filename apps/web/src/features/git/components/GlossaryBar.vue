<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { ArrowRight, ChevronDown, ChevronRight, SpellCheck } from 'lucide-vue-next'
import { hasJinKit, jinGlossary } from '../../../core/lib/jinKit'
import { changesDiff, type ChangeEntry } from '../../../core/lib/preview'
import { parseUnifiedDiff, type DiffFile } from '../lib/diff'
import { buildRules, groupHits, scanDiff, type GlossaryHit, type GlossaryRule } from '../lib/glossaryScan'

const MAX_FILES = 40
const DEBOUNCE_MS = 600

const props = defineProps<{ root: string; entries: readonly ChangeEntry[] }>()
const emit = defineEmits<{ select: [path: string] }>()

const { t } = useI18n()

const rules = ref<GlossaryRule[] | null>(null)
const hits = ref<GlossaryHit[]>([])
const open = ref(false)
let run = 0
let timer: ReturnType<typeof setTimeout> | null = null

const groups = computed(() => groupHits(hits.value))
const signature = computed(() => `${props.root}|${props.entries.map((e) => `${e.path}:${e.kind}:${e.added ?? 0}:${e.removed ?? 0}`).join(',')}`)

async function ensureRules(): Promise<GlossaryRule[]> {
  if (rules.value) return rules.value
  rules.value = hasJinKit ? buildRules(await jinGlossary()) : []
  return rules.value
}

async function scan(): Promise<void> {
  const mine = ++run
  const list = await ensureRules()
  if (!list.length) {
    hits.value = []
    return
  }
  const files: DiffFile[] = []
  const targets = props.entries.filter((e) => !e.binary && e.kind !== 'deleted').slice(0, MAX_FILES)
  for (const e of targets) {
    const res = await changesDiff(props.root, e.path)
    if (mine !== run) return
    if (res.ok && !res.binary && !res.tooLarge) files.push(...parseUnifiedDiff(res.text))
  }
  if (mine === run) hits.value = scanDiff(files, list)
}

watch(
  signature,
  () => {
    if (!hasJinKit) return
    if (timer) clearTimeout(timer)
    timer = setTimeout(() => void scan(), DEBOUNCE_MS)
  },
  { immediate: true },
)

onBeforeUnmount(() => {
  run++
  if (timer) clearTimeout(timer)
})
</script>

<template>
  <section v-if="hits.length" class="flex shrink-0 flex-col border-b border-line bg-fill text-xs text-ink" data-glossary-bar>
    <button
      type="button"
      class="flex min-h-7 items-center gap-2 px-3 py-1 text-left"
      :aria-expanded="open"
      :title="t('jinKit.glossary.hint')"
      data-glossary-toggle
      @click="open = !open"
    >
      <SpellCheck :size="13" class="shrink-0 text-st-waiting" aria-hidden="true" />
      <span class="min-w-0 flex-1 truncate">{{ t('jinKit.glossary.count', { n: hits.length, files: groups.length }, hits.length) }}</span>
      <component :is="open ? ChevronDown : ChevronRight" :size="13" class="shrink-0 text-ink-faint" aria-hidden="true" />
    </button>
    <ul v-if="open" class="ccm-scroll flex max-h-44 flex-col gap-1 overflow-y-auto px-3 pb-2" :aria-label="t('jinKit.glossary.list')">
      <li v-for="g in groups" :key="g.path" class="flex flex-col gap-0.5">
        <button type="button" class="truncate text-left font-semibold text-ink hover:underline" :title="g.path" @click="emit('select', g.path)">{{ g.path }}</button>
        <ul class="flex flex-col gap-0.5">
          <li v-for="h in g.hits" :key="`${h.line}:${h.term}`" class="flex min-w-0 items-baseline gap-2 text-ink-muted" data-glossary-hit>
            <span class="w-10 shrink-0 text-right tabular-nums text-ink-faint">{{ h.line }}</span>
            <span class="shrink-0 text-st-waiting line-through">{{ h.term }}</span>
            <ArrowRight :size="11" class="shrink-0 text-ink-faint" aria-hidden="true" />
            <span class="min-w-0 truncate text-ink" :title="h.use">{{ h.use }}</span>
          </li>
        </ul>
      </li>
    </ul>
  </section>
</template>
