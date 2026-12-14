import { describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import { reactive } from 'vue'
import en from '../../../i18n/en'
import viMessages from '../../../i18n/vi'
import { buildBoard, type PaneRef, type Pipeline } from '../lib/pipelineBoard'

const ROOT = '/w/Orrery'
const pipeline: Pipeline = {
  kind: 'v120',
  args: '',
  status: 'waiting',
  waiting: { gate: 'G2', note: 'approve the wireframe' },
  phases: [
    { id: 'w1', status: 'done' },
    { id: 'w2', status: 'running' },
    { id: 'w3', status: 'todo' },
  ],
}
const panes: PaneRef[] = [{ key: 'p-wp', cwd: `${ROOT}.wp/2-tele`, branch: 'wp/2-tele', agent: true, waiting: false, progress: 0.5, title: 'WP-2 tele' }]
const board = buildBoard(
  [
    {
      root: ROOT,
      pipeline,
      wps: [{ n: '1', spec: true, report: 'DONE' }, { n: '2', spec: true }],
      diffs: { '1': { files: 3, added: 10, removed: 2, ahead: 1, merged: false } },
    },
  ],
  panes,
)

const store = reactive({ board, loaded: true, loading: false, loadedAt: Date.now(), load: vi.fn(), focusPane: vi.fn(() => true), fillMerge: vi.fn(() => true) })
vi.mock('../stores/pipelineBoard', () => ({ usePipelineBoardStore: () => store }))

import PipelineBoard from './PipelineBoard.vue'

const i18n = createI18n({ legacy: false, locale: 'en', messages: { en, vi: viMessages } })
const mountIt = () => mount(PipelineBoard, { global: { plugins: [i18n], stubs: { Teleport: true } } })

describe('PipelineBoard', () => {
  it('lays out four columns with waiting first and shows the reason', () => {
    const w = mountIt()
    const cols = w.findAll('[data-pipeline-col]').map((c) => c.attributes('data-pipeline-col'))
    expect(cols).toEqual(['waiting', 'running', 'todo', 'done'])
    const waiting = w.find('[data-pipeline-col="waiting"]')
    expect(waiting.find('[data-pipeline-reason]').text()).toBe('Waiting at G2: approve the wireframe')
    expect(w.find('[data-pipeline-col="running"]').text()).toContain('WP-2')
    expect(w.find('[data-pipeline-col="running"] [role="progressbar"]').attributes('aria-valuenow')).toBe('50')
  })

  it('shows diff stat and a merge button that only asks the store to fill the command', async () => {
    const w = mountIt()
    const done = w.find('[data-pipeline-card="/w/Orrery@wp1"]')
    expect(done.find('[data-pipeline-diff]').text()).toContain('3 files, +10 -2')
    await done.find('[data-pipeline-merge]').trigger('click')
    expect(store.fillMerge).toHaveBeenCalledWith(expect.objectContaining({ label: 'WP-1', mergeCmd: expect.stringContaining('wp-pane.mjs merge 1') }))
    expect(w.text()).toContain('Merge package 1')
  })

  it('focuses the linked pane when the card title is pressed', async () => {
    const w = mountIt()
    await w.find('[data-pipeline-card="/w/Orrery@wp2"] [data-pipeline-go]').trigger('click')
    expect(store.focusPane).toHaveBeenCalledWith(expect.objectContaining({ paneKey: 'p-wp' }))
    expect(w.emitted('close')).toBeTruthy()
  })

  it('shows the empty message when no card exists', () => {
    const empty = reactive({ ...store, board: buildBoard([], []) })
    Object.assign(store, { board: empty.board })
    const w = mountIt()
    expect(w.find('[data-pipeline-empty]').exists()).toBe(true)
    Object.assign(store, { board })
  })
})
