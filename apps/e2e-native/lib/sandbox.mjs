import { randomBytes, randomInt } from 'node:crypto'
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { delimiter, join } from 'node:path'
import { fileURLToPath } from 'node:url'

export const SANDBOX_MARKER = '.orrery-e2e-sandbox'
export const FAKE_AGENT = fileURLToPath(new URL('../fixtures/fake-agent.mjs', import.meta.url))
export const AGENT_NAMES = ['claude', 'codex']

export const shellQuote = (s) => `'${String(s).replaceAll("'", "'\\''")}'`

function fakeAgentPath(base, home, claudeDir) {
  const bin = join(base, 'bin')
  mkdirSync(bin, { recursive: true })
  for (const name of AGENT_NAMES) {
    writeFileSync(join(bin, name), `#!/bin/sh\nexec ${shellQuote(process.execPath)} ${shellQuote(FAKE_AGENT)} ${shellQuote(claudeDir)} "$PWD" "$@"\n`, { mode: 0o755 })
  }
  const first = `export PATH=${shellQuote(bin)}:"$PATH"\n`
  writeFileSync(join(home, '.zprofile'), first)
  writeFileSync(join(home, '.zshrc'), first)
  return { PATH: [bin, process.env.PATH ?? ''].join(delimiter), SHELL: '/bin/zsh', ORRERY_E2E_AGENT_BIN: bin }
}

function macIsolation(base, claudeDir) {
  const home = join(base, 'home')
  const webview = join(base, 'webview')
  const electron = join(base, 'electron')
  for (const d of [home, webview, electron]) mkdirSync(d, { recursive: true })
  return {
    ...fakeAgentPath(base, home, claudeDir),
    HOME: home,
    CFFIXED_USER_HOME: home,
    CCM_PORT: String(randomInt(20000, 60000)),
    CCM_E2E_DEVTOOLS: '1',
    CCM_E2E_CDP_PORT: '1',
    CCM_E2E_ISOLATED: '1',
    CCM_SHELL_WEBVIEW_DIR: webview,
    CCM_KEYRING_SERVICE: 'Orrery E2E',
    CCM_ELECTRON_USER_DATA: electron,
  }
}

export function createSandbox({ root = tmpdir(), allowOsInput = false, allowAgentInput = false, platform = process.platform } = {}) {
  const base = mkdtempSync(join(root, 'orrery-e2e-'))
  const dataDir = join(base, 'data')
  const claudeDir = join(base, 'claude')
  const codexDir = join(base, 'codex')
  const outDir = join(base, 'out')
  for (const d of [dataDir, claudeDir, join(claudeDir, 'sessions'), codexDir, outDir]) mkdirSync(d, { recursive: true })
  writeFileSync(join(dataDir, SANDBOX_MARKER), 'orrery-e2e\n')
  const token = randomBytes(32).toString('hex')
  const env = {
    CCM_DATA_DIR: dataDir,
    CLAUDE_CONFIG_DIR: claudeDir,
    CODEX_HOME: codexDir,
    CCM_PORT: '0',
    ORRERY_E2E_PORT: '0',
    ORRERY_E2E_TOKEN: token,
    ORRERY_E2E_OUT: outDir,
    ORRERY_E2E_NO_SINGLE: '1',
    ORRERY_CHANNEL: 'qa',
    CCM_VERIFY_PROCESSES: '0',
  }
  if (platform === 'darwin') Object.assign(env, macIsolation(base, claudeDir))
  if (allowOsInput) env.ORRERY_E2E_ALLOW_OS_INPUT = '1'
  if (allowAgentInput) env.ORRERY_E2E_ALLOW_AGENT_INPUT = '1'
  return {
    base,
    dataDir,
    outDir,
    token,
    env,
    dispose() {
      rmSync(base, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 })
    },
  }
}

export function isInsideTemp(dir, root = tmpdir()) {
  const a = String(dir).replace(/\\/g, '/').replace(/\/+$/, '')
  const b = String(root).replace(/\\/g, '/').replace(/\/+$/, '')
  return a !== b && a.startsWith(`${b}/`)
}
