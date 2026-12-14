<script setup lang="ts">
import { ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { History } from 'lucide-vue-next'
import { dayMonth, noteErrorSeen, shownHit, type ErrorSeenHit, type ErrorSeenKind } from '../lib/errorSeen'

const props = defineProps<{ project: string; kind: ErrorSeenKind; text: string; id: string }>()

const { t } = useI18n()
const hit = ref<(ErrorSeenHit & { prev: number }) | null>(null)

watch(
  () => [props.project, props.kind, props.id, props.text] as const,
  async ([project, kind, id, text]) => {
    hit.value = null
    const got = await noteErrorSeen({ project, kind, id, text })
    if (id === props.id && shownHit(got)) hit.value = got
  },
  { immediate: true },
)
</script>

<template>
  <span v-if="hit" class="inline-flex min-w-0 shrink-0 items-center gap-1 text-2xs font-medium text-warning" :title="t('errorSeen.title')" role="status" data-error-seen>
    <History :size="12" class="shrink-0" aria-hidden="true" />
    <span class="truncate tabular-nums">{{ t('errorSeen.label', { n: hit.count, day: dayMonth(hit.prev) }) }}</span>
  </span>
</template>
