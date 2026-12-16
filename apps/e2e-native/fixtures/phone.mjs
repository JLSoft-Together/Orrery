export const PROTO = 1

export class PhoneError extends Error {
  constructor(code, message) {
    super(message || code)
    this.name = 'PhoneError'
    this.code = code
  }
}

export function createPhone({ transport, role = 'full', name = 'E2E Phone', platform = 'e2e', caps = ['chat'], defaultTimeoutMs = 8000 } = {}) {
  if (!transport || typeof transport.send !== 'function') throw new PhoneError('bad_args', 'transport.send required')
  const pending = new Map()
  const inbox = []
  const watchers = new Set()
  let seq = 0
  const phone = {
    role,
    name,
    inbox,
    hello: null,
    rev: null,
    snapshot: null,
    receive(raw) {
      const msg = typeof raw === 'string' ? JSON.parse(raw) : raw
      if (msg.re !== undefined && pending.has(msg.re)) {
        const p = pending.get(msg.re)
        pending.delete(msg.re)
        clearTimeout(p.timer)
        if (msg.ok === false) p.reject(new PhoneError(msg.error || 'internal', msg.detail || msg.error))
        else p.resolve(msg)
        return
      }
      inbox.push(msg)
      if (msg.t === 'ws.snapshot') {
        phone.snapshot = msg
        phone.rev = msg.rev ?? null
      }
      if (msg.t === 'ws.patch' && msg.base === phone.rev) phone.rev = msg.rev ?? phone.rev
      for (const w of [...watchers]) w(msg)
    },
    call(t, args = {}, timeoutMs = defaultTimeoutMs) {
      const id = `p${++seq}`
      return new Promise((resolve, reject) => {
        const timer = setTimeout(() => {
          pending.delete(id)
          reject(new PhoneError('timeout', `${t} timeout ${timeoutMs}ms`))
        }, timeoutMs)
        pending.set(id, { resolve, reject, timer })
        transport.send(JSON.stringify({ id, t, ...args }))
      })
    },
    async connect() {
      phone.hello = await phone.call('hello', { proto: PROTO, app: 'orrery-e2e-phone', platform, caps })
      return phone.hello
    },
    waitEvent(pred, timeoutMs = defaultTimeoutMs) {
      const hit = inbox.find(pred)
      if (hit) return Promise.resolve(hit)
      return new Promise((resolve, reject) => {
        const timer = setTimeout(() => {
          watchers.delete(w)
          reject(new PhoneError('timeout', `waitEvent timeout ${timeoutMs}ms`))
        }, timeoutMs)
        const w = (m) => {
          if (!pred(m)) return
          clearTimeout(timer)
          watchers.delete(w)
          resolve(m)
        }
        watchers.add(w)
      })
    },
    waitType: (t, timeoutMs) => phone.waitEvent((m) => m.t === t, timeoutMs),
    wsGet: () => phone.call('ws.get'),
    send: (paneKey, text) => phone.call('ws.send', { paneKey, text }),
    menu: (paneKey, sig, index) => phone.call('ws.menu', { paneKey, sig, index }),
    close() {
      for (const p of pending.values()) {
        clearTimeout(p.timer)
        p.reject(new PhoneError('closed', 'phone closed'))
      }
      pending.clear()
      watchers.clear()
      transport.close?.()
    },
  }
  return phone
}

export function connectWsTransport({ url, token, connectTimeoutMs = 5000, onMessage }) {
  const u = new URL(url)
  if (!['127.0.0.1', 'localhost', '[::1]'].includes(u.hostname)) throw new PhoneError('forbidden', `non-loopback relay ${u.hostname}`)
  const ws = token ? new WebSocket(url, `orrery.phone.${token}`) : new WebSocket(url)
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      try {
        ws.close()
      } catch {}
      reject(new PhoneError('timeout', `connect ${url} timeout`))
    }, connectTimeoutMs)
    ws.addEventListener('message', (m) => onMessage?.(m.data))
    ws.addEventListener('open', () => {
      clearTimeout(timer)
      resolve({ send: (s) => ws.send(s), close: () => ws.close() })
    })
    ws.addEventListener('error', () => {
      clearTimeout(timer)
      reject(new PhoneError('connect_failed', `connect ${url} failed`))
    })
  })
}

export async function connectPhone({ url, token, ...opts }) {
  let phone = null
  const transport = await connectWsTransport({ url, token, onMessage: (d) => phone?.receive(String(d)) })
  phone = createPhone({ transport, ...opts })
  return phone
}

export function memoryPair({ handle }) {
  let phone = null
  const transport = {
    send: (s) => {
      const msg = JSON.parse(s)
      queueMicrotask(() => {
        const out = handle(msg)
        for (const o of [].concat(out ?? [])) phone.receive(o)
      })
    },
    close: () => {},
  }
  phone = createPhone({ transport })
  return phone
}
