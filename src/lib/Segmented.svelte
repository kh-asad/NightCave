<script lang="ts" generics="T">
  import { Spring } from './spring.svelte'

  let { label, options, value, change }: {
    label: string; options: { value: T; text: string }[]; value: T; change: (v: T) => void
  } = $props()

  const uid = $props.id()
  const at = $derived(Math.max(0, options.findIndex((o) => o.value === value)))
  // svelte-ignore state_referenced_locally
  const pos = new Spring(at, 1, 0.3)
  $effect(() => pos.to(at))
</script>

<div class="seg" role="radiogroup" aria-label={label} style:--n={options.length}>
  <div class="thumb" style:transform="translateX({pos.value * 100}%)"></div>
  {#each options as o (o.text)}
    <label class:on={o.value === value}>
      <input type="radio" name={uid} checked={o.value === value} onchange={() => change(o.value)} />{o.text}
    </label>
  {/each}
</div>

<style>
  .seg { position: relative; display: grid; grid-template-columns: repeat(var(--n), 1fr); padding: 2px; border-radius: 9px; background: var(--fill); }
  .thumb { position: absolute; inset-block: 2px; left: 2px; width: calc((100% - 4px) / var(--n)); border-radius: 7px; background: var(--raise); box-shadow: 0 1px 3px rgb(0 0 0 / 0.16); }
  label { position: relative; padding: 5px 4px; text-align: center; white-space: nowrap; color: var(--ink2); transition: color 120ms, opacity 100ms; }
  label.on { color: var(--ink); font-weight: 600; }
  label:active { opacity: 0.55; }
  input { position: absolute; inset: 0; margin: 0; opacity: 0; }
  label:has(:focus-visible) { outline: 2px solid var(--focus); outline-offset: 1px; border-radius: 7px; }
</style>
