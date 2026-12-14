import { bridgeCall, type ChatCall, type ChatTarget } from './feed'
import { parseChatPage, type ChatItem } from './model'

export const TURN_AT_PAGES = 8
const PAGE_LIMIT = 60

export function pickTurn(items: readonly ChatItem[], atMs: number): number | null {
  let best: ChatItem | null = null
  for (const item of items) {
    if (item.k !== 'me' || item.at === undefined || item.at > atMs) continue
    if (!best || item.at > (best.at ?? 0) || (item.at === best.at && item.seq > best.seq)) best = item
  }
  return best ? best.seq : null
}

export async function findTurnAt(target: ChatTarget, atMs: number, call: ChatCall = bridgeCall, maxPages = TURN_AT_PAGES): Promise<number | null> {
  if (!target.session || !Number.isFinite(atMs)) return null
  const key = `tl:${target.key}`
  const base = { key, agent: target.agent, session: target.session, cwd: target.cwd }
  let before: number | undefined
  try {
    for (let n = 0; n < maxPages; n++) {
      const page = parseChatPage(await call({ op: 'page', ...base, limit: PAGE_LIMIT, ...(before === undefined ? {} : { before }) }))
      if (!page) return null
      const hit = pickTurn(page.items, atMs)
      if (hit !== null) return hit
      if (page.older === null || page.older === before) return null
      before = page.older
    }
    return null
  } catch {
    return null
  } finally {
    await Promise.resolve(call({ op: 'unwatch', key })).catch(() => undefined)
  }
}
