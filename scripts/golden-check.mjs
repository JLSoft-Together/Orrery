import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { actualLock, lockProblems, readLock, updateLock } from './lib/golden-lock.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
export const GOLDEN = path.join(ROOT, 'apps/core/crates/core-vm/tests/golden')
const USAGE = 'usage: node scripts/golden-check.mjs [--root <dir>] [--accept <module> --reason "<why>"]'

function opt(argv, name) {
  const i = argv.indexOf(name)
  return i >= 0 ? argv[i + 1] : undefined
}

export function main(argv, io = { log: console.log, err: console.error }, today = new Date().toLocaleDateString('sv-SE')) {
  const root = path.resolve(opt(argv, '--root') ?? GOLDEN)
  const accept = opt(argv, '--accept')
  if (!argv.includes('--accept')) {
    const problems = lockProblems(root)
    if (problems.length) {
      io.err(problems.join('\n'))
      return 1
    }
    io.log(`golden lock ok: ${Object.keys(readLock(root)).length} modules`)
    return 0
  }
  const reason = (opt(argv, '--reason') ?? '').trim()
  if (!accept || accept.startsWith('-') || !reason) {
    io.err(USAGE)
    return 2
  }
  const old = readLock(root)?.[accept]
  const have = actualLock(root)[accept]
  if (!old && !have) {
    io.err(`golden accept: unknown module ${accept}`)
    return 2
  }
  if (old && have && old.hash === have.hash && old.cases === have.cases) {
    io.log(`golden accept ${accept}: nothing to accept`)
    return 0
  }
  updateLock(root, [accept], [{ date: today, module: accept, old: old?.hash, next: have?.hash ?? '', changed: have?.cases ?? 0, reason }])
  io.log(`golden accepted ${accept}: lock and CHANGES.tsv updated`)
  return 0
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exit(main(process.argv.slice(2)))
