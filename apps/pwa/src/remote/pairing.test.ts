import { describe, expect, it } from 'vitest'
import { createPairFlow, PAIR_TRIES, PairError, pairCandidates } from './pairing'
import type { NoiseSuite, QrView } from './noise'
import { toHex } from './bytes'
import { connectionDeps, createNetwork, FakeLink, jsonFrame, MemoryMachines, type FakeSocket } from '../test/fakes'
import { fakeNoise } from '../test/fakes'

const mkey = new Uint8Array(32).fill(5)
const view: QrView = { v: 1, machine: 'm9', name: 'Desk', host: null, port: null, relay: 'https://relay.example', mkey: toHex(mkey), exp: 0 }

function suite(): NoiseSuite {
  return {
    ...fakeNoise,
    decodeQr: () => view,
    pairFromQr: () => ({
      msg1: new Uint8Array([10]),
      finish: (msg2) => {
        if (msg2[0] !== 20) throw new Error('keyMismatch')
        return new Uint8Array([30])
      },
      desktopStatic: () => mkey,
      intoLink: () => new FakeLink(),
      dispose: () => {},
    }),
  }
}

function flow(reply: unknown) {
  const net = createNetwork()
  const sockets: FakeSocket[] = []
  net.routes.set('wss://relay.example/p/m9?t=boot', (socket) => {
    sockets.push(socket)
    socket.onClientSend = (data) => {
      if (data[0] === 10) socket.serverPush(new Uint8Array([20]))
      if (data[0] === 30) socket.serverPush(jsonFrame(reply))
    }
  })
  return { flow: createPairFlow({ ...connectionDeps(net, new MemoryMachines()), noise: suite() }), sockets }
}

describe('pair flow', () => {
  it('pairs over the relay with a bootstrap token and returns the machine', async () => {
    const { flow: f, sockets } = flow({ t: 'pair.ok', machine: 'm9', name: 'Real name', relay: 'https://relay.example', relayToken: 'x' })
    const machine = await f.pair({ qr: 'qr', token: 'boot', deviceName: 'phone' })
    expect(machine).toMatchObject({ id: 'm9', name: 'Real name', relayUrl: 'https://relay.example', policy: 'auto' })
    expect([...machine.mkey]).toEqual([...mkey])
    expect(sockets[0]?.isClosed).toBe(true)
  })

  it('maps pair.denied to a PairError', async () => {
    const { flow: f } = flow({ t: 'pair.denied' })
    await expect(f.pair({ qr: 'qr', token: 'boot', deviceName: 'phone' })).rejects.toMatchObject({ code: 'denied' })
  })

  it('tries again when the relay drops the first socket, but not on a final close', async () => {
    const net = createNetwork()
    let opens = 0
    net.routes.set('wss://relay.example/p/m9?t=boot', (socket) => {
      opens++
      socket.onClientSend = (data) => {
        if (opens === 1) {
          socket.serverClose(4503)
          return
        }
        if (data[0] === 10) socket.serverPush(new Uint8Array([20]))
        if (data[0] === 30) socket.serverPush(jsonFrame({ t: 'pair.ok', name: 'Desk' }))
      }
    })
    const f = createPairFlow({ ...connectionDeps(net, new MemoryMachines()), noise: suite() })
    await expect(f.pair({ qr: 'qr', token: 'boot', deviceName: 'phone' })).resolves.toMatchObject({ id: 'm9' })
    expect(opens).toBe(2)
    opens = 0
    net.routes.set('wss://relay.example/p/m9?t=boot', (socket) => {
      opens++
      socket.onClientSend = () => socket.serverClose(4429)
    })
    await expect(f.pair({ qr: 'qr', token: 'boot', deviceName: 'phone' })).rejects.toMatchObject({ code: 4429 })
    expect(opens).toBe(1)
  })

  it('gives up after PAIR_TRIES transient failures', async () => {
    const net = createNetwork()
    let opens = 0
    net.routes.set('wss://relay.example/p/m9?t=boot', (socket) => {
      opens++
      socket.onClientSend = () => socket.serverClose(4503)
    })
    const f = createPairFlow({ ...connectionDeps(net, new MemoryMachines()), noise: suite() })
    await expect(f.pair({ qr: 'qr', token: 'boot', deviceName: 'phone' })).rejects.toMatchObject({ code: 4503 })
    expect(opens).toBe(PAIR_TRIES)
  })

  it('dials every LAN address at once and uses the one that answers', async () => {
    const net = createNetwork()
    const lanView: QrView = { ...view, lan: [{ host: '10.9.9.9', port: 4320 }, { host: '192.168.1.5', port: 4320 }], tls: true, pt: 'tk' }
    const order: string[] = []
    const connector = async (url: string, budget: number) => {
      order.push(url)
      if (url.includes('10.9.9.9')) {
        await new Promise((r) => setTimeout(r, budget))
        throw new Error('unreachable')
      }
      return net.connector(url, budget)
    }
    net.routes.set('wss://192.168.1.5:4320/remote', (socket) => {
      socket.onClientSend = (data) => {
        if (data[0] === 10) socket.serverPush(new Uint8Array([20]))
        if (data[0] === 30) socket.serverPush(jsonFrame({ t: 'pair.ok', name: 'Desk' }))
      }
    })
    const noise = { ...suite(), decodeQr: () => lanView }
    const f = createPairFlow({ ...connectionDeps(net, new MemoryMachines()), connector, noise })
    const routes: string[] = []
    const machine = await f.pair({ qr: 'qr', deviceName: 'phone', onRoute: (r) => routes.push(r) })
    expect(machine.lastHost).toBe('192.168.1.5')
    expect(order).toEqual(['wss://10.9.9.9:4320/remote', 'wss://192.168.1.5:4320/remote'])
    expect(routes).toEqual(['lan'])
  })

  it('has no route without a token or LAN host', async () => {
    const { flow: f } = flow({})
    await expect(f.pair({ qr: 'qr', deviceName: 'phone' })).rejects.toBeInstanceOf(PairError)
  })
})

