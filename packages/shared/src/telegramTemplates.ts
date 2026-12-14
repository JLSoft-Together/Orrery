export const TELEGRAM_TEMPLATES_MAX = 8
export const TELEGRAM_TEMPLATE_LABEL_MAX = 24
export const TELEGRAM_TEMPLATE_TEXT_MAX = 200
export const TELEGRAM_TEMPLATE_ID_MAX = 8

export interface TelegramTemplate {
  id: string
  label: string
  text: string
}

const CTL = /[\u0000-\u001f\u007f-\u009f​-‏‪-‮⁦-⁩]/g
const CTL_KEEP_NL = /[\u0000-\u0009\u000b-\u001f\u007f-\u009f​-‏‪-‮⁦-⁩]/g

export const cleanTemplateLabel = (s: string): string => s.replace(CTL, ' ').replace(/\s+/g, ' ').trim()
export const cleanTemplateText = (s: string): string => s.replace(/\r\n?/g, '\n').replace(CTL_KEEP_NL, '').trim()
const chars = (s: string): number => [...s].length

function one(raw: unknown): TelegramTemplate | null {
  if (!raw || typeof raw !== 'object') return null
  const r = raw as Record<string, unknown>
  if (typeof r.id !== 'string' || !/^[A-Za-z0-9]+$/.test(r.id) || r.id.length > TELEGRAM_TEMPLATE_ID_MAX) return null
  if (typeof r.label !== 'string' || typeof r.text !== 'string') return null
  const label = cleanTemplateLabel(r.label)
  const text = cleanTemplateText(r.text)
  if (!label || !text || chars(label) > TELEGRAM_TEMPLATE_LABEL_MAX || chars(text) > TELEGRAM_TEMPLATE_TEXT_MAX) return null
  return { id: r.id, label, text }
}

export function readTelegramTemplates(raw: unknown): TelegramTemplate[] {
  if (!Array.isArray(raw)) return []
  const out: TelegramTemplate[] = []
  for (const t of raw.map(one)) if (t && out.length < TELEGRAM_TEMPLATES_MAX && !out.some((o) => o.id === t.id)) out.push(t)
  return out
}

export function parseTelegramTemplates(raw: unknown): TelegramTemplate[] | null {
  if (!Array.isArray(raw) || raw.length > TELEGRAM_TEMPLATES_MAX) return null
  const list = readTelegramTemplates(raw)
  return list.length === raw.length ? list : null
}
