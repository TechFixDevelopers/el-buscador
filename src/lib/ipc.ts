import { invoke } from '@tauri-apps/api/core';
import type { SearchResult } from './types';

export async function search(query: string): Promise<SearchResult[]> {
  return await invoke<SearchResult[]>('search', { query });
}

export async function launch(result: SearchResult): Promise<void> {
  await invoke('launch', { result });
}

export async function hideWindow(): Promise<void> {
  await invoke('hide_window');
}
