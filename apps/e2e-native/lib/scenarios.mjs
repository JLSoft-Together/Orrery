import { readdirSync, statSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { gateRank } from './args.mjs'

export function findFiles(dir) {
  const out = []
  let entries
  try {
    entries = readdirSync(dir)
  } catch {
    return out
  }
  for (const name of entries.sort()) {
    const p = join(dir, name)
    if (statSync(p).isDirectory()) out.push(...findFiles(p))
    else if (name.endsWith('.e2e.mjs')) out.push(p)
  }
  return out
}

export async function loadScenarios(dir) {
  const list = []
  for (const file of findFiles(dir)) {
    const mod = await import(pathToFileURL(resolve(file)).href)
    if (!mod.meta || typeof mod.run !== 'function') throw new Error(`${file}: needs export meta + run`)
    const m = mod.meta
    if (!m.id || !m.group) throw new Error(`${file}: meta.id and meta.group required`)
    list.push({
      id: m.id,
      group: m.group,
      gate: m.gate || 'G9',
      platforms: m.platforms || ['win', 'mac'],
      budgetMs: m.budgetMs || 30000,
      seed: m.seed || null,
      telegram: Boolean(m.telegram),
      agentInput: Boolean(m.agentInput),
      serial: Boolean(m.serial),
      stubOnly: m.stubOnly || null,
      blocked: m.blocked || {},
      file,
      run: mod.run,
    })
  }
  const seen = new Set()
  for (const s of list) {
    if (seen.has(s.id)) throw new Error(`duplicate scenario id ${s.id}`)
    seen.add(s.id)
  }
  return list
}

export function selectScenarios(all, { group, gate, only = [], platform, quarantined = new Set(), stub = false }) {
  const run = []
  const skipped = []
  for (const s of all) {
    if (only.length && !only.includes(s.id)) continue
    if (group && s.group !== group) continue
    if (gate && gateRank(s.gate) > gateRank(gate)) continue
    if (!stub && !s.platforms.includes(platform)) {
      skipped.push({ id: s.id, group: s.group, gate: s.gate, reason: `platform ${platform} not in [${s.platforms.join(',')}]` })
      continue
    }
    const why = stub ? null : s.stubOnly ? `stub only: ${s.stubOnly}` : s.blocked?.[platform] ? `blocked on ${platform}: ${s.blocked[platform]}` : null
    if (why) {
      skipped.push({ id: s.id, group: s.group, gate: s.gate, reason: why })
      continue
    }
    if (quarantined.has(s.id)) {
      skipped.push({ id: s.id, group: s.group, gate: s.gate, reason: 'quarantine (flaky)' })
      continue
    }
    run.push(s)
  }
  return { run, skipped }
}
