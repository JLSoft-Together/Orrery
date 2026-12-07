const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')
process.env.CCM_E2E_PORT = process.env.CCM_E2E_PORT || '4618'
process.env.CCM_E2E_DBG = process.env.CCM_E2E_DBG || '9618'
process.env.CCM_E2E_OUT = process.env.CCM_E2E_OUT || path.join(os.tmpdir(), 'ccm-e2e-v118')
const { launch, OUT } = require('./cdp.cjs')
const S = `document.querySelector('#app').__vue_app__.config.globalProperties.$pinia._s`
const W = `${S}.get('workspace')`
const ST = `${S}.get('workspaceStage')`
const results = []
const check = (name, ok, extra = '') => { results.push(`${ok ? 'PASS' : 'FAIL'} ${name}${extra ? ' - ' + extra : ''}`); console.log(results.at(-1)) }
const PREP = `localStorage.setItem('ccm.tourDone','1'); localStorage.setItem('ccm.locale','en'); localStorage.setItem('ccm.setupDone','1'); localStorage.setItem('ccm.tourWorkspaceDone','1')`
const BASE = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'ccm-e2e-118-')))
const DIRS = ['alpha', 'beta'].map((n) => path.join(BASE, n))
for (const d of DIRS) fs.mkdirSync(d, { recursive: true })

async function run() {
  const app = await launch({ ui: 'next', wsMode: 'stage', env: { CCM_VERIFY_PROCESSES: '0', CLAUDE_CONFIG_DIR: path.join(BASE, 'claude'), CCM_CODEX: '0', CCM_DEEPSEEK: '0' } })
  const { evaluate, waitFor, shot, sleep } = app
  const wait = (expr, ms, label) => waitFor(expr, ms, label).then(() => true, () => false)
  const inPane = (key) => `(() => { const el = document.activeElement; const p = document.querySelector('[data-pane-of="${key}"]')?.closest('[data-pane]'); return !!el && !!p && p.contains(el) })()`
  const pickOf = (key) => `(document.querySelector('[data-stage-row][data-pane="${key}"] [data-stage-pick]') ?? document.querySelector('[data-stage-chip="${key}"]')).click()`
  const xtermOf = (key) => `document.querySelector('[data-pane-of="${key}"]')?.closest('[data-pane]')?.querySelector('.xterm') ?? null`
  try {
    await waitFor(`!!window.ccmDesktop && !!${S}.get('ui')`, 30000, 'app ready')
    await evaluate(PREP)
    await app.cmd('Page.reload')
    await sleep(1500)
    await waitFor(`!!${S}.get('ui')`, 30000, 'reloaded')
    await evaluate(`${S}.get('ui').setView('workspace')`)

    check('stage is the default mode', (await evaluate(`${ST}.mode`)) === 'stage' && (await evaluate(`localStorage.getItem('ccm.ws.layoutMode')`)) !== 'grid')
    check('empty stage shows the add-project button', await wait(`!!document.querySelector('[data-stage-list] [data-stage-add]')`, 8000, 'stage add'))
    await evaluate(`document.querySelector('[data-stage-add]').click()`)
    check('"+ Add project" opens its popover', await wait(`!!document.querySelector('[data-stage-add-pop]')`, 4000, 'add pop'))
    await evaluate(`document.querySelector('[data-stage-add]').click()`)

    for (const d of DIRS) await evaluate(`${W}.open('shell', ${JSON.stringify(d)}, undefined, { tab: true })`)
    check('two shell panes running', await wait(`${W}.panes.length >= 2 && ${W}.panes.every((p) => p.state === 'running')`, 30000, 'running'))
    const keys = await evaluate(`${W}.panes.map((p) => p.key)`)
    const [a, b] = keys
    check('agent list groups panes by project', await wait(`document.querySelectorAll('[data-stage-project]').length >= 2 && document.querySelectorAll('[data-stage-row], [data-stage-chip]').length >= 2`, 8000, 'groups'))
    check('add-project button stays under the list', await evaluate(`!!document.querySelector('[data-stage-list] [data-stage-add]')`))
    await shot('v118-stage-list')

    await evaluate(`${pickOf(a)}`)
    check('picking agent A shows its terminal and focuses it', await wait(`${inPane(a)}`, 8000, 'focus A'))
    const elA = await evaluate(`(window.__e2eA = ${xtermOf(a)}) ? true : false`)
    check('terminal A has an xterm element', elA)

    await evaluate(`${pickOf(b)}`)
    check('picking agent B moves focus into B', await wait(`${inPane(b)}`, 8000, 'focus B'))
    await evaluate(`(window.__e2eB = ${xtermOf(b)}) ? true : false`)
    await evaluate(`${pickOf(a)}`)
    check('switching back to A focuses A', await wait(`${inPane(a)}`, 8000, 'focus A again'))
    check('xterm of A is the same element after switching away and back', await evaluate(`${xtermOf(a)} === window.__e2eA`))

    await evaluate(`${ST}.setCount(2)`)
    check('two-pane stage shows both terminals', await wait(`document.querySelectorAll('[data-pane-of]').length === 2`, 6000, 'two panes'))
    check('xterm A survives the 1 to 2 switch', await evaluate(`${xtermOf(a)} === window.__e2eA`))
    check('xterm B survives the 1 to 2 switch', await evaluate(`${xtermOf(b)} === window.__e2eB`))
    await shot('v118-stage-two')

    await evaluate(`${ST}.setMode('grid')`)
    check('grid mode shows both terminals and no stage list', await wait(`!document.querySelector('[data-stage-list]') && document.querySelectorAll('[data-pane-of]').length >= 2`, 6000, 'grid'))
    check('mode is persisted as grid', (await evaluate(`localStorage.getItem('ccm.ws.layoutMode')`)) === 'grid')
    check('xterm A survives stage to grid', await evaluate(`${xtermOf(a)} === window.__e2eA`))

    await evaluate(`${ST}.setMode('stage'); ${ST}.setCount(1)`)
    check('back in stage with the agent list', await wait(`!!document.querySelector('[data-stage-list]')`, 6000, 'stage again'))
    check('xterm A survives grid to stage', await evaluate(`${xtermOf(a)} === window.__e2eA`))
    await shot('v118-stage-back')
  } catch (e) {
    check('run', false, e.message)
    await shot('v118-stage-error').catch(() => {})
  } finally {
    app.stop()
    fs.writeFileSync(path.join(OUT, 'results-v118-stage.txt'), results.join('\n'))
    try { fs.rmSync(BASE, { recursive: true, force: true }) } catch {}
    process.exit(0)
  }
}
run()
