const FLAGS = new Set(['stub', 'list-skipped', 'shots-on-fail', 'os-input', 'exclusive', 'json', 'no-flaky-write', 'help'])
const VALUES = new Set(['platform', 'group', 'gate', 'only', 'exe', 'jobs', 'retry', 'report', 'flaky-file', 'scenarios'])

export function parseArgs(argv) {
  const out = { ids: [] }
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i]
    if (!a.startsWith('--')) {
      out.ids.push(a)
      continue
    }
    const eq = a.indexOf('=')
    const name = eq > 0 ? a.slice(2, eq) : a.slice(2)
    if (FLAGS.has(name)) {
      out[camel(name)] = true
    } else if (VALUES.has(name)) {
      const v = eq > 0 ? a.slice(eq + 1) : argv[++i]
      if (v === undefined) throw new Error(`--${name} needs a value`)
      out[camel(name)] = v
    } else {
      throw new Error(`unknown flag --${name}`)
    }
  }
  out.jobs = clampInt(out.jobs, 1, 1, 4)
  out.retry = clampInt(out.retry, 0, 0, 1)
  out.only = [...splitList(out.only), ...out.ids]
  out.platform = out.platform || 'auto'
  return out
}

export const splitList = (s) => (s ? String(s).split(',').map((x) => x.trim()).filter(Boolean) : [])

export function resolvePlatform(p, osPlatform = process.platform) {
  if (p && p !== 'auto') return p
  if (osPlatform === 'win32') return 'win'
  if (osPlatform === 'darwin') return 'mac'
  return osPlatform
}

export function gateRank(g) {
  const m = /^G(\d+)$/.exec(String(g || ''))
  return m ? Number(m[1]) : Infinity
}

function clampInt(v, def, lo, hi) {
  const n = v === undefined ? def : Number.parseInt(v, 10)
  if (!Number.isFinite(n)) return def
  return Math.min(hi, Math.max(lo, n))
}

function camel(s) {
  return s.replace(/-([a-z])/g, (_, c) => c.toUpperCase())
}
