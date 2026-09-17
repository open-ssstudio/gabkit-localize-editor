export function nextManualDisclosureState(open, action) {
  if (action === 'toggle') return !open
  if (action === 'escape') return false
  return open
}
