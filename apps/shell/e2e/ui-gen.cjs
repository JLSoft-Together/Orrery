function uiGenScript(opts = {}) {
  const sets = []
  if (opts.palette) sets.push(`localStorage.setItem('ccm.nextTheme', ${JSON.stringify(opts.palette)})`)
  if (opts.motion) sets.push(`localStorage.setItem('ccm.next.motion', ${JSON.stringify(opts.motion)})`)
  if (opts.reduceGlass !== undefined) sets.push(`localStorage.setItem('ccm.next.reduceGlass', '${opts.reduceGlass ? '1' : '0'}')`)
  return sets.join('; ')
}

module.exports = { uiGenScript }
