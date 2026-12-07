import { computed, ref, type Ref } from 'vue'
import type { PtyPreset } from '@ccm/shared'
import { chooseFor, isTemplateAgent, loadDefaults, loadTemplates, newTemplateId, saveDefaults, saveTemplates, TEMPLATE_MAX, type LaunchTemplate, type TemplateAgent } from './launchTemplates'

export type TemplateDraftFields = Omit<LaunchTemplate, 'id' | 'agent'>

export function useLaunchTemplates(preset: Ref<PtyPreset>, enabled: (p: PtyPreset) => boolean) {
  const templates = ref<LaunchTemplate[]>(loadTemplates())
  const defaults = ref(loadDefaults())
  const templateId = ref<string | null>(null)
  const editing = ref<'new' | string | null>(null)

  const templateAgent = computed<TemplateAgent | null>(() => (isTemplateAgent(preset.value) ? preset.value : null))
  const agentTemplates = computed(() => templates.value.filter((x) => x.agent === templateAgent.value))
  const activeTemplate = computed(() => agentTemplates.value.find((x) => x.id === templateId.value) ?? null)

  function applyChoice(dir: string | undefined): void {
    const c = chooseFor(dir, defaults.value, templates.value, preset.value, enabled)
    preset.value = c.agent
    templateId.value = c.template?.id ?? null
  }

  function openEditor(target: 'new' | LaunchTemplate): void {
    if (!templateAgent.value) return
    editing.value = target === 'new' ? 'new' : target.id
  }

  function saveEditor(draft: TemplateDraftFields): void {
    const agent = templateAgent.value
    if (!editing.value || !agent) return
    const id = editing.value === 'new' ? newTemplateId() : editing.value
    const next: LaunchTemplate = { id, agent, ...draft }
    const at = templates.value.findIndex((x) => x.id === id)
    if (at >= 0) templates.value.splice(at, 1, next)
    else if (templates.value.length < TEMPLATE_MAX) templates.value.push(next)
    saveTemplates(templates.value)
    templateId.value = id
    editing.value = null
  }

  function deleteTemplate(): void {
    const id = editing.value
    if (!id || id === 'new') return
    templates.value = templates.value.filter((x) => x.id !== id)
    saveTemplates(templates.value)
    if (templateId.value === id) templateId.value = null
    defaults.value = Object.fromEntries(Object.entries(defaults.value).map(([k, v]) => [k, v.template === id ? { agent: v.agent } : v]))
    saveDefaults(defaults.value)
    editing.value = null
  }

  const pickTemplate = (id: string | null): void => {
    templateId.value = templateId.value === id ? null : id
  }

  return { templates, defaults, templateId, editing, templateAgent, agentTemplates, activeTemplate, applyChoice, openEditor, saveEditor, deleteTemplate, pickTemplate }
}
