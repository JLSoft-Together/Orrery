import { describe, expect, it } from 'vitest'
import { fileLabel, gitPill, isSecretPath, lineWindow, placePopover, unavailableOf, windowStart } from './hoverPreview'
import { checkOptions, groupErrors } from './checks'

describe('hover preview more: secret paths', () => {
  it('blocks every named secret file and extension, any case, any separator', () => {
    for (const p of ['/p/.ENV', '/p/.env.', 'C:\\p\\.Env.production', '/p/.envrc', '/p/.npmrc', '/p/.netrc', '/p/.pypirc', '/p/local.properties', '/p/GoogleService-Info.plist', '/p/id_ed25519.pub', '/p/id_dsa', '/p/credentials', '/p/credentials.json', '/p/secret', '/p/secrets.env', '/p/a.P12', '/p/b.pfx', '/p/c.jks', '/p/d.mobileprovision', '/p/e.gpg', '/p/f.asc', '/p/g.kdbx', '/p/.pem', '/home/u/.AWS/credentials', '/home/u/.gnupg/pubring.kbx', 'C:\\Users\\x\\.ssh\\known_hosts']) {
      expect(isSecretPath(p), p).toBe(true)
    }
  })
  it('lets look-alikes and templates through', () => {
    for (const p of ['/p/.env.sample', '/p/.ENV.TEMPLATE', '/p/envfile', '/p/.environment', '/p/credential', '/p/mysecret.txt', '/p/id_rsa.bak', '/p/notes.pemx', '/p/.sshd/config', '/p/dir/.ssh', '', '/', '/p/secrets_manager.ts', '/p/idol.ts']) {
      expect(isSecretPath(p), p).toBe(false)
    }
  })
})

describe('hover preview more: window and rows', () => {
  it('clamps the window start for odd sizes and lines', () => {
    expect(windowStart(100, 0)).toBe(1)
    expect(windowStart(100, -5)).toBe(1)
    expect(windowStart(10, 5, 4)).toBe(4)
    expect(windowStart(10, 10, 4)).toBe(7)
    expect(windowStart(8, 8)).toBe(1)
    expect(windowStart(9, 9)).toBe(2)
  })
  it('splits mixed line endings and keeps Vietnamese text', () => {
    const rows = lineWindow('một\rhai\r\nba\nbốn\n', 3)
    expect(rows.map((r) => r.text)).toEqual(['một', 'hai', 'ba', 'bốn'])
    expect(rows.map((r) => r.hit)).toEqual([false, false, true, false])
    expect(lineWindow('x\n\n', 1).map((r) => r.text)).toEqual(['x', ''])
    expect(lineWindow('a\nb\nc', 2, 2).map((r) => r.n)).toEqual([2, 3])
    expect(lineWindow('\n', 1).map((r) => r.text)).toEqual([''])
    expect(lineWindow(`${'đ'.repeat(161)}`, 1)[0]!.text).toBe(`${'đ'.repeat(160)}...`)
  })
  it('labels and places a popover in all four corners', () => {
    expect(fileLabel('')).toBe('')
    expect(fileLabel('/')).toBe('/')
    expect(fileLabel('dir/')).toBe('dir')
    expect(placePopover(-50, 10, 1000, 800)).toEqual({ left: 8, top: 26 })
    expect(placePopover(2000, 10, 1000, 800, 300)).toEqual({ left: 692, top: 26 })
    expect(placePopover(100, 480, 1000, 800)).toEqual({ left: 100, top: 496 })
    expect(placePopover(100, 481, 1000, 800)).toEqual({ left: 100, bottom: 333 })
    expect(placePopover(100, 799, 1000, 800)).toEqual({ left: 100, bottom: 15 })
  })
  it('maps change kinds and unavailable views', () => {
    expect(gitPill({ ok: true, root: '/r', rel: 'a', kind: 'deleted', staged: false, text: '', binary: false, tooLarge: false, untracked: false })).toBe('modified')
    expect(gitPill({ ok: true, root: '/r', rel: 'a', kind: 'renamed', staged: false, text: '', binary: false, tooLarge: false, untracked: false })).toBe('modified')
    expect(unavailableOf({ kind: 'text', path: '/a', size: 1, mtimeMs: 0 })).toBeNull()
  })
})

describe('checks more', () => {
  const g = (source: string, names: string[]) => ({ source, file: 'f', items: names.map((name) => ({ name, run: `${source} run ${name}` })) })
  it('keeps only check names of known runners and caps at twenty', () => {
    const scripts = { dir: '/r', groups: [g('npm', ['test:e2e', 'lint:fix', 'check:a.b-c', 'tests', 'unit', 'test:', 'Test', 'vet', 'analyse']), g('flutter', ['test']), g('cargo', ['check', 'build'])] } as never
    expect(checkOptions(scripts, false).map((o) => `${o.source}/${o.name}`)).toEqual(['npm/test:e2e', 'npm/lint:fix', 'npm/check:a.b-c', 'npm/tests', 'npm/vet', 'npm/analyse', 'cargo/check'])
    const many = { dir: '/r', groups: Array.from({ length: 30 }, (_, i) => g('npm', [`test:${i}`])) } as never
    expect(checkOptions(many, true)).toHaveLength(20)
    expect(checkOptions({ dir: '/r', groups: [] }, true)).toEqual([{ source: 'flutter', name: 'analyze', label: 'flutter analyze' }])
  })
  it('orders errors before warnings, then by line, keeping first-seen files', () => {
    const e = (file: string, line: number, severity: 'error' | 'warning') => ({ file, line, col: 1, message: 'm', severity })
    const out = groupErrors([e('b', 4, 'warning'), e('a', 7, 'warning'), e('b', 9, 'error'), e('a', 3, 'warning'), e('b', 1, 'warning'), e('a', 1, 'error')])
    expect(out.map((x) => [x.file, x.items.map((i) => `${i.severity[0]}${i.line}`)])).toEqual([
      ['b', ['e9', 'w1', 'w4']],
      ['a', ['e1', 'w3', 'w7']],
    ])
    expect(groupErrors([])).toEqual([])
  })
})
