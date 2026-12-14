import { isMcpRunTool, parseMcpRunResult, type McpRunCall, type McpRunResult } from './mcpRun'
import { isAgentSessionId, isPtyPreset, type PtyPreset } from './pty'

/** v80: MCP tools of the PTY host that need the workspace page (docs §11w). */
export const AGENT_NOTE_LEVELS = ['info', 'attention', 'done'] as const
export type AgentNoteLevel = (typeof AGENT_NOTE_LEVELS)[number]
export const AGENT_NOTE_MAX = 200

export const isAgentNoteLevel = (v: unknown): v is AgentNoteLevel => (AGENT_NOTE_LEVELS as readonly unknown[]).includes(v)

/** One line, no control / bidi override characters (a toast must not be able to fake its own sender). */
export function cleanNoteText(v: unknown): string | null {
  if (typeof v !== 'string') return null
  const text = v
    .replace(/[\x00-\x1f\x7f-\x9f]+/g, ' ')
    .replace(/[\u2028\u2029]+/g, ' ')
    .replace(/[\u061c\u180e\u200b-\u200f\u202a-\u202e\u2066-\u2069\ufeff]|[\u{e0000}-\u{e007f}]/gu, '')
    .replace(/\s{2,}/g, ' ')
    .trim()
  return text ? [...text].slice(0, AGENT_NOTE_MAX).join('') : null
}

export type McpPageCall =
  | { id: string; tool: 'notify_owner'; from: string; cwd: string; text: string; level: AgentNoteLevel; merged: number }
  | { id: string; tool: 'open_in_workspace'; from: string; cwd: string; path: string; line?: number; diff: boolean }
  | { id: string; tool: 'who_is_editing'; from: string; cwd: string; path: string }
  /** v81: a DeepSeek pane hands its finished work back; `report` was checked by the host (inside cwd, existing .md). */
  | { id: string; tool: 'hand_back'; from: string; cwd: string; report: string; summary: string }
  | { id: string; tool: 'list_sessions'; from: string; cwd: string }
  | { id: string; tool: 'send_to_session'; from: string; cwd: string; session: string; text: string }
  | { id: string; tool: 'close_session'; from: string; cwd: string; session: string }
  | McpRunCall

export type McpPageTool = McpPageCall['tool']

export interface CrossEditor {
  name: string
  agent: PtyPreset
  project: string
  editedAt: string
}

export interface FileEditor {
  /** Alias the owner set, else the folder name: never the auto title summarised from another session's chat. */
  name: string
  agent: PtyPreset
  status?: string
  branch: string | null
  /** Checkout (worktree) root the other session works in. */
  root: string
  /** Same working tree as the caller: the change is there, but which session made it cannot be told. */
  sameCheckout: boolean
  /** The file in that checkout, absolute. */
  file: string
  lastActivityAt?: string
  /** Epoch ms of the file's last write in that checkout, filled in by the PTY host. */
  modifiedAt?: number
}

/** One pane of the caller's project as list_sessions tells it; never terminal content. */
export interface SessionRef {
  /** PTY host session id: what send_to_session / close_session take. */
  sessionId: string
  /** The agent's own session uuid (what open_session returns and `resume` takes); absent until known. */
  agentSessionId?: string
  name: string
  agent: PtyPreset
  /** Monitor status of the agent, else the pane state (`running`, `starting`). */
  status: string
  /** The caller itself. */
  self: boolean
  /** Opened by the caller: close_session may close it. */
  openedByYou: boolean
  /** Claude pane whose monitor session is at its usage limit (`TerminalSession.limitHit`). */
  limit?: SessionLimit
  /** ISO time the monitor status turned idle (`statusSince`); only while idle. */
  idleSince?: string
}

export interface SessionLimit {
  resetsAt?: string
  window?: string
}

/** target: no such pane in the caller's project (or the caller itself); busy: it already has a prompt waiting. */
export type McpPageError = 'unavailable' | 'caller' | 'failed' | 'limit' | 'target' | 'busy'

