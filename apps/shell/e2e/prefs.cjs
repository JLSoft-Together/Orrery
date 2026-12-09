const fs = require('node:fs')
const path = require('node:path')
const { launch, sleep, OUT } = require('./cdp.cjs')

const DATA = path.join(OUT, 'run', 'data')
const FILE = path.join(DATA, 'prefs.json')
const results = []
const check = (name, ok, extra = '') => {
  results.push(`${ok ? 'PASS' : 'FAIL'} ${name}${extra ? ' - ' + extra : ''}`)
  console.log(results.at(-1))
}
const BIG = 'ồ'.repeat(400000)
const KEYS = { 'ccm.e2e.flag': '1', 'ccm.e2e.uni': 'Việt ✓ 日本', 'ccm.e2e.big': BIG, 'ccm.promptQueue.e2e': '[{"text":"x"}]' }
const ready = `!!window.ccmDesktop && document.readyState === 'complete'`
const wipe = `(() => { const f = document.createElement('iframe'); document.body.appendChild(f); f.contentWindow.Storage.prototype.clear.call(window.localStorage); f.remove(); return localStorage.length })()`
const readKeys = (names) => `JSON.stringify(Object.fromEntries(${JSON.stringify(names)}.map((k) => [k, localStorage.getItem(k)])))`
const fileValues = () => {
  try {
    return JSON.parse(fs.readFileSync(FILE, 'utf8')).values ?? {}
  } catch {
    return {}
  }
}

;(async () => {
  let app = await launch(process.argv[2] ? { exe: process.argv[2] } : {})
  try {
    await app.waitFor(ready, 30000, 'app ready')
    await sleep(1500)
    const setAll = Object.entries(KEYS).map(([k, v]) => `localStorage.setItem(${JSON.stringify(k)}, ${JSON.stringify(v)})`).join(';')
    await app.evaluate(`${setAll}; localStorage.setItem('ccm.e2e.gone', 'x'); localStorage.removeItem('ccm.e2e.gone'); true`)
    await sleep(1200)
    const disk = fileValues()
    check('setItem reaches prefs.json', Object.entries(KEYS).every(([k, v]) => disk[k] === v), Object.keys(disk).filter((k) => k.startsWith('ccm.e2e')).join(','))
    const tomb = JSON.parse(fs.readFileSync(FILE, 'utf8')).tombstones ?? {}
    check('removeItem writes a tombstone', typeof tomb['ccm.e2e.gone'] === 'string' && disk['ccm.e2e.gone'] === undefined)
    const left = await app.evaluate(wipe)
    check('localStorage wiped without telling Rust', left === 0 && fileValues()['ccm.e2e.flag'] === '1', `left ${left}`)
    await sleep(500)
    app.stop()
    app = await launch({ keep: true, ...(process.argv[2] ? { exe: process.argv[2] } : {}) })
    await app.waitFor(ready, 30000, 'app ready again')
    const back = JSON.parse(await app.evaluate(readKeys([...Object.keys(KEYS), 'ccm.e2e.gone'])))
    check('every key is back after losing localStorage', Object.entries(KEYS).every(([k, v]) => back[k] === v), Object.entries(back).map(([k, v]) => `${k}=${v === null ? 'null' : v.length}`).join(','))
    check('a removed key stays removed', back['ccm.e2e.gone'] === null)
    for (const ms of [50, 150, 240]) {
      const key = `ccm.e2e.kill${ms}`
      await app.evaluate(`localStorage.setItem(${JSON.stringify(key)}, '${ms}'); true`)
      await sleep(ms)
      app.stop()
      app = await launch({ keep: true, ...(process.argv[2] ? { exe: process.argv[2] } : {}) })
      await app.waitFor(ready, 30000, `ready after kill ${ms}`)
      await sleep(800)
      const page = await app.evaluate(`localStorage.getItem(${JSON.stringify(key)})`)
      check(`kill -9 ${ms} ms after setItem keeps the value`, page === String(ms) && fileValues()[key] === String(ms), `page ${page}, file ${fileValues()[key] ?? 'none'}`)
    }
  } catch (e) {
    check('run', false, String(e?.message ?? e))
  } finally {
    app.stop()
    const failed = results.filter((r) => r.startsWith('FAIL')).length
    console.log(`${results.length - failed} pass / ${failed} fail`)
    process.exit(failed ? 1 : 0)
  }
})()
