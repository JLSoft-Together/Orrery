import { SAMPLE_EMAILS } from './helpers'

export const account = (id: string, email: string | null, plan: string | null, loggedIn = true) => ({ id, email, plan, loggedIn, homeKey: id })

export const THREE_CLAUDE = {
  claude: {
    pick: 'auto',
    list: [
      account('system', SAMPLE_EMAILS.dev, 'max', true),
      account('acc-work', SAMPLE_EMAILS.work, 'pro', true),
      account('acc-old', SAMPLE_EMAILS.old, null, false),
    ],
  },
  codex: { pick: 'system', list: [account('system', SAMPLE_EMAILS.dev, 'plus', true)] },
}

export const ONLY_SYSTEM = {
  claude: { pick: 'system', list: [account('system', null, null, true)] },
  codex: { pick: 'system', list: [account('system', null, null, true)] },
}