export type McpPageResult =
  | { ok: true; tool: 'notify_owner'; name: string; terminalId?: string; inbox: boolean }
  | { ok: true; tool: 'open_in_workspace'; paneKey: string; reused: boolean }
  | { ok: true; tool: 'who_is_editing'; repo: boolean; editors: FileEditor[]; crossProject?: CrossEditor[] }
  /** `origin`: shown name of the pane that will receive the prompt once it is idle. */
  | { ok: true; tool: 'hand_back'; origin: string }
  | { ok: true; tool: 'list_sessions'; sessions: SessionRef[] }
  | { ok: true; tool: 'send_to_session'; name: string }
  /** `confirm`: the pane runs something, so the owner is asked in the close sheet and the pane stays until then. */
  | { ok: true; tool: 'close_session'; name: string; confirm: boolean }
  | McpRunResult
  | { ok: false; error: McpPageError }

const ERRORS: readonly McpPageError[] = ['unavailable', 'caller', 'failed', 'limit', 'target', 'busy']
const SESSIONS_MAX = 16
const REF = /^(?!-)(?!.*\.\.)[A-Za-z0-9._\/-]{1,255}$/
const STATUS = /^[a-z]{1,20}$/
const WINDOW = /^[a-z0-9_]{1,40}$/
const iso = (v: unknown): string | undefined => {
  const t = str(v, 40)
  return t && Number.isFinite(Date.parse(t)) ? t : undefined
}
const EDITORS_MAX = 16
const str = (v: unknown, max: number): string | undefined => (typeof v === 'string' && v.length <= max ? v : undefined)
const isObj = (v: unknown): v is Record<string, unknown> => !!v && typeof v === 'object' && !Array.isArray(v)

function parseEditor(v: unknown): FileEditor | null {
  if (!isObj(v)) return null
  const name = cleanNoteText(str(v.name, 400))?.slice(0, 80)
  const root = str(v.root, 4096)
  const file = str(v.file, 4096)
  if (!name || !root || !file || /[\0\r\n]/.test(root + file) || !isPtyPreset(v.agent)) return null
  const status = str(v.status, 20)
  const branch = str(v.branch, 255)
  const at = str(v.lastActivityAt, 40)
  return {
    name,
    agent: v.agent,
    ...(status && STATUS.test(status) ? { status } : {}),
    branch: branch && REF.test(branch) ? branch : null,
    root,
    sameCheckout: v.sameCheckout === true,
    file,
    ...(at ? { lastActivityAt: at } : {}),
  }
}

function parseCrossEditor(v: unknown): CrossEditor | null {
  if (!isObj(v)) return null
  const name = cleanNoteText(str(v.name, 400))?.slice(0, 80)
  const project = cleanNoteText(str(v.project, 400))?.slice(0, 120)
  const editedAt = iso(v.editedAt)
  if (!name || !project || !editedAt || !isPtyPreset(v.agent)) return null
  return { name, agent: v.agent, project, editedAt }
}

function parseSessionRef(v: unknown): SessionRef | null {
  if (!isObj(v)) return null
  const sessionId = str(v.sessionId, 200)
  const name = cleanNoteText(str(v.name, 400))?.slice(0, 80)
  const status = str(v.status, 20)
  if (!sessionId || !name || !status || !STATUS.test(status) || !isPtyPreset(v.agent)) return null
  const agentSessionId = isAgentSessionId(v.agentSessionId) ? v.agentSessionId : undefined
  const idleSince = iso(v.idleSince)
  return {
    sessionId,
    ...(agentSessionId ? { agentSessionId } : {}),
    name,
    agent: v.agent,
    status,
    self: v.self === true,
    openedByYou: v.openedByYou === true,
    ...(isObj(v.limit) ? { limit: parseLimit(v.limit) } : {}),
    ...(idleSince ? { idleSince } : {}),
  }
}

function parseLimit(v: Record<string, unknown>): SessionLimit {
  const resetsAt = iso(v.resetsAt)
  const window = str(v.window, 40)
  return { ...(resetsAt ? { resetsAt } : {}), ...(window && WINDOW.test(window) ? { window } : {}) }
}

