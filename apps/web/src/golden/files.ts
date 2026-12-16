import type { SearchQuery } from '../core/lib/preview'
import { highlighter, hitRuns, replaceRuns } from '../features/files/lib/searchView'

export const hitRunsQ = (text: string, q: SearchQuery) => hitRuns(text, highlighter(q))

export const replaceRunsQ = (text: string, q: SearchQuery, template: string) => replaceRuns(text, highlighter(q), template, q.regex)
