import { describe, expect, it, vi } from 'vitest'
import { catalogClaims, createTopicMerge, isFreshInstallWith, pickChatAfterDiscover, tipsScenario } from './p10misc'

vi.mock('../features/telegram/lib/telegram', () => ({
  hasTelegram: true,
  onTelegram: vi.fn(() => () => undefined),
  telegramCreateTopic: vi.fn(),
  telegramDiscover: vi.fn(),
  telegramInstallCommand: vi.fn(),
  telegramInstallReceive: vi.fn(),
  telegramPair: vi.fn(),
  telegramRouteRemove: vi.fn(),
  telegramRouteSet: vi.fn(),
  telegramSessionRouteRemove: vi.fn(),
  telegramSessionRouteSet: vi.fn(),
  telegramSet: vi.fn(),
  telegramState: vi.fn(async () => null),
  telegramTest: vi.fn(),
  telegramUnpair: vi.fn(),
  telegramUser: vi.fn(),
}))

const chat = (chatId: string, isForum = false, topics: { threadId: number; name: string }[] = []) => ({ chatId, title: chatId, isForum, botAdmin: true, canManageTopics: isForum, topics })

describe('telegram store chat pick', () => {
  const list = [chat('-1', false), chat('-2', true), chat('-3', true)]

  it('keeps the chosen chat while it is still listed', async () => {
    expect(await pickChatAfterDiscover(list, [], '-3')).toBe('-3')
  })

  it('prefers a routed chat, then the first forum, then the first chat', async () => {
    expect(await pickChatAfterDiscover(list, [{ chatId: 'x' }, { chatId: '-3' }], null)).toBe('-3')
    expect(await pickChatAfterDiscover(list, [], '-9')).toBe('-2')
    expect(await pickChatAfterDiscover([chat('-1'), chat('-4')], [], null)).toBe('-1')
    expect(await pickChatAfterDiscover([], [], null)).toBeNull()
  })
})

describe('telegram store create topic', () => {
  it('adds the new topic to its chat once', async () => {
    const list = [chat('-1', true, [{ threadId: 2, name: 'a' }]), chat('-2', true)]
    const out = await createTopicMerge(list, '-1', { threadId: 5, name: 'app' })
    expect(out?.[0]?.topics.map((t) => t.threadId)).toEqual([2, 5])
    expect(out?.[1]?.topics).toEqual([])
    const again = await createTopicMerge(list, '-1', { threadId: 2, name: 'a' })
    expect(again?.[0]?.topics).toHaveLength(1)
  })
})

describe('fresh install', () => {
  it('is fresh until a setup or tour key exists', () => {
    expect(isFreshInstallWith([])).toBe(true)
    expect(isFreshInstallWith(['ccm.tourDone'])).toBe(false)
    expect(isFreshInstallWith(['ccm.setupDone', 'ccm.tourWorkspaceDone'])).toBe(false)
    expect(isFreshInstallWith(['other'])).toBe(true)
  })
})

describe('tips store', () => {
  it('tips after three mouse uses, spaces tips out and retires on a key', () => {
    const out = tipsScenario({
      raw: null,
      steps: [
        { op: 'mouse', action: 'newTab', at: 1_000_000_000 },
        { op: 'mouse', action: 'newTab', at: 1_000_001_000 },
        { op: 'mouse', action: 'newTab', at: 1_000_002_000 },
        { op: 'mouse', action: 'split', at: 1_000_003_000 },
        { op: 'dismiss' },
        { op: 'key', action: 'newTab' },
        { op: 'setOff', off: true },
      ],
    }) as { state: { off: boolean; learned: string[]; shown: Record<string, number> }; current: string | null }[]
    expect(out[2]!.current).toBe('newTab')
    expect(out[2]!.state.shown.newTab).toBe(1)
    expect(out[4]!.current).toBeNull()
    expect(out[5]!.state.learned).toEqual(['newTab'])
    expect(out[6]!.state.off).toBe(true)
  })

  it('honours stored state and the gap between tips', () => {
    const out = tipsScenario({
      raw: '{"off":false,"learned":["tab"],"shown":{"split":1}}',
      steps: [
        { op: 'mouse', action: 'tab', at: 2_000_000_000 },
        { op: 'mouse', action: 'tab', at: 2_000_000_100 },
        { op: 'mouse', action: 'tab', at: 2_000_000_200 },
        { op: 'mouse', action: 'split', at: 2_000_000_300 },
        { op: 'mouse', action: 'split', at: 2_000_000_400 },
        { op: 'mouse', action: 'split', at: 2_000_000_500 },
        { op: 'mouse', action: 'focus', at: 2_000_000_600 },
        { op: 'mouse', action: 'focus', at: 2_000_000_700 },
        { op: 'mouse', action: 'focus', at: 2_000_000_800 },
        { op: 'mouse', action: 'focus', at: 2_000_300_000 },
        { op: 'mouse', action: 'focus', at: 2_000_300_100 },
        { op: 'mouse', action: 'focus', at: 2_000_300_200 },
      ],
    }) as { current: string | null }[]
    expect(out[2]!.current).toBeNull()
    expect(out[5]!.current).toBe('split')
    expect(out[8]!.current).toBe('split')
    expect(out[11]!.current).toBe('focus')
  })
})

describe('catalog claims', () => {
  it('lists the server names and plugin ids the catalog owns', () => {
    const c = catalogClaims()
    expect(c.servers).toContain('github')
    expect(c.plugins).toContain('pm-toolkit@pm-skills')
  })
})
