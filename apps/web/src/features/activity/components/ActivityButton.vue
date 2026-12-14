<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { Activity } from 'lucide-vue-next'
import { useActivityFeedStore } from '../stores/feed'

const { t } = useI18n()
const feed = useActivityFeedStore()
const waiting = computed(() => feed.counts.waiting)
</script>

<template>
  <button
    type="button"
    class="ccm-press inline-flex h-full min-w-0 cursor-pointer items-center gap-1 rounded-inner px-1.5 transition-colors duration-(--ccm-dur-fast) hover:bg-fill focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-accent"
    :aria-label="t('actFeed.open')"
    :title="t('actFeed.open')"
    aria-haspopup="dialog"
    :aria-expanded="feed.open"
    data-activity-button
    @click="feed.show('all')"
  >
    <Activity :size="12" class="shrink-0" aria-hidden="true" />
    <span class="truncate">{{ t('actFeed.title') }}</span>
  </button>
</template>
