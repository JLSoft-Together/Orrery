<script setup lang="ts">
import { computed, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleCheck, CircleHelp, CircleX, LoaderCircle, PackageSearch, SkipForward, TriangleAlert } from 'lucide-vue-next'
import type { BuildStatus, RunSession } from '@ccm/shared'
import { checking, hasBuildCheck, openBuildCheck, results, runBuildCheck, skipBuildCheck, statusTone } from '../lib/buildCheck'
import { apkPathOf } from '../lib/runApk'

const props = defineProps<{ session: RunSession | null; root: string }>()
const { t } = useI18n()
const path = computed(() => apkPathOf(props.session))
const result = computed(() => (path.value ? results.value[path.value] : undefined))
const busy = computed(() => !!path.value && !!checking.value[path.value])
const status = computed<BuildStatus | null>(() => (result.value?.ok ? result.value.entry.status : null))
const blocked = computed(() => !!result.value?.ok && result.value.blocked)
const skipped = computed(() => !!result.value?.ok && result.value.skipped)
const ICON = { ok: CircleCheck, warn: TriangleAlert, fail: CircleX, unknown: CircleHelp }

watch(
  path,
  (p) => {
    if (p && hasBuildCheck) void runBuildCheck(props.root, p)
  },
  { immediate: true },
)

function open(): void {
  openBuildCheck(props.root, path.value)
}
</script>

<template>
  <div v-if="hasBuildCheck" class="flex shrink-0 items-center gap-1.5" data-run-build-check>
    <button
      type="button"
      class="ccm-btn-plain shrink-0"
      :class="status ? statusTone(status) : ''"
      :title="t('buildCheck.buttonTitle')"
      :aria-label="busy ? t('buildCheck.chip.checking') : status ? t(`buildCheck.chip.${status}`) : t('buildCheck.button')"
      data-build-check-open
      @click="open"
    >
      <LoaderCircle v-if="busy" :size="13" class="ccm-spin" aria-hidden="true" />
      <component :is="ICON[status]" v-else-if="status" :size="13" aria-hidden="true" />
      <PackageSearch v-else :size="13" aria-hidden="true" />
      <span class="hidden text-xs @2xl:inline" :data-build-check-status="status ?? 'none'">{{ busy ? t('buildCheck.chip.checking') : status ? t(`buildCheck.chip.${status}`) : t('buildCheck.button') }}</span>
    </button>
    <button v-if="blocked" type="button" class="ccm-btn-plain shrink-0" :title="t('buildCheck.skipTitle')" :aria-label="t('buildCheck.skip')" data-build-check-skip @click="skipBuildCheck(root, path!)">
      <SkipForward :size="13" aria-hidden="true" />
      <span class="hidden text-xs @3xl:inline">{{ t('buildCheck.skip') }}</span>
    </button>
    <span v-else-if="skipped" class="hidden text-2xs text-ink-faint @3xl:inline" data-build-check-skipped>{{ t('buildCheck.skipped') }}</span>
  </div>
</template>
