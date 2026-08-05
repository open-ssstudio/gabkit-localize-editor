import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const css = readFileSync(new URL('../../style.css', import.meta.url), 'utf8')

function zIndexesFor(selector) {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  return [...css.matchAll(new RegExp(`${escaped}\\s*\\{([^}]+)\\}`, 'g'))]
    .flatMap((match) => [...match[1].matchAll(/z-index:\s*(\d+)/g)])
    .map((match) => Number(match[1]))
}

test('JSON suggestions paint above the Edit Value modal backdrop', () => {
  const popupLayers = zIndexesFor('.json-autocomplete-menu')
  const modalLayers = zIndexesFor('.modal-backdrop')

  assert.ok(popupLayers.length, 'JSON autocomplete must declare a stacking layer')
  assert.ok(modalLayers.length, 'modal backdrop must declare a stacking layer')
  assert.ok(popupLayers.at(-1) > modalLayers.at(-1), `expected popup layer ${popupLayers.at(-1)} to exceed modal layer ${modalLayers.at(-1)}`)
})
