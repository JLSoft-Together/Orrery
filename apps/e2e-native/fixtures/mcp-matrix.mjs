import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

export const TOOLS_JSON = fileURLToPath(new URL('../../core/crates/core-desk/src/mcp/tools.json', import.meta.url))

export const WORKSPACE_TOOLS = ['open_session', 'notify_owner', 'open_in_workspace', 'who_is_editing', 'list_sessions', 'send_to_session', 'close_session', 'wait_session', 'run_app', 'run_status', 'run_log']

export const DESK_TOOLS = ['preview_layout', 'list_servers', 'free_port', 'device_screenshot', 'device_ui_tree', 'device_ui_tap', 'device_input', 'device_clipboard', 'device_screen', 'device_batch', 'telegram_notify', 'telegram_send', 'telegram_receive', 'disk_search', 'disk_usage', 'disk_propose_delete', 'todo_add', 'todo_done', 'todo_list']

export const MATRIX = {
  open_session: { args: { agent: 'shell', name: 'e2e-matrix' }, ok: true, keys: ['preset', 'cwd'] },
  notify_owner: { args: { text: 'e2e matrix ping', level: 'info' }, ok: true },
  open_in_workspace: { args: { path: 'README.md' }, ok: 'any' },
  who_is_editing: { args: { path: 'README.md' }, ok: true },
  list_sessions: { args: {}, ok: 'any', keys: ['sessions'], arrays: ['sessions'] },
  send_to_session: { args: { session: 'missing-session', text: 'x' }, ok: 'any', guarded: true },
  close_session: { args: { session: 'missing-session' }, ok: 'any' },
  wait_session: { args: { session: 'missing-session', until: 'idle', timeoutMs: 200 }, ok: 'any' },
  run_app: { args: { action: 'status' }, ok: 'any' },
  run_status: { args: {}, ok: true },
  run_log: { args: { lines: 5 }, ok: true },
  preview_layout: { args: { path: 'missing.xml' }, ok: 'any' },
  list_servers: { args: {}, ok: true, arrays: ['servers'] },
  free_port: { args: { port: 1 }, ok: 'any', dialog: 'cancel' },
  device_screenshot: { args: {}, ok: 'any' },
  device_ui_tree: { args: { serial: 'e2e-missing' }, ok: 'any' },
  device_ui_tap: { args: { serial: 'e2e-missing', text: 'x' }, ok: 'any' },
  device_input: { args: { serial: 'e2e-missing', type: 'key', key: 'back' }, ok: 'any' },
  device_clipboard: { args: { serial: 'e2e-missing', action: 'get' }, ok: 'any' },
  device_screen: { args: { serial: 'e2e-missing', state: 'on' }, ok: 'any' },
  device_batch: { args: { serial: 'e2e-missing', steps: [{ type: 'wait', ms: 0 }] }, ok: 'any' },
  telegram_notify: { args: { state: 'status' }, ok: true },
  telegram_send: { args: { text: 'e2e matrix' }, ok: 'any', needsFakeApi: true },
  telegram_receive: { args: { state: 'status' }, ok: true },
  disk_search: { args: { query: 'README', limit: 3 }, ok: 'any', arrays: ['items'] },
  disk_usage: { args: { path: '.', limit: 3 }, ok: 'any' },
  disk_propose_delete: { args: { paths: ['/nonexistent/e2e-matrix'], reason: 'e2e' }, ok: 'any', dialog: 'cancel' },
  todo_add: { args: { text: 'e2e matrix todo' }, ok: true, keys: ['item'], cleanup: 'todo_done' },
  todo_done: { args: { id: 'missing-id' }, ok: 'any' },
  todo_list: { args: {}, ok: true, arrays: ['todos'] },
}

export function toolNames(file = TOOLS_JSON) {
  const t = JSON.parse(readFileSync(file, 'utf8'))
  return (Array.isArray(t) ? t : t.tools).map((x) => x.name)
}

export function checkCoverage(names, matrix = MATRIX) {
  const have = Object.keys(matrix)
  return {
    missing: names.filter((n) => !have.includes(n)),
    extra: have.filter((n) => !names.includes(n)),
    split: [...WORKSPACE_TOOLS, ...DESK_TOOLS].sort().join() === [...names].sort().join(),
  }
}

export function checkShape(name, reply, spec = MATRIX[name]) {
  const errs = []
  if (!reply || typeof reply !== 'object') return [`${name}: reply not an object`]
  if (typeof reply.ok !== 'boolean') errs.push(`${name}: ok not boolean`)
  if (reply.tool !== undefined && reply.tool !== name) errs.push(`${name}: tool=${reply.tool}`)
  if (spec.ok === true && reply.ok !== true) errs.push(`${name}: expected ok:true got ${JSON.stringify(reply).slice(0, 120)}`)
  if (reply.ok === false && typeof reply.error !== 'string' && typeof reply.message !== 'string' && typeof reply.refused?.code !== 'string') errs.push(`${name}: error reply without error text`)
  if (reply.ok === true) {
    for (const k of spec.keys ?? []) if (!(k in reply)) errs.push(`${name}: missing key ${k}`)
    for (const k of spec.arrays ?? []) if (k in reply && !Array.isArray(reply[k])) errs.push(`${name}: ${k} not array`)
  }
  return errs
}
