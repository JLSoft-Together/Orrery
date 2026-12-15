import { describe, expect, it } from 'vitest'
import { ansiStrip, normalizeUrl, scanForget, scanLog, urlLabel, urlsOfLine } from './devServer'

describe('dev server scan', () => {
  it('finds urls in vite', () => {
    expect(scanLog(['\n  VITE v7.1.0  ready in 312 ms\n\n  \x1b[32m➜\x1b[39m  \x1b[1mLocal\x1b[22m:   \x1b[36mhttp://localhost:\x1b[1m5173\x1b[22m/\x1b[39m\n  ➜  Network: http://192.168.1.20:5173/\n']).flat()).toEqual(['http://localhost:5173/'])
  })

  it('finds urls in vite preview', () => {
    expect(scanLog(['  ➜  Local:   http://localhost:4173/\n  ➜  Network: use --host to expose\n']).flat()).toEqual(['http://localhost:4173/'])
  })

  it('finds urls in next', () => {
    expect(scanLog(['   ▲ Next.js 15.1.0\n   - Local:        http://localhost:3000\n   - Network:      http://192.168.0.5:3000\n\n ✓ Ready in 1.2s\n']).flat()).toEqual(['http://localhost:3000/'])
  })

  it('finds urls in nuxt', () => {
    expect(scanLog(['  ➜ Local:    http://localhost:3000/\n  ➜ Network:  http://10.0.0.7:3000/\n']).flat()).toEqual(['http://localhost:3000/'])
  })

  it('finds urls in angular', () => {
    expect(scanLog(['** Angular Live Development Server is listening on localhost:4200, open your browser on http://localhost:4200/ **\n']).flat()).toEqual(['http://localhost:4200/'])
  })

  it('finds urls in webpack', () => {
    expect(scanLog(['<i> [webpack-dev-server] Project is running at:\n<i> [webpack-dev-server] Loopback: http://localhost:8080/\n<i> [webpack-dev-server] On Your Network (IPv4): http://172.20.10.3:8080/\n']).flat()).toEqual(['http://localhost:8080/'])
  })

  it('finds urls in expo', () => {
    expect(scanLog(['Starting Metro Bundler\nWeb is waiting on http://localhost:8081\n']).flat()).toEqual(['http://localhost:8081/'])
  })

  it('finds urls in flutter', () => {
    expect(scanLog(['Launching lib/main.dart on Web Server in debug mode...\nlib/main.dart is being served at http://localhost:54321\n']).flat()).toEqual(['http://localhost:54321/'])
  })

  it('finds urls in python', () => {
    expect(scanLog(['Serving HTTP on 0.0.0.0 port 8000 (http://0.0.0.0:8000/) ...\n']).flat()).toEqual(['http://localhost:8000/'])
  })

  it('finds urls in ipv6', () => {
    expect(scanLog(['  ➜  Local:   http://[::1]:5173/\n']).flat()).toEqual(['http://localhost:5173/'])
  })

  it('finds urls in lan only', () => {
    expect(scanLog(['  Network: http://192.168.1.20:3000/\n']).flat()).toEqual(['http://192.168.1.20:3000/'])
  })

  it('finds urls in network 172', () => {
    expect(scanLog(['Network: http://172.31.4.5:3000/path?a=b c\n']).flat()).toEqual(['http://172.31.4.5:3000/path?a=b'])
  })

  it('finds urls in request log', () => {
    expect(scanLog(['Server ready\nGET http://localhost:3000/api/users 200 12ms\n']).flat()).toEqual([])
  })

  it('finds urls in access log', () => {
    expect(scanLog(['127.0.0.1 - - [23/Nov/2026 10:00:00] "GET / HTTP/1.1" 200 -\nlistening\n']).flat()).toEqual([])
  })

  it('finds urls in post log', () => {
    expect(scanLog(['ready\n[nuxt] POST http://localhost:3000/api/x 201\n']).flat()).toEqual([])
  })

  it('finds urls in fetching', () => {
    expect(scanLog(['Fetching http://localhost:3000/health\n']).flat()).toEqual([])
  })

  it('finds urls in public host', () => {
    expect(scanLog(['Local: https://example.com:3000/\n']).flat()).toEqual([])
  })

  it('finds urls in public ip', () => {
    expect(scanLog(['Network: http://8.8.8.8:3000/\n']).flat()).toEqual([])
  })

  it('finds urls in marker reach', () => {
    expect(scanLog(['Server running\n\n  http://localhost:6001/\nfoo\nbar\nbaz\nhttp://localhost:6002/\n']).flat()).toEqual(['http://localhost:6001/'])
  })

  it('finds urls in https default port', () => {
    expect(scanLog(['Local: https://localhost:443/\nLocal: http://localhost:80/\n']).flat()).toEqual([])
  })

  it('finds urls in bad octet', () => {
    expect(scanLog(['Network: http://10.0.0.300:3000/\n']).flat()).toEqual([])
  })

  it('finds urls in uppercase', () => {
    expect(scanLog(['LOCAL: HTTP://LOCALHOST:3000/Path\n']).flat()).toEqual(['http://localhost:3000/Path'])
  })

  it('finds urls in port long', () => {
    expect(scanLog(['Local: http://localhost:123456/x\n']).flat()).toEqual(['http://localhost:12345/'])
  })

  it('finds urls in dup port lan', () => {
    expect(scanLog(['Local: http://192.168.1.2:3000/\nNetwork: http://10.0.0.1:3000/\n']).flat()).toEqual(['http://192.168.1.2:3000/'])
  })

  it('keeps a partial line between chunks', () => {
    expect(scanLog(['  ➜  Local:   http://loc', 'alhost:5173/\n  ➜  Network: x\n'])).toEqual([[], ['http://localhost:5173/']])
  })

  it('handles crlf and cr line ends', () => {
    expect(scanLog(['Local: http://localhost:3001/\r\nNetwork: http://10.1.1.1:3002/\rdone\r'])[0]).toEqual(['http://localhost:3001/', 'http://10.1.1.1:3002/'])
  })

  it('forgets a url so it shows again', () => {
    const r = scanForget(['Local: http://localhost:5173/\n'], 'http://localhost:5173/', 'Local: http://localhost:5173/\n')
    expect(r.before).toEqual(['http://localhost:5173/'])
    expect(r.after).toEqual(['http://localhost:5173/'])
  })

  it('strips ansi', () => {
    expect(ansiStrip('\x1b[32mgreen\x1b[0m \x1b]0;title\x07x \x1b]8;;http://a\x1b\\link\x1b]8;;\x1b\\ \x1bM \x1b[ broken')).toBe('green x link  roken')
    expect(ansiStrip('plain')).toBe('plain')
  })

  it('lists loopback urls of a line', () => {
    expect(urlsOfLine('open http://localhost:3000/a, or http://127.0.0.1:3001.')).toEqual(['http://localhost:3000/a', 'http://127.0.0.1:3001/'])
  })

  it('normalizes and labels urls', () => {
    expect(normalizeUrl('http://0.0.0.0:8000/.')).toBe('http://localhost:8000/')
    expect(normalizeUrl('http://localhost:80/')).toBeNull()
    expect(normalizeUrl('http://[::]:9000')).toBe('http://localhost:9000/')
    expect(normalizeUrl('http://192.168.01.5:3000/a/../b/./c')).toBe('http://192.168.1.5:3000/b/c')
    expect(urlLabel('http://localhost:5173/')).toBe('localhost:5173')
    expect(urlLabel('nonsense')).toBe('nonsense')
  })
})
