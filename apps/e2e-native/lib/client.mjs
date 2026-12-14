export const PROTO = 1
export const SUBPROTOCOL_PREFIX = 'orrery.e2e.'

export class E2EError extends Error {
  constructor(code, message, extra = {}) {
    super(message || code)
    this.name = 'E2EError'
    this.code = code
    this.timeoutMs = extra.timeoutMs
    this.cmd = extra.cmd
  }
}

export class Client {
  constructor(ws, { defaultTimeoutMs = 15000, allowOsInput = false } = {}) {
    this.ws = ws
    this.nextId = 1
    this.pending = new Map()
    this.events = []
    this.listeners = new Set()
    this.defaultTimeoutMs = defaultTimeoutMs
    this.allowOsInput = allowOsInput
    this.closed = false
    this.closeReason = null
    ws.addEventListener('message', (m) => this.onMessage(m.data))
    ws.addEventListener('close', (e) => this.onClose(e.reason || `closed ${e.code}`))
    ws.addEventListener('error', () => this.onClose('socket error'))
  }

  static connect({ port, token, host = '127.0.0.1', connectTimeoutMs = 5000, ...opts }) {
    const url = `ws://${host}:${port}/e2e`
    const ws = new WebSocket(url, `${SUBPROTOCOL_PREFIX}${token}`)
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        try {
          ws.close()
        } catch {}
        reject(new E2EError('timeout', `connect ${url} timeout ${connectTimeoutMs}ms`, { timeoutMs: connectTimeoutMs }))
      }, connectTimeoutMs)
      ws.addEventListener('open', () => {
        clearTimeout(timer)
        resolve(new Client(ws, opts))
      })
      ws.addEventListener('error', () => {
        clearTimeout(timer)
        reject(new E2EError('connect_failed', `connect ${url} failed`))
      })
    })
  }

  onMessage(data) {
    let msg
    try {
      msg = JSON.parse(typeof data === 'string' ? data : Buffer.from(data).toString('utf8'))
    } catch {
      return
    }
    if (msg.event) {
      this.events.push(msg)
      if (this.events.length > 2000) this.events.shift()
      for (const l of this.listeners) l(msg)
      return
    }
    const p = this.pending.get(msg.id)
    if (!p) return
    this.pending.delete(msg.id)
    clearTimeout(p.timer)
    if (msg.ok) p.resolve(msg.result)
    else {
      const err = msg.error || {}
      p.reject(new E2EError(err.code || 'unknown', err.message, { timeoutMs: err.timeoutMs, cmd: p.cmd }))
    }
  }

  onClose(reason) {
    if (this.closed) return
    this.closed = true
    this.closeReason = reason
    for (const [, p] of this.pending) {
      clearTimeout(p.timer)
      p.reject(new E2EError('closed', `connection closed during ${p.cmd}: ${reason}`, { cmd: p.cmd }))
    }
    this.pending.clear()
  }

  on(listener) {
    this.listeners.add(listener)
    return () => this.listeners.delete(listener)
  }

  call(cmd, args = {}, { timeoutMs } = {}) {
    if (this.closed) return Promise.reject(new E2EError('closed', `connection closed: ${this.closeReason}`, { cmd }))
    if (cmd === 'key' && args.os && !this.allowOsInput) {
      return Promise.reject(new E2EError('forbidden', 'key os:true needs --os-input', { cmd }))
    }
    const id = this.nextId++
    const wait = timeoutMs ?? (cmd === 'waitFor' && args.timeoutMs ? args.timeoutMs + 2000 : this.defaultTimeoutMs)
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        this.pending.delete(id)
        reject(new E2EError('timeout', `${cmd} no reply in ${wait}ms`, { timeoutMs: wait, cmd }))
      }, wait)
      this.pending.set(id, { resolve, reject, timer, cmd })
      this.ws.send(JSON.stringify({ id, cmd, args }))
    })
  }

  async hello({ client = 'e2e-native', proto = PROTO } = {}) {
    const info = await this.call('hello', { client, proto })
    if (info.sandbox !== true) throw new E2EError('forbidden', 'app did not confirm sandbox', { cmd: 'hello' })
    return info
  }

  close() {
    if (this.closed) return
    try {
      this.ws.close()
    } catch {}
  }
}
