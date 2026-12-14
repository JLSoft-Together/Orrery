<script setup lang="ts">
import { ref, useId } from 'vue'
import { ChevronDown, Settings2 } from 'lucide-vue-next'
import { readAdvanced, writeAdvanced } from '../lib/advancedState'

defineOptions({ inheritAttrs: false })
const props = defineProps<{ page: string; title: string; hint?: string }>()

const bodyId = `adv-${props.page}-${useId()}`
const open = ref(readAdvanced(props.page))

function toggle(): void {
  open.value = !open.value
  writeAdvanced(props.page, open.value)
}
</script>

<template>
  <div class="mt-4" data-setting-advanced :data-advanced-page="page">
    <button
      v-bind="$attrs"
      type="button"
      class="ccm-group flex w-full items-center gap-2.5 px-3 py-2.5 text-left outline-none ccm-focus"
      :aria-expanded="open"
      :aria-controls="bodyId"
      @click="toggle"
    >
      <Settings2 :size="15" class="shrink-0 text-ink-muted" aria-hidden="true" />
      <span class="min-w-0 flex-1 text-sm font-semibold">{{ title }}</span>
      <span v-if="hint" class="hidden min-w-0 truncate text-xs text-ink-muted sm:block">{{ hint }}</span>
      <ChevronDown :size="15" class="shrink-0 text-ink-muted transition-transform duration-(--ccm-dur-base)" :class="open ? 'rotate-180' : ''" aria-hidden="true" />
    </button>
    <Transition name="ccm-fade">
      <div v-show="open" :id="bodyId" class="mt-4" data-advanced-body>
        <slot />
      </div>
    </Transition>
  </div>
</template>
