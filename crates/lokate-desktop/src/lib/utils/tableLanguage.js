export function isEnglishLanguage(language) {
  const normalized = String(language || '').trim().toLowerCase()
  if (!normalized) return false
  if (/^english(?:\s|\(|$)/.test(normalized)) return true

  const locale = [...normalized.matchAll(/\(([^()]+)\)/g)].at(-1)?.[1]?.trim() || normalized
  return /^en(?:[-_][a-z0-9]+)*$/.test(locale)
}

export function defaultTableLanguage(languages, sourceLanguage = '') {
  const available = Array.isArray(languages) ? languages.filter(Boolean) : []
  return available.find(isEnglishLanguage)
    || (available.includes(sourceLanguage) ? sourceLanguage : '')
    || available[0]
    || sourceLanguage
    || ''
}
