<script lang="ts">
  import type { Rgb } from './bridge'
  let { lights }: { lights: Rgb[] } = $props()
</script>

<svg viewBox="0 0 34 20" width="34" height="20" aria-hidden="true">
  <rect width="34" height="20" rx="4.5" fill="#171b19" />
  {#each lights as c, i (i)}
    <rect x={3 + (i % 6) * 4.8} y={3 + Math.floor(i / 6) * 4.9} width="4" height="4.1" rx="1.1" fill={Math.max(...c) > 20 ? `rgb(${c.map(Math.round).join(' ')})` : '#3d4540'} />
  {/each}
</svg>
