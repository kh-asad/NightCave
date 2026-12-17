<script lang="ts">
  import { Spring } from './spring.svelte'
  let { label, note = '', value, change }: { label: string; note?: string; value: boolean; change: (v: boolean) => void } = $props()
  // svelte-ignore state_referenced_locally
  const pos = new Spring(value ? 1 : 0, 1, 0.28)
  $effect(() => pos.to(value ? 1 : 0))
</script>

<button class="toggle" role="switch" aria-checked={value} onclick={() => change(!value)}>
  <span class="text"><span class="label">{label}</span>{#if note}<span class="note">{note}</span>{/if}</span>
  <span class="pill" class:on={value}><i style:transform="translateX({pos.value * 16}px)"></i></span>
</button>

<style>
  .toggle { display: flex; align-items: center; justify-content: space-between; gap: 16px; width: 100%; min-height: 36px; text-align: left; border-radius: 8px; }
  .text { display: grid; }
  .pill { flex: none; width: 40px; height: 24px; padding: 2px; border-radius: 12px; background: var(--line-strong); transition: background 160ms ease-out; }
  .pill.on { background: var(--ink); }
  i { display: block; width: 20px; height: 20px; border-radius: 10px; background: var(--knob); box-shadow: 0 1px 3px rgb(0 0 0 / 0.3); transition: width 120ms ease-out; }
  .on i { background: var(--desk); }
  .toggle:active i { width: 23px; }
  .toggle:active .on i { margin-left: -3px; }
</style>