/** The page's answer is checked like any other input before it reaches an agent. */
export function parseMcpPageResult(raw: unknown, tool: McpPageTool): McpPageResult {
  if (!isObj(raw)) return { ok: false, error: 'failed' }
  if (raw.ok !== true) return { ok: false, error: ERRORS.includes(raw.error as McpPageError) ? (raw.error as McpPageError) : 'failed' }
  if (isMcpRunTool(tool)) return parseMcpRunResult(raw, tool) ?? { ok: false, error: 'failed' }
  if (tool === 'notify_owner') {
    const name = str(raw.name, 120)
    const terminalId = str(raw.terminalId, 200)
    return name ? { ok: true, tool, name, ...(terminalId ? { terminalId } : {}), inbox: raw.inbox === true } : { ok: false, error: 'failed' }
  }
  if (tool === 'hand_back') {
    const origin = cleanNoteText(str(raw.origin, 400))?.slice(0, 80)
    return origin ? { ok: true, tool, origin } : { ok: false, error: 'failed' }
  }
  if (tool === 'list_sessions') {
    const list = Array.isArray(raw.sessions) ? raw.sessions.slice(0, SESSIONS_MAX).map(parseSessionRef).filter((r): r is SessionRef => !!r) : []
    return { ok: true, tool, sessions: list }
  }
  if (tool === 'send_to_session' || tool === 'close_session') {
    const name = cleanNoteText(str(raw.name, 400))?.slice(0, 80)
    if (!name) return { ok: false, error: 'failed' }
    return tool === 'send_to_session' ? { ok: true, tool, name } : { ok: true, tool, name, confirm: raw.confirm === true }
  }
  if (tool === 'open_in_workspace') {
    const paneKey = str(raw.paneKey, 100)
    return paneKey ? { ok: true, tool, paneKey, reused: raw.reused === true } : { ok: false, error: 'failed' }
  }
  const editors = Array.isArray(raw.editors) ? raw.editors.slice(0, EDITORS_MAX).map(parseEditor).filter((e): e is FileEditor => !!e) : []
  const cross = Array.isArray(raw.crossProject) ? raw.crossProject.slice(0, EDITORS_MAX).map(parseCrossEditor).filter((e): e is CrossEditor => !!e) : []
  return { ok: true, tool, repo: raw.repo === true, editors, ...(cross.length ? { crossProject: cross } : {}) }
}

/** Desktop main → collector: toast / phone for an agent's note; quiet hours and toast kinds are applied there. */
export interface AgentNoteMessage {
  type: 'agent.note'
  episode: string
  level: AgentNoteLevel
  text: string
  /** Shown name when the collector has no session for `terminalId`. */
  name: string
  terminalId?: string
  /** Notes folded into this one by the per-pane rate limit. */
  merged: number
}

export function parseAgentNote(raw: unknown): AgentNoteMessage | null {
  if (!isObj(raw) || raw.type !== 'agent.note') return null
  const episode = str(raw.episode, 200)
  const text = cleanNoteText(raw.text)
  const name = cleanNoteText(raw.name)
  if (!episode || !text || !name || !isAgentNoteLevel(raw.level)) return null
  const terminalId = str(raw.terminalId, 200)
  const merged = typeof raw.merged === 'number' && Number.isInteger(raw.merged) && raw.merged > 0 && raw.merged < 10_000 ? raw.merged : 0
  return { type: 'agent.note', episode, level: raw.level, text, name: name.slice(0, 80), ...(terminalId ? { terminalId } : {}), merged }
}

/**
 * v81: the prompt submitted into the origin pane (owner-approved second exception to "prompts are only prefilled",
 * docs §11am). Fixed wording: the DeepSeek session only picks the report file and a one-line summary.
 */
export function handBackPrompt(report: string, summary: string): string {
  return `Hand-back from the DeepSeek session: ${summary}
Read its report ${report}, review the changes it lists and continue the task.`
}
