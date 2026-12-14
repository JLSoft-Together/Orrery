import { defineStore } from 'pinia'
import { ref, shallowRef } from 'vue'
import { randomHex } from '../remote/bytes'
import type { LogEntry } from '../remote/hub'
import { EMPTY_VIEW, type MachineView } from '../remote/machineData'
import { deniedAfterHello, viewOnlyFrom } from '../lib/paneActions'
import { canChat as chatAllowed, canFull as fullAllowed, deniedByRole, roleOf as helloRole, type Role } from '../lib/role'
import { linkState } from '../remote/linkRules'
import { RemoteCommandError, type JsonMap, type LinkState, type Machine, type RoutePolicy } from '../remote/types'
import type { PtyStreams } from '../terminal/ptyStreams'
import type { Runtime } from '../runtime'

export interface Notice {
  id: string
  kind: 'revoked'
  name: string
}

export const useHubStore = defineStore('hub', () => {
  const ready = ref(false)
  const bootError = ref<string | null>(null)
  const machines = shallowRef<Machine[]>([])
  const links = shallowRef<Record<string, LinkState>>({})
  const views = shallowRef<Record<string, MachineView>>({})
  const rtt = shallowRef<Record<string, number>>({})
  const log = shallowRef<LogEntry[]>([])
  const notices = ref<Notice[]>([])
  const viewOnly = shallowRef<Record<string, boolean>>({})
  let runtime: Runtime | null = null

  function linkOf(id: string): LinkState {
    return links.value[id] ?? linkState('idle')
  }

  function viewOf(id: string): MachineView {
    return views.value[id] ?? EMPTY_VIEW
  }

  function isViewOnly(id: string): boolean {
    return viewOnlyFrom(viewOf(id).hello, viewOnly.value[id] === true)
  }

  function roleOf(id: string): Role {
    return helloRole(viewOf(id).hello)
  }

  function canChat(id: string): boolean {
    return chatAllowed(roleOf(id), isViewOnly(id))
  }

  function canFull(id: string): boolean {
    return fullAllowed(roleOf(id), isViewOnly(id))
  }

  function syncAll(hub: Runtime['hub']) {
    const nextLinks: Record<string, LinkState> = {}
    const nextViews: Record<string, MachineView> = {}
    for (const machine of hub.machines()) {
      nextLinks[machine.id] = hub.link(machine.id)
      nextViews[machine.id] = hub.view(machine.id)
    }
    links.value = nextLinks
    views.value = nextViews
  }

  async function start(next: Runtime): Promise<void> {
    runtime = next
    const hub = next.hub
    hub.events.on((event) => {
      switch (event.kind) {
        case 'machines':
          machines.value = event.machines
          syncAll(hub)
          break
        case 'link':
          links.value = { ...links.value, [event.machineId]: event.link }
          break
        case 'view': {
          const prev = views.value[event.machineId]?.hello
          const next = event.view.hello
          const was = viewOnly.value[event.machineId] === true
          const now = deniedAfterHello(prev, next, was)
          if (now !== was) viewOnly.value = { ...viewOnly.value, [event.machineId]: now }
          views.value = { ...views.value, [event.machineId]: event.view }
          break
        }
        case 'rtt':
          rtt.value = { ...rtt.value, [event.machineId]: event.ms }
          break
        case 'log':
          log.value = hub.log.slice(-200)
          break
        case 'revoked':
          notices.value = [...notices.value, { id: randomHex(4), kind: 'revoked', name: event.name }]
          break
      }
    })
    await hub.init()
    syncAll(hub)
    ready.value = true
  }

  function need(): Runtime {
    if (!runtime) throw new Error('hub not started')
    return runtime
  }

  async function pair(qr: string, token: string | undefined, deviceName: string, onRoute?: (route: 'lan' | 'relay') => void): Promise<Machine> {
    const rt = need()
    const machine = await rt.pair.pair({ qr, token, deviceName, onRoute })
    await rt.hub.addMachine(machine)
    return machine
  }

  async function setPolicy(id: string, policy: RoutePolicy): Promise<void> {
    await need().hub.setPolicy(id, policy)
  }

  async function forget(id: string): Promise<void> {
    await need().hub.forget(id)
  }

  async function wipeAll(): Promise<void> {
    const rt = need()
    await rt.hub.forgetAll()
    await rt.resetKeys()
    await rt.db.clearAll()
  }

  async function rename(id: string, alias: string): Promise<void> {
    await need().hub.rename(id, alias.trim() || undefined)
  }

  async function refresh(id: string): Promise<void> {
    const rt = need()
    rt.hub.connect(id)
    try {
      await rt.hub.session(id)?.request('resync')
    } catch {
      return
    }
  }

  function ptyFor(id: string): PtyStreams {
    return need().pty.for(id)
  }

  async function command(id: string, type: string, fields?: JsonMap, timeoutMs?: number): Promise<JsonMap> {
    const session = need().hub.session(id)
    if (!session || linkOf(id).status !== 'ready') throw new RemoteCommandError('offline')
    try {
      const reply = await session.request(type, fields, timeoutMs)
      return reply
    } catch (error) {
      if (error instanceof RemoteCommandError && error.code === 'denied' && !deniedByRole(error)) viewOnly.value = { ...viewOnly.value, [id]: true }
      throw error
    }
  }

  function events(id: string, handler: (event: JsonMap) => void): () => void {
    return need().hub.device.on((item) => {
      if (item.machineId === id) handler(item.event)
    })
  }

  function onDevice(handler: (machineId: string, event: JsonMap) => void): () => void {
    return need().hub.device.on((item) => handler(item.machineId, item.event))
  }

  function pushKey(id: string): string | undefined {
    return runtime?.hub.pushKey(id)
  }

  async function answerConfirm(id: string, cid: string, ok: boolean): Promise<JsonMap> {
    return need().hub.answerConfirm(id, cid, ok)
  }

  function foreground(): void {
    runtime?.hub.foreground()
    runtime?.pty.resumeAll()
  }

  function background(): void {
    runtime?.pty.suspendAll()
    runtime?.hub.background()
  }

  function dismiss(id: string): void {
    notices.value = notices.value.filter((n) => n.id !== id)
  }

  function note(text: string): void {
    runtime?.hub.note(text)
  }

  return { ready, bootError, machines, links, views, rtt, log, notices, viewOnly, ptyFor, command, events, onDevice, pushKey, answerConfirm, linkOf, viewOf, isViewOnly, roleOf, canChat, canFull, start, pair, setPolicy, forget, rename, refresh, wipeAll, foreground, background, dismiss, note }
})
