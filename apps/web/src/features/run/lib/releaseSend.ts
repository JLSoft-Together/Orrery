import type { ReleaseSendResult, ReleaseSendTarget, RunDevice } from '@ccm/shared'
import { desktop } from '../../../core/lib/desktop'
import { fmtSize } from '../../devices/lib/apkSize'

export interface SendRequest {
  root: string
  path: string
  to: ReleaseSendTarget
  device?: string
  caption?: string
  version?: string
  changelog?: string
}

interface SendBridge {
  releaseSend?: (req: SendRequest) => Promise<ReleaseSendResult>
}

const bridge = desktop as unknown as SendBridge | undefined

export const CAPTION_MAX = 1000
export const CHANGELOG_MAX = 600
export const PHONE_NOTES_MAX = 240

export type SendTo = ReleaseSendTarget
export type TargetState = 'ok' | 'aab' | 'noPhone' | 'noDevice' | 'blocked'

export interface CaptionInput {
  name: string
  versionName: string | null
  versionCode: string | null
  sha256: string | null
  size: number
  changelog: string
}

export interface CaptionLabels {
  version: string
  size: string
  sha: string
  changes: string
}

export function sendCaption(i: CaptionInput, locale: string, l: CaptionLabels): string {
  const lines = [i.name]
  if (i.versionName) lines.push(`${l.version}: ${i.versionName}${i.versionCode ? ` (${i.versionCode})` : ''}`)
  lines.push(`${l.size}: ${fmtSize(i.size, locale)}`)
  if (i.sha256) lines.push(`${l.sha}: ${i.sha256}`)
  const log = i.changelog.trim().slice(0, CHANGELOG_MAX)
  if (log) lines.push('', `${l.changes}:`, log)
  return lines.join('\n').slice(0, CAPTION_MAX)
}

export const isAab = (path: string): boolean => /\.aab$/i.test(path)

export const usbDevices = (devices: readonly RunDevice[]): RunDevice[] => devices.filter((d) => d.platform.startsWith('android') && d.state === 'ready')

export function targetState(to: SendTo, o: { path: string; blocked: boolean; hasPhone: boolean; devices: readonly RunDevice[]; device: string | null }): TargetState {
  if (o.blocked && to !== 'telegram') return 'blocked'
  if (to === 'telegram') return 'ok'
  if (isAab(o.path)) return 'aab'
  if (to === 'usb') return o.device && usbDevices(o.devices).some((d) => d.id === o.device) ? 'ok' : 'noDevice'
  return o.hasPhone ? 'ok' : 'noPhone'
}

export function phoneVersion(versionName: string | null, versionCode: string | null): string {
  return versionName ? `${versionName}${versionCode ? ` (${versionCode})` : ''}`.slice(0, 40) : ''
}

export const phoneNotes = (changelog: string): string => changelog.replace(/\s+/g, ' ').trim().slice(0, PHONE_NOTES_MAX)

export function sendFile(req: SendRequest): Promise<ReleaseSendResult> {
  const failed: ReleaseSendResult = { ok: false, error: 'unavailable' }
  return bridge?.releaseSend?.(req).catch(() => failed) ?? Promise.resolve(failed)
}
