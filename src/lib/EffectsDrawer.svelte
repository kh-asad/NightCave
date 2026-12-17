<script lang="ts">
  import EffectIcon from './EffectIcon.svelte'
  import { EFFECTS, icon } from './effects'
  import { devices } from './store.svelte'

  let { open, toggle }: { open: boolean; toggle: () => void } = $props()
  const s = $derived(devices.lighting.shown)
</script>

<button class="head" aria-expanded={open} aria-controls="effects" aria-label="Effects" title={open ? 'Collapse (Ctrl+B)' : 'Expand (Ctrl+B)'} onclick={toggle}>
  <svg width="20" height="16" viewBox="0 0 20 16" aria-hidden="true">
    <rect x=".8" y=".8" width="18.4" height="14.4" rx="3.6" /><path d="M7.3 1v14" /><path class="way" class:open d="M11.8 5.2L14.600 8l-2.8 2.8" />
  </svg>
  <span>Effects</span>
</button>
<div id="effects" class="list" class:locked={devices.keyboard.bluetooth} role="radiogroup" aria-label="Effects">
  {#each EFFECTS as e (e.id)}
    <label class:on={e.id === s?.effect} title={open ? undefined : e.name}>
      <input type="radio" name="effect" aria-label={e.name} checked={e.id === s?.effect} disabled={!s || devices.keyboard.bluetooth} onchange={() => s && devices.lighting.set({ ...s, effect: e.id })} />
      <EffectIcon lights={icon(e.id, s?.slots[e.id - 1], devices.palettes.shown?.[e.id])} />
      <span>{e.name}</span>
    </label>
  {/each}
</div>

<style>
  .head { flex: none; display: flex; align-items: center; gap: 19px; height: 40px; padding: 0 11px; margin-bottom: 2px; border-radius: 10px; font-size: 15px; font-weight: 600; white-space: nowrap; text-align: left; }
  .head:hover { background: var(--fill); }
  .head:active { opacity: 0.6; }
  .head svg { flex: none; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .way { transform-origin: 13.2px 8px; transition: transform 300ms cubic-bezier(0.2, 0.8, 0.3, 1); }
  .way.open { transform: rotate(180deg); }
  .list { flex: 1; min-height: 0; display: flex; flex-direction: column; overflow: hidden auto; scrollbar-width: none; gap: 1px; }
  label { position: relative; flex: 1 0 33px; max-height: 40px; display: flex; align-items: center; gap: 12px; padding: 0 4px; border-radius: 9px; white-space: nowrap; transition: opacity 100ms; }
  label:hover { background: var(--fill); }
  label:active { opacity: 0.55; }
  /* the same as the settings beside it: only to look at */
  .locked label { opacity: 0.45; }
  .locked label:hover { background: none; }
  .locked .on, .locked .on:hover { opacity: 0.8; background: var(--fill); color: var(--ink); }
  .on, .on:hover { background: var(--ink); color: var(--desk); font-weight: 600; }
  label > :global(svg) { flex: none; }
  input { position: absolute; inset: 0; margin: 0; opacity: 0; }
  label:has(:focus-visible) { outline: 2px solid var(--focus); outline-offset: -2px; }
  .on:has(:focus-visible) { outline-color: var(--desk); outline-offset: -4px; }
</style>
