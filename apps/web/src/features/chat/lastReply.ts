import { bridgeCall, hasChatView, type ChatCall, type ChatTarget } from './feed'
import { parseChatPage } from './model'

export async function fetchLastReply(target: ChatTarget | null, call: ChatCall = bridgeCall): Promise<string | null> {
  if (!target || (call === bridgeCall && !hasChatView)) return null
  try {
    const raw = await call({ op: 'page', key: target.key, agent: target.agent, session: target.session, cwd: target.cwd })
    const page = parseChatPage(raw)
    call({ op: 'unwatch', key: target.key }).catch(() => undefined)
    if (!page) return null
    let best: { seq: number; text: string } | null = null
    for (const it of page.items) {
      if (it.k !== 'ai' || !it.text.trim()) continue
      if (!best || it.seq >= best.seq) best = { seq: it.seq, text: it.text }
    }
    return best?.text ?? null
  } catch {
    return null
  }
}
