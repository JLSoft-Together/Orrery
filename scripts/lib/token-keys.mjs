const range = (prefix, from, to) => Array.from({ length: to - from + 1 }, (_, i) => `${prefix}${from + i}`)

export const GROUPS = {
  base: ['canvas', 'bg-a', 'bg-b', 'bg-c', 'bg-image', 'side', 'surface', 'raised', 'control', 'material', 'material-pop', 'glass-edge'],
  ink: ['ink', 'ink-muted', 'ink-faint', 'ink-disabled', 'line', 'line-strong', 'hover', 'fill', 'fill-strong'],
  accent: ['accent', 'accent-ink', 'accent-hi', 'on-accent', 'accent-soft', 'focus', 'selection', 'line-accent'],
  status: ['working', 'waiting', 'idle', 'done', 'error', 'stale', 'working-soft', 'waiting-soft', 'error-soft', 'done-soft'],
  extra: ['warning', 'warning-soft', 'favorite', 'peer', 'peer-soft'],
  diff: ['diff-add', 'diff-del', 'diff-mod', 'diff-add-soft', 'diff-del-soft', 'diff-mod-soft', 'diff-add-well', 'diff-del-well', 'diff-mod-well'],
  agent: ['agent-claude', 'agent-claude-ink', 'agent-codex', 'agent-shell-mark', 'agent-deepseek', 'agent-browser', 'agent-file'],
  well: ['well', 'well-clear', 'well-ink', 'well-dim', 'well-selection', 'well-line'],
  term: [...range('ansi-', 0, 15), 'syn-keyword', 'syn-string', 'syn-number', 'syn-comment', 'syn-type', 'syn-func', 'syn-var'],
  cat: [...range('cat-', 1, 8), ...range('model-', 1, 8)],
  shadow: ['shadow', 'shadow-control', 'shadow-pop', 'shadow-accent', 'scrim', 'drawer-scrim'],
  derived: ['grid', 'flow-dot', 'edge'],
  shapeColor: [
    'panel-bg',
    'panel-edge',
    'chrome-line',
    'chrome-fill',
    'tab-on-bg',
    'tab-on-shadow',
    'tab-on-bar',
    'tab-rail',
    'chip-fill',
    'pane-ring',
    'pane-ring-mix',
    'pane-bar',
    'pane-head-tint',
    'dim-inactive',
    'seg-track',
    'seg-thumb',
    'seg-thumb-shadow',
    'seg-on-ink',
  ],
}

export const KEYS = Object.values(GROUPS).flat()

export const SHADOW_KEYS = ['shadow', 'shadow-control', 'shadow-pop', 'shadow-accent', 'panel-edge', 'tab-on-shadow', 'tab-on-bar', 'pane-bar', 'seg-thumb-shadow']
export const IMAGE_KEYS = ['bg-image']
export const RAW_KEYS = ['chip-fill', 'pane-ring-mix', 'dim-inactive']

export function kindOf(key) {
  if (SHADOW_KEYS.includes(key)) return 'shadow'
  if (IMAGE_KEYS.includes(key)) return 'image'
  if (RAW_KEYS.includes(key)) return 'raw'
  return 'color'
}

export const LEGACY_OVERRIDES = {
  'bg-a': 'transparent',
  'bg-b': 'transparent',
  'bg-c': 'transparent',
  'bg-image': 'none',
  side: 'var(--ccm-material)',
  'glass-edge': 'var(--ccm-line-strong)',
  hover: 'color-mix(in srgb, var(--ccm-ink) 6%, transparent)',
  'well-clear': 'var(--ccm-well)',
  'well-dim': 'color-mix(in srgb, var(--ccm-well-ink) 62%, var(--ccm-well))',
  grid: 'color-mix(in srgb, var(--ccm-ink) 7%, var(--ccm-canvas))',
  'flow-dot': 'color-mix(in srgb, var(--ccm-ink) 16%, var(--ccm-canvas))',
  edge: 'color-mix(in srgb, var(--ccm-ink) 36%, var(--ccm-canvas))',
  'drawer-scrim': 'color-mix(in srgb, var(--ccm-canvas) 10%, transparent)',
}

export const ACCENT_HI_FACTOR = 0.08

export const FRAME_SPEC = {
  z: { chrome: 10, drawer: 20, popover: 30, dialog: 40, toast: 50, tooltip: 60 },
  size: { row: 32, tab: 28, tabstrip: 36, pane_head: 34, rail: 264, rail_avatar: 56 },
}

export const ALIASES = { nebula: 'mist', aurora: 'mist', dawn: 'orrery', 'console-next': 'graphite' }
