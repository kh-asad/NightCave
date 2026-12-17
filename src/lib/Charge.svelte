<script lang="ts">
  // Shown while a device is on its cable: how full it is, and that it's filling.
  // On the cable neither device says how full it is, so then the bar only shows that it's filling.
  let { percent, name }: { percent: number | null; name: string } = $props()
  const known = $derived(percent !== null)
  // the F75 stops at 99 until its cable is plugged in again
  const full = $derived(known && percent! >= 99)
  const says = $derived(full ? 'Charged' : 'Charging')
</script>

<div
  class="charge" class:full class:unknown={!known}
  role="progressbar" aria-label="{name} battery" aria-valuemin="0" aria-valuemax="100"
  aria-valuenow={known ? percent : undefined} aria-valuetext="{says}{known ? `, ${percent}%` : ''}"
>
  <div class="words">
    <svg width="11" height="16" viewBox="0 0 11 16" aria-hidden="true"><path d="M6.8 0L0 9h4.2L3 16l8-9.8H6.2Z" /></svg>
    <span class="says">{says}</span>
    {#if known}<span class="n">{percent}<small>%</small></span>{/if}
  </div>
  <div class="bar"><div class="level" style:width="{known ? Math.max(4, percent!) : 100}%"><i></i></div></div>
</div>

<style>
  .charge { width: 232px; text-align: left; }
  .words { display: flex; align-items: baseline; gap: 7px; margin-bottom: 7px; }
  svg { align-self: center; fill: var(--charge); }
  .says { font-weight: 600; }
  .n { margin-left: auto; font-size: 22px; line-height: 1; font-weight: 600; letter-spacing: -0.02em; font-variant-numeric: tabular-nums; }
  small { font-size: 0.65em; color: var(--ink2); margin-left: 0.05em; letter-spacing: 0; }
  .bar { height: 12px; padding: 2px; border-radius: 6px; background: var(--line); }
  .level { position: relative; height: 100%; border-radius: 4px; background: var(--charge); overflow: hidden; transition: width 600ms cubic-bezier(0.2, 0.8, 0.3, 1); }
  i { position: absolute; inset: 0; width: 70px; background: linear-gradient(90deg, transparent, rgb(255 255 255 / 0.5), transparent); animation: run 2.2s linear infinite; }
  .full i { display: none; }
  .unknown .level { background: none; }
  .unknown i { background: linear-gradient(90deg, transparent, var(--charge), transparent); }
  @keyframes run { from { transform: translateX(-70px) } to { transform: translateX(232px) } }
  @media (prefers-reduced-motion: reduce) { i { display: none; } .unknown .level { background: var(--charge); opacity: 0.4; } }
</style>
