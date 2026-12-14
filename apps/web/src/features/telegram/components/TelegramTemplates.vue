<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { ArrowDown, ArrowUp, MessageSquareReply, Pencil, Plus, Trash2, TriangleAlert } from 'lucide-vue-next'
import { TELEGRAM_TEMPLATE_LABEL_MAX, TELEGRAM_TEMPLATE_TEXT_MAX, TELEGRAM_TEMPLATES_MAX, type TelegramTemplate } from '@ccm/shared'
import { useTelegramStore } from '../stores/telegram'
import { useTelegramPanel } from '../composables/useTelegramPanel'
import { draftError, moveTemplate, removeTemplate, saveTemplate, type TemplateDraftError } from '../lib/templates'

const { t } = useI18n()
const tg = useTelegramStore()
const { patch } = useTelegramPanel()
const list = computed<TelegramTemplate[]>(() => tg.state?.templates ?? [])
const full = computed(() => list.value.length >= TELEGRAM_TEMPLATES_MAX)
const editing = ref<string | null>(null)
const open = ref(false)
const label = ref('')
const text = ref('')
const error = ref<TemplateDraftError | null>(null)
const textLeft = computed(() => TELEGRAM_TEMPLATE_TEXT_MAX - [...text.value].length)

function start(item?: TelegramTemplate): void {
  editing.value = item?.id ?? null
  label.value = item?.label ?? ''
  text.value = item?.text ?? ''
  error.value = null
  open.value = true
}

function cancel(): void {
  open.value = false
  editing.value = null
}

async function save(): Promise<void> {
  const next = saveTemplate(list.value, editing.value, label.value, text.value)
  if (typeof next === 'string') {
    error.value = next
    return
  }
  await patch({ templates: next })
  cancel()
}

const set = (next: TelegramTemplate[]): Promise<void> => patch({ templates: next })
const live = computed(() => (open.value ? draftError(label.value, text.value) : null))
</script>

<template>
  <div v-if="tg.state" class="mt-4" data-telegram-templates data-setting-row="tgTemplates">
    <h4 class="mb-1.5 px-3 text-2xs font-semibold text-ink-muted">{{ t('tgTemplates.title') }}</h4>
    <div class="ccm-group flex flex-col gap-2 px-3 py-2">
      <div class="flex items-center gap-2">
        <MessageSquareReply :size="15" class="shrink-0 text-ink-muted" aria-hidden="true" />
        <p class="min-w-0 flex-1 text-2xs leading-relaxed text-ink-muted">{{ t('tgTemplates.hint') }}</p>
        <span class="shrink-0 text-2xs text-ink-faint tabular-nums">{{ t('tgTemplates.count', { n: list.length, max: TELEGRAM_TEMPLATES_MAX }) }}</span>
      </div>
      <TransitionGroup v-if="list.length" tag="ul" name="ccm-list" class="flex flex-col divide-y divide-line rounded-inner bg-fill" data-telegram-template-list>
        <li v-for="(item, i) in list" :key="item.id" class="flex items-center gap-1.5 px-2 py-1.5" :data-telegram-template="item.id">
          <div class="min-w-0 flex-1">
            <p class="truncate text-xs font-medium" :title="item.label">{{ item.label }}</p>
            <p class="truncate text-2xs text-ink-faint" :title="item.text">{{ item.text }}</p>
          </div>
          <button type="button" class="ccm-btn-plain shrink-0" :disabled="i === 0" :aria-label="t('tgTemplates.up', { name: item.label })" :title="t('tgTemplates.up', { name: item.label })" @click="set(moveTemplate(list, item.id, -1))">
            <ArrowUp :size="13" aria-hidden="true" />
          </button>
          <button type="button" class="ccm-btn-plain shrink-0" :disabled="i === list.length - 1" :aria-label="t('tgTemplates.down', { name: item.label })" :title="t('tgTemplates.down', { name: item.label })" @click="set(moveTemplate(list, item.id, 1))">
            <ArrowDown :size="13" aria-hidden="true" />
          </button>
          <button type="button" class="ccm-btn-plain shrink-0" :aria-label="t('tgTemplates.edit', { name: item.label })" :title="t('tgTemplates.edit', { name: item.label })" data-telegram-template-edit @click="start(item)">
            <Pencil :size="13" aria-hidden="true" />
          </button>
          <button type="button" class="ccm-btn-plain shrink-0 text-st-error" :aria-label="t('tgTemplates.remove', { name: item.label })" :title="t('tgTemplates.remove', { name: item.label })" data-telegram-template-remove @click="set(removeTemplate(list, item.id))">
            <Trash2 :size="13" aria-hidden="true" />
          </button>
        </li>
      </TransitionGroup>
      <p v-else-if="!open" class="text-2xs text-ink-faint">{{ t('tgTemplates.empty') }}</p>
      <form v-if="open" class="flex flex-col gap-1.5" data-telegram-template-form @submit.prevent="save">
        <label class="flex flex-col gap-0.5 text-2xs text-ink-muted">
          {{ t('tgTemplates.label') }}
          <input v-model="label" class="ccm-field text-xs" :maxlength="TELEGRAM_TEMPLATE_LABEL_MAX" :placeholder="t('tgTemplates.labelHolder')" data-telegram-template-label />
        </label>
        <label class="flex flex-col gap-0.5 text-2xs text-ink-muted">
          {{ t('tgTemplates.text') }}
          <textarea v-model="text" rows="3" class="ccm-field resize-none text-xs" :maxlength="TELEGRAM_TEMPLATE_TEXT_MAX" :placeholder="t('tgTemplates.textHolder')" data-telegram-template-text />
        </label>
        <div class="flex items-center gap-2">
          <span class="min-w-0 flex-1 text-2xs text-ink-faint tabular-nums" aria-live="polite">{{ t('tgTemplates.left', { n: textLeft }) }}</span>
          <button type="button" class="ccm-btn text-xs" @click="cancel">{{ t('tgTemplates.cancel') }}</button>
          <button type="submit" class="ccm-btn text-xs" :disabled="!!live" data-telegram-template-save>{{ t('tgTemplates.save') }}</button>
        </div>
        <p v-if="error" class="flex items-center gap-1.5 text-2xs text-st-error" role="alert">
          <TriangleAlert :size="12" class="shrink-0" aria-hidden="true" />{{ t(`tgTemplates.error.${error}`, { max: TELEGRAM_TEMPLATES_MAX }) }}
        </p>
      </form>
      <button v-else type="button" class="ccm-btn self-start text-xs" :disabled="full" data-telegram-template-add @click="start()">
        <Plus :size="13" aria-hidden="true" />{{ full ? t('tgTemplates.error.full', { max: TELEGRAM_TEMPLATES_MAX }) : t('tgTemplates.add') }}
      </button>
      <p class="text-2xs leading-relaxed text-ink-faint">{{ t('tgTemplates.rule') }}</p>
    </div>
  </div>
</template>
