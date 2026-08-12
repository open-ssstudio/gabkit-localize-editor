import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const app = readFileSync(new URL('../../App.svelte', import.meta.url), 'utf8')
const notifications = readFileSync(new URL('../components/NotificationStack.svelte', import.meta.url), 'utf8')
const css = readFileSync(new URL('../../style.css', import.meta.url), 'utf8')

function functionBody(source, name, nextName) {
  const start = source.indexOf(`function ${name}`)
  const end = source.indexOf(`function ${nextName}`, start)
  assert.ok(start >= 0 && end > start, `expected ${name} before ${nextName}`)
  return source.slice(start, end)
}

test('explicit activation replaces the Git-ignore notice while refreshes leave it alone', () => {
  const activation = functionBody(app, 'activateWorkspace', 'openWorkspace')
  const refresh = functionBody(app, 'applyRefreshedWorkspace', 'resetWorkspaceLazyData')

  assert.match(activation, /gitignoreNotice\s*=\s*openedState\.gitignore_warning\s*\|\|\s*null/)
  assert.doesNotMatch(refresh, /gitignoreNotice/)
})

test('the Git-ignore notice is persistent and has one explicit confirmation action', () => {
  assert.match(notifications, /export let persistentNotice = null/)
  assert.match(notifications, /export let persistentBusy = false/)
  assert.match(notifications, /class="toast warning gitignore-notice"/)
  assert.match(notifications, /dispatch\('confirmPersistent'\)/)
  assert.match(notifications, /persistentBusy \? 'Adding…' : 'OK'/)
  assert.doesNotMatch(notifications, /setTimeout/)
  assert.match(app, /on:confirmPersistent=\{confirmGitignoreNotice\}/)
})

test('OK creates a missing file but only dismisses warnings for existing files', () => {
  const confirmation = functionBody(app, 'confirmGitignoreNotice', 'run')

  assert.match(confirmation, /notice\.reason !== 'missing_file'/)
  assert.match(confirmation, /gitignoreNotice = null/)
  assert.match(confirmation, /invoke\('create_workspace_gitignore', \{ path: workspace \}\)/)
  assert.match(confirmation, /gitignoreNoticeSaving = true/)
  assert.match(confirmation, /pushNotification\(log, 'error'\)/)
})

test('long paths and suggested contents remain bounded at compact widths', () => {
  assert.match(css, /\.gitignore-notice\s*\{[^}]*max-height:[^}]*overflow:\s*auto/s)
  assert.match(css, /\.gitignore-notice-path\s*\{[^}]*overflow-wrap:\s*anywhere/s)
  assert.match(css, /\.gitignore-notice pre\s*\{[^}]*max-height:[^}]*overflow:\s*auto[^}]*white-space:\s*pre-wrap/s)
})
