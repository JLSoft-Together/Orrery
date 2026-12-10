import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { pathToFileURL } from 'node:url'
import { parseCsv } from './core.mjs'
import { evaluate } from './stats.mjs'
import { parseArgs } from './sampler.mjs'

const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])

function chart(rows, key, title, color) {
  const pts = rows.filter((r) => typeof r[key] === 'number' && typeof r.t_s === 'number')
  if (pts.length < 2) return `<h3>${esc(title)}</h3><p>no data</p>`
  const W = 760
  const H = 160
  const maxT = Math.max(...pts.map((r) => r.t_s))
  const maxV = Math.max(...pts.map((r) => r[key])) || 1
  const d = pts.map((r, i) => `${i ? 'L' : 'M'}${((r.t_s / (maxT || 1)) * W).toFixed(1)} ${(H - (r[key] / maxV) * (H - 10) - 5).toFixed(1)}`).join('')
  return `<h3>${esc(title)} <small>max ${maxV.toFixed(1)}</small></h3><svg viewBox="0 0 ${W} ${H}" width="100%" role="img" aria-label="${esc(title)}"><rect width="${W}" height="${H}" fill="none" stroke="currentColor" opacity=".2"/><path d="${d}" fill="none" stroke="${color}" stroke-width="1.5"/></svg>`
}

export function buildReport(rows, opts = {}) {
  const result = evaluate(rows, opts)
  const label = opts.label ?? 'perf'
  const checkRows = result.checks
    .map((c) => `<tr class="${c.status}"><td>${esc(c.id)}</td><td>${esc(c.status)}</td><td>${c.value ?? ''}</td><td>${esc(c.limit)}</td><td>${esc(c.note)}</td></tr>`)
    .join('')
  const sum = Object.entries(result.summary ?? {})
    .map(([k, v]) => `<tr><td>${esc(k)}</td><td>${v ?? ''}</td></tr>`)
    .join('')
  const html = `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>${esc(label)}</title><style>:root{color-scheme:light dark;font-family:system-ui,sans-serif}body{max-width:820px;margin:0 auto;padding:16px;overflow-x:hidden}table{border-collapse:collapse;width:100%}td,th{border-bottom:1px solid #8884;padding:4px 8px;text-align:left}.fail td{color:#c33;font-weight:600}.pass td:nth-child(2){color:#2a7}.na{opacity:.6}small{font-weight:400;opacity:.7}</style></head><body><h1>${esc(label)} <small>${result.pass ? 'PASS' : 'FAIL'}</small></h1><p>duration ${result.duration_s}s, warm-up ${result.warmup_s}s, rows ${result.rows} (clean ${result.clean_rows}), mode ${esc(result.mode ?? '')}</p><h2>Summary</h2><table>${sum}</table><h2>Checks</h2><table><tr><th>id</th><th>status</th><th>value</th><th>limit</th><th>note</th></tr>${checkRows}</table>${chart(rows, 'app_private_mb', 'app_private_mb', '#38f')}${chart(rows, 'webview_private_mb', 'webview_private_mb', '#a5a')}${chart(rows, 'core_private_mb', 'core_private_mb', '#c80')}${chart(rows, 'cpu_app_pct', 'cpu_app_pct', '#d44')}${chart(rows, 'threads', 'threads', '#888')}</body></html>`
  return { result, html }
}

export function writeReport(csvFile, { html, json, label, warmupS } = {}) {
  const rows = parseCsv(readFileSync(csvFile, 'utf8'))
  const base = csvFile.replace(/\.csv$/, '')
  const { result, html: page } = buildReport(rows, { label: label ?? path.basename(base), warmupS })
  mkdirSync(path.dirname(path.resolve(html ?? `${base}.html`)), { recursive: true })
  writeFileSync(html ?? `${base}.html`, page)
  writeFileSync(json ?? `${base}.json`, `${JSON.stringify(result, null, 2)}\n`)
  return result
}

function main() {
  const a = parseArgs(process.argv.slice(2))
  const file = process.argv.slice(2).find((x) => !x.startsWith('--') && /\.csv$/.test(x))
  if (!file) {
    console.error('usage: report.mjs <file.csv> [--html out.html] [--json out.json] [--warmup <s>] [--check]')
    process.exit(2)
  }
  const result = writeReport(file, { html: a.html, json: a.json, label: a.label, warmupS: a.warmup === undefined ? undefined : Number(a.warmup) })
  if (a.check !== undefined) {
    for (const c of result.checks) console.log(`${c.status.toUpperCase().padEnd(4)} ${c.id} ${c.value ?? '-'} (${c.limit})`)
    console.log(result.pass ? 'PASS' : 'FAIL')
    process.exit(result.pass ? 0 : 1)
  }
  console.log(`ok ${result.pass ? 'pass' : 'fail'} -> ${a.html ?? file.replace(/\.csv$/, '.html')}`)
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main()
