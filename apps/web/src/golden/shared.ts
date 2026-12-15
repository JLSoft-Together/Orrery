import * as shared from '@ccm/shared'
import { isQuiet as quiet, statusMeta as meta, type AnyStatus } from '../core/lib/status'
import * as agentStatus from '../features/monitor/lib/agentStatus'

export const waitReason = (waitingFor?: string | null) => shared.waitReason(waitingFor)
export const mapRegistryStatus = (raw: string | undefined) => shared.mapRegistryStatus(raw)
export const mapTaskNotificationStatus = (raw: string | undefined) => shared.mapTaskNotificationStatus(raw)
export const mainAgentStatus = (status: shared.TerminalStatus) => shared.mainAgentStatus(status)
export const normalizeTerminalStatus = (value: unknown) => shared.normalizeTerminalStatus(value)
export const normalizeAgentStatus = (value: unknown) => shared.normalizeAgentStatus(value)
export const isAgentFinished = (status: shared.AgentStatus) => shared.isAgentFinished(status)
export const cleanStatusText = (raw: unknown, max: number) => shared.cleanStatusText(raw, max)
export const parseAgentStatus = (text: string, updatedAt: number) => shared.parseAgentStatus(text, updatedAt)
export const cleanAgentStatus = (raw: unknown) => shared.cleanAgentStatus(raw)
export const parseRemoteInbox = (value: unknown) => shared.parseRemoteInbox(value)
export const sortInbox = (items: readonly { reason: shared.InboxReason; since?: string }[]) => shared.sortInbox(items)
export const isQuiet = (status: AnyStatus) => quiet(status)
export const isStatusStale = (s: Pick<shared.WorkflowStatus, 'updatedAt'>, nowMs: number) => agentStatus.isStatusStale(s, nowMs)
export const parseStatusEvent = (raw: unknown) => agentStatus.parseStatusEvent(raw)
export const progressPct = (s: Pick<shared.WorkflowStatus, 'progress'>) => agentStatus.progressPct(s)

export function statusMeta(status: string | undefined): { glyph: string; labelKey: string; tone: string } {
  const m = meta(status)
  return { glyph: m.glyph, labelKey: m.labelKey, tone: m.text.replace(/^text-st-/, '') }
}
