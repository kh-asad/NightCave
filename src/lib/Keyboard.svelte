<script lang="ts">
  import type { Rgb } from './bridge'
  import { COLS, KEYS, ROWS } from './keys'
  import { KEYBOARDS, looks, sides } from './looks.svelte'

  let { lights, paint, bar = 0, moving = false }: {
    lights: Rgb[]; paint?: (index: number) => void
    /** the light bar's mode, as the keyboard numbers them */
    bar?: number
    moving?: boolean
  } = $props()
  const BAR = ['', 'filling', 'breathing', '']

  const U = 10 // one quarter key
  const PAD = 22, TOP = 20
  const W = COLS * U + 2 * PAD
  const H = ROWS * U + TOP + 21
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
  const level = (c: Rgb) => Math.max(...c) / 255
  // a dim light is a see-through one, or it would darken the white case
  const pure = (c: Rgb) => `rgb(${c.map((v) => Math.round(v / level(c))).join(' ')})`

  const look = $derived(KEYBOARDS[looks.keyboard])
  const tones = $derived.by(() => {
    const of = ({ face, text }: { face: string; text: string }) => {
      const s = sides(face)
      return `--face:${face};--text:${text};--cap:${s.cap};--right:${s.right};--front:${s.front}`
    }
    return { letter: of(look.letter), mod: of(look.mod), accent: of(look.accent) }
  })

  // the drawn legends, and where the word beside them starts
  const ICONS: Record<string, [string, number]> = {
    Backspace: ['M17 18H25M20.5 15L17 18L20.5 21', 27.5],
    Tab: ['M9 6.5V11M22 8.7H10M13 6.5L10 8.7L13 10.9M22 22V26.5M9 24.3H21M18 22L21 24.3L18 26.5', 8],
    Enter: ['M13.5 18.5H27.5V14.5M18 15.5L13.5 18.5L18 21.5', 31],
    Shift: ['M14.5 10.5L20.5 17H17.3V23.5H11.7V17H8.5Z', 24],
    '↑': ['M17 22.5V9.5M14 13.5L17 9.5L20 13.5', 0],
    '↓': ['M17 9.5V22.5M14 18.5L17 22.5L20 18.5', 0],
    '←': ['M23.5 16H10.5M14.5 13L10.5 16L14.5 19', 0],
    '→': ['M10.5 16H23.5M19.5 13L23.5 16L19.5 19', 0],
  }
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
    <filter id="spill" x="-10%" y="-20%" width="120%" height="140%"><feGaussianBlur stdDeviation="3" /></filter>
    <linearGradient id="case" x2="0" y2="1"><stop stop-color={look.body[0]} /><stop offset="1" stop-color={look.body[1]} /></linearGradient>
    <linearGradient id="metal" x2="1" y2="1"><stop stop-color="#f4f4f3" /><stop offset=".45" stop-color="#8f908f" /><stop offset=".7" stop-color="#d9dad8" /><stop offset="1" stop-color="#6d6e6d" /></linearGradient>
    <linearGradient id="dish" x2="1"><stop stop-color="#fff" stop-opacity="0" /><stop offset="1" stop-color="#fff" stop-opacity=".1" /></linearGradient>
    <filter id="bar-glow" filterUnits="userSpaceOnUse" x="40" y="-14" width="40" height="72"><feGaussianBlur stdDeviation="3" /></filter>
  </defs>
  <rect fill={look.edge} width={W} height={H} rx="17" />
  <rect class="body" width={W} height={H - 2.5} rx="17" />
  <rect class="lip" stroke-opacity={look.lip} x="4.5" y="4.5" width={W - 9} height={H - 15} rx="12" />
  <g transform="translate({PAD} {TOP})">
    <!-- the openings in the case, in the key grid's own units -->
    <path class="well" d="M.5 .5H39.5V39.5H.5ZM80.5 .5H239.5V39.5H80.5ZM253.5 .5H412.5V39.5H253.5ZM426.5 .5H585.5V39.5H426.5ZM.5 56.5H639.5V255.5H520.5V215.5H499.5V255.5H.5Z" />
    <rect class="slot" x="57.7" y="4.5" width="4.2" height="34.5" rx="2" />
    {#if bar}
      <!-- its lights are white only, whatever colour the keys have -->
      <g class="bar {moving ? BAR[bar] : ''}">
        <!-- blurred from outside, so the glow stays soft where the filling stops -->
        <g class="halo" filter="url(#bar-glow)"><rect class="lit" x="56.5" y="4" width="6.6" height="35.5" rx="3" /></g>
        <rect class="lit" x="58.1" y="4.9" width="3.4" height="33.7" rx="1.7" />
      </g>
    {/if}
    <rect class="slot" x="-7.8" y="152" width="3" height="7.5" rx="1.5" />
    <g filter="url(#spill)">
      {#each KEYS as k, i (k.index)}
        {#if level(lights[i]) > 0.02}
          <rect x={k.x * U - 2.5} y={k.y * U - 2.5} width={k.w * U + 5} height={4 * U + 5} rx="5" fill={pure(lights[i])} opacity={level(lights[i])} />
        {/if}
      {/each}
    </g>
    {#each KEYS as k, i (k.index)}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <g
        class="key" style={tones[k.tone]} data-key={k.index} transform="translate({k.x * U} {k.y * U})"
        role={paint ? 'button' : undefined} tabindex={paint ? 0 : undefined} aria-label={paint ? k.label || 'Space' : undefined}
        onkeydown={(e) => {
          if (paint && (e.key === 'Enter' || e.key === ' ')) {
            e.preventDefault()
            paint(k.index)
          }
        }}
      >
        <rect class="cap" x="1.7" y="1.7" width={k.w * U - 3.4} height={4 * U - 3.4} rx="2.6" />
        <path class="right" d="M{k.w * U - 1.9} 2.5V{4 * U - 2.2}L{k.w * U - 6} {4 * U - 9}V4Z" />
        <path class="front" d="M2.2 {4 * U - 1.8}H{k.w * U - 2.2}L{k.w * U - 6} {4 * U - 9.5}H6Z" />
        {#if level(lights[i]) > 0.02}
          <rect x="1.7" y="1.7" width={k.w * U - 3.4} height={4 * U - 3.4} rx="2.6" fill={pure(lights[i])} opacity={level(lights[i]) * 0.5} />
        {/if}
        <rect class="face" x="4.6" y="2.6" width={k.w * U - 9.2} height={4 * U - 11.2} rx="3.6" />
        <rect x="4.6" y="2.6" width={k.w * U - 9.2} height={4 * U - 11.2} rx="3.6" fill="url(#dish)" />
        {#if k.shifted}
          <text class="pair" x="8" y="13">{k.shifted}</text><text class="pair" x="8" y="24.5">{k.label}</text>
        {:else if ICONS[k.label]}
          {@const [path, x] = ICONS[k.label]}
          <path class="icon" d={path} />
          {#if x}<text class="word" {x} y={k.label === 'Tab' ? 18.8 : 20.5}>{k.label}</text>{/if}
        {:else}
          <text class:word={k.label.length > 1} x="8" y={k.label.length > 1 ? 20.5 : 15}>{k.label}</text>
        {/if}
        {#if k.label === 'F' || k.label === 'J'}<path class="bump" d="M15.5 28.5H24.5" />{/if}
      </g>
    {/each}
    <g transform="translate(623 17)">
      <circle class="rim" r="25" />
      <circle r="24.3" fill="url(#metal)" />
      <circle fill={look.knob} r="18.8" />
    </g>
  </g>
</svg>

<style>
  svg { display: block; width: 100%; overflow: visible; user-select: none; }
  .body { fill: url(#case); }
  .lip { fill: none; stroke: #fff; }
  .well { fill: #23241f; stroke: #23241f; stroke-width: 6; stroke-linejoin: round; }
  .slot { fill: #373534; }
  .bar { fill: #fff; }
  .halo { fill: #dfeaff; opacity: 0.75; }
  .breathing { animation: breathe 3s ease-in-out infinite; }
  .filling .lit { animation: fill 1.8s steps(8) infinite; }
  @keyframes breathe { 50% { opacity: 0.08 } }
  @keyframes fill { from { clip-path: inset(0 0 100%) } 75%, to { clip-path: inset(0 0 0%) } }
  @media (prefers-reduced-motion: reduce) { .bar, .bar .lit { animation: none; } }
  .cap { fill: var(--cap); }
  .right { fill: var(--right); }
  .front { fill: var(--front); }
  .face { fill: var(--face); }
  .rim { fill: #8b8b88; }
  text { fill: var(--text); font: 700 12.5px Arial, 'Segoe UI', sans-serif; }
  text.word { font-size: 7.4px; letter-spacing: 0.03em; }
  text.pair { font-size: 9.6px; }
  .icon { fill: none; stroke: var(--text); stroke-width: 1.2; stroke-linejoin: round; }
  .bump { stroke: var(--front); stroke-width: 1.2; stroke-linecap: round; }
  .paintable { touch-action: none; cursor: crosshair; }
  .paintable .key:hover .face { stroke: #2f7a62; stroke-width: 1.8; }
  .key:focus-visible { outline: none; }
  .key:focus-visible .face { stroke: #2f7a62; stroke-width: 2.6; }
</style>
