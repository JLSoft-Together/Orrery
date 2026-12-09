export const THRESHOLDS = {
  appMaxMb: 350,
  a1MaxMb: 250,
  slopeMbPerHour: 2,
  slopeMbPerHourShort: 4,
  cpuMeanPct: 1.0,
  cpuHourMaxPct: 1.5,
  warmupS: 600,
  wakeSettleS: 60,
  shortRunS: 7200,
}

const nums = (rows, key) => rows.map((r) => r[key]).filter((v) => typeof v === 'number' && Number.isFinite(v))

export const mean = (a) => (a.length ? a.reduce((x, y) => x + y, 0) / a.length : NaN)

export function median(a) {
  if (!a.length) return NaN
  const s = [...a].sort((x, y) => x - y)
  const m = s.length >> 1
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2
}

export function percentile(a, p) {
  if (!a.length) return NaN
  const s = [...a].sort((x, y) => x - y)
  return s[Math.min(s.length - 1, Math.max(0, Math.ceil((p / 100) * s.length) - 1))]
}

export function slopePerHour(rows, key) {
  const pts = rows.filter((r) => typeof r[key] === 'number' && typeof r.t_s === 'number')
  if (pts.length < 2) return NaN
  const mx = mean(pts.map((r) => r.t_s))
  const my = mean(pts.map((r) => r[key]))
  let num = 0
  let den = 0
  for (const r of pts) {
    num += (r.t_s - mx) * (r[key] - my)
    den += (r.t_s - mx) ** 2
  }
  return den === 0 ? NaN : (num / den) * 3600
}

export function cleanRows(rows, th = THRESHOLDS, warmupS = th.warmupS) {
  const shownAt = rows.filter((r) => r.window_state === 'shown').map((r) => r.t_s)
  return rows.filter((r) => {
    if (typeof r.t_s !== 'number' || r.t_s < warmupS) return false
    return !shownAt.some((t) => r.t_s >= t && r.t_s <= t + th.wakeSettleS)
  })
}

export function hourBuckets(rows, bucketS = 3600) {
  const m = new Map()
  for (const r of rows) {
    const k = Math.floor(r.t_s / bucketS)
    if (!m.has(k)) m.set(k, [])
    m.get(k).push(r)
  }
  return [...m.entries()].sort((a, b) => a[0] - b[0]).map(([, v]) => v)
}

const res = (id, status, value, limit, note = '') => ({ id, status, value, limit, note })
const r2 = (n) => (Number.isFinite(n) ? Math.round(n * 100) / 100 : null)

export function evaluate(rows, opts = {}) {
  const th = { ...THRESHOLDS, ...(opts.thresholds ?? {}) }
  const duration = rows.length ? Math.max(...nums(rows, 't_s')) : 0
  const short = duration <= th.shortRunS
  const warmup = opts.warmupS ?? Math.min(th.warmupS, Math.floor(duration * 0.1))
  const clean = cleanRows(rows, th, warmup)
  const checks = []
  if (!clean.length) {
    return { duration_s: duration, warmup_s: warmup, rows: rows.length, clean_rows: 0, checks: [res('rows', 'fail', 0, '>0', 'no rows after warm-up')], pass: false }
  }
  const app = nums(clean, 'app_private_mb')
  const maxApp = Math.max(...app)
  checks.push(res('1-app-max-mb', maxApp <= th.appMaxMb ? 'pass' : 'fail', r2(maxApp), `<= ${th.appMaxMb}`))
  const hasHost = clean.some((r) => typeof r.host_core_mb === 'number')
  if (hasHost) {
    const a1 = Math.max(...clean.filter((r) => typeof r.host_core_mb === 'number').map((r) => r.app_private_mb - r.host_core_mb))
    checks.push(res('1-a1-max-mb', a1 <= th.a1MaxMb ? 'pass' : 'fail', r2(a1), `<= ${th.a1MaxMb}`))
  } else {
    checks.push(res('1-a1-max-mb', 'na', null, `<= ${th.a1MaxMb}`, 'no host_core_mb (release run)'))
  }
  const slopeStart = duration > th.shortRunS ? 3600 : warmup
  const slopeRows = clean.filter((r) => r.t_s >= slopeStart)
  const limit = short ? th.slopeMbPerHourShort : th.slopeMbPerHour
  const slope = slopePerHour(slopeRows, 'app_private_mb')
  checks.push(Number.isFinite(slope) ? res('2-slope-mb-per-hour', slope <= limit ? 'pass' : 'fail', r2(slope), `<= ${limit}`) : res('2-slope-mb-per-hour', 'na', null, `<= ${limit}`, 'too few rows'))
  for (const key of ['handles', 'fds']) {
    if (!slopeRows.some((r) => typeof r[key] === 'number')) continue
    const v = nums(slopeRows, key)
    const q = Math.max(1, Math.floor(v.length / 4))
    const growth = mean(v.slice(-q)) - mean(v.slice(0, q))
    const rel = growth / Math.max(1, mean(v.slice(0, q)))
    checks.push(res(`2-${key}-growth`, rel <= 0.1 ? 'pass' : 'fail', r2(rel), '<= 0.10 (last vs first quarter)'))
  }
  const hiddenRows = clean.filter((r) => r.window_state === 'hidden')
  const cpuRows = hiddenRows.length ? hiddenRows : clean
  const cpu = nums(cpuRows, 'cpu_app_pct')
  if (cpu.length) {
    const cpuMean = mean(cpu)
    const bucketS = short ? Math.max(60, Math.floor(duration / 4)) : 3600
    const hourMax = Math.max(...hourBuckets(cpuRows, bucketS).map((b) => mean(nums(b, 'cpu_app_pct'))).filter(Number.isFinite))
    checks.push(res('3-cpu-mean-pct', cpuMean < th.cpuMeanPct ? 'pass' : 'fail', r2(cpuMean), `< ${th.cpuMeanPct}`, hiddenRows.length ? 'hidden rows' : 'all rows (no window_state)'))
    checks.push(res('3-cpu-hour-max-pct', hourMax < th.cpuHourMaxPct ? 'pass' : 'fail', r2(hourMax), `< ${th.cpuHourMaxPct}`))
  } else {
    checks.push(res('3-cpu-mean-pct', 'na', null, `< ${th.cpuMeanPct}`, 'no cpu column'))
  }
  for (const id of ['4-wake-latency', '5-no-crash', '6-panes-alive']) checks.push(res(id, 'na', null, '', 'WP-09.8b / Q run'))
  const summary = {
    host_idle_mb: r2(median(app)),
    webview_mb: r2(median(nums(clean, 'webview_private_mb'))),
    core_mb: r2(median(nums(clean, 'core_private_mb'))),
    children_mb: r2(median(nums(clean, 'children_private_mb'))),
    cpu_app_pct_mean: r2(mean(nums(clean, 'cpu_app_pct'))),
    cpu_core_pct_mean: r2(mean(nums(clean, 'cpu_core_pct'))),
    app_private_max_mb: r2(maxApp),
  }
  return {
    duration_s: duration,
    warmup_s: warmup,
    rows: rows.length,
    clean_rows: clean.length,
    mode: short ? 'short' : 'full',
    summary,
    checks,
    pass: checks.every((c) => c.status !== 'fail'),
  }
}
