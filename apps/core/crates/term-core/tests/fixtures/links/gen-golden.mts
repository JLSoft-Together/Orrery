import { writeFileSync } from 'node:fs'
import { breaksInsideUrl, fileUrlToPath, findLinks, inLinks, isLoopbackUrl, joinPath, joinWrappedLinks, oscLinkUri, resolveLink, type RowInfo } from '../../../../../../../apps/web/src/features/files/lib/fileLinks'

const out = process.argv[2]!
const U = 'https://www.figma.com/oauth?client_id=abc123&redirect_uri=http%3A%2F%2Flocalhost%3A5555%2Fcallback&state=xyz'

const finds = [
  'error at C:\\work\\app\\src\\main.ts:42:7 here',
  'see /home/me/site/index.html.',
  'D:/x/y.vue:10',
  'Wrote src/components/App.vue',
  './dist/index.html',
  'src/a.ts(12,5): error TS2322',
  'src/a.ts(12, 5): error',
  'src/a.ts(12,5 broken',
  'src/a.ts(12) ok',
  'Updated package.json and README.md',
  'e.g. version 1.2.3 on example.com',
  'Agent.model is node_modules/foo',
  'ratio 3/4 and a/b',
  'via https://github.com/a/b.js.',
  '(see https://www.figma.com/oauth?client_id=x&state=y)',
  '│ http://example.com/a │',
  'Local: http://localhost:5173/, network off',
  '(open http://127.0.0.1:8080/app?x=1)',
  'file:///C:/work/a%20b/index.html',
  'file:///home/me/a.html.',
  'file://server/share/a.txt',
  'file:///bad%zz/a.txt',
  '  src/x.ts:9 ok',
  'src/x.ts:0 zero',
  'src/x.ts:12:0 zero col',
  'src/x.ts:12:3:4',
  '/etc/hosts',
  '/etc/hosts:3',
  '/a',
  '/ab',
  '/ab.c',
  'x/ab.c',
  'foo.bar',
  'foo.ts',
  'Makefile.mk',
  'a.b.c/d.e',
  '~/dev/app/main.rs:10:5',
  'a//b.ts',
  '../up/file.ts:7',
  'C:\\',
  'C:\\a',
  'C:\\a.b',
  'xC:\\a\\b.ts',
  'user@host.com/path/file.ts',
  'http://',
  'https://a',
  'HTTP://upper.case/x',
  'see (https://example.com/a(b)c) now',
  'https://a.dev/x?y=1;',
  'https://a.dev/x.,',
  'two https://a.dev/one and https://a.dev/two!',
  'src/a.ts:5 src/b.ts:6',
  'ok `src/a.ts` ok',
  '"src/a.ts"',
  '[src/a.ts]',
  'docs/readme.MD:3:4',
  'caf\u00e9 src/caf\u00e9/x.ts:2',
  '\u2502 src/a.ts:12 \u2502',
  'tsc src/very/long/path/to/some/deep/component/File.tsx(120,15): error',
  'a.ts:1',
  'dir\\sub\\file.py:3',
  'dir\\sub\\noext',
  '/tmp/noext',
  '/tmp/noext:4',
  '/tmp/.hidden',
  '/tmp/a.',
  '/tmp/a..',
  '..',
  './',
  'name.dockerfile',
  'Dockerfile',
  'x.longextension12',
  'x/y.longext1234',
  'x/y.longext12345',
  'port 3000/tcp and v1.0/x.y',
  'a:1 b:2',
  'file:///a/b.txt:3',
  'https://x.dev/a)',
  'https://x.dev/a(1))',
]

const joins = [
  { sel: `${U.slice(0, 40)}\n  ${U.slice(40, 80)}\r\n  ${U.slice(80)}`, uris: [U] },
  { sel: `copy this URL manually\n  ${U.slice(0, 50)}\n  ${U.slice(50)}\nPress Enter`, uris: [U] },
  { sel: `\u2502 ${U.slice(0, 50)} \u2502\n\u2502 ${U.slice(50)}        \u2502`, uris: [U] },
  { sel: 'a\nb\r\nc', uris: [] },
  { sel: 'https://a.dev/one\nhttps://a.dev/two', uris: ['https://a.dev/one', 'https://a.dev/two'] },
  { sel: `${U.slice(0, 40)}\n${U.slice(40)}`, uris: [] },
  { sel: 'one\ntwo', uris: [U] },
  { sel: '', uris: [] },
  { sel: '\n', uris: [U] },
  { sel: 'x\n\ny', uris: ['xy'] },
]

