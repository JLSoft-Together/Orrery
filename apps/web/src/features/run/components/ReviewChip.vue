<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { CircleCheck, CircleDashed, CircleX, Clock, Hand, Tag, TriangleAlert, Upload } from 'lucide-vue-next'
import { REVIEW_STATUSES, type ReviewStatus } from '@ccm/shared'
import AppSelect from '../../../core/components/AppSelect.vue'
import { daysSince, ensureReviews, hasReview, isOverdue, REMIND_DAYS, reviewCache, reviewOf, reviewTone, tagName, updateReview } from '../lib/reviewStatus'

const props = defineProps<{ root: string; app: string; version: string }>()
const { t } = useI18n()
const ICON = { uploaded: Upload, inReview: Clock, approved: CircleCheck, rejected: CircleX }

onMounted(() => void ensureReviews(props.root))

const now = Date.now()
const item = computed(() => reviewOf(reviewCache[props.root] ?? [], props.app, props.version))
const days = computed(() => (item.value ? daysSince(item.value.since, now) : 0))
const overdue = computed(() => isOverdue(item.value, now))
const tag = computed(() => (item.value?.status === 'approved' ? tagName(props.version) : ''))
const NONE = '__none'
const options = computed(() => [{ value: NONE, label: t('releaseTools.review.none') }, ...REVIEW_STATUSES.map((s) => ({ value: s as string, label: t(`releaseTools.review.status.${s}`) }))])
const model = computed({
  get: () => item.value?.status ?? NONE,
  set: (v: string) => void updateReview(props.root, props.app, props.version, v === NONE ? null : (v as ReviewStatus)),
})
</script>

<template>
  <span v-if="hasReview && version" class="inline-flex min-w-0 flex-wrap items-center gap-1.5 text-2xs" data-review-chip :data-status="item?.status ?? 'none'">
    <span v-if="item" class="ccm-chip inline-flex items-center gap-1 font-medium" :class="reviewTone(item.status)" :title="t('releaseTools.review.manualHint')">
      <component :is="ICON[item.status]" :size="12" aria-hidden="true" />
      {{ t(`releaseTools.review.status.${item.status}`) }}
      <span v-if="item.status !== 'approved'" class="text-ink-muted">{{ t('releaseTools.review.days', { n: days }, days) }}</span>
    </span>
    <span v-else class="inline-flex items-center gap-1 text-ink-faint"><CircleDashed :size="12" aria-hidden="true" />{{ t('releaseTools.review.none') }}</span>
    <span class="inline-flex items-center gap-0.5 text-ink-faint" :title="t('releaseTools.review.manualHint')" data-review-manual><Hand :size="11" aria-hidden="true" />{{ t('releaseTools.review.manual') }}</span>
    <span v-if="overdue" class="inline-flex items-center gap-1 text-warning" role="status" data-review-overdue><TriangleAlert :size="12" aria-hidden="true" />{{ t('releaseTools.review.overdue', { n: REMIND_DAYS }) }}</span>
    <span v-if="tag" class="inline-flex items-center gap-1 text-st-done" :title="t('releaseTools.review.tagHint')" data-review-tag><Tag :size="12" aria-hidden="true" />{{ t('releaseTools.review.tag', { tag }) }}</span>
    <AppSelect v-model="model" :options="options" :label="t('releaseTools.review.set')" size="sm" data-review-set />
  </span>
</template>
