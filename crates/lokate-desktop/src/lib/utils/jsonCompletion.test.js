import test from 'node:test'
import assert from 'node:assert/strict'
import {
  applyJsonCompletion,
  findJsonCompletionContext,
  jsonCompletionOptions
} from './jsonCompletion.js'

const items = [
  { kind: 'json', label: 'const_minion.M01001.Amount#Get.0', preview: '1' },
  { kind: 'json', label: 'const_minion.M01001.Amount#Get.1', preview: '2' },
  { kind: 'json', label: 'const_minion.M01001.SummonID', preview: '1002' },
  { kind: 'json', label: 'const_minion.item_1001.Name', preview: 'Test item' },
  { kind: 'reference', label: 'menu#start', preview: 'Start' }
]

test('finds bracketed and bare JSON tokens only', () => {
  assert.deepEqual(findJsonCompletionContext('Value [json.const_', 18), {
    start: 6,
    end: 18,
    bracketed: true,
    completed: [],
    partial: 'const_'
  })
  assert.equal(findJsonCompletionContext('notjson.const_', 14), null)
  assert.equal(findJsonCompletionContext('json.const_', 11)?.partial, 'const_')
})

test('offers one JSON path level and excludes other completion kinds', () => {
  const root = findJsonCompletionContext('[json.', 6)
  assert.deepEqual(jsonCompletionOptions(items, root).map((option) => option.segment), ['const_minion'])

  const row = findJsonCompletionContext('[json.const_minion.M01001.', 28)
  assert.deepEqual(jsonCompletionOptions(items, row).map((option) => option.segment), ['Amount#Get', 'SummonID'])
})

test('continues branches and closes scalar leaves using canonical syntax', () => {
  const branchContext = findJsonCompletionContext('json.const_minion.M010', 23)
  const branch = jsonCompletionOptions(items, branchContext)[0]
  assert.deepEqual(applyJsonCompletion('json.const_minion.M010', branchContext, branch), {
    value: '[json.const_minion.M01001.',
    cursor: 26,
    complete: false
  })

  const leafContext = findJsonCompletionContext('[json.const_minion.M01001.Sum', 31)
  const leaf = jsonCompletionOptions(items, leafContext)[0]
  assert.deepEqual(applyJsonCompletion('[json.const_minion.M01001.Sum', leafContext, leaf), {
    value: '[json.const_minion.M01001.SummonID]',
    cursor: 35,
    complete: true
  })
})

test('corrects path casing and replaces an existing closing bracket', () => {
  const value = '[json.CONST_MINION.M01001.Sum]'
  const context = findJsonCompletionContext(value, value.length - 1)
  const option = jsonCompletionOptions(items, context)[0]
  assert.deepEqual(applyJsonCompletion(value, context, option), {
    value: '[json.const_minion.M01001.SummonID]',
    cursor: 35,
    complete: true
  })
})

test('includes JSON keys when the query occurs after a prefix', () => {
  const context = findJsonCompletionContext('[json.const_minion.1001', 23)
  assert.deepEqual(
    jsonCompletionOptions(items, context).map((option) => option.segment),
    ['M01001', 'item_1001']
  )
})
