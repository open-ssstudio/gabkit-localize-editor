const JSON_PREFIX = 'json.'

export function jsonCompletionItemsFromFiles(files) {
  const items = []
  for (const file of files || []) {
    if (!file?.key) continue
    for (const entry of file.paths || []) {
      if (!entry?.path_text || entry.value_type === 'object' || entry.value_type === 'array') continue
      const label = `${file.key}.${entry.path_text}`
      items.push({
        kind: 'json',
        label,
        value: `[json.${label}]`,
        preview: entry.scalar_preview || ''
      })
    }
  }
  return items
}

export function findJsonCompletionContext(value, cursor = String(value || '').length) {
  const text = String(value || '')
  const end = Math.max(0, Math.min(Number.isFinite(cursor) ? cursor : text.length, text.length))
  const prefix = text.slice(0, end)
  const bracketedIndex = prefix.toLowerCase().lastIndexOf(`[${JSON_PREFIX}`)
  const bareIndex = prefix.toLowerCase().lastIndexOf(JSON_PREFIX)
  const start = bracketedIndex >= 0 && bareIndex === bracketedIndex + 1
    ? bracketedIndex
    : Math.max(bracketedIndex, bareIndex)
  if (start < 0) return null

  const bracketed = prefix[start] === '['
  if (!bracketed && start > 0 && /[A-Za-z0-9_]/.test(prefix[start - 1])) return null

  const token = prefix.slice(start)
  const expectedPrefix = bracketed ? `[${JSON_PREFIX}` : JSON_PREFIX
  if (!token.toLowerCase().startsWith(expectedPrefix) || /[\s\]]/.test(token)) return null

  const body = token.slice(expectedPrefix.length)
  const segments = body.split('.')
  const partial = segments.pop() || ''
  return {
    start,
    end,
    bracketed,
    completed: segments,
    partial
  }
}

export function jsonCompletionOptions(items, context, limit = 80) {
  if (!context) return []
  const completed = context.completed.map((segment) => segment.toLowerCase())
  const partial = context.partial.toLowerCase()
  const grouped = new Map()

  for (const item of items || []) {
    if (item?.kind !== 'json' || !item.label) continue
    const segments = String(item.label).split('.')
    if (segments.length <= completed.length) continue
    if (completed.some((segment, index) => segments[index]?.toLowerCase() !== segment)) continue

    const next = segments[completed.length]
    if (!next) continue
    const key = next.toLowerCase()
    const matchIndex = key.indexOf(partial)
    if (matchIndex < 0) continue
    let option = grouped.get(key)
    if (!option) {
      option = {
        segment: next,
        path: segments.slice(0, completed.length + 1).join('.'),
        leaf: segments.length === completed.length + 1,
        preview: '',
        descendants: 0,
        numeric: /^\d+$/.test(next),
        matchIndex
      }
      grouped.set(key, option)
    }
    option.descendants += 1
    if (segments.length === completed.length + 1) {
      option.leaf = true
      option.preview = item.preview || ''
    }
  }

  return [...grouped.values()]
    .sort((left, right) => {
      if (left.matchIndex !== right.matchIndex) return left.matchIndex - right.matchIndex
      if (left.numeric !== right.numeric) return left.numeric ? 1 : -1
      return left.segment.localeCompare(right.segment, undefined, { numeric: true, sensitivity: 'base' })
    })
    .slice(0, limit)
}

export function applyJsonCompletion(value, context, option) {
  const text = String(value || '')
  if (!context || !option) return { value: text, cursor: context?.end ?? text.length, complete: false }

  const path = option.path
  const replacement = option.leaf ? `[json.${path}]` : `[json.${path}.`
  let suffixStart = context.end
  if (text[suffixStart] === ']') suffixStart += 1
  const nextValue = `${text.slice(0, context.start)}${replacement}${text.slice(suffixStart)}`
  return {
    value: nextValue,
    cursor: context.start + replacement.length,
    complete: option.leaf
  }
}

export function jsonCompletionDescription(option) {
  if (!option) return ''
  if (option.leaf) return option.preview || 'JSON value'
  const label = option.numeric ? 'Array item' : 'JSON branch'
  return `${label} · ${option.descendants} ${option.descendants === 1 ? 'value' : 'values'}`
}