const screen = (...lines: string[]) =>
  lines.map((l): RowInfo => {
    const wrapped = l.startsWith('~')
    const text = wrapped ? l.slice(1) : l
    return { text, end: text.replace(/[\s\u2500-\u257f]+$/, '').length, wrapped }
  })
const url = 'https://example.com/oauth?client_id=abcdefghij&state=0123456789'
const long = `${url}&more=${'x'.repeat(60)}`
const tail = long.slice(105)
const long2 = `${url}&tail=${'y'.repeat(30)}`
const screens = [
  screen(`  ${url.slice(0, 38)}`, `  ${url.slice(38)}`, 'Press Enter'),
  screen(`\u2502 ${long.slice(0, 35)} \u2502`, `\u2502 ${long.slice(35, 70)} \u2502`, `\u2502 ${long.slice(70, 105)} \u2502`, `\u2502 ${tail}${' '.repeat(35 - tail.length)} \u2502`),
  screen(long2.slice(0, 40), `~${long2.slice(40, 78)}`, `  ${long2.slice(78)}`),
  screen(`  ${url.slice(0, 20)}`, `  ${url.slice(20)}`),
  screen('this sentence is long enough to reach the', 'edge of the row'),
  screen(`  ${url.slice(0, 38)}`, '  https://other.dev/'),
  screen(`  ${url.slice(0, 38)}`, ''),
  screen('x'.repeat(39), 'y'.repeat(10)),
]

const breaks = screens.flatMap((rows, s) => rows.map((_, y) => ({ screen: s, y, cols: 40, expect: breaksInsideUrl((i) => rows[i], y, 40) })))

const doc = {
  finds: finds.map((text) => ({ text, expect: findLinks(text).map((l) => ({ start: l.start, end: l.end, text: l.text, target: l.target })) })),
  joins: joins.map((j) => ({ ...j, expect: joinWrappedLinks(j.sel, inLinks(j.uris)) })),
  screens: screens.map((rows) => rows.map((r) => ({ text: r.text, end: r.end, wrapped: r.wrapped }))),
  breaks,
  joinPaths: [
    ['C:\\work\\app', './src/../dist/index.html'],
    ['/home/me/app', 'src/a.ts'],
    ['/', 'a/b'],
    ['/a/b', '../../../x'],
    ['D:/proj', 'x\\y.ts'],
    ['c:\\p', '..\\q.ts'],
    ['/home/me/app/', './a//b.ts'],
  ].map(([cwd, rel]) => ({ cwd, rel, expect: joinPath(cwd!, rel!) })),
  resolves: ['src/a.ts:3', 'http://localhost:3000', '/abs/a.ts:2:1', 'C:\\x\\y.ts', 'file://server/s/a.txt', './b.ts'].flatMap((text) =>
    [undefined, '/p', 'C:\\w'].map((cwd) => {
      const link = findLinks(text)[0]!
      return { text, cwd: cwd ?? null, expect: resolveLink(link, cwd) }
    }),
  ),
  fileUrls: ['file:///home/me/a.html', 'https://x', 'file:///C:/a/b.txt', 'file://srv/a/b', 'file:///a/%E4%BD%A0.txt', 'file:///a/../b/./c.txt', 'file://localhost/etc/x', 'file:///bad%zz'].map((u) => ({ url: u, expect: fileUrlToPath(u) })),
  loopbacks: ['http://localhost:5173/', 'http://127.0.0.1:8080/x', 'http://[::1]:3000', 'https://www.figma.com/oauth', 'https://localhost.evil.com/', 'not a url', 'http://LOCALHOST/', 'http://user@localhost:1/', 'localhost:5173'].map((u) => ({ url: u, expect: isLoopbackUrl(u) })),
  oscUris: [';https://figma.com/oauth?x=1', 'id=a1;https://a.b/c;d', ';', '', 'noseparator'].map((d) => ({ data: d, expect: oscLinkUri(d) })),
}
writeFileSync(out, JSON.stringify(doc, (_k, v) => (v === undefined ? null : v), 1))
