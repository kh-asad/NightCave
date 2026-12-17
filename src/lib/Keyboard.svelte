<script lang="ts">
  import type { Rgb } from './bridge'
  import { COLS, KEYS, ROWS } from './keys'

  let { lights, paint }: { lights: Rgb[]; paint?: (index: number) => void } = $props()

  const U = 10 // one quarter key
  const PAD = 17
  const W = COLS * U + 2 * PAD
  const H = ROWS * U + 2 * PAD
  let painting = false

  let from = { x: 0, y: 0 }

  // a quick stroke reports few points, so walk the line between them
  function stroke(e: PointerEvent) {
    const dx = e.clientX - from.x, dy = e.clientY - from.y
    const n = Math.max(1, Math.ceil(Math.hypot(dx, dy) / 12))
    const hit = new Set<string>()
    for (let i = 1; i <= n; i++) {
      const key = document.elementFromPoint(from.x + (dx * i) / n, from.y + (dy * i) / n)?.closest<SVGElement>('[data-key]')
      if (key?.dataset.key) hit.add(key.dataset.key)
    }
    from = { x: e.clientX, y: e.clientY }
    for (const k of hit) paint?.(Number(k))
  }
  const css = (c: Rgb) => `rgb(${c[0] | 0} ${c[1] | 0} ${c[2] | 0})`
  const level = (c: Rgb) => Math.max(...c) / 255
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<svg
  viewBox="0 0 {W} {H}" class:paintable={!!paint} role={paint ? 'group' : 'img'}
  aria-label={paint ? 'Keys to colour' : 'AULA F75'}
  onpointerdown={(e) => {
    if (!paint) return
    painting = true
    e.currentTarget.setPointerCapture(e.pointerId)
    from = { x: e.clientX, y: e.clientY }
    stroke(e)
  }}
  onpointermove={(e) => painting && stroke(e)}
  onpointerup={() => (painting = false)}
  onpointercancel={() => (painting = false)}
>
  <defs>
    <filter id="spill" x="-10%" y="-20%" width="120%" height="140%"><feGaussianBlur stdDeviation="3.6" /></filter>
  </defs>
  <rect class="edge" width={W} height={H} rx="19" />
  <rect class="body" x="1" y="1" width={W - 2} height={H - 3.5} rx="18" />
  <rect class="well" x={PAD - 5} y={PAD - 5} width={COLS * U + 10} height={ROWS * U + 10} rx="8" />
  <g transform="translate({PAD} {PAD})">
    <g filter="url(#spill)">
      {#each KEYS as k, i (k.index)}
        {#if level(lights[i]) > 0.02}
          <rect x={k.x * U - 4} y={k.y * U - 4} width={k.w * U + 8} height={4 * U + 8} rx="8" fill={css(lights[i])} />
        {/if}
      {/each}
    </g>
    {#each KEYS as k, i (k.index)}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <g
        class="key" data-key={k.index} transform="translate({k.x * U} {k.y * U})"
        role={paint ? 'button' : undefined} tabindex={paint ? 0 : undefined} aria-label={paint ? k.label || 'Space' : undefined}
        onkeydown={(e) => {
          if (paint && (e.key === 'Enter' || e.key === ' ')) {
            e.preventDefault()
            paint(k.index)
          }
        }}
      >
        <rect class="skirt" x="2" y="2" width={k.w * U - 4} height={4 * U - 4} rx="5" />
        <rect class="cap" x="4" y="2.6" width={k.w * U - 8} height={4 * U - 9.6} rx="4" />
        <text x={k.w * U / 2} y="19" class:word={k.label.length > 1}>{k.label}</text>
      </g>
    {/each}
    <g transform="translate({63 * U} {2 * U})">
      <circle class="skirt" r="18.5" />
      <circle class="cap" r="15" />
      <path class="notch" d="M0 -12.5V-7" />
    </g>
  </g>
</svg>

<style>
  svg { display: block; width: 100%; overflow: visible; user-select: none; }
  .edge { fill: #15171a; }
  .body { fill: #34383d; }
  .well { fill: #1c1f22; }
  .skirt { fill: #3f444a; }
  .cap { fill: #52585f; }
  .notch { stroke: #d9dde1; stroke-width: 2; stroke-linecap: round; }
  text { fill: #e4e7ea; font-size: 11.5px; font-weight: 500; text-anchor: middle; }
  text.word { font-size: 8.6px; letter-spacing: 0.01em; }
  .paintable { touch-action: none; cursor: crosshair; }
  .paintable .key:hover .cap { fill: #626971; }
  .key:focus-visible { outline: none; }
  .key:focus-visible .skirt { stroke: #fff; stroke-width: 2; }
</style>
