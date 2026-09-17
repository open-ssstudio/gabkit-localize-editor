import test from 'node:test'
import assert from 'node:assert/strict'
import { defaultTableLanguage, isEnglishLanguage } from './tableLanguage.js'

test('recognizes English names and locale codes', () => {
  for (const language of ['English', 'English(en)', 'English (United States)(en-US)', 'en', 'en-GB']) {
    assert.equal(isEnglishLanguage(language), true, language)
  }
  assert.equal(isEnglishLanguage('French(fr)'), false)
})

test('defaults each table to English even when another source language is configured', () => {
  assert.equal(
    defaultTableLanguage(['Vietnamese(vi)', 'English(en)', 'French(fr)'], 'Vietnamese(vi)'),
    'English(en)'
  )
})

test('falls back to the configured source language when English is unavailable', () => {
  assert.equal(
    defaultTableLanguage(['French(fr)', 'Vietnamese(vi)'], 'Vietnamese(vi)'),
    'Vietnamese(vi)'
  )
})

test('falls back to the first table language and handles an empty table', () => {
  assert.equal(defaultTableLanguage(['French(fr)', 'German(de)'], 'Spanish(es)'), 'French(fr)')
  assert.equal(defaultTableLanguage([], 'English(en)'), 'English(en)')
  assert.equal(defaultTableLanguage([], ''), '')
})
