import { tokenLife, type TokenLife } from '../remote/relayToken'
import { CloseCode, type LinkStatus, type Machine } from '../remote/types'

export type RowState = 'run' | 'ok' | 'warn' | 'fail' | 'skip'

export interface Msg {
  key: string
  args?: Record<string, string | number>
}

export interface CheckRow {
  id: string
  state: RowState
  label: Msg
  detail?: Msg
  hint?: Msg
}

export type CloseKind = 'reachable' | 'desktopOff' | 'tokenBad' | 'rate' | 'protoOld' | 'replaced' | 'handshake' | 'refused'

export function classifyProbeClose(code: number | null): CloseKind {
  switch (code) {
    case CloseCode.gatewayDown:
      return 'desktopOff'
    case CloseCode.revoked:
      return 'tokenBad'
    case CloseCode.rate:
      return 'rate'
    case CloseCode.protoTooOld:
      return 'protoOld'
    case CloseCode.desktopReplaced:
      return 'replaced'
    case CloseCode.handshake:
      return 'handshake'
    default:
      return 'refused'
  }
}

export function closeState(kind: CloseKind): RowState {
  if (kind === 'reachable') return 'ok'
  if (kind === 'rate' || kind === 'replaced' || kind === 'desktopOff') return 'warn'
  return 'fail'
}

export function tokenMsg(life: TokenLife): Msg {
  if (life.state === 'none') return { key: 'conn.tokenNone' }
  if (life.state === 'expired') return { key: 'conn.tokenExpired' }
  if (life.days >= 1) return { key: 'conn.tokenDays', args: { n: life.days } }
  if (life.hours >= 1) return { key: 'conn.tokenHours', args: { n: life.hours } }
  return { key: 'conn.tokenMinutes', args: { n: Math.max(1, life.minutes) } }
}

export function expiringMachines(machines: Machine[], status: (id: string) => LinkStatus, nowMs: number): Machine[] {
  return machines.filter((m) => {
    if (m.revoked || !m.relayUrl || status(m.id) === 'ready') return false
    const life = tokenLife(m.relayTokenExp, m.relayToken, nowMs)
    return life.state === 'soon' || life.state === 'expired'
  })
}

export function shortId(id: string): string {
  return id.length <= 10 ? id : `${id.slice(0, 4)}..${id.slice(-4)}`
}

export function redact(text: string, secrets: readonly string[] = []): string {
  let out = text
  for (const secret of secrets) if (secret.length >= 8) out = out.split(secret).join('***')
  return out
    .replace(/[A-Za-z0-9_-]{40,}/g, '***')
    .replace(IPV4, (_, a: string, b: string) => `${a}.${b}.x.x`)
    .replace(IPV6, '[ipv6]')
}

const OCTET = '(?:25[0-5]|2[0-4]\\d|1\\d\\d|[1-9]?\\d)'
const IPV4 = new RegExp(`(?<![\\d.])(${OCTET})\\.(${OCTET})\\.${OCTET}\\.${OCTET}(?![\\d.])`, 'g')
const IPV6 = /(?<![\w:])(?:(?:[0-9A-Fa-f]{1,4}:){3,7}[0-9A-Fa-f]{1,4}|[0-9A-Fa-f]{0,4}(?::[0-9A-Fa-f]{1,4})*::(?:[0-9A-Fa-f]{1,4}(?::[0-9A-Fa-f]{1,4})*)?)(?![\w:])|\[[0-9A-Fa-f:.]+\]/g

export interface DiagnosticsInput {
  at: number
  web: string | null
  proto: number
  online: boolean
  userAgent: string
  rows: Array<{ state: RowState; label: string; detail?: string; hint?: string }>
  secrets?: readonly string[]
}

const MARK: Record<RowState, string> = { run: '...', ok: 'OK', warn: 'WARN', fail: 'FAIL', skip: '-' }

export function buildDiagnostics(input: DiagnosticsInput): string {
  const lines = [
    'Orrery web diagnostics',
    `time: ${new Date(input.at).toISOString()}`,
    `web: ${input.web ?? 'unknown'}`,
    `proto: ${input.proto}`,
    `online: ${input.online ? 'yes' : 'no'}`,
    `agent: ${input.userAgent.slice(0, 160)}`,
    '',
  ]
  for (const row of input.rows) {
    lines.push(`[${MARK[row.state]}] ${row.label}${row.detail ? `: ${row.detail}` : ''}`)
    if (row.hint && (row.state === 'warn' || row.state === 'fail')) lines.push(`    -> ${row.hint}`)
  }
  return redact(lines.join('\n'), input.secrets)
}
