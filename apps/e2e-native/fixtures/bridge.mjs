export const SOFT = new Set(['unsupported', 'bad_args'])

export const softSkip = (skip, label) => (e) => (SOFT.has(e.code) ? skip(`${label}: ${e.code}`) : Promise.reject(e))

export const needSeed = async (app, skip, fixture, args = {}) => app.seed(fixture, args).catch(softSkip(skip, `seed ${fixture}`))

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
    return hit ? hit.slice('toast.'.length) : null
  }, timeoutMs)
}

export function needPanes(seeded, skip, n = 1) {
  const ids = paneIds(seeded)
  if (ids.length < n) skip(`fixture gave ${ids.length} pane ids, need ${n}`)
  return ids
}
