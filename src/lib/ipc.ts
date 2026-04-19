import { invoke } from '@tauri-apps/api/core';
import type { SearchResult } from './types';

export async function search(query: string): Promise<SearchResult[]> {
  return await invoke<SearchResult[]>('search', { query });
}

export async function launch(id: string, path: string): Promise<void> {
  await invoke('launch', { id, path });
}

export async function hideWindow(): Promise<void> {
  await invoke('hide_window');
}
