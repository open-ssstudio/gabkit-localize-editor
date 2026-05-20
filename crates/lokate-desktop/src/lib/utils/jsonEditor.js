export function prettyJson(value) {
  return JSON.stringify(value ?? null, null, 2)
}

export function parseJsonText(value) {
  try {
    return { ok: true, value: JSON.parse(value || 'null'), error: '' }
  } catch (error) {
    return { ok: false, value: null, error: error?.message || 'Invalid JSON' }
  }
}

export function jsonSyntaxParts(value) {
  const text = value || ''
  const parts = []
  const pattern = /"(?:\\.|[^"\\])*"(?=\s*:)|"(?:\\.|[^"\\])*"|-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?|\b(?:true|false|null)\b|[{}\[\],:]/g
  let index = 0
  for (const match of text.matchAll(pattern)) {
    const start = match.index ?? 0
    if (start > index) parts.push({ type: 'plain', value: text.slice(index, start) })
    const token = match[0]
    let type = 'punctuation'
    if (token.startsWith('"')) type = text.slice(start + token.length).match(/^\s*:/) ? 'key' : 'string'
    else if (/^-?\d/.test(token)) type = 'number'
    else if (token === 'true' || token === 'false') type = 'boolean'
    else if (token === 'null') type = 'null'
    parts.push({ type, value: token })
    index = start + token.length
  }
  if (index < text.length) parts.push({ type: 'plain', value: text.slice(index) })
  return parts.length ? parts : [{ type: 'plain', value: ' ' }]
}

export function lineAtOffset(text, offset) {
  return (text.slice(0, Math.max(0, offset)).match(/\n/g)?.length || 0) + 1
}

export function lineStartOffset(text, lineNumber) {
  if (lineNumber <= 1) return 0
  let line = 1
  for (let index = 0; index < text.length; index += 1) {
    if (text[index] === '\n') {
      line += 1
      if (line === lineNumber) return index + 1
    }
  }
  return text.length
}

export function findJsonSearchMatches(text, query, limit = 1200) {
  const q = (query || '').trim()
  if (!q) return []
  const matches = []
  const pattern = new RegExp(escapeRegExp(q), 'gi')
  for (const match of text.matchAll(pattern)) {
    matches.push({ offset: match.index ?? 0, length: match[0].length })
    if (matches.length >= limit) break
  }
  return matches
}

export function findJsonPathPosition(text, path, indexedPaths = []) {
  if (!path?.length) return { line: 1, column: 0, offset: 0 }
  const indexed = indexedJsonPathPosition(text, path, indexedPaths)
  if (indexed) return indexed
  const lines = text.split('\n')
  let startLine = 0
  let foundLine = -1
  let foundColumn = 0
  for (let depth = 0; depth < path.length; depth += 1) {
    const part = String(path[depth])
    const indent = ' '.repeat((depth + 1) * 2)
    foundLine = -1
    if (/^\d+$/.test(part)) {
      const targetIndex = Number(part)
      let seen = -1
      const childIndent = indent.length
      for (let index = startLine; index < lines.length; index += 1) {
        const line = lines[index]
        const leading = line.match(/^\s*/)?.[0]?.length || 0
        if (leading < childIndent && index > startLine) break
        if (leading === childIndent && !/^\s*[\]}]/.test(line)) {
          seen += 1
          if (seen === targetIndex) {
            foundLine = index
            foundColumn = leading
            break
          }
        }
      }
    } else {
      const keyPattern = new RegExp(`^${escapeRegExp(indent)}"${escapeRegExp(part)}"\\s*:`)
      for (let index = startLine; index < lines.length; index += 1) {
        const line = lines[index]
        const leading = line.match(/^\s*/)?.[0]?.length || 0
        if (leading < indent.length && index > startLine) break
        if (keyPattern.test(line)) {
          foundLine = index
          foundColumn = line.indexOf(`"${part}"`)
          break
        }
      }
    }
    if (foundLine < 0) return null
    startLine = foundLine + 1
  }
  const offset = lineStartOffset(text, foundLine + 1) + Math.max(0, foundColumn)
  return { line: foundLine + 1, column: foundColumn, offset }
}

function indexedJsonPathPosition(text, path, indexedPaths) {
  const pathText = (path || []).map(String).join('.')
  const entry = indexedPaths?.find((item) => item.path_text === pathText)
  if (!entry?.line) return null
  const lineNumber = Number(entry.line)
  const column = Number(entry.column || 0)
  const lines = text.split('\n')
  const line = lines[lineNumber - 1]
  if (line == null) return null
  const last = String(path[path.length - 1] || '')
  if (last && !/^\d+$/.test(last) && !line.includes(`"${last}"`)) return null
  return {
    line: lineNumber,
    column,
    offset: lineStartOffset(text, lineNumber) + Math.max(0, column)
  }
}

function escapeRegExp(value) {
  return (value || '').replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
}