describe('pairCandidates', () => {
  const base: QrView = { ...view, lan: [{ host: '192.168.1.5', port: 4320 }, { host: '10.0.0.4', port: 4321 }], pt: 'ticket 1', tls: true }

  it('tries every LAN address first, then the relay with the ticket', () => {
    const list = pairCandidates(base, {}, 3000, 8000, 4320)
    expect(list.map((c) => c.url)).toEqual(['wss://192.168.1.5:4320/remote', 'wss://10.0.0.4:4321/remote', 'wss://relay.example/p/m9?pt=ticket%201'])
    expect(list.map((c) => c.budgetMs)).toEqual([3000, 3000, 8000])
  })

  it('falls back to a v1 host and a bootstrap token', () => {
    const v1: QrView = { ...view, host: '10.1.1.1', port: null, lan: undefined, pt: undefined, tls: true }
    expect(pairCandidates(v1, { token: 'abc' }, 1, 2, 4320).map((c) => c.url)).toEqual(['wss://10.1.1.1:4320/remote', 'wss://relay.example/p/m9?t=abc'])
  })

  it('skips the wss:// LAN addresses while the QR does not announce a TLS listener', () => {
    const list = pairCandidates({ ...base, tls: undefined }, {}, 3000, 8000, 4320)
    expect(list.map((c) => c.url)).toEqual(['wss://relay.example/p/m9?pt=ticket%201'])
    expect(pairCandidates({ ...base, tls: false, relay: null }, {}, 3000, 8000, 4320)).toEqual([])
  })

  it('has nothing to dial without any route', () => {
    expect(pairCandidates({ ...view, relay: null }, {}, 1, 2, 4320)).toEqual([])
  })
})
