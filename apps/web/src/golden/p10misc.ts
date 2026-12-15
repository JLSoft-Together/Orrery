import { createPinia, setActivePinia } from 'pinia'
import { vi } from 'vitest'
import type { TelegramChat, TelegramTopic } from '@ccm/shared'
import { telegramCreateTopic, telegramDiscover } from '../features/telegram/lib/telegram'
import { useTelegramStore } from '../features/telegram/stores/telegram'
import { isFreshInstall } from '../features/update/lib/changelog'
import { useTipsStore } from '../features/update/stores/tips'
import type { TipAction } from '../features/update/lib/tips'
import { CATALOG } from '@ccm/shared'
import { namesOf, pluginIds } from '../features/extensions/lib/extensions'

const mocked = <T extends (...a: never[]) => unknown>(fn: T) => fn as unknown as { mockResolvedValue: (v: unknown) => void }

export async function pickChatAfterDiscover(chats: TelegramChat[], routes: { chatId: string }[], current: string | null): Promise<string | null> {
  setActivePinia(createPinia())
  const tg = useTelegramStore()
  tg.state = { configured: true, routes } as never
  tg.chatId = current
  mocked(telegramDiscover).mockResolvedValue({ ok: true, chats })
  await tg.discover()
  return tg.chatId
}

export async function createTopicMerge(chats: TelegramChat[], chatId: string, topic: TelegramTopic): Promise<TelegramChat[] | null> {
  setActivePinia(createPinia())
  const tg = useTelegramStore()
  tg.chats = chats
  tg.chatId = chatId
  mocked(telegramCreateTopic).mockResolvedValue({ ok: true, state: { configured: true, routes: [] }, topic })
  await tg.createTopic('/p', topic.name)
  return tg.chats
}

export function isFreshInstallWith(keys: string[]): boolean {
  localStorage.clear()
  for (const k of keys) localStorage.setItem(k, '1')
  const out = isFreshInstall()
  localStorage.clear()
  return out
}

export interface TipsStep {
  op: 'mouse' | 'key' | 'dismiss' | 'setOff'
  action?: TipAction
  at?: number
  off?: boolean
}

export function tipsScenario(input: { raw: string | null; steps: TipsStep[] }): unknown[] {
  localStorage.clear()
  if (input.raw !== null) localStorage.setItem('ccm.tips', input.raw)
  setActivePinia(createPinia())
  const tips = useTipsStore()
  const out: unknown[] = []
  for (const step of input.steps) {
    if (step.op === 'mouse') {
      vi.setSystemTime(step.at ?? 0)
      tips.mouse(step.action!)
    } else if (step.op === 'key') tips.key(step.action!)
    else if (step.op === 'dismiss') tips.dismiss()
    else tips.setOff(step.off === true)
    out.push(JSON.parse(JSON.stringify({ state: tips.state, current: tips.current })))
  }
  localStorage.clear()
  return out
}

export const catalogClaims = (): { servers: string[]; plugins: string[] } => ({
  servers: [...new Set(CATALOG.filter((e) => e.kind === 'mcp').flatMap(namesOf).map((s) => s.toLowerCase()))].sort(),
  plugins: [...new Set(CATALOG.flatMap(pluginIds))].sort(),
})
