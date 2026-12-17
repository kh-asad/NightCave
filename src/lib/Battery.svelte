<script lang="ts">
  let { percent, charging = false, size = 'large', approx = false }: {
    percent: number | null; charging?: boolean; size?: 'large' | 'small'; approx?: boolean
  } = $props()
  const known = $derived(percent !== null)
  const low = $derived(percent !== null && percent <= 20 && !charging)
</script>

{#if percent !== null || charging}
  <span class="battery {size}" class:low class:charging aria-label="Battery{known ? `${approx ? ' about' : ''} ${percent}%` : ''}{charging ? ', charging' : ''}">
    <svg viewBox="0 0 30 14" aria-hidden="true">
      <rect class="shell" x=".75" y=".75" width="25.500" height="12.500" rx="4" />
      <path class="tip" d="M28 5v4c1-.3 1.500-1 1.500-2S29 5.300 28 5Z" />
      <rect class="level" x="2.500" y="2.500" width={Math.max(1.5, (22 * (known ? percent! : 0)) / 100)} height="9" rx="2.400" />
      {#if charging}<path class="bolt" d="M14.600 1.500L9.500 7.800h3.300l-.9 4.700L17 6.200h-3.300Z" />{/if}
    </svg>
    {#if known}<span class="n" aria-hidden="true">{percent}<small>%</small></span>{/if}
  </span>
{/if}

<style>
  .battery { display: inline-flex; align-items: center; gap: 0.36em; font-variant-numeric: tabular-nums; }
  .large { font-size: 34px; font-weight: 600; letter-spacing: -0.025em; line-height: 1; }
  .small { font-size: 14px; font-weight: 600; }
  svg { height: 0.5em; min-height: 12px; overflow: visible; }
  small { font-size: 0.6em; font-weight: 600; margin-left: 0.06em; letter-spacing: 0; color: var(--ink2); }
  .small small { font-size: 1em; color: inherit; }
  .shell { fill: none; stroke: var(--ink2); stroke-width: 1.500; }
  .tip { fill: var(--ink2); }
  .level { fill: var(--ink); }
  .charging .level { fill: var(--charge); }
  .low .level { fill: var(--low); }
  .low .n { color: var(--low); }
  .bolt { fill: var(--ink); stroke: var(--desk); stroke-width: 1.600; paint-order: stroke; }
</style>
