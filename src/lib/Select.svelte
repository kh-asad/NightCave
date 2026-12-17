<script lang="ts">
  let { label, options, value, change, hideLabel = false, onfocus, onblur }: {
    label: string; options: { value: number; text: string }[]; value: number; change: (v: number) => void
    hideLabel?: boolean; onfocus?: () => void; onblur?: () => void
  } = $props()
  // keep whatever the device holds, even if we wouldn't offer it
  const all = $derived(options.some((o) => o.value === value) ? options : [{ value, text: 'As set' }, ...options])
</script>

<label class="pick" class:bare={hideLabel}>
  <span class="label" class:sr={hideLabel}>{label}</span>
  <select {value} onchange={(e) => change(Number(e.currentTarget.value))} {onfocus} {onblur}>
    {#each all as o (o.value)}<option value={o.value}>{o.text}</option>{/each}
  </select>
</label>

<style>
  .pick { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 36px; }
  .bare { display: block; min-height: 0; }
  select {
    appearance: none; font: inherit; color: var(--ink); border: 0; border-radius: 8px; padding: 5px 28px 5px 11px;
    background: var(--fill) var(--chevron) no-repeat right 9px center; transition: opacity 100ms;
  }
  select:active { opacity: 0.6; }
  .bare select { width: 100%; }
  option { background: var(--raise); color: var(--ink); }
</style>
