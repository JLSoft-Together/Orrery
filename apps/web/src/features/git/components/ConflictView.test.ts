import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { i18n } from '../../../i18n'
import ConflictView from './ConflictView.vue'

const readFile = vi.fn()

vi.mock('../../../core/lib/preview', async (orig) => ({
  ...(await orig<Record<string, unknown>>()),
  readFile: (...a: unknown[]) => readFile(...a),
}))

async function open(text: string) {
  readFile.mockResolvedValue({ kind: 'text', text, mtimeMs: 1 })
  const w = mount(ConflictView, { props: { root: 'C:\\w', path: 'a.md', abs: 'C:\\w\\a.md' }, global: { plugins: [i18n] } })
  await flushPromises()
  return w
}

describe('ConflictView', () => {
  beforeEach(() => {
    i18n.global.locale.value = 'en'
  })

  it('does not offer Mark resolved while markers it cannot split are left', async () => {
    for (const text of ['<<<<<<< HEAD\nTitle\n=======\nmine\n=======\ntheirs\n>>>>>>> side\n', '<<<<<<<<< HEAD\na\n=========\nb\n>>>>>>>>> side\n']) {
      const w = await open(text)
      expect(w.find('[data-conflict-broken]').exists()).toBe(true)
      expect(w.find('[data-conflict-resolved]').exists()).toBe(false)
      expect(w.find('[data-take]').exists()).toBe(false)
    }
  })

  it('offers Mark resolved once the file is clean and the choices on a normal block', async () => {
    const clean = await open('Title\n=======\ntext\n')
    expect(clean.find('[data-conflict-resolved]').exists()).toBe(true)
    const block = await open('<<<<<<< HEAD\na\n=======\nb\n>>>>>>> side\n')
    expect(block.findAll('[data-take]')).toHaveLength(3)
    expect(block.find('[data-conflict-resolved]').exists()).toBe(false)
  })
})
