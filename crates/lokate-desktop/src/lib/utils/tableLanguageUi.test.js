import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const appSource = readFileSync(new URL('../../App.svelte', import.meta.url), 'utf8')

test('table activation uses the English-first default without a global carried preference', () => {
  assert.match(appSource, /async function chooseTable[\s\S]*?selectedLanguage = tableDefaultLanguage\(table\)/)
  assert.match(appSource, /function tableDefaultLanguage\(table\)[\s\S]*?defaultTableLanguage\(table\?\.languages, state\?\.source_language\)/)
  assert.doesNotMatch(appSource, /preferredLanguage/)
})

test('explicit navigation languages still override the table default', () => {
  assert.match(
    appSource,
    /selectedLanguage = location\.language && table\.languages\?\.includes\(location\.language\)[\s\S]*?\? location\.language[\s\S]*?: tableDefaultLanguage\(table\)/
  )
})

test('workspace refresh preserves a language that remains available', () => {
  assert.match(
    appSource,
    /selectedLanguage = active\?\.languages\?\.includes\(selectedLanguage\) \? selectedLanguage : tableDefaultLanguage\(active\)/
  )
})
