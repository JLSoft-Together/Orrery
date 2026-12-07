export const imageName = (r) => `${r.scene}--${r.theme}--${r.width}`

export function statusOf(r) {
  if (r.error) return 'ERROR'
  if (r.console?.length) return 'CONSOLE'
  if (r.overflow) return 'OVERFLOW'
  if (r.status === 'changed') return 'CHANGED'
  if (r.status === 'new') return 'NEW'
  return 'OK'
}

export const isFailure = (r) => ['ERROR', 'CONSOLE', 'OVERFLOW'].includes(statusOf(r))

export function summaryLines(results, indexPath, limit = 20) {
  const byScene = new Map()
  for (const r of results) byScene.set(r.scene, [...(byScene.get(r.scene) ?? []), r])
  const lines = [...byScene].map(([scene, rows]) => `${scene}  ${rows.map((r) => `${r.theme}/${r.width} ${statusOf(r)}`).join('  ')}`)
  const count = (s) => results.filter((r) => statusOf(r) === s).length
  const total = `tổng ${results.length}: OK ${count('OK')}, CHANGED ${count('CHANGED')}, NEW ${count('NEW')}, OVERFLOW ${count('OVERFLOW')}, CONSOLE ${count('CONSOLE')}, ERROR ${count('ERROR')}`
  const errs = results.filter((r) => r.error || r.console?.length).map((r) => `  ${imageName(r)}: ${(r.error ?? r.console[0]).slice(0, 140)}`)
  const room = limit - 2
  const errRoom = Math.min(errs.length, 4, Math.max(0, room - 2))
  const headRoom = room - errRoom
  const head = lines.length > headRoom ? lines.slice(0, Math.max(1, headRoom - 1)) : lines
  const hidden = lines.length - head.length
  const out = [...head, ...(hidden > 0 ? [`... +${hidden} scene`] : []), ...errs.slice(0, errRoom), total, `index: ${indexPath}`]
  return out.slice(0, limit)
}

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')

const CSS = `:root{--bg:#f5f5f7;--fg:#1d1d1f;--mut:#6e6e73;--card:#fff;--line:#d2d2d7;--ok:#2e9e5b;--chg:#d98a00;--bad:#d93a3a;--new:#3b7ddd}
@media (prefers-color-scheme:dark){:root{--bg:#131315;--fg:#f2f2f5;--mut:#9a9aa3;--card:#1c1c20;--line:#34343b}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:14px/1.4 system-ui,sans-serif;padding:16px;overflow-x:hidden}
h1{font-size:18px;margin:0 0 4px}h2{font-size:15px;margin:20px 0 8px}p{margin:0;color:var(--mut)}
.legend{display:flex;flex-wrap:wrap;gap:8px;margin-top:8px}.legend span{border-left:4px solid var(--c);padding-left:6px;color:var(--mut)}
.grid{display:flex;align-items:flex-start;gap:12px}.grid figure{min-width:0}@media (max-width:700px){.grid{flex-direction:column}.grid figure{flex:none!important;width:100%}}
figure{margin:0;background:var(--card);border:2px solid var(--line);border-radius:8px;overflow:hidden}
figure.changed{border-color:var(--chg)}figure.overflow,figure.console,figure.error{border-color:var(--bad)}figure.new{border-color:var(--new)}
figure img{display:block;width:100%;height:auto;background:#888}
figcaption{display:flex;flex-wrap:wrap;gap:6px;padding:6px 8px;font-size:12px;color:var(--mut)}
.tag{font-weight:600;color:var(--fg)}.tag.CHANGED{color:var(--chg)}.tag.OVERFLOW,.tag.CONSOLE,.tag.ERROR{color:var(--bad)}.tag.NEW{color:var(--new)}.tag.OK{color:var(--ok)}
.msg{padding:0 8px 8px;font-size:12px;color:var(--bad);word-break:break-word}
.fail{padding:24px 8px;text-align:center;color:var(--bad)}`

export function renderIndex({ tag, results, browser, date }) {
  const bad = results.filter(isFailure).length
  const changed = results.filter((r) => statusOf(r) === 'CHANGED').length
  const scenes = [...new Set(results.map((r) => r.scene))]
  const figure = (r) => {
    const st = statusOf(r)
    const name = imageName(r)
    const img = r.error ? '<div class="fail">Scene lỗi</div>' : `<a href="shots/${esc(name)}.png"><img src="shots/${esc(name)}.png" alt="${esc(name)}" loading="lazy"></a>`
    const diff = r.diffFile ? `<a href="shots/${esc(r.diffFile)}"><img src="shots/${esc(r.diffFile)}" alt="${esc(name)} diff" loading="lazy"></a>` : ''
    const flags = [r.overflow ? 'Cuộn ngang' : '', r.console?.length ? `Lỗi console ${r.console.length}` : ''].filter(Boolean).join(', ')
    const msg = r.error ?? r.console?.[0] ?? ''
    const head = `<figcaption><span class="tag ${st}">${st}</span><span>${esc(r.theme)}</span><span>${r.width}px</span>${flags ? `<span>${esc(flags)}</span>` : ''}</figcaption>`
    return `<figure class="${st.toLowerCase()}" style="flex:${r.width} 1 0">${head}${img}${diff}${msg ? `<div class="msg">${esc(msg)}</div>` : ''}</figure>`
  }
  const sections = scenes.map((id) => `<h2>${esc(id)}</h2><div class="grid">${results.filter((r) => r.scene === id).map(figure).join('')}</div>`).join('')
  const legend = '<div class="legend"><span style="--c:var(--ok)">Giống ảnh gốc</span><span style="--c:var(--chg)">Ảnh đổi</span><span style="--c:var(--new)">Chưa có ảnh gốc</span><span style="--c:var(--bad)">Cuộn ngang, lỗi console, scene lỗi</span></div>'
  const info = `${results.length} ảnh, ${changed} ảnh đổi, ${bad} lỗi. ${esc(browser)}, ${esc(date)}`
  return `<!doctype html><html lang="vi"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>UI shots ${esc(tag)}</title><style>${CSS}</style></head><body><h1>UI shots ${esc(tag)}</h1><p>${info}</p>${legend}${sections}</body></html>`
}
