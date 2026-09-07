const workspaceDraftLabels = [
  ['rowDirty', 'row translation'],
  ['workflowDirty', 'workflow notes'],
  ['jsonDirty', 'JSON data'],
  ['styleDirty', 'style data'],
  ['appSettingsDirty', 'application settings'],
  ['glossaryDirty', 'glossary'],
  ['gameContextDirty', 'game context'],
  ['referenceAliasDirty', 'reference aliases']
]

export function contextualRefreshTarget(tab, selectedTable) {
  if ((tab === 'editor' || tab === 'formats') && selectedTable) {
    return { scope: 'table', table: selectedTable }
  }
  return { scope: 'workspace', table: '' }
}

export function affectedRefreshDrafts(scope, dirtyState) {
  const labels = scope === 'table'
    ? workspaceDraftLabels.slice(0, 2)
    : workspaceDraftLabels
  return labels.filter(([key]) => dirtyState[key]).map(([, label]) => label)
}

export function workflowHasChanges(saved, current) {
  return saved.status !== current.status
    || saved.comment !== current.comment
    || saved.context !== current.context
}

export function refreshedSelection(preferred, available) {
  if (available.includes(preferred)) return preferred
  return available[0] || ''
}
