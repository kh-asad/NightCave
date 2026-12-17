<script lang="ts">
  import { untrack } from 'svelte'
  import type { Rgb } from './bridge'

  // `input` follows the hand, `change` is called once it lets go.
  let { value, input, change }: { value: Rgb; input: (c: Rgb) => void; change: (c: Rgb) => void } = $props()

  type Hsv = { h: number; s: number; v: number }
  const toRgb = ({ h, s, v }: Hsv): Rgb => {
    const f = (n: number) => {
      const k = (n + h / 60) % 6
      return Math.round(255 * v * (1 - s * Math.max(0, Math.min(k, 4 - k, 1))))
    }
    return [f(5), f(3), f(1)]
  }
  const toHsv = ([r, g, b]: Rgb, old?: Hsv): Hsv => {
    const max = Math.max(r, g, b), d = max - Math.min(r, g, b)
    const h = max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4
    return { h: d ? h * 60 : (old?.h ?? 0), s: max ? d / max : (old?.s ?? 0), v: max / 255 }
  }
  const same = (a: Rgb, b: Rgb) => a.every((x, i) => x === b[i])
  const hex = (c: Rgb) => c.map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase()

  // svelte-ignore state_referenced_locally
  let at = $state.raw(toHsv(value))
  const rgb = $derived(toRgb(at))
  let dragging = false
  // grey has no hue and black no strength, so keep the ones the hand last chose
  $effect(() => {
    const v = value
    untrack(() => { if (!dragging && !same(toRgb(at), v)) at = toHsv(v, at) })
  })

  let plane: HTMLElement
  const clamp = (x: number) => Math.min(1, Math.max(0, x))
  function follow(next: Hsv) {
    at = next
    input(toRgb(next))
  }
  function move(e: PointerEvent) {
    const r = plane.getBoundingClientRect()
    follow({ ...at, s: clamp((e.clientX - r.left) / r.width), v: 1 - clamp((e.clientY - r.top) / r.height) })
  }
  function done() {
    if (!dragging) return
    dragging = false
    change(toRgb(at))
  }
  const ARROWS: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }
  function key(e: KeyboardEvent) {
    const step = ARROWS[e.key]
    if (!step) return
    e.preventDefault()
    const by = e.shiftKey ? 0.1 : 0.02
    dragging = true
    follow({ ...at, s: clamp(at.s + step[0] * by), v: clamp(at.v + step[1] * by) })
  }

  type Typed = Event & { currentTarget: HTMLInputElement }
  function typed(c: Rgb) {
    at = toHsv(c, at)
    change(c)
  }
  function typedHex(e: Typed) {
    let t = e.currentTarget.value.trim().replace(/^#/, '')
    if (/^[0-9a-f]{3}$/i.test(t)) t = [...t].map((x) => x + x).join('')
    if (/^[0-9a-f]{6}$/i.test(t)) typed([0, 2, 4].map((i) => parseInt(t.slice(i, i + 2), 16)) as Rgb)
    e.currentTarget.value = hex(toRgb(at)) // tidy it, or go back if it wasn't a colour
  }
  function typedPart(i: number, e: Typed) {
    const t = e.currentTarget.value.trim()
    if (/^\d+$/.test(t)) typed(rgb.map((x, j) => (j === i ? Math.min(255, Number(t)) : x)) as Rgb)
    e.currentTarget.value = String(toRgb(at)[i])
  }
  const enter = (e: KeyboardEvent & { currentTarget: HTMLInputElement }) => {
    e.stopPropagation() // typing here isn't a shortcut
    if (e.key === 'Enter') e.currentTarget.blur()
  }
</script>

<div class="editor" style:--hue="hsl({at.h} 100% 50%)" style:--now="rgb({rgb.join(' ')})">
  <div
    class="plane" bind:this={plane} role="slider" tabindex="0" aria-label="Strength and brightness"
    aria-valuenow={Math.round(at.s * 100)} aria-valuetext="{Math.round(at.s * 100)}% strength, {Math.round(at.v * 100)}% brightness"
    onpointerdown={(e) => { e.currentTarget.setPointerCapture(e.pointerId); dragging = true; move(e) }}
    onpointermove={(e) => dragging && move(e)} onpointerup={done} onpointercancel={done}
    onkeydown={key} onkeyup={done} onblur={done}
  >
    <i style:left="{at.s * 100}%" style:top="{(1 - at.v) * 100}%"></i>
  </div>
  <input
    class="hue" type="range" min="0" max="359" aria-label="Hue" value={Math.round(at.h)}
    oninput={(e) => { dragging = true; follow({ ...at, h: Number(e.currentTarget.value) }) }} onchange={done}
  />
  <div class="fields">
    <label><input value={hex(rgb)} maxlength="7" spellcheck="false" autocomplete="off" onchange={typedHex} onkeydown={enter} onfocus={(e) => e.currentTarget.select()} /><span>Hex</span></label>
    {#each ['R', 'G', 'B'] as n, i (n)}
      <label><input inputmode="numeric" value={rgb[i]} maxlength="3" aria-label={['Red', 'Green', 'Blue'][i]} onchange={(e) => typedPart(i, e)} onkeydown={enter} onfocus={(e) => e.currentTarget.select()} /><span>{n}</span></label>
    {/each}
  </div>
</div>

<style>
  .plane { position: relative; height: 104px; border-radius: 9px; touch-action: none; cursor: crosshair; background: linear-gradient(transparent, #000), linear-gradient(90deg, #fff, var(--hue)); }
  .plane i { position: absolute; width: 18px; height: 18px; margin: -9px; border-radius: 50%; background: var(--now); border: 2.5px solid #fff; box-shadow: 0 0 0 0.5px rgb(0 0 0 / 0.4), 0 1px 4px rgb(0 0 0 / 0.5); pointer-events: none; }
  .hue { appearance: none; display: block; width: 100%; height: 14px; margin: 12px 0; border-radius: 7px; background: linear-gradient(90deg, red, #ff0 16.7%, lime 33.3%, cyan 50%, blue 66.7%, #f0f 83.3%, red); }
  .hue::-webkit-slider-thumb { appearance: none; width: 18px; height: 18px; border-radius: 50%; background: var(--hue); border: 2.5px solid #fff; box-shadow: 0 0 0 0.5px rgb(0 0 0 / 0.4), 0 1px 4px rgb(0 0 0 / 0.5); }
  .fields { display: grid; grid-template-columns: 1.7fr 1fr 1fr 1fr; gap: 6px; }
  .fields input { width: 100%; font: inherit; font-variant-numeric: tabular-nums; color: inherit; text-align: center; padding: 4px 2px; border: 0; border-radius: 7px; background: var(--fill); user-select: text; }
  .fields span { display: block; text-align: center; font-size: 12px; color: var(--ink2); margin-top: 2px; }
</style>
