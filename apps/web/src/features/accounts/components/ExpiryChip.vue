<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { Clock } from 'lucide-vue-next'
import type { LoginExpiry } from '../lib/loginExpiry'

const props = defineProps<{ expiry: LoginExpiry }>()
const { t } = useI18n()
const text = computed(() => t(props.expiry.unit === 'h' ? 'accountsExpiry.inHours' : 'accountsExpiry.inMinutes', { n: props.expiry.value }))
</script>

<template>
  <span class="inline-flex max-w-full items-center gap-1 rounded-inner bg-warning-soft px-1.5 py-0.5 text-2xs font-medium text-warning" data-account-expiry>
    <Clock :size="11" aria-hidden="true" />
    {{ text }}
  </span>
</template>
