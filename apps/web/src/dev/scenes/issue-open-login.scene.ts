import { defineComponent, h } from 'vue'
import { i18n } from '../../i18n'
import gitV117 from '../../features/git/i18n/git-v117'
import { waitFor } from './helpers'
import { defineScene } from './types'

export default defineScene({
  id: 'issue-open-login',
  title: 'Open from GitHub issue when gh is not signed in',
  covers: ['features/git/components/IssueOpenDialog'],
  desktop: { ghIssues: () => Promise.resolve({ ok: false, error: 'gh.login' }) },
  setup: async () => {
    i18n.global.mergeLocaleMessage('en', gitV117.en)
    i18n.global.mergeLocaleMessage('vi', gitV117.vi)
    const { default: IssueOpenDialog } = await import('../../features/git/components/IssueOpenDialog.vue')
    return defineComponent({ render: () => h(IssueOpenDialog, { root: 'F:/work/x' }) })
  },
  play: async () => {
    await waitFor(() => !!document.querySelector('[data-issue-signin]'))
  },
})
