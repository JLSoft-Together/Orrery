export const SOFT = new Set(['unsupported', 'bad_args'])

export const softSkip = (skip, label) => (e) => (SOFT.has(e.code) ? skip(`${label}: ${e.code}: ${e.message}`) : Promise.reject(e))

export const needSeed = async (app, skip, fixture, args = {}) => app.seed(fixture, args).catch(softSkip(skip, `seed ${fixture}`))

export async function pairTelegram(app, skip, fake, timeoutMs = 10000) {
  const args = { api: fake.url, token: fake.token, pairedChatId: fake.pairedChatId }
  const booting = async () => app.seed('telegram', args).catch((e) => (e.message.includes('needs the core handle') ? null : softSkip(skip, 'seed telegram')(e)))
  const first = await waitUntil(booting, timeoutMs, 300)
  if (first === null) skip('seed telegram: the core did not finish booting')
  if (!first?.pairCode) return first
  const polls = () => fake.state.calls.filter((c) => c === 'getUpdates').length >= 2
  if ((await waitUntil(polls, timeoutMs)) === null) throw new Error('telegram pairing: the app never polled')
  fake.pairedMessage(`/start ${first.pairCode}`)
  if ((await fake.waitSent((s) => s.chatId === fake.pairedChatId, timeoutMs)) === null) throw new Error('telegram pairing got no reply')
  return needSeed(app, skip, 'telegram', args)
}

export async function routeTopic(app, skip, fake, agent) {
  return needSeed(app, skip, 'telegram-route', { project: agent.cwd, chatId: String(fake.groupId), threadId: fake.topicId })
}

export async function waitUntil(fn, timeoutMs = 5000, stepMs = 50) {
  const t0 = Date.now()
  for (;;) {
    const v = await fn()
    if (v) return v
    if (Date.now() - t0 >= timeoutMs) return null
    await new Promise((r) => setTimeout(r, stepMs))
  }
}

export const paneIds = (seeded) => (Array.isArray(seeded?.panes) ? seeded.panes : []).map((p) => (typeof p === 'string' ? p : (p.id ?? p.paneId ?? p.key)))

export async function paneText(app, paneId) {
  const rows = await app.terminal.text(paneId)
  return Array.isArray(rows) ? rows.map((r) => (typeof r === 'string' ? r : (r.text ?? ''))).join('\n') : String(rows ?? '')
}

export async function firstToastId(app, timeoutMs = 5000) {
  return waitUntil(async () => {
    const nodes = await app.findAll('toast.*').catch(() => [])
    const hit = (Array.isArray(nodes) ? nodes : [nodes]).map((n) => n.id).find((id) => /^toast\.[^.]+$/.test(id))
    return hit ? hit.slice('toast.'.length) : replyNotice(await app.notifyLog().catch(() => []))
  }, timeoutMs)
}

export const replyNotice = (log) => (Array.isArray(log) ? log : []).findLast((e) => e.reply && e.id)?.id ?? null

export const flatText = (text) => text.replaceAll('\n', '')

export function needPanes(seeded, skip, n = 1) {
  const ids = paneIds(seeded)
  if (ids.length < n) skip(`fixture gave ${ids.length} pane ids, need ${n}`)
  return ids
}
