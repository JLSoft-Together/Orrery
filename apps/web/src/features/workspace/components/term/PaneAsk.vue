<script setup lang="ts">
import { BellRing } from 'lucide-vue-next'

defineProps<{ text: string }>()
</script>

<template>
  <p class="flex min-w-0 items-center gap-1.5 px-2 text-xs font-medium text-st-waiting" :title="text" role="status" data-pane-ask>
    <BellRing :size="12" class="shrink-0" aria-hidden="true" />
    <span class="min-w-0 truncate">{{ text }}</span>
  </p>
</template>
