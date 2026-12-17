<script lang="ts">
  import { rubberband, Spring, Tracker } from './spring.svelte'

  let { label, value, max, text = String, change }: {
    label: string; value: number; max: number; text?: (v: number) => string; change: (v: number) => void
  } = $props()

  const KNOB = 22
  let track: HTMLElement
  let width = $state(200)
  let held = $state<number | null>(null) // the step under the pointer while dragging
  // svelte-ignore state_referenced_locally
  const pos = new Spring(value / max, 0.9, 0.3)
  const speed = new Tracker()
  let grab = 0

  $effect(() => { if (held === null) pos.to(value / max) })

  function move(e: PointerEvent) {
    const span = width - KNOB
    const raw = e.clientX - track.getBoundingClientRect().left - KNOB / 2 - grab
    const over = raw < 0 ? raw : raw > span ? raw - span : 0
    const x = (raw - over + rubberband(over, 40)) / span
    pos.jump(x)
    speed.add(x)
    held = Math.round(Math.min(1, Math.max(0, x)) * max)
  }
  function down(e: PointerEvent) {
    track.setPointerCapture(e.pointerId)
    const knob = track.getBoundingClientRect().left + KNOB / 2 + pos.value * (width - KNOB)
    grab = Math.abs(e.clientX - knob) <= KNOB ? e.clientX - knob : 0
    move(e)
  }
  function up() {
    if (held === null) return
    const v = held
    pos.to(v / max, speed.velocity)
    change(v)
    held = null
  }
  function key(e: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1, Home: -max, End: max }[e.key]
    if (!step) return
    e.preventDefault()
    change(Math.min(max, Math.max(0, value + step)))
  }
  const now = $derived(held ?? value)
</script>

<div class="row">
  <span class="label">{label}</span><span class="value">{text(now)}</span>
</div>
<div
  class="track" class:held={held !== null} bind:this={track} bind:clientWidth={width}
  role="slider" tabindex="0" aria-label={label} aria-valuemin="0" aria-valuemax={max} aria-valuenow={now} aria-valuetext={text(now)}
  onpointerdown={down} onpointermove={(e) => held !== null && move(e)} onpointerup={up} onpointercancel={up} onkeydown={key}
>
  <div class="rail"></div>
  <div class="fill" style:width="{KNOB / 2 + Math.max(0, pos.value) * (width - KNOB)}px"></div>
  <div class="knob" style:transform="translateX({pos.value * (width - KNOB)}px)"><i></i></div>
</div>

<style>
  .track { position: relative; height: 32px; touch-action: none; border-radius: 8px; }
  .rail, .fill { position: absolute; top: 14px; height: 4px; border-radius: 2px; }
  .rail { inset-inline: 0; background: var(--line); }
  .fill { background: var(--ink); }
  .knob { position: absolute; top: 5px; width: 22px; height: 22px; }
  .knob i { display: block; height: 100%; border-radius: 50%; background: var(--knob); box-shadow: 0 0 0 0.5px rgb(0 0 0 / 0.18), 0 1.5px 4px rgb(0 0 0 / 0.28); transition: transform 160ms ease-out; }
  .held .knob i { transform: scale(1.14); }
</style>
