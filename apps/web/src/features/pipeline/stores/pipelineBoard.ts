import { defineStore } from 'pinia'
import { computed, ref, shallowRef, watch } from 'vue'
import { joinPath } from '@features/files'
import { useAgentStatusStore } from '@features/monitor'
import { isTerm, presetOf, useWorkspaceStore, workCwd } from '@features/workspace'
import { listDir, logRefs, readFile, wtCompare } from '../../../core/lib/preview'
import { useTerminalsStore } from '../../../core/stores/terminals'
import { useUiStore } from '../../../core/stores/ui'
import { buildBoard, parsePipeline, parseReportStatus, PIPELINE_MAX_BYTES, rootsOf, wpBranches, wpFilesOf, wpOfPane, type BoardCard, type DiffStat, type PaneRef, type RootData, type WpFile } from '../lib/pipelineBoard'

const DIFF_MAX = 12
const RELOAD_MS = 800

export const usePipelineBoardStore = defineStore('pipelineBoard', () => {
  const workspace = useWorkspaceStore()
  const terminals = useTerminalsStore()
  const agentStatus = useAgentStatusStore()
  const ui = useUiStore()

  const open = ref(false)
  const loading = ref(false)
  const loaded = ref(false)
  const loadedAt = ref(0)
  const data = shallowRef<RootData[]>([])
  let seq = 0
  let timer: ReturnType<typeof setTimeout> | undefined

  const paneRefs = computed<PaneRef[]>(() => {
    const out: PaneRef[] = []
    for (const p of workspace.panes) {
      if (!isTerm(p)) continue
      const st = agentStatus.statusOf(p.key)
      const term = p.terminalId ? terminals.byId[p.terminalId] : undefined
      out.push({
        key: p.key,
        ...(workCwd(p) ? { cwd: workCwd(p) } : {}),
        ...(p.project ? { project: p.project } : {}),
        ...(p.sessionName || p.title ? { title: p.sessionName ?? p.title } : {}),
        ...(p.branch ? { branch: p.branch } : {}),
        agent: presetOf(p) !== 'shell',
        waiting: p.attention === 'waiting' || term?.status === 'waiting',
        ...(st?.progress !== undefined ? { progress: st.progress } : {}),
        ...(st?.note || st?.phase ? { note: st.note ?? st.phase } : {}),
      })
    }
    return out
  })

  const board = computed(() => buildBoard(data.value, paneRefs.value))
  const watchKey = computed(() => {
    const refs = paneRefs.value
    const wp = refs.filter((p) => wpOfPane(p)).map((p) => `${p.key}:${p.branch ?? ''}:${p.cwd ?? ''}`)
    return `${rootsOf(refs).join('|')}#${wp.join('|')}`
  })

  async function readReports(root: string, files: ReturnType<typeof wpFilesOf>): Promise<WpFile[]> {
    return Promise.all(
      files.map(async (f) => {
        let report: WpFile['report']
        if (f.reportName) {
          const view = await readFile(joinPath(root, `.planning/wp/${f.reportName}`))
          if (view?.kind === 'text' && view.size <= PIPELINE_MAX_BYTES) report = parseReportStatus(view.text) ?? undefined
        }
        return { n: f.n, spec: f.spec, ...(report ? { report } : {}) }
      }),
    )
  }

  async function loadRoot(root: string, panes: readonly PaneRef[]): Promise<RootData> {
    const view = await readFile(joinPath(root, '.planning/pipeline.json'))
    const pipeline = view?.kind === 'text' ? parsePipeline(view.text, view.size) : null
    const entries = (await listDir(root, joinPath(root, '.planning/wp'))) ?? []
    const files = wpFilesOf(entries.filter((e) => !e.directory && !e.outOfRoot).map((e) => e.name))
    const wps = await readReports(root, files)
    const branches = new Map<string, string>()
    const paneWps = panes.map((p) => wpOfPane(p)).filter((w) => !!w)
    if (wps.length || paneWps.length) {
      const refs = await logRefs(root)
      if ('ok' in refs && refs.ok) for (const [n, b] of wpBranches(refs.local.map((r) => r.name))) branches.set(n, b)
      for (const w of paneWps) if (w && !branches.has(w.n)) branches.set(w.n, w.branch)
    }
    const diffs: Record<string, DiffStat> = {}
    const asked = [...branches].slice(0, DIFF_MAX)
    await Promise.all(
      asked.map(async ([n, branch]) => {
        const r = await wtCompare(root, branch)
        if ('ok' in r && r.ok) diffs[n] = { files: r.files, added: r.added, removed: r.removed, ahead: r.ahead, merged: r.merged }
      }),
    )
    return { root, pipeline, wps, diffs }
  }

  async function load(): Promise<void> {
    const mine = ++seq
    loading.value = true
    const panes = paneRefs.value
    const roots = rootsOf(panes)
    const next: RootData[] = []
    for (const root of roots) next.push(await loadRoot(root, panes).catch(() => ({ root, pipeline: null, wps: [], diffs: {} })))
    if (mine !== seq) return
    data.value = next
    loading.value = false
    loaded.value = true
    loadedAt.value = Date.now()
  }

  function schedule(): void {
    clearTimeout(timer)
    timer = setTimeout(() => void load(), RELOAD_MS)
  }

  watch(watchKey, () => {
    if (open.value) schedule()
  })

  function show(): void {
    open.value = true
    void load()
  }

  function close(): void {
    open.value = false
    clearTimeout(timer)
  }

  function toggle(): void {
    if (open.value) close()
    else show()
  }

  function focusPane(card: BoardCard): boolean {
    if (!card.paneKey || !workspace.panes.some((p) => p.key === card.paneKey)) return false
    workspace.activate(card.paneKey)
    ui.setView('workspace')
    close()
    return true
  }

  function fillMerge(card: BoardCard): boolean {
    if (!card.mergeCmd) return false
    workspace.runScript(card.root, card.mergeCmd, { typeOnly: true })
    ui.setView('workspace')
    close()
    return true
  }

  return { open, loading, loaded, loadedAt, board, show, close, toggle, load, focusPane, fillMerge }
})
