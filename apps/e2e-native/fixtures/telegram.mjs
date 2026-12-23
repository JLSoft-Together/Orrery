import { createServer } from 'node:http'

export const PAIRED = { id: 1001, is_bot: false, first_name: 'Owner', username: 'owner_fake' }
export const STRANGER = { id: 2002, is_bot: false, first_name: 'Stranger', username: 'stranger_fake' }
export const GROUP = { id: -1001234567, type: 'supergroup', title: 'Orrery e2e' }
export const TOPIC = 5
export const BOT = { id: 9009, is_bot: true, first_name: 'OrreryFake', username: 'orrery_fake_bot' }

const readBody = (req) =>
  new Promise((resolve) => {
    const chunks = []
    req.on('data', (c) => chunks.push(c))
    req.on('end', () => {
      const raw = Buffer.concat(chunks).toString('utf8')
      if (!raw) return resolve({})
      try {
        resolve(JSON.parse(raw))
      } catch {
        resolve(Object.fromEntries(new URLSearchParams(raw)))
      }
    })
  })

export async function startFakeTelegram({ token = '900900:e2eFakeBotTokenOnlyForLoopbackUse', pairedChatId = PAIRED.id, longPollMs = 300 } = {}) {
  const state = { updates: [], nextUpdate: 1, nextMessage: 1, sent: [], answered: [], edited: [], calls: [], waiters: new Set() }

  const push = (update) => {
    const u = { update_id: state.nextUpdate++, ...update }
    state.updates.push(u)
    for (const w of [...state.waiters]) w()
    return u
  }

  const message = (from, text) => ({
    message_id: state.nextMessage++,
    from,
    chat: { id: from.id, type: 'private', first_name: from.first_name },
    date: Math.floor(Date.now() / 1000),
    text,
    ...(text.includes(`@${BOT.username}`) ? { entities: [{ type: 'mention', offset: text.indexOf(`@${BOT.username}`), length: BOT.username.length + 1 }] } : {}),
  })

  const handlers = {
    getMe: () => BOT,
    getUpdates: async (p) => {
      const offset = Number(p.offset || 0)
      const pick = () => state.updates.filter((u) => u.update_id >= offset)
      if (offset) state.updates = pick()
      if (pick().length) return pick()
      await new Promise((resolve) => {
        const done = () => {
          clearTimeout(timer)
          state.waiters.delete(done)
          resolve()
        }
        const timer = setTimeout(done, Math.min(Number(p.timeout || 0) * 1000 || longPollMs, longPollMs))
        state.waiters.add(done)
      })
      return pick()
    },
    sendMessage: (p) => {
      const m = { message_id: state.nextMessage++, chat: { id: Number(p.chat_id), type: 'private' }, date: Math.floor(Date.now() / 1000), text: p.text }
      const buttons = p.reply_markup?.inline_keyboard?.flat() ?? []
      state.sent.push({ chatId: Number(p.chat_id), text: p.text, buttons, messageId: m.message_id })
      return m
    },
    sendDocument: (p) => {
      const m = { message_id: state.nextMessage++, chat: { id: Number(p.chat_id), type: 'private' }, date: Math.floor(Date.now() / 1000) }
      state.sent.push({ chatId: Number(p.chat_id), text: p.caption ?? '', buttons: [], document: true, messageId: m.message_id })
      return m
    },
    editMessageText: (p) => {
      state.edited.push({ chatId: Number(p.chat_id), messageId: Number(p.message_id), text: p.text })
      return true
    },
    answerCallbackQuery: (p) => {
      state.answered.push({ id: String(p.callback_query_id), text: p.text ?? '' })
      return true
    },
    setMyCommands: () => true,
    deleteWebhook: () => true,
  }

  const server = createServer(async (req, res) => {
    const m = /^\/bot([^/]+)\/(\w+)/.exec(req.url || '')
    const send = (code, body) => {
      res.writeHead(code, { 'content-type': 'application/json' })
      res.end(JSON.stringify(body))
    }
    if (!m) return send(404, { ok: false, error_code: 404, description: 'Not Found' })
    if (m[1] !== token) return send(401, { ok: false, error_code: 401, description: 'Unauthorized' })
    const fn = handlers[m[2]]
    state.calls.push(m[2])
    if (!fn) return send(404, { ok: false, error_code: 404, description: `Not Found ${m[2]}` })
    const params = { ...Object.fromEntries(new URL(req.url, 'http://x').searchParams), ...(await readBody(req)) }
    try {
      send(200, { ok: true, result: await fn(params) })
    } catch (e) {
      send(500, { ok: false, error_code: 500, description: String(e.message) })
    }
  })

  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve))
  const port = server.address().port

  const api = {
    port,
    token,
    pairedChatId,
    url: `http://127.0.0.1:${port}`,
    env: () => ({ CCM_TELEGRAM_URL_OVERRIDE: `http://127.0.0.1:${port}` }),
    state,
    pairedMessage: (text) => push({ message: message(PAIRED, text) }),
    groupId: GROUP.id,
    topicId: TOPIC,
    strangerMessage: (text) => push({ message: message(STRANGER, text) }),
    topicMessage: (text, { from = PAIRED, threadId = TOPIC } = {}) => push({ message: { ...message(from, text), chat: GROUP, message_thread_id: threadId, is_topic_message: true } }),
    callback: (data, { from = PAIRED, messageId } = {}) => {
      const target = messageId ?? state.sent.at(-1)?.messageId ?? 0
      return push({
        callback_query: {
          id: `cb-${state.nextUpdate}`,
          from,
          data,
          message: { message_id: target, chat: { id: from.id, type: 'private' }, date: Math.floor(Date.now() / 1000) },
        },
      })
    },
    waitSent: async (pred = () => true, timeoutMs = 5000) => {
      const t0 = Date.now()
      while (Date.now() - t0 < timeoutMs) {
        const hit = state.sent.find(pred)
        if (hit) return hit
        await new Promise((r) => setTimeout(r, 25))
      }
      return null
    },
    sentTo: (chatId) => state.sent.filter((s) => s.chatId === chatId),
    close: () =>
      new Promise((resolve) => {
        for (const w of [...state.waiters]) w()
        server.closeAllConnections?.()
        server.close(() => resolve())
      }),
  }
  return api
}

export function isLoopback(url) {
  try {
    const u = new URL(url)
    return u.hostname === '127.0.0.1' || u.hostname === 'localhost' || u.hostname === '[::1]'
  } catch {
    return false
  }
}
