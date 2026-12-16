import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'
import { ROOT } from './shots.mjs'

export const macDir = () => resolve(ROOT, '..', 'mac')

export function macCaptureEnv(entries, capturedDir, env = process.env) {
  return {
    ...env,
    ORRERY_SCENES_OUT: capturedDir,
    ORRERY_SCENES_ONLY: entries.map((e) => e.name).join(','),
    ORRERY_SCENES_LOCALES: [...new Set(entries.map((e) => e.locale))].join(','),
  }
}

export function captureMac(entries, capturedDir, { run = spawnSync, jobs = process.env.JIN_MAX_THREADS || '4', cwd = macDir(), log = console.log } = {}) {
  rmSync(capturedDir, { recursive: true, force: true })
  mkdirSync(capturedDir, { recursive: true })
  const r = run('swift', ['test', '--filter', 'SceneSnapshotTests', '-j', String(jobs)], {
    cwd,
    env: macCaptureEnv(entries, capturedDir),
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
  })
  if (r.error) throw new Error(`swift test: ${r.error.message}`)
  const errors = {}
  const tail = `${r.stdout || ''}${r.stderr || ''}`.split('\n').filter((l) => /error:|failed/.test(l)).slice(0, 5).join(' | ')
  for (const e of entries) {
    if (!existsSync(resolve(capturedDir, `${e.name}.png`))) errors[e.name] = `scene not rendered by SceneSnapshotTests${tail ? ` (${tail})` : ''}`
  }
  if (r.status !== 0 && !Object.keys(errors).length) log(`swift test exit ${r.status}`)
  return errors
}
