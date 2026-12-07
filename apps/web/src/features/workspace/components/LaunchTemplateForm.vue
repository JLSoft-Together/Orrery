<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { EFFORTS, isModelId, NAME_MAX, PERMISSIONS, PROMPT_MAX, type LaunchTemplate, type TemplateAgent } from '../lib/launchTemplates'

export type TemplateDraft = Omit<LaunchTemplate, 'id' | 'agent'>

const props = defineProps<{ agent: TemplateAgent; initial: LaunchTemplate | null }>()
const emit = defineEmits<{ save: [draft: TemplateDraft]; cancel: []; remove: [] }>()

const { t } = useI18n()
const nameInput = ref<HTMLInputElement | null>(null)
const form = reactive({
  name: props.initial?.name ?? '',
  model: props.initial?.model ?? '',
  permissionMode: props.initial?.permissionMode ?? '',
  effort: props.initial?.effort ?? '',
  prompt: props.initial?.prompt ?? '',
})
const modelBad = computed(() => !!form.model.trim() && !isModelId(form.model.trim()))
const valid = computed(() => !!form.name.trim() && !modelBad.value)

function save(): void {
  if (!valid.value) return
  emit('save', {
    name: form.name.trim().slice(0, NAME_MAX),
    ...(form.model.trim() ? { model: form.model.trim() } : {}),
    ...(form.permissionMode ? { permissionMode: form.permissionMode } : {}),
    ...(form.effort ? { effort: form.effort } : {}),
    ...(form.prompt.trim() ? { prompt: form.prompt.slice(0, PROMPT_MAX) } : {}),
  })
}

onMounted(() => nameInput.value?.focus())
</script>

<template>
  <form class="flex flex-col gap-1.5 rounded-card border border-line p-2" data-launch-tpl-form @submit.prevent="save" @keydown.enter.stop>
    <label class="flex flex-col gap-0.5 text-2xs text-ink-faint">
      {{ t('launchTpl.name') }}
      <input ref="nameInput" v-model="form.name" data-launch-tpl-name type="text" :maxlength="NAME_MAX" class="ccm-field h-7 text-xs" />
    </label>
    <label class="flex flex-col gap-0.5 text-2xs text-ink-faint">
      {{ t('launchTpl.model') }}
      <input v-model="form.model" data-launch-tpl-model type="text" maxlength="64" :placeholder="t('launchTpl.modelHint')" class="ccm-field h-7 text-xs" :aria-invalid="modelBad" />
      <span v-if="modelBad" class="text-warning" role="status">{{ t('launchTpl.modelBad') }}</span>
    </label>
    <div class="grid grid-cols-[repeat(auto-fit,minmax(120px,1fr))] gap-1.5">
      <label class="flex min-w-0 flex-col gap-0.5 text-2xs text-ink-faint">
        {{ t(agent === 'codex' ? 'launchTpl.sandbox' : 'launchTpl.permission') }}
        <select v-model="form.permissionMode" data-launch-tpl-permission class="ccm-field h-7 text-xs">
          <option value="">{{ t('launchTpl.keep') }}</option>
          <option v-for="p in PERMISSIONS[agent]" :key="p" :value="p">{{ p }}</option>
        </select>
      </label>
      <label v-if="EFFORTS[agent].length" class="flex min-w-0 flex-col gap-0.5 text-2xs text-ink-faint">
        {{ t('launchTpl.effort') }}
        <select v-model="form.effort" data-launch-tpl-effort class="ccm-field h-7 text-xs">
          <option value="">{{ t('launchTpl.keep') }}</option>
          <option v-for="p in EFFORTS[agent]" :key="p" :value="p">{{ p }}</option>
        </select>
      </label>
    </div>
    <label class="flex flex-col gap-0.5 text-2xs text-ink-faint">
      {{ t('launchTpl.prompt') }}
      <textarea v-model="form.prompt" data-launch-tpl-prompt rows="2" :maxlength="PROMPT_MAX" class="ccm-field min-h-12 resize-none py-1 text-xs"></textarea>
      <span>{{ t('launchTpl.promptNote') }}</span>
    </label>
    <div class="flex flex-wrap items-center gap-1.5">
      <button type="submit" class="ccm-btn-primary h-7 text-xs" data-launch-tpl-save :disabled="!valid">{{ t('launchTpl.save') }}</button>
      <button type="button" class="ccm-btn-plain h-7 text-xs" @click="emit('cancel')">{{ t('launchTpl.cancel') }}</button>
      <button v-if="initial" type="button" class="ccm-btn-plain ml-auto h-7 text-xs text-danger" data-launch-tpl-delete @click="emit('remove')">{{ t('launchTpl.delete') }}</button>
    </div>
  </form>
</template>
