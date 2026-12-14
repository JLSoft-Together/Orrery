<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { ImageOff } from 'lucide-vue-next'
import { qa } from '../lib/qaLab'

const props = defineProps<{ root: string; path: string | null | undefined; label: string }>()
const { t } = useI18n()
const el = ref<HTMLElement | null>(null)
const src = ref<string | null>(null)
const state = ref<'idle' | 'loading' | 'ok' | 'error'>('idle')
let io: IntersectionObserver | null = null

async function load(): Promise<void> {
  if (!props.path || state.value === 'loading') return
  state.value = 'loading'
  const r = await qa.scnImage(props.root, props.path)
  if (r.ok) {
    src.value = r.png
    state.value = 'ok'
  } else state.value = 'error'
}

onMounted(() => {
  if (!el.value || typeof IntersectionObserver === 'undefined') return void load()
  io = new IntersectionObserver((entries) => {
    if (entries.some((e) => e.isIntersecting)) {
      io?.disconnect()
      void load()
    }
  })
  io.observe(el.value)
})
watch(() => props.path, () => {
  src.value = null
  state.value = 'idle'
  void load()
})
onBeforeUnmount(() => io?.disconnect())
</script>

<template>
  <figure ref="el" class="flex min-w-0 flex-col gap-1" data-qa-shot>
    <div class="flex aspect-[9/16] w-full items-center justify-center overflow-hidden rounded-inner border border-line bg-fill">
      <img v-if="src" :src="src" :alt="label" class="size-full object-contain" />
      <div v-else-if="state === 'loading' || state === 'idle'" class="ccm-shimmer size-full" aria-hidden="true" />
      <span v-else class="inline-flex items-center gap-1 text-2xs text-ink-faint"><ImageOff :size="12" aria-hidden="true" />{{ t('qaLab.scn.noImage') }}</span>
    </div>
    <figcaption class="truncate text-2xs text-ink-muted" :title="path ?? ''">{{ label }}</figcaption>
  </figure>
</template>
