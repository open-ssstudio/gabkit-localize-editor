import test from 'node:test'
import assert from 'node:assert/strict'

const disclosure = import('./manualDisclosure.js').catch(() => ({}))

test('manual disclosure changes state only for explicit toggle and Escape actions', async () => {
  const { nextManualDisclosureState } = await disclosure
  assert.equal(typeof nextManualDisclosureState, 'function')
  assert.equal(nextManualDisclosureState(false, 'toggle'), true)
  assert.equal(nextManualDisclosureState(true, 'toggle'), false)
  assert.equal(nextManualDisclosureState(true, 'escape'), false)
  assert.equal(nextManualDisclosureState(true, 'outside'), true)
  assert.equal(nextManualDisclosureState(true, 'navigate'), true)
})
