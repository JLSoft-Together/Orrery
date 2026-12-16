import { copyFileSync, mkdirSync } from 'node:fs'
import { join } from 'node:path'

export async function captureEntry(app, entry, destDir, { idleMs = 300 } = {}) {
  await app.prefs.set('theme', entry.theme)
  await app.prefs.set('locale', entry.locale)
  await app.window('resize', { w: entry.width, h: entry.height }).catch((e) => {
    if (e.code !== 'unsupported') throw e
  })
  if (entry.seed) await app.seed(entry.seed)
  for (const step of entry.steps || []) {
    if (step.key) await app.key(step.key)
    else if (step.click) await app.click(step.click)
    else if (step.type !== undefined) await app.type(step.type, step.id)
  }
  await app.waitFor({ idle: idleMs }, 10000)
  const shot = await app.screenshot(entry.name)
  mkdirSync(destDir, { recursive: true })
  copyFileSync(shot.path, join(destDir, `${entry.name}.png`))
  return shot
}

export async function captureAll(app, entries, destDir, opts = {}) {
  const errors = {}
  for (const e of entries) {
    try {
      await captureEntry(app, e, destDir, opts)
    } catch (err) {
      errors[e.name] = `${err.code ? `${err.code}: ` : ''}${err.message}`.slice(0, 200)
    }
  }
  return errors
}
