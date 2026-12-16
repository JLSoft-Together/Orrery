import { timingSafeEqual } from 'node:crypto'
import { existsSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { SANDBOX_MARKER } from './sandbox.mjs'
import { startWsServer } from './wsserver.mjs'

const eqToken = (a, b) => {
  const x = Buffer.from(String(a))
  const y = Buffer.from(String(b))
  return x.length === y.length && timingSafeEqual(x, y)
}

const globToRe = (g) => new RegExp(`^${g.replace(/[.+^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '.*')}$`)

export const defaultTree = () => [
  { id: 'rail.filter.input', role: 'textbox', label: 'Filter', value: '', enabled: true },
  { id: 'rail.row.s-1', role: 'row', label: 'payments api', value: '', enabled: true },
  { id: 'rail.row.s-2', role: 'row', label: 'billing worker', value: '', enabled: true },
  { id: 'rail.row.s-3', role: 'row', label: 'payments web', value: '', enabled: true },
  { id: 'toolbar.open', role: 'button', label: 'Open', value: '', enabled: true },
  { id: 'toolbar.disabled', role: 'button', label: 'Locked', value: '', enabled: false },
]

export async function startStub({ token, dataDir, outDir, platform = 'mac', temp, nodes = defaultTree(), unsupported = ['menu', 'ime.replay', 'mcp'] }) {
  const state = { nodes: nodes.map((n) => ({ ...n })), filter: '', focused: null, quit: false, log: [] }
  let busy = false
  const visible = () => state.nodes.filter((n) => !n.id.startsWith('rail.row.') || !state.filter || n.label.includes(state.filter))
  const byId = (id) => visible().filter((n) => globToRe(id).test(n.id))

  const handlers = {
    hello: () => ({ app: 'orrery-stub', version: '0.0.0', os: platform, build: 'stub', proto: 1, dataDir, sandbox: sandboxOk(dataDir, temp) }),
    tree: () => visible(),
    find: ({ id, role, text, all }) => {
      let r = id ? byId(id) : visible()
      if (role) r = r.filter((n) => n.role === role)
      if (text) r = r.filter((n) => n.label.includes(text) || n.value.includes(text))
      if (all) return r
      if (r.length === 0) throw fail('not_found', 'no node')
      if (r.length > 1) throw fail('ambiguous', `${r.length} nodes`)
      return r[0]
    },
    click: ({ id }) => {
      const n = one(byId(id), id)
      if (!n.enabled) throw fail('disabled', id)
      state.focused = n.id
      return { hit: { x: 10, y: 10 } }
    },
    type: ({ text, id }) => {
      const n = id ? one(byId(id), id) : state.nodes.find((x) => x.id === state.focused)
      if (!n) throw fail('not_found', 'no focus')
      n.value += text
      if (n.id === 'rail.filter.input') state.filter = n.value
      return {}
    },
    key: ({ combo, os }) => {
      if (os) throw fail('forbidden', 'os input')
      state.log.push(combo)
      return {}
    },
    text: ({ id }) => one(byId(id), id).label,
    scroll: () => ({ offset: 0 }),
    waitFor: async ({ cond, timeoutMs = 1000 }) => {
      const t0 = Date.now()
      while (Date.now() - t0 <= timeoutMs) {
        if (condMet(cond)) return { elapsedMs: Date.now() - t0 }
        await new Promise((r) => setTimeout(r, 10))
      }
      throw fail('timeout', 'waitFor', timeoutMs)
    },
    metrics: () => ({ rssPrivate: 100 * 1024 * 1024, cpu: 1.5, frames: { n: 10, p50: 4, p95: 8, p99: 12, max: 16 }, threads: 12, handles: 40 }),
    seed: ({ fixture }) => {
      if (['telegram', 'phone', 'workspace'].includes(fixture)) throw fail('unsupported', `seed ${fixture}`)
      return { sessions: fixture === 'monitor' ? 3 : 0, panes: 0 }
    },
    'prefs.get': () => null,
    'prefs.set': ({ value }) => value,
    screenshot: ({ name }) => {
      const path = join(outDir, `${name}.png`)
      writeFileSync(path, Buffer.from('89504e470d0a1a0a', 'hex'))
      return { path, w: 1, h: 1 }
    },
    app: ({ op, url }) => {
      if (op === 'quit') state.quit = true
      if (op === 'open-link' && !/^(agent-monitor|orrery):\/\//i.test(String(url ?? ''))) throw fail('bad_args', 'open-link scheme')
      if (op === 'second-instance') return { exited: true, code: 0 }
      return {}
    },
  }

  const one = (list, id) => {
    if (list.length === 0) throw fail('not_found', id)
    if (list.length > 1) throw fail('ambiguous', id)
    return list[0]
  }
  const condMet = (c) => {
    if (c.id === undefined) return true
    const l = byId(c.id)
    if (c.hidden) return l.length === 0
    if (c.visible) return l.length > 0
    if (c.enabled) return l.length > 0 && l[0].enabled
    if (c.count !== undefined) return l.length === c.count
    if (c.text !== undefined) return l.length > 0 && l[0].label.includes(c.text)
    return l.length > 0
  }

  const server = await startWsServer({
    accept: (req) => {
      if (req.headers.origin) return 403
      const proto = String(req.headers['sec-websocket-protocol'] || '').split(',')[0].trim()
      if (!proto.startsWith('orrery.e2e.') || !eqToken(proto.slice('orrery.e2e.'.length), token)) return 401
      if (busy) return 409
      return true
    },
    onConnection: (conn) => {
      busy = true
      conn.onClose = () => {
        busy = false
      }
      conn.onMessage = async (raw) => {
        let req
        try {
          req = JSON.parse(raw)
        } catch {
          return
        }
        const { id, cmd, args = {} } = req
        try {
          if (unsupported.includes(cmd)) throw fail('unsupported', cmd)
          const h = handlers[cmd]
          if (!h) throw fail('unsupported', cmd)
          conn.send({ id, ok: true, result: await h(args) })
          if (state.quit) setTimeout(() => conn.close(), 5)
        } catch (e) {
          conn.send({ id, ok: false, error: { code: e.code || 'bad_args', message: e.message, timeoutMs: e.timeoutMs || 0 } })
        }
      }
    },
  })
  const pid = process.pid
  writeFileSync(join(dataDir, 'e2e.json'), JSON.stringify({ port: server.port, pid }))
  return { port: server.port, pid, state, close: () => server.close() }
}

function fail(code, message, timeoutMs = 0) {
  const e = new Error(message)
  e.code = code
  e.timeoutMs = timeoutMs
  return e
}

function sandboxOk(dataDir, temp) {
  if (!temp) return true
  const d = String(dataDir).replace(/\\/g, '/')
  const t = String(temp).replace(/\\/g, '/').replace(/\/+$/, '')
  return d.startsWith(`${t}/`) && existsSync(join(dataDir, SANDBOX_MARKER))
}
