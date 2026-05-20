import { invoke } from '@tauri-apps/api/core'

export function invokeCommand(command, args = {}) {
  return invoke(command, args)
}
