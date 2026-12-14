import { copyFileSync, mkdirSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { buildRemoteApk, desktopVersion, jobs } from './dist-tauri.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')

const version = desktopVersion()
const source = buildRemoteApk(jobs(process.env, os.cpus().length), version)
const outDir = path.join(ROOT, 'apps', 'mobile', 'build', 'release-apk')
mkdirSync(outDir, { recursive: true })
const out = path.join(outDir, 'orrery-remote.apk')
copyFileSync(source, out)
console.log(`remote-apk: Orrery Remote ${version} signed and ready at ${path.relative(ROOT, out)}`)
console.log('remote-apk: publish it as the pre-release the desktop CI downloads:')
console.log(`  gh release create remote-apk-v${version} --prerelease --title "Orrery Remote ${version}" --notes "Orrery Remote ${version}" "${path.relative(ROOT, out)}"`)
console.log('remote-apk: then commit apps/mobile/pubspec.yaml so the phone version stays in step with the desktop.')
