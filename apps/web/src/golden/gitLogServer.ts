export interface LogServerInput {
  refs: Record<string, unknown>
  total: number
  size: number
  detailFail?: string[]
}

export interface LogServer {
  input: LogServerInput
  calls: unknown[][]
  fail: number
  refsFail: string | null
  hold: boolean
  held: (() => void) | null
  listeners: ((c: { root: string }) => void)[]
}

export const server: LogServer = { input: { refs: {}, total: 0, size: 5 }, calls: [], fail: 0, refsFail: null, hold: false, held: null, listeners: [] }

export const commitAt = (i: number) => ({ hash: `h${i}`, parents: [`h${i + 1}`], author: i % 3 === 1 ? 'Bo' : i % 3 === 2 ? 'Émile' : 'Ann', email: '', time: 0, refs: '', subject: `c${i}` })

interface Q {
  author: string | null
  text: string | null
  skip: number
}

export function pageFor(q: Q): unknown {
  const all = Array.from({ length: server.input.total }, (_, i) => commitAt(i)).filter((c) => (!q.author || c.author === q.author) && (!q.text || c.subject.includes(q.text)))
  const list = all.slice(q.skip, q.skip + server.input.size)
  return { ok: true, commits: list, more: q.skip + server.input.size < all.length }
}

export const fakePreview = {
  logRefs: async (root: string) => {
    server.calls.push(['refs', root])
    if (server.refsFail) return { ok: false, error: server.refsFail }
    return JSON.parse(JSON.stringify(server.input.refs)) as unknown
  },
  logPage: (root: string, q: Q) => {
    server.calls.push(['page', root, JSON.parse(JSON.stringify(q)) as unknown])
    const reply = server.fail > 0 ? (server.fail--, { ok: false, error: 'failed' }) : pageFor(q)
    if (server.hold) {
      server.hold = false
      return new Promise((resolve) => {
        server.held = () => resolve(reply)
      })
    }
    return Promise.resolve(reply)
  },
  logCommit: async (root: string, hash: string) => {
    server.calls.push(['commit', root, hash])
    if (server.input.detailFail?.includes(hash)) return { ok: false, error: 'unavailable' }
    return { ok: true, hash }
  },
  logContains: async () => ({ ok: true, branches: [] }),
  changesWatch: async (root: string) => {
    server.calls.push(['watch', root])
    return true
  },
  changesUnwatch: async (root: string) => {
    server.calls.push(['unwatch', root])
    return true
  },
  onChangesUpdated: (h: (c: { root: string }) => void) => {
    server.listeners.push(h)
    return () => {
      server.listeners = server.listeners.filter((x) => x !== h)
    }
  },
}
