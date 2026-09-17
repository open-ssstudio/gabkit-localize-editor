export function booleanSelectionState(items, field) {
  const total = items.length
  const enabled = items.reduce((count, item) => count + (item?.[field] ? 1 : 0), 0)
  const all = total > 0 && enabled === total
  return {
    total,
    enabled,
    all,
    mixed: enabled > 0 && enabled < total,
    nextValue: !all
  }
}
