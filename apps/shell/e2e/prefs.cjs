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

const EXE = process.argv[2] ? { exe: process.argv[2] } : {}
const BACKUP = path.join(OUT, 'restore-backup.json')
const RS = { flag: '1', uni: 'Việt ✓ 日本 😀', json: '{"a":[1,"ồ",{"b":null}],"c":"日本"}', over: 'from-backup' }
const RS_BIG = 'ồ'.repeat(1500000)
const rsKey = (n) => `ccm.e2e.rs.${n}`
const rsNames = [...Object.keys(RS), 'keep', 'big']
const sameJson = (a, b) => {
  try {
    return JSON.stringify(JSON.parse(a)) === JSON.stringify(JSON.parse(b))
  } catch {
    return false
  }
}
const matches = (back) => Object.entries(RS).every(([n, v]) => (n === 'json' ? sameJson(back[rsKey(n)], v) : back[rsKey(n)] === v))

async function restoreScenario() {
  let app
  const writeBackup = () => {
    const local = Object.fromEntries([...Object.entries(RS).map(([n, v]) => [rsKey(n), v]), [rsKey('big'), RS_BIG]])
    fs.writeFileSync(BACKUP, JSON.stringify({ format: 'orrery-backup', version: 1, app: 'e2e', platform: 'win32', createdAt: new Date().toISOString(), local, files: {}, github: [] }))
  }
  writeBackup()
  app = await launch({ ...EXE, env: { CCM_E2E_BACKUP_FILE: BACKUP, CCM_E2E_CONFIRM: 'ok' } })
  try {
    await app.waitFor(ready, 30000, 'restore: app ready')
    await sleep(1500)
    await app.evaluate(`localStorage.setItem(${JSON.stringify(rsKey('keep'))}, 'stays'); localStorage.setItem(${JSON.stringify(rsKey('over'))}, 'old'); true`)
    await sleep(1200)
    check('restore: page keys reach prefs.json before the restore', fileValues()[rsKey('keep')] === 'stays' && fileValues()[rsKey('over')] === 'old')
    const preview = await app.evaluate(`window.ccmDesktop.backup.pick()`)
    check('restore: pick previews the backup', preview?.ok === true && preview.sections?.some((s) => s.id === 'settings' && s.count === 5), JSON.stringify(preview).slice(0, 200))
    const applied = await app.evaluate(`window.ccmDesktop.backup.apply(${JSON.stringify(preview?.token ?? '')}, ['settings'])`)
    check('restore: apply is stored by the host', applied?.ok === true && applied.stored === true, JSON.stringify(applied).slice(0, 120))
    check('restore: only the rejected key goes back to the page', JSON.stringify(Object.keys(applied?.local ?? {})) === JSON.stringify([rsKey('big')]), Object.keys(applied?.local ?? {}).join(','))
    const writeLocal = Object.entries(applied?.local ?? {}).map(([k, v]) => `localStorage.setItem(${JSON.stringify(k)}, ${JSON.stringify(v)})`).join(';')
    await app.evaluate(`${writeLocal || 'true'}; true`)
    await sleep(1200)
    const disk = fileValues()
    check('restore: prefs.json has every accepted backup key', matches(Object.fromEntries(rsNames.map((n) => [rsKey(n), disk[rsKey(n)]]))))
    check('restore: key outside the backup is kept on disk', disk[rsKey('keep')] === 'stays')
    check('restore: oversize key is not in prefs.json', disk[rsKey('big')] === undefined)
    app.stop()
    app = await launch({ keep: true, ...EXE })
    await app.waitFor(ready, 30000, 'restore: app ready again')
    await sleep(800)
    const back = JSON.parse(await app.evaluate(readKeys(rsNames.map(rsKey))))
    check('restore: relaunch has every backup key with the same value', matches(back), rsNames.map((n) => `${n}=${back[rsKey(n)] === null ? 'null' : back[rsKey(n)].length}`).join(','))
    check('restore: relaunch keeps the key outside the backup', back[rsKey('keep')] === 'stays')
    check('restore: relaunch keeps the oversize key the host refused', back[rsKey('big')] === RS_BIG)
    await app.evaluate(wipe)
    await sleep(500)
    app.stop()
    app = await launch({ keep: true, ...EXE })
    await app.waitFor(ready, 30000, 'restore: app ready after wipe')
    await sleep(800)
    const fromFile = JSON.parse(await app.evaluate(readKeys(rsNames.map(rsKey))))
    check('restore: backup keys and the other key come back from prefs.json alone', matches(fromFile) && fromFile[rsKey('keep')] === 'stays')
  } finally {
    app.stop()
  }
}

;(async () => {
  let app = await launch(EXE)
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
    app.stop()
    await restoreScenario()
  } catch (e) {
    check('run', false, String(e?.message ?? e))
  } finally {
    app.stop()
    const failed = results.filter((r) => r.startsWith('FAIL')).length
    console.log(`${results.length - failed} pass / ${failed} fail`)
    process.exit(failed ? 1 : 0)
  }
})()
