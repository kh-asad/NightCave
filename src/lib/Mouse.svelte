<script lang="ts">
  import { looks, MICE } from './looks.svelte'
  /** `picked` is the button being changed, in the order the settings list them. */
  let { picked = null, flash = null }: {
    picked?: number | null
    /** the light in the wheel, which comes on for a moment when the DPI stage changes */
    flash?: { color: string; n: number } | null
  } = $props()
  const look = $derived(MICE[looks.mouse])
</script>

<!-- 63 x 118 mm, two units to the millimetre -->
<svg viewBox="0 0 126 236" role="img" aria-label="Attack Shark R1" style="--seam:{look.seam};--gap:{look.gap};--small:{look.small}">
  <defs>
    <clipPath id="shell"><path d="M52.5 0.3C49.6 1.2 41.4 3.5 35.2 5.4C29 7.3 20.3 9.9 15.5 11.8C10.7 13.7 8.5 14.6 6.6 16.6C4.7 18.6 4.5 20.4 4.2 24C3.9 27.6 4.4 32.8 4.8 38.5C5.2 44.2 6.1 51.1 6.5 58C6.9 64.9 6.9 72.3 7 80C7.1 87.7 7 96.3 7 104C7 111.7 7.1 119.3 6.7 126C6.3 132.7 5.4 137.7 4.6 144C3.7 150.3 2.3 158.3 1.6 164C0.9 169.7 0.3 173.3 0.3 178C0.3 182.7 0.7 187.6 1.6 192C2.5 196.4 3.9 200.7 5.6 204.5C7.3 208.3 9.3 211.6 12 215C14.7 218.4 17.6 221.8 22 224.8C26.4 227.8 32.6 231.2 38.4 233C44.2 234.8 50.7 235.8 57 235.8C63.3 235.8 70.3 235.2 76.3 233.2C82.3 231.2 87.9 227.5 93 223.6C98.1 219.7 103 214.8 107 209.5C111 204.2 114.3 197.9 117 192C119.7 186.1 121.6 180.2 123 174C124.4 167.8 125.3 161.8 125.6 155C125.9 148.2 125.4 140 124.9 133C124.4 126 123.2 119.5 122.4 113C121.6 106.5 120.6 100.5 120.2 94C119.8 87.5 119.7 81.3 119.8 74C119.9 66.7 120.4 57.3 120.6 50C120.8 42.7 121.5 34.8 121.2 30C120.9 25.2 120.5 24 119 21.4C117.5 18.8 114.6 16.4 112 14.4C109.4 12.4 107.3 11.1 103.4 9.3C99.5 7.5 93.8 5.1 88.6 3.6C83.4 2.1 74.9 0.9 72.2 0.3V5.5H52.5Z" /></clipPath>
    <linearGradient id="body" x2="0" y2="1">
      <stop stop-color={look.body[0]} /><stop offset=".5" stop-color={look.body[1]} /><stop offset=".78" stop-color={look.body[2]} /><stop offset="1" stop-color={look.body[3]} />
    </linearGradient>
    <linearGradient id="sides" x2="1">
      <stop stop-color={look.shade} stop-opacity=".34" /><stop offset=".13" stop-color={look.shade} stop-opacity=".05" /><stop offset=".3" stop-color={look.shade} stop-opacity="0" />
      <stop offset=".8" stop-color={look.shade} stop-opacity="0" /><stop offset="1" stop-color={look.shade} stop-opacity=".26" />
    </linearGradient>
    <radialGradient id="shine"><stop stop-color="#fff" stop-opacity={look.shine} /><stop offset="1" stop-color="#fff" stop-opacity="0" /></radialGradient>
    <linearGradient id="tread" x2="0" y2="1"><stop stop-color="#131416" /><stop offset=".45" stop-color="#3b3d41" /><stop offset="1" stop-color="#101113" /></linearGradient>
    <filter id="glow" x="-60%" y="-40%" width="220%" height="180%"><feGaussianBlur stdDeviation="3" /></filter>
  </defs>
  <g clip-path="url(#shell)">
    <rect width="126" height="236" fill="url(#body)" />
    <ellipse cx="50" cy="126" rx="44" ry="44" fill="url(#shine)" />
    <rect width="126" height="236" fill="url(#sides)" />
    <path class="button" class:picked={picked === 0} d="M52.5 0V62H62.5V118C45 117.5 30 113 21 109C16.5 106.8 14.6 102 14 97L6.2 18L3 0Z" />
    <path class="button" class:picked={picked === 1} d="M72.2 0V62H62.5V118C80 117.5 94 114.5 104 110.8C109.5 108.5 113 105 113.6 99L119.4 24L123 0Z" />
    <path class="seam" d="M6.2 18L14 97C14.6 102 16.5 106.8 21 109C30 113 45 117.5 62.5 118C80 117.5 94 114.5 104 110.8C109.5 108.5 113 105 113.6 99L119.4 24M62.5 62V118" />
    <path class="gap" d="M52.5 5.5H72.2V30H52.5Z" />
    <path class="wall" d="M52.5 0V30M72.2 0V30" />
  </g>
  <rect class="slot" x="52.6" y="26.8" width="19.8" height="36" rx="5" />
  <rect class="wheel" class:picked={picked === 2} x="54.6" y="27.8" width="16" height="34" rx="3.5" />
  {#if flash}
    <!-- shines out around the tyre, which stays dark -->
    {#key flash.n}
      <g class="flash" fill={flash.color}>
        <rect x="52.6" y="26.8" width="19.8" height="36" rx="5" filter="url(#glow)" />
        <rect x="52.6" y="26.8" width="19.8" height="36" rx="5" />
        <rect x="54.6" y="27.8" width="16" height="34" rx="3.5" fill="#fff" opacity="0.35" />
      </g>
    {/key}
  {/if}
  <rect x="56.8" y="27.4" width="11.7" height="34.8" rx="2" fill="url(#tread)" />
  {#each { length: 14 }, i}<path class="rib" d="M57.4 {31 + i * 2.2}L67.9 {29.6 + i * 2.2}" />{/each}
  <rect class="dpi" class:picked={picked === 5} x="57.4" y="77.7" width="10.2" height="22" rx="5.1" />
  <path class="side" class:picked={picked === 3} d="M8.6 72.6C9.8 76 11.6 92 12.3 107.2H7.2C6.6 96 6.7 84 7.4 75.5C7.6 73.2 8.2 72 8.6 72.6Z" />
  <path class="side" class:picked={picked === 4} d="M7.3 111.2H12.7C13.6 122 13.4 134 12.2 143.5C11.8 146.8 10 147 9.2 145.2C8.3 142.5 7.3 127 7.3 111.2Z" />
</svg>

<style>
  svg { display: block; width: 100%; overflow: visible; }
  .button { fill: #fff; fill-opacity: 0.06; }
  .seam { fill: none; stroke: var(--seam); stroke-width: 0.8; stroke-linejoin: round; }
  .gap { fill: var(--gap); }
  .wall { stroke: var(--seam); stroke-opacity: 0.55; stroke-width: 1; }
  .slot { fill: #1c1d1f; }
  .wheel { fill: #ececec; }
  .rib { stroke: #000; stroke-opacity: 0.5; stroke-width: 0.8; }
  .dpi { fill: var(--small); stroke: var(--seam); stroke-width: 0.8; }
  .side { fill: var(--small); stroke: var(--seam); stroke-opacity: 0.7; stroke-width: 0.6; stroke-linejoin: round; }
  .button, .wheel, .dpi, .side { transition: fill 140ms ease-out, fill-opacity 140ms ease-out; }
  .flash { pointer-events: none; opacity: 0; animation: flash 2.2s ease-out; }
  @keyframes flash { 0%, 55% { opacity: 1 } to { opacity: 0 } }
  .picked { fill: #6fa892; fill-opacity: 1; }
</style>
