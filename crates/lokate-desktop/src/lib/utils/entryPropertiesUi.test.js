import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const app = readFileSync(new URL('../../App.svelte', import.meta.url), 'utf8')
const css = readFileSync(new URL('../../style.css', import.meta.url), 'utf8')

test('entry properties precede bulk AI and replace separate dynamic actions', () => {
  const properties = app.indexOf('<section class="bulk-entry-properties"')
  const ai = app.indexOf('<section class="bulk-ai-workspace"')
  assert.ok(properties >= 0 && ai > properties)
  assert.doesNotMatch(app, /bulk-dynamic-actions/)
})

test('Link is limited to linkable tables and structure-editing roles', () => {
  assert.match(app, /\{#if activeTable\?\.is_linkable\}/)
  assert.match(app, /disabled=\{!canEditStructure \|\| busy\}/)
  assert.match(app, /invoke\('set_link_keys'/)
})

test('mixed checkboxes expose native and accessible indeterminate state', () => {
  assert.match(app, /use:setIndeterminate=\{selectedDynamicStringRowsMixed\}/)
  assert.match(app, /use:setIndeterminate=\{selectedLinkStringRowsMixed\}/)
  assert.match(app, /aria-checked=\{selectedDynamicStringRowsMixed \? 'mixed'/)
  assert.match(app, /aria-checked=\{selectedLinkStringRowsMixed \? 'mixed'/)
  assert.match(css, /\.entry-property-row:focus-within/)
  assert.match(css, /@media \(forced-colors: active\)/)
})
