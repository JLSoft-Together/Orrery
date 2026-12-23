#!/usr/bin/env node
import { mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

export const RULE = '─'.repeat(40)
export const BUSY_BEFORE_WAIT_MS = 2500
export const BUSY_AFTER_ENTER_MS = 1500
export const PASTE_START = '\x1b[200~'
export const PASTE_END = '\x1b[201~'
export const MODE_FILE = 'e2e-agent-mode'

export function modeOf(claudeDir) {
  try {
    return readFileSync(join(claudeDir, MODE_FILE), 'utf8').trim() === 'waiting' ? 'waiting' : 'idle'
  } catch {
    return 'idle'
  }
}

export function sessionRecord({ pid, cwd, status, now, startedAt = now, sessionId }) {
  return {
    pid,
    sessionId,
    cwd,
    startedAt,
    kind: 'interactive',
    entrypoint: 'cli',
    name: `fake agent ${pid}`,
    nameSource: 'user',
    status,
    ...(status === 'waiting' ? { waitingFor: 'input needed' } : {}),
    updatedAt: now,
    statusUpdatedAt: now,
  }
}

export const sessionIdFor = (pid) => `00000000-0000-4000-9000-${String(pid).padStart(12, '0')}`

export function sessionIdFrom(args, pid) {
  const at = args.findIndex((a) => a === '--resume' || a === '--session-id' || a === 'resume')
  return (at >= 0 && args[at + 1]) || sessionIdFor(pid)
}

export function screen(transcript, buffer, sessionId = '') {
  return ['\x1b[2J\x1b[H', 'fake agent ready', `session ${sessionId}`, ...transcript, RULE, `❯ ${buffer}`, RULE, '  orrery e2e stand-in'].join('\r\n')
}

export function feed(state, chunk) {
  let buffer = state.buffer
  let pasting = Boolean(state.pasting)
  const lines = []
  for (const token of chunk.match(/\x1b\[[0-9;?]*[A-Za-z~]|[\s\S]/gu) ?? []) {
    if (token === PASTE_START) pasting = true
    else if (token === PASTE_END) pasting = false
    else if (token === '\r' || token === '\n') {
      if (pasting) buffer += ' '
      else {
        if (buffer) lines.push(buffer)
        buffer = ''
      }
    } else if (token === '\x7f') buffer = buffer.slice(0, -1)
    else if (token.length <= 2 && token >= ' ') buffer += token
  }
  return { buffer, pasting, lines }
}

function main() {
  const [claudeDir, cwd, ...rest] = process.argv.slice(2)
  const pid = process.ppid
  const mode = modeOf(claudeDir)
  const dir = join(claudeDir, 'sessions')
  mkdirSync(dir, { recursive: true })
  const file = join(dir, `${pid}.json`)
  const sessionId = sessionIdFrom(rest, pid)
  const startedAt = Date.now()
  const write = (status) => {
    writeFileSync(`${file}.tmp`, JSON.stringify(sessionRecord({ pid, cwd, status, now: Date.now(), startedAt, sessionId })))
    renameSync(`${file}.tmp`, file)
  }
  let state = { buffer: '', pasting: false }
  const transcript = []
  let timer = null
  const draw = () => process.stdout.write(screen(transcript.slice(-6), state.buffer, sessionId))
  const later = (status, ms) => {
    clearTimeout(timer)
    timer = setTimeout(() => write(status), ms)
  }
  process.stdin.setRawMode(true)
  process.stdin.setEncoding('utf8')
  process.stdout.write('\x1b[?2004h')
  draw()
  if (mode === 'waiting') {
    write('busy')
    later('waiting', BUSY_BEFORE_WAIT_MS)
  } else write('idle')
  process.stdin.on('data', (chunk) => {
    if (chunk === '\x03' || chunk === '\x04') process.exit(0)
    const next = feed(state, chunk)
    state = next
    for (const line of next.lines) {
      transcript.push(`you said: ${line}`)
      write('busy')
      later('idle', BUSY_AFTER_ENTER_MS)
    }
    draw()
  })
  setInterval(() => {}, 60000)
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main()
