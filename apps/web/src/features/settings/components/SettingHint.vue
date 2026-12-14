<script setup lang="ts">
import InfoHint from '../../../core/components/InfoHint.vue'

defineProps<{ text: string; info?: string; what?: string }>()
</script>

<template>
  <p class="flex min-w-0 items-start gap-1">
    <span class="min-w-0">{{ text }}</span>
    <InfoHint v-if="info" :text="info" :what="what ?? text" />
  </p>
</template>
