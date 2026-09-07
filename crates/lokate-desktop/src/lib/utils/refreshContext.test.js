import test from 'node:test'
import assert from 'node:assert/strict'

const refreshContext = import('./refreshContext.js').catch(() => ({}))

test('table views target the selected table while every other context targets the workspace', async () => {
  const { contextualRefreshTarget } = await refreshContext
  assert.equal(typeof contextualRefreshTarget, 'function')
  assert.deepEqual(contextualRefreshTarget('editor', 'ui'), { scope: 'table', table: 'ui' })
  assert.deepEqual(contextualRefreshTarget('formats', 'formats'), { scope: 'table', table: 'formats' })
  assert.deepEqual(contextualRefreshTarget('editor', ''), { scope: 'workspace', table: '' })
  assert.deepEqual(contextualRefreshTarget('sprites', 'ui'), { scope: 'workspace', table: '' })
})

test('table refresh reports only unsaved work that it can replace', async () => {
  const { affectedRefreshDrafts } = await refreshContext
  assert.equal(typeof affectedRefreshDrafts, 'function')
  assert.deepEqual(affectedRefreshDrafts('table', {
    rowDirty: true,
    workflowDirty: true,
    jsonDirty: true,
    styleDirty: true,
    appSettingsDirty: true,
    glossaryDirty: true,
    gameContextDirty: true,
    referenceAliasDirty: true
  }), ['row translation', 'workflow notes'])
})

test('workspace refresh reports every unsaved editor with stable user-facing labels', async () => {
  const { affectedRefreshDrafts } = await refreshContext
  assert.equal(typeof affectedRefreshDrafts, 'function')
  assert.deepEqual(affectedRefreshDrafts('workspace', {
    rowDirty: true,
    workflowDirty: false,
    jsonDirty: true,
    styleDirty: true,
    appSettingsDirty: true,
    glossaryDirty: true,
    gameContextDirty: true,
    referenceAliasDirty: true
  }), [
    'row translation',
    'JSON data',
    'style data',
    'application settings',
    'glossary',
    'game context',
    'reference aliases'
  ])
})

test('workflow dirty tracking compares the editable status and notes', async () => {
  const { workflowHasChanges } = await refreshContext
  assert.equal(typeof workflowHasChanges, 'function')
  const saved = { status: 'Todo', comment: 'Needs context', context: 'Menu title' }
  assert.equal(workflowHasChanges(saved, { ...saved }), false)
  assert.equal(workflowHasChanges(saved, { ...saved, comment: 'Ready' }), true)
  assert.equal(workflowHasChanges(saved, { ...saved, status: 'Done' }), true)
})

test('refreshed selections keep an available value and otherwise choose the first result', async () => {
  const { refreshedSelection } = await refreshContext
  assert.equal(typeof refreshedSelection, 'function')
  assert.equal(refreshedSelection('hero', ['menu', 'hero']), 'hero')
  assert.equal(refreshedSelection('missing', ['menu', 'hero']), 'menu')
  assert.equal(refreshedSelection('missing', []), '')
})
