let NucleoMatcherCtor = null
let nucleoLoadStarted = false

function ensureNucleoMatcher() {
  if (NucleoMatcherCtor || nucleoLoadStarted) return
  nucleoLoadStarted = true
  import('nucleo-matcher-wasm')
    .then((module) => {
      NucleoMatcherCtor = module.NucleoMatcher
    })
    .catch((error) => {
      console.warn('Nucleo WASM matcher unavailable; using JS fuzzy fallback.', error)
    })
}

export function fuzzyFilter(entries, queryText, limit) {
  const q = normalizeSearchText(queryText)
  if (!q) return entries.slice(0, limit).map((entry) => entry.item)
  return nucleoScoreEntries(entries, [q], limit).map((entry) => entry.item)
}

export function nucleoScoreEntries(entries, patterns, limit) {
  ensureNucleoMatcher()
  if (!entries.length) return []
  if (!NucleoMatcherCtor) return fallbackScoreEntries(entries, patterns, limit)
  const haystacks = entries.map((entry) => normalizeSearchText(entry.search))
  const matcher = new NucleoMatcherCtor(haystacks, {
    matchPaths: true,
    preferPrefix: true,
    caseMatching: 'ignore',
    normalization: 'smart'
  })
  const best = new Map()
  try {
    for (const pattern of patterns) {
      const query = normalizeSearchText(pattern)
      if (!query) continue
      let result = null
      try {
        result = matcher.matchPatternIndexed(query, {
          maxResults: limit,
          caseMatching: 'ignore',
          normalization: 'smart'
        })
      } catch {
        result = matcher.matchLiteralIndexed(query, 'fuzzy', {
          maxResults: limit,
          caseMatching: 'ignore',
          normalization: 'smart'
        })
      }
      const indices = result?.indices || []
      const scores = result?.scores || []
      for (let position = 0; position < indices.length; position += 1) {
        const index = indices[position]
        const score = Number(scores[position] || 0)
        const current = best.get(index)
        if (!current || score > current.score) {
          best.set(index, { item: entries[index].item, score, index })
        }
      }
    }
  } finally {
    matcher.free?.()
  }
  return [...best.values()]
    .sort((left, right) => right.score - left.score || left.index - right.index)
    .slice(0, limit)
}

function fallbackScoreEntries(entries, patterns, limit) {
  const queries = patterns.map(normalizeSearchText).filter(Boolean)
  if (!queries.length) return entries.slice(0, limit).map((entry, index) => ({ item: entry.item, score: 0, index }))
  const best = new Map()
  entries.forEach((entry, index) => {
    const haystack = normalizeSearchText(entry.search)
    for (const query of queries) {
      const score = fallbackScore(haystack, query)
      if (score == null) continue
      const current = best.get(index)
      if (!current || score > current.score) {
        best.set(index, { item: entry.item, score, index })
      }
    }
  })
  return [...best.values()]
    .sort((left, right) => right.score - left.score || left.index - right.index)
    .slice(0, limit)
}

function fallbackScore(haystack, query) {
  if (!query) return 0
  const exact = haystack.indexOf(query)
  if (exact >= 0) return 10000 - exact
  let cursor = 0
  let score = 0
  for (const char of query) {
    const next = haystack.indexOf(char, cursor)
    if (next < 0) return null
    score += Math.max(1, 100 - (next - cursor))
    cursor = next + 1
  }
  return score
}

export function normalizeSearchText(value) {
  return (value || '')
    .toString()
    .normalize('NFKD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .trim()
}

export function searchTerms(value) {
  return normalizeSearchText(value)
    .split(/[\s#._:/\\\-[\](){}]+/)
    .filter(Boolean)
}
