import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { parseTermMenu, type TermCursor, type TermMenu } from '../../../../../web/src/features/click-menu/lib/termMenu'
import { menuQuestion } from '../../../../../web/src/features/click-menu/lib/termMenuQuestion'
import { menuLayoutKey, menuStateKey, planConfirmKeys, planHighlightKeys, planMenuKeys } from '../../../../../web/src/features/click-menu/lib/termMenuKeys'
import { isPlainClick, itemAtRow, rowAt, rowBox } from '../../../../../web/src/features/click-menu/lib/termMenuHit'

const here = dirname(fileURLToPath(import.meta.url))
const out = resolve(here, '../fixtures/golden')
const fx = resolve(here, '../../../../../web/src/features/click-menu/lib/__fixtures__/term-menu')
const expectDir = resolve(here, '../fixtures/expect')
mkdirSync(out, { recursive: true })

interface Input {
  name: string
  lines: string[]
  cursor: TermCursor | null
}

function describeCase(c: Input) {
  const menu = parseTermMenu(c.lines, c.cursor ?? undefined)
  if (!menu) return { ...c, menu: null }
  const plans = menu.items.map((item, i) => {
    const froms = [undefined, 0, menu.items.length - 1]
    return {
      item: i,
      plans: froms.map((from) => ({
        from: from ?? null,
        menu: planMenuKeys(menu, item, from),
        highlight: planHighlightKeys(menu, item, from),
        confirm: planConfirmKeys(menu, item, from),
      })),
    }
  })
  return {
    ...c,
    menu,
    question: menuQuestion(c.lines, menu as TermMenu),
    layoutKey: menuLayoutKey(menu),
    stateKey: menuStateKey(menu),
    plans,
  }
}

const fixtureNames = readdirSync(fx)
  .filter((f) => f.endsWith('.txt'))
  .map((f) => f.slice(0, -4))
  .sort()

const fixtures = fixtureNames.map((name) => {
  const lines = readFileSync(`${fx}/${name}.txt`, 'utf8').replace(/\n$/, '').split('\n')
  let cursor: TermCursor | null = null
  try {
    cursor = JSON.parse(readFileSync(`${fx}/${name}.cursor.json`, 'utf8')) as TermCursor
  } catch {
    cursor = null
  }
  return describeCase({ name, lines, cursor })
})

const BIN = [
  'claude-idle',
  'claude-running',
  'claude-menu-permission',
  'claude-ask-multi',
  'codex-approval',
  'htop',
  'ls-color',
  'tui-fullscreen-mouse',
  'powershell-psreadline',
  'link-url-hardwrap-ink-box',
]
const bins = BIN.map((name) => {
  const lines = readFileSync(`${expectDir}/${name}/screen.txt`, 'utf8').replace(/\n$/, '').split('\n')
  return describeCase({ name, lines, cursor: null })
})

const long = 'x'.repeat(200)
const synthetic = [
  { name: 'framed numbered', lines: ['╭────────────╮', '│ Do you want to proceed? │', '│ ❯ 1. Yes │', '│   2. No │', '╰────────────╯', '  Esc to cancel'], cursor: null },
  { name: 'plain strong footer', lines: ['Pick one', '', '  ❯ Alpha', '    Beta', '    Gamma', '', 'Enter to select'], cursor: null },
  { name: 'cursor fallback', lines: ['Choose?', '  1. One', '  2. Two', 'Esc to cancel'], cursor: { x: 0, y: 2 } },
  { name: 'cursor miss', lines: ['Choose?', '  1. One', '  2. Two', 'Esc to cancel'], cursor: { x: 0, y: 9 } },
  { name: 'long question clip', lines: [long + '?', '❯ 1. Yes', '  2. No', 'Esc to cancel'], cursor: null },
  { name: 'fallback question', lines: ['Some heading', '', '❯ 1. Yes', '  2. No, and tell Claude', 'Esc to cancel'], cursor: null },
  { name: 'wide label split', lines: ['Pick model?', '❯ 1. Haiku   fast and cheap ✔', '  2. Sonnet  balanced', 'Enter to confirm'], cursor: null },
  { name: 'non sequential', lines: ['Pick?', '❯ 1. A', '  3. B', 'Enter to select'], cursor: null },
  { name: 'vietnamese', lines: ['Chọn trái cây?', '❯ 1. Táo', '  2. Chuối', 'Enter to select'], cursor: null },
  { name: 'trailing text', lines: ['Pick?', '❯ 1. A', '  2. B', 'random trailing words'], cursor: null },
  { name: 'only one item', lines: ['Pick?', '❯ 1. A', 'Enter to select'], cursor: null },
  { name: 'empty', lines: ['', ''], cursor: null },
  { name: 'codex yes no', lines: ['Allow command?', '› 1. Yes, proceed', '  2. No, and tell Codex what to do', 'Press enter to confirm'], cursor: null },
  { name: 'ten items', lines: ['Pick?', ...Array.from({ length: 11 }, (_, i) => `${i === 0 ? '❯' : ' '} ${i + 1}. Item ${i + 1}`), 'Enter to select'], cursor: null },
].map((c) => describeCase(c as Input))

const box = { left: 10, top: 20, width: 800, height: 480 }
const hits = {
  rowAt: [
    [10, 20], [809.9, 499.9], [810, 100], [9, 100], [100, 19], [100, 500], [100, 259.9], [100, 260], [400, 499],
  ].flatMap(([x, y]) => [24, 0, 1].map((rows) => ({ box, rows, x, y, expect: rowAt(box, rows, x!, y!) }))),
  rowAtBadBox: [{ box: { left: 0, top: 0, width: 0, height: 10 }, rows: 5, x: 0, y: 0, expect: rowAt({ left: 0, top: 0, width: 0, height: 10 }, 5, 0, 0) }],
  rowBox: [0, 3, 23].map((row) => ({ box, rows: 24, row, expect: rowBox(box, 24, row) })),
  isPlainClick: [
    { button: 0, shiftKey: false, altKey: false, ctrlKey: false, metaKey: false },
    { button: 1, shiftKey: false, altKey: false, ctrlKey: false, metaKey: false },
    { button: 0, shiftKey: true, altKey: false, ctrlKey: false, metaKey: false },
    { button: 0, shiftKey: false, altKey: true, ctrlKey: false, metaKey: false },
    { button: 0, shiftKey: false, altKey: false, ctrlKey: true, metaKey: false },
    { button: 0, shiftKey: false, altKey: false, ctrlKey: false, metaKey: true },
  ].map((e) => ({ ...e, expect: isPlainClick(e) })),
  itemAtRow: (() => {
    const m = parseTermMenu(fixtures.find((f) => f.name === 'claude-permission')!.lines, undefined)!
    return [null, -1, ...m.items.map((i) => i.row), m.lastRow + 5].map((row) => ({ row, expect: itemAtRow(m, row)?.index ?? null }))
  })(),
}

writeFileSync(`${out}/menu.json`, JSON.stringify({ fixtures, bins, synthetic, hits }))
