import { copyFileSync, mkdirSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { buildRemoteApk, desktopVersion, gradleReleaseArgs, jobs, phoneBackend, phoneLayout } from './dist-tauri.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const argv = process.argv.slice(2)
const rel = (p) => path.relative(ROOT, p).split(path.sep).join('/')

const backend = phoneBackend(argv, process.env)
const version = desktopVersion()
const j = jobs(process.env, os.cpus().length)
const layout = phoneLayout(backend)

if (argv.includes('--dry')) {
  console.log(`remote-apk: dry run, backend ${backend}, version ${version}`)
  console.log(`remote-apk: version file ${rel(layout.versionFile)}`)
  console.log(`remote-apk: cert file ${rel(layout.certFile)}`)
  console.log(backend === 'compose' ? `remote-apk: apps/android$ ./gradlew ${gradleReleaseArgs(j).join(' ')}` : 'remote-apk: apps/mobile$ flutter build apk --release --target-platform android-arm64')
  console.log(`remote-apk: apk ${rel(layout.apk)} -> ${rel(path.join(layout.outDir, 'orrery-remote.apk'))}`)
  process.exit(0)
}

const source = buildRemoteApk(j, version, backend)
mkdirSync(layout.outDir, { recursive: true })
const out = path.join(layout.outDir, 'orrery-remote.apk')
copyFileSync(source, out)
console.log(`remote-apk: Orrery Remote ${version} (${backend}) signed and ready at ${rel(out)}`)
console.log('remote-apk: publish it as the pre-release the desktop CI downloads:')
console.log(`  gh release create remote-apk-v${version} --prerelease --title "Orrery Remote ${version}" --notes "Orrery Remote ${version}" "${rel(out)}"`)
console.log(`remote-apk: then commit ${backend === 'compose' ? 'apps/android/version.properties' : 'apps/mobile/pubspec.yaml'} so the phone version stays in step with the desktop.`)
