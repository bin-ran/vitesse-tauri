import { invoke } from '@tauri-apps/api/core'

export function sendMessage(text: string): Promise<string> {
  return invoke<string>('message', { text })
}
