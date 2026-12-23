export const meta = { id: 'a11y-keyboard-only', group: 'a11y', gate: 'G3', platforms: ['mac'], budgetMs: 45000, seed: 'monitor', serial: true }

const CHORD = {
  palette: 'Cmd+K',
  usage: 'Cmd+Shift+U',
  orbit: 'Cmd+Shift+O',
  layouts: 'Cmd+Alt+L',
}

function focusedNode(node, skipRoot = true) {
  if (!node) return null
  for (const c of node.children || []) {
    const hit = focusedNode(c, false)
    if (hit) return hit
  }
  if (!skipRoot && node.focused && node.id && node.role !== 'window') return node
  return null
}

export async function run({ app, expect, skip }) {
  const root = await app.tree({})
  const treeHasFocus = JSON.stringify(root).includes('"focused":true')
  if (!treeHasFocus) skip('bridge tree reports no focused node (AX focus not exposed)')

  const startFocus = focusedNode(root)

  await app.key(CHORD.palette)
  await app.waitFor({ id: 'kit.input.palette', visible: true })
  const inPalette = focusedNode(await app.tree({}))
  expect(inPalette && inPalette.id).toBe('kit.input.palette')
  await app.key('Escape')
  await app.waitFor({ id: 'kit.input.palette', hidden: true })

  await app.key(CHORD.usage)
  await app.waitFor({ idle: 250 })
  const usageShown = await app.exists('kit.segmented.usage-period')
  await app.key(CHORD.orbit)
  await app.waitFor({ idle: 250 })
  expect(await app.exists('kit.input.palette')).toBe(false)
  if (usageShown) expect(await app.exists('kit.segmented.usage-period')).toBe(false)

  const before = focusedNode(await app.tree({}))
  await app.key(CHORD.layouts)
  await app.waitFor({ id: 'kit.dialog.dialog', visible: true })
  const dialog = await app.find('kit.dialog.dialog')
  expect(dialog.role === 'dialog' || dialog.role === 'group' || dialog.role === 'window').toBe(true)
  await app.key('Tab')
  const inDialog = focusedNode(await app.tree({}))
  expect(inDialog !== null).toBe(true)
  await app.key('Escape')
  await app.waitFor({ id: 'kit.dialog.dialog', hidden: true })
  await app.waitFor({ idle: 200 })

  const after = focusedNode(await app.tree({}))
  expect(after !== null).toBe(true)
  if (before && startFocus) expect(after.id).toBe(before.id)
  expect(await app.exists('kit.dialog.dialog')).toBe(false)
}
