import { computed, nextTick, ref, watch, type ComputedRef, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { withViewTransition } from '../../../../core/lib/motion'
import { changesStatus, fullAccess, hasFullAccess, openExternal, pickFile, previewUrl, readFile, requestAccess, type SearchQuery } from '../../../../core/lib/preview'
import { dirKey } from '../../../../core/stores/favorites'
import { useToastsStore } from '../../../../core/stores/toasts'
import { isLoopbackUrl, type LinkOpenOptions, type LinkTarget } from '../../../files/lib/fileLinks'
import { renamedPanePatches, trashedPaneKeys } from '../../../files/lib/explorer/tree'
import { useExplorerStore } from '../../../files/stores/explorer'
import { useAttachmentsStore } from '../../../agent-tools/stores/attachments'
import { handoffSteps, type HandoffImage } from '../../lib/browserHandoff'
import { rememberScript } from '../../lib/projects'
import { paneProjectOf, useWorkspaceStore, workCwd, type Pane } from '../../stores/workspace'
import { useProjectRoots } from '../useProjectRoots'

export interface OpenersDeps {
  isNext: ComputedRef<boolean>
  explorerOpen: Ref<boolean>
  explorerDrawerOpen: Ref<boolean>
  setFocusMode: (on: boolean) => void
  paneOf: (key: string) => Pane | undefined
  closeMenu: (focusTrigger?: boolean) => void
  closePanes: (keys: string[], opts?: { record?: boolean }) => void
}

const HTML = /\.html?$/i

export function useWorkspaceOpeners(o: OpenersDeps) {
  const { t } = useI18n()
  const workspace = useWorkspaceStore()
  const explorer = useExplorerStore()
  const toasts = useToastsStore()
  const attachStore = useAttachmentsStore()
  const { rootOf, resolve } = useProjectRoots()

  // Opened without a view transition: the tree must exist on the next tick to take focus.
  const explorerPanel = ref<{ showSearch: (query?: SearchQuery) => Promise<void> } | null>(null)
  async function showSearch(query?: SearchQuery): Promise<void> {
    o.setFocusMode(false)
    if (o.isNext.value) o.explorerDrawerOpen.value = true
    else o.explorerOpen.value = true
    await nextTick()
    await explorerPanel.value?.showSearch(query)
  }
  watch(
    () => workspace.searchRequest,
    (req) => {
      if (!req) return
      if (req.root) explorer.setRoot(req.root)
      void showSearch(req.query)
    },
  )

  async function showExplorer(): Promise<void> {
    o.setFocusMode(false)
    if (o.isNext.value) o.explorerDrawerOpen.value = true
    else o.explorerOpen.value = true
    await nextTick()
    ;(document.querySelector<HTMLElement>('[data-explorer-tree] [tabindex="0"]') ?? document.querySelector<HTMLElement>('[data-explorer] [role="tab"][tabindex="0"]'))?.focus()
  }

  /** Folder the focused pane works in: Changes, Quick open and "Open file…" start from it. */
  const contextCwd = computed(() => (workspace.active ? workCwd(workspace.active) : undefined))

  /** A path outside every allowed folder asks for every folder at once (one native confirm), not that folder alone. */
  async function ensureReadable(path: string, html: boolean): Promise<void> {
    const ok = html ? !!(await previewUrl(path)) : (await readFile(path))?.kind !== 'denied'
    if (ok) return
    if (hasFullAccess) await fullAccess(true)
    else await requestAccess(path)
  }

  /** Ctrl/⌘+click in a terminal. Each target opens in its own tab, reusing one already showing it; remote URLs (sign-in pages) go to the system browser. */
  async function openLink(from: Pane, target: LinkTarget, opts: Partial<LinkOpenOptions>): Promise<void> {
    if (target.kind === 'url') {
      if (!isLoopbackUrl(target.url)) return void openExternal(target.url)
      withViewTransition(() => workspace.openBrowser(target.url, { cwd: workCwd(from) }))
      return
    }
    const html = HTML.test(target.path) && !opts.shift
    await ensureReadable(target.path, html)
    withViewTransition(() => {
      if (html) workspace.openBrowser(target.path, { cwd: workCwd(from) })
      else workspace.openFile(target.path, opts.line ?? target.line, { cwd: workCwd(from) })
    })
  }

  function openBrowserTab(url: string): void {
    o.closeMenu(false)
    workspace.openBrowser(url, { cwd: contextCwd.value })
  }

  async function openFileTab(): Promise<void> {
    o.closeMenu(false)
    const path = await pickFile('any', contextCwd.value ?? workspace.recentDirs[0])
    if (!path) return
    if (HTML.test(path)) workspace.openBrowser(path, { cwd: contextCwd.value })
    else workspace.openFile(path)
  }

  function openChangesTab(): void {
    o.closeMenu(false)
    if (contextCwd.value) workspace.openChanges(contextCwd.value)
  }

  function openLogTab(): void {
    o.closeMenu(false)
    if (contextCwd.value) workspace.openLog(contextCwd.value)
  }

  const quickOpen = ref(false)
  const quickRoot = ref<string | null>(null)
  // Focus before Quick open: `>` hands over to Scripts, whose own opener (the Quick open input) is gone when it closes.
  let quickReturn: HTMLElement | null = null
  const scriptsReturn = ref<HTMLElement | null>(null)

  /** Root = git toplevel of the focused pane's folder (ls-files from a sub-folder lists only that sub-folder). */
  async function openQuick(): Promise<void> {
    const pane = workspace.active
    const cwd = pane?.kind === 'changes' || pane?.kind === 'log' ? (pane.root ?? pane.cwd) : pane && workCwd(pane)
    quickRoot.value = cwd ?? null
    if (!quickOpen.value) quickReturn = document.activeElement as HTMLElement | null
    quickOpen.value = true
    if (!cwd) return
    const status = await changesStatus(cwd)
    if (status.ok && quickRoot.value === cwd) quickRoot.value = status.root
  }

  function onQuickPick(target: { path: string; line?: number; split: boolean }): void {
    const key = workspace.activeKey
    const cwd = quickRoot.value ?? undefined
    withViewTransition(() => workspace.openFile(target.path, target.line, target.split && key ? { cwd, split: { key, dir: 'row' } } : { cwd }))
  }

  /** Browser → agent target; several candidates in other tabs → a picker, none → a notice. */
  const agentChoices = ref<{ from: string; text: string | null; panes: Pane[]; image?: HandoffImage } | null>(null)

  function insertFromBrowser(browserKey: string, text: string | null, image?: HandoffImage): void {
    const res = workspace.resolveAgentPane(browserKey)
    if ('pane' in res) return deliver(res.pane.key, text, image)
    if (res.choices.length === 1) return deliver(res.choices[0]!.key, text, image)
    if (!res.choices.length) return showNotice(t('workspace.handoff.noTarget'))
    agentChoices.value = { from: browserKey, text, panes: res.choices, image }
  }

  function pickAgent(paneKey: string, text: string | null): void {
    deliver(paneKey, text, agentChoices.value?.image)
  }

  function showNotice(text: string): void {
    toasts.push({ id: 'ws-notice', kind: 'info', text, timeoutMs: 4000 })
  }

  function deliver(paneKey: string, text: string | null, image?: HandoffImage): void {
    agentChoices.value = null
    for (const step of handoffSteps(text, image)) {
      if (step === 'insertImage') workspace.insertImage(paneKey)
      else if (step === 'insertText') workspace.insertInto(paneKey, text!)
      else if (image) attachStore.add(paneKey, [{ kind: 'image', name: t('workspace.handoff.pickImage'), source: 'paste', data: image.data, thumb: image.thumb }])
    }
  }

  /** Checkout a pane works in: git toplevel of its tab's project (a worktree stays itself), else that folder. */
  function paneProject(pane: Pane): string | null {
    const dir = paneProjectOf(workspace.tabOf(pane.key), pane, o.paneOf)
    return dir ? (rootOf(dir) ?? dir) : null
  }

  const activeProject = computed(() => (workspace.active ? paneProject(workspace.active) : null))

  /** File shown by the focused viewer: the Explorer marks and reveals it. */
  const activeFile = computed(() => (workspace.active?.kind === 'file' ? (workspace.active.path ?? null) : null))

  /** Every file opened from the Explorer gets its own viewer, kept in the project. */
  function openFromExplorer(path: string, _keep?: boolean, line?: number): void {
    const cwd = activeProject.value ?? undefined
    withViewTransition(() => workspace.openFile(path, line, { cwd }))
  }

  function openSplitFromExplorer(path: string): void {
    const cwd = activeProject.value ?? undefined
    const key = workspace.activeKey
    withViewTransition(() => workspace.openFile(path, undefined, key ? { cwd, split: { key, dir: 'row' } } : { cwd }))
  }

  function onExplorerTrashed(path: string): void {
    const keys = trashedPaneKeys(workspace.panes, path)
    if (keys.length) o.closePanes(keys, { record: false })
  }

  function onExplorerRenamed(from: string, to: string): void {
    for (const { key, patch } of renamedPanePatches(workspace.panes, from, to)) workspace.update(key, patch)
  }

  const scripts = ref<{ dirs: string[]; query?: string } | null>(null)
  let scriptsSeq = 0

  /** Pane's current folder first (a sub-package), then its project root. */
  async function openScripts(dirs: string[], query?: string): Promise<void> {
    const given = dirs.filter(Boolean)
    const run = ++scriptsSeq
    scripts.value = { dirs: given, query }
    const roots = await Promise.all(given.map((d) => resolve(d)))
    if (run === scriptsSeq && scripts.value && roots.some((r) => !given.some((d) => dirKey(d) === dirKey(r)))) scripts.value = { dirs: [...given, ...roots], query }
  }

  function openScriptsForActive(query?: string): void {
    o.closeMenu(false)
    const pane = workspace.active
    const dir = pane ? workCwd(pane) : undefined
    void openScripts(dir ? [dir] : [], query)
  }

  function scriptsFromQuick(query: string): void {
    scriptsReturn.value = quickReturn
    openScriptsForActive(query)
  }

  function closeScripts(): void {
    scripts.value = null
    scriptsReturn.value = null
  }

  function runScript(target: { dir: string; run: string; split: boolean }): void {
    rememberScript(target.dir, target.run)
    const key = workspace.activeKey
    withViewTransition(() => workspace.runScript(target.dir, target.run, target.split && key ? { split: { key, dir: 'row' } } : {}))
  }

  return {
    explorerPanel,
    showSearch,
    showExplorer,
    contextCwd,
    openLink,
    openBrowserTab,
    openFileTab,
    openChangesTab,
    openLogTab,
    quickOpen,
    quickRoot,
    scriptsReturn,
    openQuick,
    onQuickPick,
    agentChoices,
    insertFromBrowser,
    pickAgent,
    showNotice,
    paneProject,
    activeProject,
    activeFile,
    openFromExplorer,
    openSplitFromExplorer,
    onExplorerTrashed,
    onExplorerRenamed,
    scripts,
    openScripts,
    openScriptsForActive,
    scriptsFromQuick,
    closeScripts,
    runScript,
  }
}

export type OpenersApi = ReturnType<typeof useWorkspaceOpeners>
