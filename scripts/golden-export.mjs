import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, isAbsolute, join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { actualLock, fieldDiff, lockProblems, readLock, updateLock } from './lib/golden-lock.mjs'

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const WEB = join(ROOT, 'apps/web')
const DEFAULT_OUT = join(ROOT, 'apps/core/crates/core-vm/tests/golden')
const TRUTH = join(ROOT, '.planning/native-ui/research/golden-spike-truth.json')
const TZS = ['Asia/Ho_Chi_Minh', 'America/Los_Angeles']
const FORMAT = 'orrery-golden/1'

const args = process.argv.slice(2)
const flag = (n) => args.includes(n)
const opt = (n) => {
  const i = args.indexOf(n)
  return i >= 0 ? args[i + 1] : undefined
}
const accept = opt('--accept')
const bless = opt('--bless')
const reason = (opt('--reason') ?? '').trim()
const mode = flag('--check') ? 'check' : flag('--spike') ? 'spike' : flag('--diff') ? 'diff' : accept ? 'accept' : bless ? 'bless' : 'write'
const only = mode === 'diff' || mode === 'accept' ? (accept ?? opt('--module')) : undefined
const today = new Date().toLocaleDateString('sv-SE')
const outArg = opt('--out')
if (outArg !== undefined && (outArg === '' || outArg.startsWith('-'))) throw new Error('--out needs a directory path not starting with -')
const outDir = resolve(outArg ?? DEFAULT_OUT)

const { GOLDEN_TARGETS } = await import(pathToFileURL(join(WEB, 'src/golden/targets.ts')).href)

const sha = (s) => `sha256:${createHash('sha256').update(s).digest('hex')}`
const slug = (s) =>
  s
    .normalize('NFKD')
    .replace(/[̀-ͯ]/g, '')
    .toLowerCase()
    .replace(/đ/g, 'd')
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 80) || 'case'
const tzSlug = (tz) => tz.replace(/[^A-Za-z0-9]+/g, '-')
const esc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')

function balanced(text, from) {
  let depth = 0
  let started = false
  let quote = null
  for (let i = from; i < text.length; i++) {
    const c = text[i]
    if (quote) {
      if (c === '\\') i++
      else if (c === quote) quote = null
      continue
    }
    if (c === "'" || c === '"' || c === '`') quote = c
    else if (c === '(' || c === '{' || c === '[') {
      depth++
      started = true
    } else if (c === ')' || c === '}' || c === ']') {
      depth--
      if (started && depth === 0) return text.slice(from, i + 1)
    }
  }
  return text.slice(from)
}

const fileCache = new Map()
const readSrc = (rel) => {
  if (!fileCache.has(rel)) fileCache.set(rel, readFileSync(join(WEB, rel), 'utf8'))
  return fileCache.get(rel)
}

function locateTest(testPath, name) {
  const text = readSrc(testPath)
  const re = new RegExp(`\\b(?:it|test)(?:\\.\\w+)?\\(\\s*(['"\`])${esc(name)}\\1`)
  const m = re.exec(text)
  if (!m || [...text.matchAll(new RegExp(re.source, 'g'))].length > 1) return null
  const body = balanced(text, text.indexOf('(', m.index))
  return { line: text.slice(0, m.index).split('\n').length, hash: sha(body) }
}

