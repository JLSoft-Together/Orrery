const globToRe = (g) => new RegExp(`^${g.replace(/[.+^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '.*')}$`)

export function createApp(client, { outDir } = {}) {
  const call = (cmd, args, opts) => client.call(cmd, args, opts)
  const target = (t) => (typeof t === 'string' ? { id: t } : t)
  const app = {
    client,
    outDir,
    call,
    info: null,
    tree: (args = {}) => call('tree', args),
    find: (args) => call('find', target(args)),
    findAll: (args) => call('find', { ...target(args), all: true }),
    exists: async (args) => {
      try {
        await call('find', target(args))
        return true
      } catch (e) {
        if (e.code === 'not_found') return false
        throw e
      }
    },
    count: async (idGlob) => {
      const nodes = await call('find', { id: idGlob, all: true }).catch((e) => {
        if (e.code === 'not_found') return []
        throw e
      })
      const list = Array.isArray(nodes) ? nodes : [nodes]
      const re = globToRe(idGlob)
      return list.filter((n) => re.test(n.id)).length
    },
    click: (t, extra = {}) => call('click', { ...target(t), ...extra }),
    type: (text, id) => call('type', id ? { text, id } : { text }),
    key: (combo, id, { os = false } = {}) => call('key', { combo, ...(id ? { id } : {}), ...(os ? { os: true } : {}) }),
    scroll: (id, args = {}) => call('scroll', { id, dx: 0, dy: 0, ...args }),
    text: (id) => call('text', { id }),
    waitFor: (cond, timeoutMs = 5000) => call('waitFor', { cond, timeoutMs }),
    metrics: (window) => call('metrics', window ? { window } : {}),
    seed: (fixture, args = {}) => call('seed', { fixture, args }),
    prefs: {
      get: (key) => call('prefs.get', { key }),
      set: (key, value) => call('prefs.set', { key, value }),
    },
    vm: (slice) => call('vm', { slice }),
    window: (op, extra = {}) => call('window', { op, ...extra }),
    terminal: {
      text: (paneId, range = {}) => call('terminal.text', { paneId, ...range }),
      grid: (paneId) => call('terminal.grid', { paneId }),
      feed: (paneId, base64, steps) => call('terminal.feed', { paneId, base64, ...(steps ? { steps } : {}) }),
    },
    latencyKey: (paneId, text, n) => call('latency.key', { paneId, text, n }),
    notifyLog: (since) => call('notify-log', since === undefined ? {} : { since }),
    screenshot: (name, extra = {}) => call('screenshot', { target: 'window', name, ...extra }),
    quit: () => call('app', { op: 'quit' }, { timeoutMs: 5000 }),
    events: () => client.events,
  }
  return app
}
