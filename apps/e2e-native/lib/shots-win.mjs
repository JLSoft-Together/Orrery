import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'
import { ROOT } from './shots.mjs'

export const winDir = () => resolve(ROOT, '..', 'win')

export function winCaptureEnv(entries, capturedDir, env = process.env) {
  return { ...env, ORRERY_SCENES_OUT: capturedDir, ORRERY_SCENES_ONLY: entries.map((e) => e.name).join(',') }
}

export function captureWin(entries, capturedDir, { run = spawnSync, jobs = process.env.JIN_MAX_THREADS || '8', cwd = winDir(), log = console.log } = {}) {
  rmSync(capturedDir, { recursive: true, force: true })
  mkdirSync(capturedDir, { recursive: true })
  const args = ['test', '--locked', '-j', String(jobs), '--features', 'qa-shot', '--test', 'scene_shots', '--', '--ignored', '--nocapture']
  const r = run('cargo', args, { cwd, env: winCaptureEnv(entries, capturedDir), encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 })
  if (r.error) throw new Error(`cargo test: ${r.error.message}`)
  const errors = {}
  const tail = `${r.stdout || ''}${r.stderr || ''}`.split('\n').filter((l) => /^error|shot FAIL|panicked/.test(l)).slice(0, 5).join(' | ')
  for (const e of entries) {
    if (!existsSync(resolve(capturedDir, `${e.name}.png`))) errors[e.name] = `scene not rendered by scene_shots${tail ? ` (${tail})` : ''}`
  }
  if (r.status !== 0 && !Object.keys(errors).length) log(`cargo test exit ${r.status}`)
  return errors
}