function hashRef(ref) {
  const m = /^(.*):(\d+)$/.exec(ref)
  if (!m) return null
  const rel = m[1].replace(/^apps\/web\//, '')
  const abs = resolve(WEB, rel)
  if (isAbsolute(rel) || abs !== WEB && !abs.startsWith(`${WEB}/`)) return null
  const lines = readSrc(rel).split('\n')
  const start = Number(m[2]) - 1
  if (start >= lines.length) return null
  if (!lines[start].includes('{')) return sha(lines[start])
  const offset = lines.slice(0, start).join('\n').length + (start ? 1 : 0)
  return sha(balanced(lines.join('\n'), offset + lines[start].indexOf('{')))
}

function runVitest(tz, vmode, outTmp) {
  const files = [...new Set(GOLDEN_TARGETS.filter((t) => !only || t.module === only).flatMap((t) => t.tests))]
  const r = spawnSync(
    process.execPath,
    [join(ROOT, 'node_modules/vitest/vitest.mjs'), 'run', ...files, '--reporter=dot', `--maxWorkers=${process.env.JIN_MAX_THREADS || 2}`],
    { cwd: WEB, env: { ...process.env, TZ: tz, ORRERY_GOLDEN: vmode, ORRERY_GOLDEN_OUT: outTmp }, encoding: 'utf8' },
  )
  if (r.status !== 0) {
    process.stderr.write(`${r.stdout}\n${r.stderr}\n${r.error ?? ''}\n`)
    throw new Error(`vitest failed under TZ=${tz}`)
  }
  const records = []
  if (existsSync(outTmp)) for (const f of readdirSync(outTmp)) records.push(...JSON.parse(readFileSync(join(outTmp, f), 'utf8')))
  return records
}

function buildCases(records, tz) {
  const byTest = new Map()
  for (const r of records) {
    const k = `${r.module}\u0000${r.testPath}\u0000${r.testName}`
    byTest.set(k, [...(byTest.get(k) ?? []), r])
  }
  const cases = []
  const used = new Map()
  for (const group of [...byTest.values()].sort((a, b) => (a[0].testPath + a[0].testName).localeCompare(b[0].testPath + b[0].testName))) {
    const multi = group.length > 1
    for (const r of group) {
      const short = r.testName.split(' > ').pop()
      const base = slug(short) + (multi ? `--${slug(r.fn)}` : '')
      const ukey = `${r.module}/${base}`
      const n = (used.get(ukey) ?? 0) + 1
      used.set(ukey, n)
      const name = n > 1 ? `${base}-${n}` : base
      const loc = locateTest(r.testPath, short)
      if (!loc) throw new Error(`cannot locate it('${short}') in ${r.testPath} (name not matched or duplicated)`)
      const c = {
        format: FORMAT,
        module: r.module,
        fn: r.fn,
        case: name,
        source: `apps/web/${r.testPath}:${loc.line}`,
        sourceHash: loc.hash,
        env: { tz, now: r.env.now, locale: r.env.locale },
      }
      if (r.calls.length === 1) {
        c.input = r.calls[0].input
        c.output = r.calls[0].output ?? null
      } else c.steps = r.calls.map((x) => ({ input: x.input, output: x.output ?? null }))
      c.asserted = r.asserted
      c.compare = { float: 1e-9, unordered: [], known_diff: [] }
      cases.push(c)
    }
  }
  return cases
}

const core2 = (c) => ({ ...c, env: { tz: c.env.tz, now: c.env.now } })
const core = (c) => JSON.stringify(core2(c))
const fileFor = (c, tzFree) => join(outDir, c.module, `${c.case}${tzFree ? '' : `@${tzSlug(c.env.tz)}`}.json`)

function collect() {
  const tmp = mkdtempSync(join(tmpdir(), 'orrery-golden-'))
  try {
    const perTz = {}
    for (const tz of TZS) {
      const sub = join(tmp, tzSlug(tz))
      perTz[tz] = buildCases(runVitest(tz, mode === 'check' ? 'check' : 'write', sub).filter((r) => !only || r.module === only), tz)
    }
    return perTz
  } finally {
    rmSync(tmp, { recursive: true, force: true })
  }
}

const tzFreeOf = (m) => GOLDEN_TARGETS.find((t) => t.module === m)?.tzFree === true

function planFiles(perTz) {
  const planned = new Map()
  const problems = []
  const [primary, ...others] = TZS
  const sig = (c) => JSON.stringify({ i: c.input, o: c.output, s: c.steps, a: c.asserted })
  for (const tz of TZS) {
    const mine = perTz[tz]
    for (const c of mine) {
      if (!tzFreeOf(c.module)) continue
      const twinTz = tz === primary ? others[0] : primary
      const twin = perTz[twinTz].find((x) => x.module === c.module && x.case === c.case)
      if (!twin) problems.push(`tz_free ${c.module}/${c.case}: present under ${tz}, missing under ${twinTz}`)
      else if (sig(twin) !== sig(c)) problems.push(`tz_free ${c.module}/${c.case}: output or asserted differs between ${tz} and ${twinTz}`)
    }
  }
  for (const c of perTz[primary]) if (tzFreeOf(c.module)) planned.set(fileFor(c, true), c)
  for (const tz of TZS) for (const c of perTz[tz]) if (!tzFreeOf(c.module)) planned.set(fileFor(c, false), c)
  return { planned, problems }
}

function existingFiles() {
  const out = []
  if (!existsSync(outDir)) return out
  for (const d of readdirSync(outDir, { withFileTypes: true }))
    if (d.isDirectory() && GOLDEN_TARGETS.some((t) => t.module === d.name) || d.isDirectory() && d.name === 'handwritten')
      for (const f of readdirSync(join(outDir, d.name))) if (f.endsWith('.json')) out.push(join(outDir, d.name, f))
  return out
}

const isHand = (file) => JSON.parse(readFileSync(file, 'utf8')).source === 'handwritten'

function checkHandwritten(problems) {
  for (const f of existingFiles()) {
    const c = JSON.parse(readFileSync(f, 'utf8'))
    if (c.source !== 'handwritten') continue
    if (!c.sourceRef) problems.push(`${f}: handwritten case without sourceRef`)
    else if (/(^|\/)\.\.(\/|:)/.test(c.sourceRef) || isAbsolute(c.sourceRef)) problems.push(`${f}: sourceRef must stay inside apps/web`)
    else if (hashRef(c.sourceRef) !== c.sourceHash) problems.push(`${f}: sourceHash changed at ${c.sourceRef}, review the case again`)
  }
}

function spike(perTz) {
  const truth = JSON.parse(readFileSync(TRUTH, 'utf8'))
  const norm = (p) => p.replace(/\[\d+\]/g, '[]')
  let tp = 0
  let fp = 0
  let fn = 0
  const rows = []
  for (const c of perTz[TZS[0]]) {
    const key = `${c.module}|${c.source.split(':')[0].split('/').pop()}|${c.case}|${c.fn}`
    const t = truth[key]
    if (!t) {
      rows.push(`NO TRUTH ${key}`)
      continue
    }
    const got = new Set(c.asserted.map(norm))
    const want = new Set(t)
    const hit = [...got].filter((x) => want.has(x))
    const extra = [...got].filter((x) => !want.has(x))
    const miss = [...want].filter((x) => !got.has(x))
    tp += hit.length
    fp += extra.length
    fn += miss.length
    rows.push(`${extra.length + miss.length === 0 ? 'OK  ' : 'DIFF'} ${key} hit=${hit.length} extra=[${extra}] miss=[${miss}]`)
  }
  console.log(rows.join('\n'))
  const recall = tp / (tp + fn)
  const precision = tp / (tp + fp)
  const jaccard = tp / (tp + fp + fn)
  console.log(`fields truth=${tp + fn} captured=${tp + fp} correct=${tp} extra=${fp} missed=${fn}`)
  console.log(`recall=${(recall * 100).toFixed(1)}% precision=${(precision * 100).toFixed(1)}% jaccard=${(jaccard * 100).toFixed(1)}%`)
}

if (mode === 'bless') {
  if (!bless || !reason) throw new Error('--bless <module> needs --reason "<one sentence>"')
  const cargoArgs = ['run', '--locked', '-q', '-j', process.env.JIN_MAX_THREADS || '2', '-p', 'core-vm', '--features', 'bless', '--bin', 'golden-bless', '--', '--module', bless, '--reason', reason]
  if (flag('--dry')) cargoArgs.push('--dry')
  cargoArgs.push('--date', today)
  if (outArg) cargoArgs.push('--dir', outDir)
  process.exit(spawnSync('cargo', cargoArgs, { cwd: join(ROOT, 'apps/core'), stdio: 'inherit' }).status ?? 1)
}
if (mode === 'accept' && (!reason || !GOLDEN_TARGETS.some((t) => t.module === accept))) throw new Error('--accept <module> needs a known module and --reason "<one sentence>"')

const perTz = collect()

if (mode === 'spike') {
  spike(perTz)
  process.exit(0)
}

const { planned, problems } = planFiles(perTz)
checkHandwritten(problems)

function classify(module) {
  const add = []
  const mod = []
  const del = []
  for (const [file, c] of planned) {
    if (module && c.module !== module) continue
    if (!existsSync(file)) add.push(file)
    else if (core(JSON.parse(readFileSync(file, 'utf8'))) !== core(c)) mod.push(file)
  }
  for (const f of existingFiles()) if (!isHand(f) && !planned.has(f) && (!module || dirname(f) === join(outDir, module))) del.push(f)
  return { add, mod, del }
}

const rel = (f) => f.slice(outDir.length + 1)
const writeCase = (file, c) => {
  mkdirSync(dirname(file), { recursive: true })
  writeFileSync(file, `${JSON.stringify(c, null, 2)}\n`)
}
const lockHash = (m) => actualLock(outDir)[m]?.hash

if (mode === 'check') {
  const have = existingFiles().filter((f) => !isHand(f))
  for (const [file, c] of planned) {
    if (!existsSync(file)) problems.push(`missing ${file}`)
    else {
      const disk = JSON.parse(readFileSync(file, 'utf8'))
      if (core(disk) !== core(c)) problems.push(`stale ${file}${disk.sourceHash !== c.sourceHash ? ' (sourceHash changed)' : ''}`)
    }
  }
  for (const f of have) if (!planned.has(f)) problems.push(`orphan ${f}`)
  problems.push(...lockProblems(outDir))
  if (problems.length) {
    console.error(problems.join('\n'))
    console.error(`golden check FAILED (${problems.length})`)
    process.exit(1)
  }
  console.log(`golden check ok: ${planned.size} generated, ${existingFiles().length - planned.size} handwritten, lock ok`)
} else if (mode === 'diff') {
  const { add, mod, del } = classify(only)
  for (const f of add) console.log(`new     ${rel(f)}`)
  for (const f of del) console.log(`removed ${rel(f)}`)
  for (const f of mod) {
    const disk = JSON.parse(readFileSync(f, 'utf8'))
    console.log(`changed ${rel(f)}`)
    for (const d of fieldDiff(core2(disk), core2(planned.get(f))).slice(0, 12)) console.log(`  ${d.path}: ${JSON.stringify(d.old)} -> ${JSON.stringify(d.next)}`.slice(0, 200))
  }
  console.log(`golden diff${only ? ` ${only}` : ''}: ${add.length} new, ${mod.length} changed, ${del.length} removed`)
} else if (mode === 'accept') {
  const { add, mod, del } = classify(accept)
  if (problems.length) {
    console.error(problems.join('\n'))
    process.exit(1)
  }
  if (!add.length && !mod.length && !del.length) {
    console.log(`golden accept ${accept}: nothing to accept`)
    process.exit(0)
  }
  const old = readLock(outDir)?.[accept]?.hash
  for (const f of [...add, ...mod]) writeCase(f, planned.get(f))
  for (const f of del) rmSync(f)
  updateLock(outDir, [accept], [{ date: today, module: accept, old, next: lockHash(accept), changed: add.length + mod.length + del.length, reason }])
  console.log(`golden accepted ${accept}: ${add.length} new, ${mod.length} changed, ${del.length} removed; lock and CHANGES.tsv updated`)
} else {
  if (problems.length) {
    console.error(problems.join('\n'))
    process.exit(1)
  }
  const { add, mod, del } = classify()
  if (mod.length || del.length) {
    console.error([...mod.map((f) => `changed ${rel(f)}`), ...del.map((f) => `removed ${rel(f)}`)].join('\n'))
    console.error('existing cases would change: nothing written. Review with --diff --module <m>, then --accept <m> --reason "<why>"')
    process.exit(1)
  }
  for (const f of add) writeCase(f, planned.get(f))
  if (!readLock(outDir)) {
    const all = Object.keys(actualLock(outDir))
    updateLock(outDir, all, [{ date: today, module: '*', old: '', next: '', changed: all.length, reason: 'bootstrap golden.lock' }])
  } else if (add.length) {
    const byModule = {}
    for (const f of add) byModule[planned.get(f).module] = (byModule[planned.get(f).module] ?? 0) + 1
    const rows = Object.entries(byModule).map(([m, n]) => ({ date: today, module: m, old: readLock(outDir)[m]?.hash, next: lockHash(m), changed: n, reason: `add ${n} case(s)` }))
    updateLock(outDir, Object.keys(byModule), rows)
  }
  console.log(`golden written: ${add.length} new case(s), ${planned.size - add.length} unchanged, to ${outDir}`)
}
