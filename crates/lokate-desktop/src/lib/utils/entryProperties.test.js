import test from 'node:test'
import assert from 'node:assert/strict'
import { booleanSelectionState } from './entryProperties.js'

test('reports checked state and toggles an all-true selection off', () => {
  assert.deepEqual(booleanSelectionState([{ value: true }, { value: true }], 'value'), {
    total: 2,
    enabled: 2,
    all: true,
    mixed: false,
    nextValue: false
  })
})

test('reports empty state and toggles an all-false selection on', () => {
  assert.deepEqual(booleanSelectionState([{ value: false }, { value: false }], 'value'), {
    total: 2,
    enabled: 0,
    all: false,
    mixed: false,
    nextValue: true
  })
})

test('reports an indeterminate state and resolves a mixed selection to true', () => {
  assert.deepEqual(booleanSelectionState([{ value: true }, { value: false }], 'value'), {
    total: 2,
    enabled: 1,
    all: false,
    mixed: true,
    nextValue: true
  })
})
