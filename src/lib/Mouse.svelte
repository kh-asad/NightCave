<script lang="ts">
  import type { Rgb } from './bridge'
  /** `picked` is the button being changed, in the order the settings list them. */
  let { light = null, picked = null }: { light?: Rgb | null; picked?: number | null } = $props()
</script>

<!-- 63 x 118 mm, two units to the millimetre -->
<svg viewBox="0 0 126 236" role="img" aria-label="Attack Shark R1">
  <defs>
    <clipPath id="shell"><path d="M63 2C35 2 15 12 11 40C8 62 13 82 12 106C11 130 3 148 4 172C6 212 30 234 63 234S120 212 122 172C123 148 115 130 114 106C113 82 118 62 115 40C111 12 91 2 63 2Z" /></clipPath>
    <linearGradient id="curve" x1="0" x2="1">
      <stop offset="0" stop-color="#000" stop-opacity=".34" /><stop offset=".2" stop-color="#000" stop-opacity="0" />
      <stop offset=".8" stop-color="#000" stop-opacity="0" /><stop offset="1" stop-color="#000" stop-opacity=".34" />
    </linearGradient>
  </defs>
  <g clip-path="url(#shell)">
    <rect class="shell" width="126" height="236" />
    <path class="button" class:picked={picked === 0} d="M0 0H61.4V96C44 98 26 103 0 116Z" />
    <path class="button" class:picked={picked === 1} d="M126 0H64.6V96C82 98 100 103 126 116Z" />
    <rect width="126" height="236" fill="url(#curve)" />
    <path class="seam" d="M0 117.5C26 104.500 44 99.500 63 97.500C82 99.500 100 104.500 126 117.500" />
  </g>
  <rect class="slot" x="54" y="24" width="18" height="42" rx="9" />
  <rect class="wheel" class:picked={picked === 2} x="57.500" y="28" width="11" height="34" rx="5.500" />
  {#each [34, 39.500, 45, 50.500, 56] as y}<path class="rib" d="M59 {y}H67" />{/each}
  <rect class="small" class:picked={picked === 5} x="57" y="74" width="12" height="17" rx="5" />
  <circle cx="63" cy="106" r="1.900" fill={light ? `rgb(${light.join(' ')})` : '#22262a'} />
  <path class="small" class:picked={picked === 3} d="M9.400 70C11.200 70 13.400 71 14 74C15 81 15.400 87 15.200 94C15.200 95.500 14.400 96 13.400 96H11.700C12 88 11 79 9.400 70Z" />
  <path class="small" class:picked={picked === 4} d="M11.900 99H13.600C14.800 99 15.200 99.800 15.200 101C15 109 14.200 115 12.600 121C12 123 10.600 124 8.800 124C11 116 11.900 108 11.900 99Z" />
</svg>

<style>
  svg { display: block; width: 100%; overflow: visible; }
  .shell { fill: #4a5056; }
  .button { fill: #535a61; }
  .seam { fill: none; stroke: #2b2f33; stroke-width: 1.4; }
  .slot { fill: #23272b; }
  .wheel { fill: #6b737b; }
  .rib { stroke: #454b51; stroke-width: 1.5; }
  .small { fill: #2b2f33; }
  .button, .wheel, .small { transition: fill 140ms ease-out; }
  .picked { fill: #e8ebee; }
</style>
