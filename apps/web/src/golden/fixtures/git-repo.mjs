import { execFileSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, rmSync, unlinkSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const run = (cwd, ...args) =>
  execFileSync('git', ['-c', 'user.name=fixture', '-c', 'user.email=fixture@example.invalid', '-c', 'commit.gpgsign=false', '-c', 'core.autocrlf=false', ...args], { cwd, encoding: 'utf8' })

const body = (i, lines) => Array.from({ length: lines }, (_, n) => `line ${i}.${n} ${'abcdefghij'.repeat(1 + ((i + n) % 4))}`).join('\n') + '\n'

export function makeGitRepo({ files = 30, dir } = {}) {
  const root = dir ? resolve(dir) : mkdtempSync(join(tmpdir(), 'orrery-git-repo-'))
  mkdirSync(root, { recursive: true })
  run(root, 'init', '-q', '-b', 'main')
  const tracked = Array.from({ length: files }, (_, i) => `src/m${String(i % 6)}/file${String(i).padStart(2, '0')}.ts`)
  tracked.forEach((p, i) => {
    mkdirSync(dirname(join(root, p)), { recursive: true })
    writeFileSync(join(root, p), body(i, 20 + (i % 7) * 10))
  })
  run(root, 'add', '-A')
  run(root, 'commit', '-q', '-m', 'initial')
  tracked.forEach((p, i) => {
    const kind = i % 10
    if (kind === 9) unlinkSync(join(root, p))
    else if (kind === 8) run(root, 'mv', p, p.replace('.ts', '.renamed.ts'))
    else if (kind === 7) writeFileSync(join(root, p), body(i, 5))
    else writeFileSync(join(root, p), body(i, 20 + (i % 7) * 10).replace(/line (\d+)\.(\d+)/g, (m, a, b) => (Number(b) % 5 === 0 ? `edit ${a}.${b}` : m)))
  })
  writeFileSync(join(root, 'src/added-new.ts'), body(99, 12))
  return { root, cleanup: () => rmSync(root, { recursive: true, force: true }) }
}

export function bigDiffText({ lines = 20000 } = {}) {
  const out = ['diff --git a/big.txt b/big.txt', '--- a/big.txt', '+++ b/big.txt']
  let at = 1
  while (out.length < lines + 3) {
    out.push(`@@ -${at},6 +${at},7 @@`, ' ctx a', ' ctx b', '-old line', '+new line', '+added line', ' ctx c', ' ctx d')
    at += 40
  }
  return out.join('\n') + '\n'
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const { root } = makeGitRepo({ dir: process.argv[2] })
  console.log(root)
}
