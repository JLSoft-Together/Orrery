import { readFileSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { phoneVersionCode } from '../../../scripts/dist-tauri.mjs'

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..')
export const VERSION_FILE = path.join(REPO, 'apps/android/version.properties')

export function desktopVersion() {
  return JSON.parse(readFileSync(path.join(REPO, 'apps/shell/package.json'), 'utf8')).version
}

export function versionProperties(version) {
  const code = phoneVersionCode(version)
  if (code === null) return null
  return `versionName=${version}\nversionCode=${code}\n`
}

export function syncVersion(version = desktopVersion(), file = VERSION_FILE) {
  const text = versionProperties(version)
  if (text === null) throw new Error(`bad desktop version ${version}`)
  let current = ''
  try {
    current = readFileSync(file, 'utf8')
  } catch {}
  if (current !== text) writeFileSync(file, text)
  return { version, code: phoneVersionCode(version), changed: current !== text }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const r = syncVersion(process.argv[2] || desktopVersion())
  console.log(`version.properties ${r.changed ? 'updated' : 'unchanged'}: ${r.version} (${r.code})`)
}
