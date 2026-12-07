<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Check, GitCommitHorizontal, Info, LoaderCircle, TriangleAlert, Upload } from 'lucide-vue-next'
import { useSettingsStore } from '../../../core/stores/settings'
import SecretGuardDialog from '../../secretGuard/SecretGuardDialog.vue'
import { useTurnCommit } from '../composables/useTurnCommit'

const props = defineProps<{ root: string; paths: string[]; suggestion: string | null; summaryState: 'loading' | 'found' | 'none' }>()
const { t } = useI18n()
const settings = useSettingsStore()

const message = ref('')
const touched = ref(false)
watch(
  () => props.suggestion,
  (s) => {
    if (!touched.value && s) message.value = s
  },
  { immediate: true },
)

const c = useTurnCommit({ root: () => props.root, paths: () => props.paths, scan: () => settings.secretGuard, message })
const noticeText = computed(() => (c.notice.value ? t(c.notice.value.key, c.notice.value.params ?? {}) : ''))
const guardText = computed(() => (c.guardNote.value ? t(c.guardNote.value.key, { path: c.guardNote.value.path }) : null))
const noSummary = computed(() => props.summaryState === 'none' && !touched.value && !message.value)
</script>

<template>
  <section class="flex shrink-0 flex-col gap-1.5 border-t border-line px-3 py-2" :aria-label="t('v117commit.title')" data-turn-commit>
    <label class="flex flex-col gap-1 text-2xs text-ink-muted">
      {{ summaryState === 'found' ? t('v117commit.labelFromSummary') : t('v117commit.label') }}
      <input
        v-model="message"
        type="text"
        spellcheck="true"
        class="h-7 w-full rounded-inner border border-line bg-control px-2 text-xs text-ink outline-none placeholder:text-ink-faint focus-visible:ring-2 focus-visible:ring-focus"
        :placeholder="summaryState === 'loading' ? t('v117commit.loading') : t('v117commit.placeholder')"
        :disabled="c.busy.value || c.committed.value"
        data-turn-commit-message
        @input="touched = true"
        @keydown.enter.prevent="c.submit(false)"
      />
    </label>
    <p v-if="noSummary" class="flex items-start gap-1.5 rounded-inner bg-fill px-2 py-1 text-2xs text-ink-muted" data-turn-commit-nosummary>
      <TriangleAlert :size="12" class="mt-px shrink-0 text-warning" aria-hidden="true" />
      <span>{{ t('v117commit.noSummary') }}</span>
    </p>
    <p v-if="c.notice.value" class="flex items-start gap-1 text-2xs" :class="c.notice.value.ok ? 'text-ink-muted' : 'text-st-error'" role="status" data-turn-commit-notice>
      <Check v-if="c.notice.value.ok" :size="12" class="mt-px shrink-0 text-success" aria-hidden="true" />
      <Info v-else :size="12" class="mt-px shrink-0" aria-hidden="true" />
      <span class="min-w-0 flex-1 break-words">{{ noticeText }}</span>
    </p>
    <div class="flex items-center justify-end gap-1.5">
      <LoaderCircle v-if="c.busy.value" :size="13" class="ccm-spin text-ink-faint" aria-hidden="true" />
      <button type="button" class="ccm-btn h-7 gap-1 text-xs" :disabled="!c.canCommit.value" data-turn-commit-submit @click="c.submit(false)">
        <GitCommitHorizontal :size="13" aria-hidden="true" />{{ t('v117commit.commit') }}
      </button>
      <button type="button" class="ccm-btn ccm-btn-primary h-7 gap-1 text-xs" :disabled="c.busy.value || (!c.committed.value && !c.canCommit.value)" data-turn-commit-push @click="c.submit(true)">
        <Upload :size="13" aria-hidden="true" />{{ c.committed.value ? t('v117commit.pushOnly') : t('v117commit.commitPush') }}
      </button>
    </div>
    <SecretGuardDialog :block="c.block.value" :mode="c.blockMode.value" :unstaging="c.unstaging.value" :note="guardText" @unstage="c.unstage" @proceed="c.proceed(false)" @cancel="c.block.value = null" />
  </section>
</template>
