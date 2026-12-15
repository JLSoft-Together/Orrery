// v38 multi-project: project rail, project-scoped strip (Spaces), needs-you list, rail column.
const { execFileSync } = require('node:child_process')
const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')
const { launch, OUT } = require('./cdp.cjs')
const S = `document.querySelector('#app').__vue_app__.config.globalProperties.$pinia._s`
const W = `${S}.get('workspace')`
const NAV = `document.querySelector('nav[aria-label=Projects]')`
const STRIP = `document.querySelector('[role=tablist][aria-label=Terminals]')`
const results = []
const check = (name, ok, extra = '') => { results.push(`${ok ? 'PASS' : 'FAIL'} ${name}${extra ? ' — ' + extra : ''}`); console.log(results.at(-1)) }
const ALT = 1, CTRL = 2, SHIFT = 8

const BASE = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'ccm-e2e-rail-')))
const A = path.join(BASE, 'alpha')
const B = path.join(BASE, 'beta')
fs.mkdirSync(A)
fs.mkdirSync(B)
fs.writeFileSync(path.join(A, 'x.txt'), 'hello\n')
let hasGit = true
try {
  execFileSync('git', ['init', '-q'], { cwd: A, stdio: 'pipe' })
} catch {
  hasGit = false
}

async function run(app) {
  const { evaluate, waitFor, shot, sleep, cmd, key } = app
  const chord = async (k, code, vk, mods) => {
    await cmd('Input.dispatchKeyEvent', { type: 'rawKeyDown', key: k, code, windowsVirtualKeyCode: vk, modifiers: mods })
    await cmd('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, windowsVirtualKeyCode: vk, modifiers: mods })
    await sleep(300)
  }
  await waitFor(`!!window.ccmDesktop && !!${S}.get('ui')`, 30000, 'app ready')
  await evaluate(`localStorage.setItem('ccm.tourDone','1'); localStorage.setItem('ccm.locale','en'); localStorage.setItem('ccm.whatsNew.seen','${require('../package.json').version}'); localStorage.setItem('ccm.setupDone','1'); localStorage.setItem('ccm.tourWorkspaceDone','1'); localStorage.setItem('ccm.workspace.preset','shell'); localStorage.setItem('ccm.theme','dark'); localStorage.setItem('ccm.workspace.sidebar','1'); localStorage.removeItem('ccm.workspace.railOrder')`)
  await cmd('Page.reload')
  await sleep(1500)
  await waitFor(`!!${S}.get('ui')`, 30000, 'reloaded')
  await evaluate(`${S}.get('ui').view = 'workspace'`)
  await waitFor(`!!document.querySelector('[data-launch-row]')`, 15000, 'picker')

  await evaluate(`${W}.open('shell', ${JSON.stringify(A)}, undefined, { tab: true })`)
  await evaluate(`${W}.open('shell', ${JSON.stringify(B)}, undefined, { tab: true })`)
  await evaluate(`${W}.open('shell', ${JSON.stringify(A)}, undefined, { tab: true })`)
  await waitFor(`${W}.panes.length === 3 && ${W}.panes.every((p) => p.state === 'running')`, 25000, 'three shells')
  await sleep(1500)

  // --- Rail ---
  const names = await evaluate(`[...${NAV}.querySelectorAll('[data-rail-name]')].map((n) => n.textContent.trim())`)
  check('rail shows one cluster per project', JSON.stringify(names) === JSON.stringify(['alpha', 'beta']), JSON.stringify(names))
  check('rail rows: one per tab without agents', (await evaluate(`${NAV}.querySelectorAll('[data-side-row]').length`)) === 3)
  check('every tab is bound to its project', await evaluate(`${W}.tabs.every((t) => !!t.project)`))

  // --- Spaces: strip scoped to the active tab's project ---
  const drawn = () => evaluate(`${STRIP}.querySelectorAll('[role=tab]').length`)
  check('strip shows only the active project tabs (alpha: 2)', (await drawn()) === 2, String(await drawn()))
  check('strip has no project chip while only one project shows', await evaluate(`!document.querySelector('[data-strip-project]')`))
  await evaluate(`${W}.activateTab(${W}.tabs[0].key)`)
  await sleep(200)
  await chord('2', 'Digit2', 50, CTRL | ALT)
  check('Ctrl+Alt+2 = second tab of this project', await evaluate(`${W}.activeTab.key === ${W}.tabs[2].key`))
  await cmd('Input.dispatchKeyEvent', { type: 'rawKeyDown', key: 'Control', code: 'ControlLeft', windowsVirtualKeyCode: 17, modifiers: CTRL })
  await chord('Tab', 'Tab', 9, CTRL)
  await sleep(100)
  check('Ctrl+Tab held lists the recent tabs of this project', (await evaluate(`document.querySelectorAll('[data-overview-card]').length`)) === 2)
  await cmd('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Control', code: 'ControlLeft', windowsVirtualKeyCode: 17, modifiers: 0 })
  await sleep(200)
  check('Ctrl+Tab goes to the recent tab of the project', await evaluate(`${W}.activeTab.key === ${W}.tabs[0].key`))
  await evaluate(`${W}.activate(${W}.panes[1].key)`)
  await sleep(300)
  check('switching to beta draws its single tab', (await drawn()) === 1, String(await drawn()))
  await shot('rail-01-spaces')

  await evaluate(`${W}.activate(${W}.panes[0].key)`)
  await evaluate(`document.querySelector('.xterm-helper-textarea')?.focus()`)
  await chord('O', 'KeyO', 79, CTRL | SHIFT)
  await sleep(500)
  check('Ctrl+Shift+O no longer opens anything', await evaluate(`!document.querySelector('[data-mission]')`))
  check('the project label on the strip is a plain label', await evaluate(`document.querySelector('[data-strip-project]')?.tagName !== 'BUTTON'`))

  // --- Needs-you list --- (focus elsewhere: the focused pane clears its own attention)
  await evaluate(`${W}.activate(${W}.panes[0].key)`)
  await sleep(200)
  await evaluate(`${W}.update(${W}.panes[1].key, { attention: 'waiting' }); ${W}.update(${W}.panes[2].key, { attention: 'waiting' })`)
  await sleep(300)
  await evaluate(`document.querySelector('[data-inbox-chip]').click()`)
  await waitFor(`!!document.querySelector('[data-inbox] [role=listbox]')`, 5000, 'needs list')
  check('chip opens a list of who needs you', (await evaluate(`document.querySelectorAll('[data-inbox] [role=option]').length`)) === 2, await evaluate(`JSON.stringify({ opts: [...document.querySelectorAll('[data-inbox] [role=option]')].map((o) => o.textContent.trim().slice(0, 60)), panes: ${W}.panes.map((p) => [p.kind, p.preset, p.state, p.attention]) })`))
  await shot('rail-03-needs')
  const second = await evaluate(`(() => { const o = document.querySelectorAll('[data-inbox] [role=option]')[1]; return o.dataset.pane })()`)
  await key('ArrowDown', 'ArrowDown', 40)
  await key('Enter', 'Enter', 13)
  await sleep(300)
  check('↓ + Enter focuses the second entry', !!second && !(await evaluate(`!!document.querySelector('[data-inbox]')`)) && [await evaluate(`${W}.panes[1].key`), await evaluate(`${W}.panes[2].key`)].includes(await evaluate(`${W}.activeKey`)))

  // --- Waiting sessions from the collector (agent rows), oldest first ---
  const T = `${S}.get('terminals')`
  await evaluate(`(() => {
    const ago = (min) => new Date(Date.now() - min * 60000).toISOString()
    for (const p of ${W}.panes) ${W}.update(p.key, { attention: undefined })
    ${T}.upsert({ id: 'e2e-newer', title: 'e2e-newer', status: 'waiting', statusSince: ago(1) })
    ${T}.upsert({ id: 'e2e-older', title: 'e2e-older', status: 'waiting', statusSince: ago(10) })
    ${W}.update(${W}.panes[1].key, { preset: 'claude', terminalId: 'e2e-newer' })
    ${W}.update(${W}.panes[2].key, { preset: 'claude', terminalId: 'e2e-older' })
  })()`)
  await sleep(400)
  await evaluate(`document.querySelector('[data-inbox-chip]').click()`)
  await waitFor(`!!document.querySelector('[data-inbox] [role=listbox]')`, 5000, 'needs list (sessions)')
  const order = await evaluate(`[...document.querySelectorAll('[data-inbox] [role=option]')].map((o) => o.textContent.match(/e2e-(?:older|newer)/)?.[0] ?? '')`)
  check('waiting sessions are listed oldest first', JSON.stringify(order) === JSON.stringify(['e2e-older', 'e2e-newer']), JSON.stringify(order))
  await key('Escape', 'Escape', 27)
  await evaluate(`(() => {
    for (const p of ${W}.panes.slice(1, 3)) ${W}.update(p.key, { preset: 'shell', terminalId: undefined })
    ${T}.remove('e2e-newer')
    ${T}.remove('e2e-older')
  })()`)
  await sleep(300)

  // --- v43 context menus: project header, keyboard, Copy path, row Split right, Close project, empty space ---
  const MENU = `document.querySelector('[data-context-menu]')`
  const headOf = (name) => `[...${NAV}.querySelectorAll('[data-side-head]')].find((h) => h.querySelector('[data-rail-name]')?.textContent.trim() === ${JSON.stringify(name)})`
  const rightClick = (sel) => evaluate(`(() => { const el = ${sel}; const r = el.getBoundingClientRect(); el.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: r.left + 20, clientY: r.top + 10, button: 2 })); return true })()`)
  const item = (id) => `document.querySelector('[data-context-menu] [data-menu-id=${JSON.stringify(id)}], [data-context-submenu] [data-menu-id=${JSON.stringify(id)}]')`
  await rightClick(headOf('alpha'))
  await waitFor(`!!${MENU}`, 5000, 'project menu')
  check('right-click on a project header opens its menu', await evaluate(`['new', 'copy-path', 'move-up', 'close-project'].every((id) => !!document.querySelector('[data-context-menu] [data-menu-id="' + id + '"]'))`))
  await shot('rail-05-project-menu')
  await cmd('Page.bringToFront')
  await evaluate(`${item('copy-path')}.click()`)
  await waitFor(`!${MENU}`, 3000, 'menu closed after pick')
  const copied = await evaluate(`navigator.clipboard.readText().catch((e) => 'ERR ' + e.message)`)
  const status = await evaluate(`${NAV}.querySelector('p[data-rail-status]')?.textContent.trim() ?? ''`)
  check('Copy path copies the project folder and says so', status === 'Path copied' && (copied === A || String(copied).startsWith('ERR')), `${status} / ${copied}`)

  const firstRow = `${NAV}.querySelector('[data-group] [data-side-row]')`
  const rowTab = await evaluate(`(() => { const k = ${firstRow}.dataset.sidePane; return ${W}.tabs.findIndex((t) => JSON.stringify(t.root).includes(k)) })()`)
  const leavesBefore = await evaluate(`JSON.stringify(${W}.tabs[${rowTab}].root).split('"pane"').length - 1`)
  await rightClick(`${firstRow}.closest('[data-rail-row]')`)
  await waitFor(`!!${MENU}`, 5000, 'row menu')
  check('right-click on a row opens the row menu', await evaluate(`['focus', 'split-right', 'copy-cwd', 'close'].every((id) => !!document.querySelector('[data-context-menu] [data-menu-id="' + id + '"]'))`))
  await evaluate(`${item('split-right')}.click()`)
  await waitFor(`!!document.querySelector('[data-context-submenu]')`, 3000, 'split submenu')
  await evaluate(`${item('split:row:shell')}.click()`)
  await waitFor(`JSON.stringify(${W}.tabs[${rowTab}].root).split('"pane"').length - 1 === ${leavesBefore + 1}`, 5000, 'split right')
  check('row menu Split right ▸ Shell adds a pane to that tab', true)
  await shot('rail-06-row-split')

  const G = path.join(BASE, 'gamma')
  fs.mkdirSync(G)
  await evaluate(`${W}.open('shell', ${JSON.stringify(G)}, undefined, { tab: true })`)
  await waitFor(`!!${headOf('gamma')}`, 10000, 'gamma cluster')
  await rightClick(headOf('gamma'))
  await waitFor(`!!${MENU}`, 5000, 'gamma menu')
  await evaluate(`${item('close-project')}.click()`)
  await sleep(500)
  if (await evaluate(`!!${W}.pendingClose`)) await evaluate(`${W}.confirmClose()`)
  await waitFor(`!${W}.tabs.some((t) => (t.project ?? '').endsWith('gamma'))`, 5000, 'gamma closed')
  check('Close project from the menu closes its tabs', true)
  await evaluate(`${W}.forget(${JSON.stringify(G)})`)
  await sleep(300)

  await evaluate(`(() => { const l = ${NAV}.querySelector('.overflow-y-auto'); const r = l.getBoundingClientRect(); l.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: r.left + 20, clientY: r.bottom - 4 })) })()`)
  await waitFor(`!!${MENU}`, 5000, 'empty menu')
  check('right-click on empty rail space offers Collapse all', await evaluate(`!!${item('collapse-all')}`))
  await key('Escape', 'Escape', 27)
  await waitFor(`!${MENU}`, 3000, 'empty menu closed')

  if (!hasGit) check('git available for the repo fixture', false, 'git not found')
}

;(async () => {
  const app = await launch(process.argv[2] ? { exe: process.argv[2] } : {})
  try {
    await run(app)
  } catch (e) {
    check('run', false, e.message)
    await app.shot('rail-99-error').catch(() => {})
  } finally {
    app.stop()
    fs.writeFileSync(path.join(OUT, 'results-rail.txt'), results.join('\n'))
    try {
      fs.rmSync(BASE, { recursive: true, force: true })
    } catch {}
    process.exit(0)
  }
})()
