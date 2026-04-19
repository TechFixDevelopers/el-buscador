<script lang="ts">
  import { search, launch, hideWindow } from '$lib/ipc';
  import type { SearchResult } from '$lib/types';

  let query = $state('');
  let results = $state<SearchResult[]>([]);
  let selected = $state(0);
  let debounceHandle: ReturnType<typeof setTimeout> | null = null;

  // Load frequent-on-open as the initial list.
  $effect(() => {
    (async () => {
      try {
        results = await search('');
      } catch {
        results = [];
      }
    })();
  });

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
          await launch(r);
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

  function kindBadge(kind: SearchResult['kind']): string {
    switch (kind) {
      case 'File':   return 'Archivo';
      case 'Folder': return 'Carpeta';
      case 'App':    return 'App';
    }
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="root">
  <input
    type="text"
    placeholder="Buscar archivos y aplicaciones..."
    bind:value={query}
    autofocus
  />
  <ul class="results">
    {#each results as r, i (r.id)}
      <li class:selected={i === selected}>
        <div class="row">
          {#if r.icon}
            <img class="icon" src={r.icon} alt="" width="20" height="20" />
          {:else}
            <span class="icon-placeholder"></span>
          {/if}
          <div class="text">
            <div class="name">{r.name}</div>
            <div class="path">{r.path}</div>
          </div>
          <span class="badge">{kindBadge(r.kind)}</span>
        </div>
      </li>
    {/each}
    {#if query && results.length === 0}
      <li class="empty">No encontré nada para "{query}"</li>
    {/if}
    {#if !query && results.length === 0}
      <li class="empty">Escribí algo para buscar...</li>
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

  /* Light theme (default) — follows Windows system theme via prefers-color-scheme. */
  .root {
    --bg: rgba(255, 255, 255, 0.35);
    --fg: #1a1a1a;
    --muted: #555;
    --border: rgba(0, 0, 0, 0.08);
    --selected: rgba(0, 120, 212, 0.12);
    --badge-bg: rgba(0, 0, 0, 0.05);
    --badge-fg: #444;

    background: var(--bg);
    color: var(--fg);
    border-radius: 12px;
    overflow: hidden;
    font-family: 'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif;
    height: 100vh;
    display: flex;
    flex-direction: column;
  }

  @media (prefers-color-scheme: dark) {
    .root {
      --bg: rgba(30, 30, 30, 0.35);
      --fg: #f0f0f0;
      --muted: #aaa;
      --border: rgba(255, 255, 255, 0.08);
      --selected: rgba(255, 255, 255, 0.10);
      --badge-bg: rgba(255, 255, 255, 0.08);
      --badge-fg: #ccc;
    }
  }

  input {
    background: transparent;
    border: none;
    border-bottom: 1px solid var(--border);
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
    background: var(--selected);
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  .text {
    flex: 1;
    min-width: 0;
  }
  .name { font-size: 14px; }
  .path {
    font-size: 11px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .badge {
    font-size: 10px;
    padding: 2px 8px;
    border-radius: 4px;
    background: var(--badge-bg);
    color: var(--badge-fg);
    flex-shrink: 0;
  }
  .icon, .icon-placeholder {
    width: 20px;
    height: 20px;
    flex-shrink: 0;
    image-rendering: -webkit-optimize-contrast;
  }
  .icon-placeholder {
    display: inline-block;
    opacity: 0;
  }
  .empty {
    color: var(--muted);
    padding: 16px 20px;
  }
</style>
