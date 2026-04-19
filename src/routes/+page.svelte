<script lang="ts">
  import { search, launch, hideWindow } from '$lib/ipc';
  import type { SearchResult } from '$lib/types';

  let query = $state('');
  let results = $state<SearchResult[]>([]);
  let selected = $state(0);
  let debounceHandle: ReturnType<typeof setTimeout> | null = null;

  $effect(() => {
    const q = query;
    if (debounceHandle) clearTimeout(debounceHandle);
    debounceHandle = setTimeout(async () => {
      try {
        results = await search(q);
      } catch (err) {
        console.error('search failed', err);
        results = [];
      }
      selected = 0;
    }, 30);
  });

  async function onKey(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') {
      selected = Math.min(selected + 1, results.length - 1);
      e.preventDefault();
    } else if (e.key === 'ArrowUp') {
      selected = Math.max(selected - 1, 0);
      e.preventDefault();
    } else if (e.key === 'Enter') {
      const r = results[selected];
      if (r) {
        try {
          await launch(r.path);
        } catch (err) {
          console.error('launch failed', err);
        }
      }
      await hideWindow();
      resetState();
    } else if (e.key === 'Escape') {
      await hideWindow();
      resetState();
    }
  }

  function resetState() {
    query = '';
    results = [];
    selected = 0;
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="root">
  <input
    type="text"
    placeholder="Buscar archivos..."
    bind:value={query}
    autofocus
  />
  <ul class="results">
    {#each results as r, i (r.id)}
      <li class:selected={i === selected}>
        <div class="name">{r.name}</div>
        <div class="path">{r.path}</div>
      </li>
    {/each}
    {#if query && results.length === 0}
      <li class="empty">No encontré nada para "{query}"</li>
    {/if}
  </ul>
</div>

<style>
  :global(html), :global(body) {
    margin: 0;
    padding: 0;
    background: transparent;
    overflow: hidden;
  }
  .root {
    background: #1e1e1e;
    color: #f0f0f0;
    border-radius: 12px;
    overflow: hidden;
    font-family: 'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif;
    height: 100vh;
    display: flex;
    flex-direction: column;
  }
  input {
    background: transparent;
    border: none;
    border-bottom: 1px solid #333;
    color: inherit;
    font-size: 18px;
    padding: 16px 20px;
    outline: none;
  }
  .results {
    list-style: none;
    margin: 0;
    padding: 4px 0;
    overflow-y: auto;
    flex: 1;
  }
  .results li {
    padding: 8px 20px;
    cursor: pointer;
  }
  .results li.selected {
    background: rgba(255, 255, 255, 0.08);
  }
  .name { font-size: 14px; }
  .path {
    font-size: 11px;
    opacity: 0.6;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .empty {
    opacity: 0.5;
    padding: 16px 20px;
  }
</style>
