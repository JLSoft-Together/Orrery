import { spawnSync } from 'node:child_process'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { syncVersion } from './sync-version.mjs'

const ANDROID = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const GRADLEW = process.platform === 'win32' ? 'gradlew.bat' : './gradlew'

const STEPS = {
  rust: [],
  debug: [':app:assembleDebug'],
  test: [':app:testDebugUnitTest'],
  device: [':app:connectedDebugAndroidTest'],
  all: [':app:assembleDebug', ':app:testDebugUnitTest'],
}

export function plan(argv) {
  const step = argv.find((a) => !a.startsWith('-')) || 'all'
  if (!STEPS[step]) throw new Error(`unknown step ${step}; use ${Object.keys(STEPS).join(', ')}`)
  if (argv.includes('--release')) throw new Error('release builds go through scripts/remote-apk.mjs or scripts/dist-native.mjs, not this script')
  const props = []
  if (argv.includes('--same-id')) props.push('-Porrery.sameId=true')
  if (argv.includes('--skip-rust')) props.push('-Porrery.skipRust=true')
  const abis = argv.find((a) => a.startsWith('--abis='))
  if (abis) props.push(`-Porrery.abis=${abis.slice(7)}`)
  return { step, tasks: STEPS[step], props }
}

function run(cmd, args, cwd) {
  const r = spawnSync(cmd, args, { cwd, stdio: 'inherit', shell: process.platform === 'win32' })
  if (r.status !== 0) process.exit(r.status ?? 1)
}

function main() {
  const p = plan(process.argv.slice(2))
  const v = syncVersion()
  console.log(`version ${v.version} (${v.code})`)
  if (p.step === 'rust') {
    run('node', [path.join(ANDROID, 'tool/build-rust.mjs'), '--host'], ANDROID)
    return
  }
  run(GRADLEW, [...p.tasks, ...p.props, '--console=plain'], ANDROID)
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    main()
  } catch (e) {
    console.error(String(e.message || e))
    process.exit(1)
  }
}
