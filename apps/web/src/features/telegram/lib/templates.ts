import { cleanTemplateLabel, cleanTemplateText, TELEGRAM_TEMPLATE_LABEL_MAX, TELEGRAM_TEMPLATE_TEXT_MAX, TELEGRAM_TEMPLATES_MAX, type TelegramTemplate } from '@ccm/shared'

export type TemplateDraftError = 'label' | 'text' | 'full'

const ALPHABET = 'abcdefghijkmnpqrstuvwxyz23456789'
const ID_LEN = 6

export function newTemplateId(taken: readonly TelegramTemplate[], rand: () => number = Math.random): string {
  for (;;) {
    const id = Array.from({ length: ID_LEN }, () => ALPHABET[Math.floor(rand() * ALPHABET.length) % ALPHABET.length]).join('')
    if (!taken.some((t) => t.id === id)) return id
  }
}

export function draftError(label: string, text: string): TemplateDraftError | null {
  const l = cleanTemplateLabel(label)
  const x = cleanTemplateText(text)
  if (!l || [...l].length > TELEGRAM_TEMPLATE_LABEL_MAX) return 'label'
  if (!x || [...x].length > TELEGRAM_TEMPLATE_TEXT_MAX) return 'text'
  return null
}

export function saveTemplate(list: readonly TelegramTemplate[], id: string | null, label: string, text: string, rand?: () => number): TelegramTemplate[] | TemplateDraftError {
  const err = draftError(label, text)
  if (err) return err
  const next = { label: cleanTemplateLabel(label), text: cleanTemplateText(text) }
  if (id && list.some((t) => t.id === id)) return list.map((t) => (t.id === id ? { ...t, ...next } : t))
  if (list.length >= TELEGRAM_TEMPLATES_MAX) return 'full'
  return [...list, { id: newTemplateId(list, rand), ...next }]
}

export const removeTemplate = (list: readonly TelegramTemplate[], id: string): TelegramTemplate[] => list.filter((t) => t.id !== id)

export function moveTemplate(list: readonly TelegramTemplate[], id: string, by: -1 | 1): TelegramTemplate[] {
  const out = [...list]
  const i = out.findIndex((t) => t.id === id)
  const j = i + by
  if (i < 0 || j < 0 || j >= out.length) return out
  ;[out[i], out[j]] = [out[j]!, out[i]!]
  return out
}
